// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Multi-physics mesh payload prototype and closed-shell mass-property integration.
//!
//! The mesh container currently emits one preview cluster. It is not a production
//! meshlet partitioner. Physical mass properties are computed at the whole-solid
//! level and are never inferred from vertex-density sums or open meshlet fragments.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::error::Error;
use std::fmt::{Display, Formatter};

/// Visual attributes plus nominal material parameters.
///
/// The per-vertex material fields are metadata only. They are not integrated to
/// obtain mass. Mass properties require an explicit uniform density argument.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[repr(C)]
pub struct MultiPhysicsVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Nominal density in kg/m^3; not used as a per-vertex mass weight.
    pub mass_density: f64,
    /// Young's modulus in Pa.
    pub elastic_modulus: f32,
    /// Thermal conductivity in W/(m*K).
    pub thermal_conductivity: f32,
    /// Acoustic impedance in Pa*s/m.
    pub acoustic_impedance: f32,
}

/// Bounds for the current single-cluster preview representation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MeshBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// One geometry cluster. Physical properties belong to the complete solid,
/// not to this potentially open fragment.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MultiPhysicsMeshlet {
    pub vertex_offset: u32,
    pub vertex_count: u32,
    pub index_offset: u32,
    pub index_count: u32,
    pub bounds: MeshBounds,
}

/// Whole-solid mass properties computed from a validated closed triangle shell.
///
/// The result is an integration result, not a complete physical qualification:
/// self-intersection testing and density-source review remain independent gates.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MassProperties {
    pub volume_m3: f64,
    pub mass_kg: f64,
    pub center_of_mass_m: [f64; 3],
    /// Full symmetric inertia tensor about the center of mass, kg*m^2.
    pub inertia_tensor_com_kg_m2: [[f64; 3]; 3],
    /// Explicitly NOT_RUN until an independent intersection checker is integrated.
    pub self_intersection_check: String,
}

/// Compiled mesh payload. The current meshlet list contains one preview cluster.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MultiPhysicsMeshletMesh {
    pub vertices: Vec<MultiPhysicsVertex>,
    /// 32-bit indices; 8-bit truncation is not supported.
    pub indices: Vec<u32>,
    pub meshlets: Vec<MultiPhysicsMeshlet>,
    /// None means no physical integration was requested or qualified.
    pub mass_properties: Option<MassProperties>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeshValidationError {
    EmptyVertices,
    EmptyIndices,
    IndexCountNotTriangleList,
    IndexOutOfBounds {
        index: u32,
        vertex_count: usize,
    },
    NonFinitePosition {
        vertex: usize,
    },
    PhysicsGeometryVertexCountMismatch {
        render_vertices: usize,
        physics_vertices: usize,
    },
    PhysicsGeometryMismatch {
        vertex: usize,
    },
    NonFiniteVertexAttribute {
        vertex: usize,
    },
    RepeatedTriangleIndex {
        triangle: usize,
    },
    DegenerateTriangle {
        triangle: usize,
    },
    UnusedVertex {
        vertex: usize,
    },
    OpenOrNonManifoldEdge {
        a: u32,
        b: u32,
        incidence: usize,
    },
    InconsistentEdgeOrientation {
        a: u32,
        b: u32,
    },
    NonManifoldVertex {
        vertex: usize,
    },
    DisconnectedShell,
    InvalidDensity,
    DensityMetadataMismatch {
        vertex: usize,
    },
    ZeroOrNonFiniteVolume,
    InvalidInertiaTensor,
    NonFiniteResult,
}

impl Display for MeshValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyVertices => write!(formatter, "mesh has no vertices"),
            Self::EmptyIndices => write!(formatter, "mesh has no triangle indices"),
            Self::IndexCountNotTriangleList => {
                write!(formatter, "index count is not divisible by three")
            }
            Self::IndexOutOfBounds {
                index,
                vertex_count,
            } => write!(
                formatter,
                "index {index} is outside vertex count {vertex_count}"
            ),
            Self::NonFinitePosition { vertex } => {
                write!(formatter, "vertex {vertex} has a non-finite position")
            }
            Self::PhysicsGeometryVertexCountMismatch {
                render_vertices,
                physics_vertices,
            } => write!(
                formatter,
                concat!(
                    "render vertex count {render_vertices} differs from physical geometry ",
                    "count {physics_vertices}"
                )
            ),
            Self::PhysicsGeometryMismatch { vertex } => write!(
                formatter,
                concat!(
                    "render vertex {vertex} does not match the f32 projection of its ",
                    "physical source position"
                )
            ),
            Self::NonFiniteVertexAttribute { vertex } => {
                write!(
                    formatter,
                    "vertex {vertex} has a non-finite normal, UV, or material field"
                )
            }
            Self::RepeatedTriangleIndex { triangle } => {
                write!(formatter, "triangle {triangle} repeats a vertex index")
            }
            Self::DegenerateTriangle { triangle } => {
                write!(formatter, "triangle {triangle} is degenerate")
            }
            Self::UnusedVertex { vertex } => {
                write!(
                    formatter,
                    "vertex {vertex} is not referenced by any triangle"
                )
            }
            Self::OpenOrNonManifoldEdge { a, b, incidence } => write!(
                formatter,
                "edge ({a}, {b}) has {incidence} incident faces; expected exactly two"
            ),
            Self::InconsistentEdgeOrientation { a, b } => {
                write!(
                    formatter,
                    "edge ({a}, {b}) has inconsistent face orientation"
                )
            }
            Self::NonManifoldVertex { vertex } => {
                write!(
                    formatter,
                    "vertex {vertex} does not have a single cyclic face link"
                )
            }
            Self::DisconnectedShell => {
                write!(formatter, "mass integration requires one connected shell")
            }
            Self::InvalidDensity => {
                write!(formatter, "density must be finite and strictly positive")
            }
            Self::DensityMetadataMismatch { vertex } => write!(
                formatter,
                "vertex {vertex} density metadata does not match the requested uniform density"
            ),
            Self::ZeroOrNonFiniteVolume => {
                write!(formatter, "mesh has zero or non-finite signed volume")
            }
            Self::InvalidInertiaTensor => {
                write!(
                    formatter,
                    "central inertia tensor is not positive semidefinite within tolerance"
                )
            }
            Self::NonFiniteResult => {
                write!(
                    formatter,
                    "mass-property integration produced a non-finite result"
                )
            }
        }
    }
}

impl Error for MeshValidationError {}

impl MultiPhysicsMeshletMesh {
    /// Build a geometry-only single-cluster preview payload.
    ///
    /// This checks indices, finite positions and non-degenerate triangles. It
    /// intentionally does not imply closed-solid or mass-property validity.
    pub fn try_build(
        vertices: Vec<MultiPhysicsVertex>,
        indices: Vec<u32>,
    ) -> Result<Self, MeshValidationError> {
        let positions = positions_f64(&vertices);
        validate_triangle_mesh(&positions, &indices)?;
        for (vertex_index, vertex) in vertices.iter().enumerate() {
            let finite = vertex.normal.iter().all(|value| value.is_finite())
                && vertex.uv.iter().all(|value| value.is_finite())
                && vertex.mass_density.is_finite()
                && vertex.elastic_modulus.is_finite()
                && vertex.thermal_conductivity.is_finite()
                && vertex.acoustic_impedance.is_finite();
            if !finite {
                return Err(MeshValidationError::NonFiniteVertexAttribute {
                    vertex: vertex_index,
                });
            }
        }

        let vertex_count =
            u32::try_from(vertices.len()).map_err(|_| MeshValidationError::IndexOutOfBounds {
                index: u32::MAX,
                vertex_count: vertices.len(),
            })?;
        let index_count = u32::try_from(indices.len())
            .map_err(|_| MeshValidationError::IndexCountNotTriangleList)?;

        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for vertex in &vertices {
            for ((minimum, maximum), position) in
                min.iter_mut().zip(max.iter_mut()).zip(vertex.position)
            {
                *minimum = (*minimum).min(position);
                *maximum = (*maximum).max(position);
            }
        }

        let meshlet = MultiPhysicsMeshlet {
            vertex_offset: 0,
            vertex_count,
            index_offset: 0,
            index_count,
            bounds: MeshBounds { min, max },
        };

        Ok(Self {
            vertices,
            indices,
            meshlets: vec![meshlet],
            mass_properties: None,
        })
    }

    /// Attach whole-solid mass properties for an explicitly uniform density.
    ///
    /// This supports one connected, closed, consistently oriented shell.
    /// Self-intersection testing is not performed here and remains a separate
    /// qualification gate. Variable-density composites are deliberately rejected.
    pub fn with_uniform_density_mass_properties(
        self,
        density_kg_m3: f64,
    ) -> Result<Self, MeshValidationError> {
        let positions = positions_f64(&self.vertices);
        self.with_uniform_density_mass_properties_from_positions(&positions, density_kg_m3)
    }

    /// Attach whole-solid mass properties using a separate high-precision
    /// physical source geometry. The `positions_m` array must use the same
    /// vertex ordering and its f32 projection must match the render payload.
    /// This prevents render quantization from silently changing the physical
    /// source. High-precision positions are not stored in the runtime payload.
    pub fn with_uniform_density_mass_properties_from_positions(
        mut self,
        positions_m: &[[f64; 3]],
        density_kg_m3: f64,
    ) -> Result<Self, MeshValidationError> {
        if positions_m.len() != self.vertices.len() {
            return Err(MeshValidationError::PhysicsGeometryVertexCountMismatch {
                render_vertices: self.vertices.len(),
                physics_vertices: positions_m.len(),
            });
        }
        if !density_kg_m3.is_finite() || density_kg_m3 <= 0.0 {
            return Err(MeshValidationError::InvalidDensity);
        }
        for (vertex_index, (render_vertex, physical_position)) in
            self.vertices.iter().zip(positions_m).enumerate()
        {
            let projected = [
                physical_position[0] as f32,
                physical_position[1] as f32,
                physical_position[2] as f32,
            ];
            if projected != render_vertex.position {
                return Err(MeshValidationError::PhysicsGeometryMismatch {
                    vertex: vertex_index,
                });
            }
            if render_vertex.mass_density.to_bits() != density_kg_m3.to_bits() {
                return Err(MeshValidationError::DensityMetadataMismatch {
                    vertex: vertex_index,
                });
            }
        }
        self.mass_properties = Some(integrate_closed_shell_uniform_density(
            positions_m,
            &self.indices,
            density_kg_m3,
        )?);
        Ok(self)
    }

    /// Serialize the payload for deterministic local fixtures and experiments.
    pub fn cook_binary(&self) -> Result<Vec<u8>, bincode::Error> {
        bincode::serialize(self)
    }

    /// Deserialize a previously cooked payload.
    pub fn load_binary(bytes: &[u8]) -> Result<Self, bincode::Error> {
        bincode::deserialize(bytes)
    }
}

/// Integrate volume, center of mass and the full central inertia tensor.
///
/// Preconditions enforced here: finite coordinates, valid non-degenerate
/// triangles, a single connected indexed shell, and exactly two oppositely
/// oriented faces per undirected edge. This routine does not test geometric
/// self-intersections, nested cavities, or material-region overlaps.
pub fn integrate_closed_shell_uniform_density(
    positions_m: &[[f64; 3]],
    indices: &[u32],
    density_kg_m3: f64,
) -> Result<MassProperties, MeshValidationError> {
    if !density_kg_m3.is_finite() || density_kg_m3 <= 0.0 {
        return Err(MeshValidationError::InvalidDensity);
    }
    let scale = validate_triangle_mesh(positions_m, indices)?;
    validate_closed_connected_shell(positions_m.len(), indices)?;

    // Integrate around the bounding-box centre to reduce cancellation when
    // the mesh is far from the world origin.
    let mut bounds_min = [f64::INFINITY; 3];
    let mut bounds_max = [f64::NEG_INFINITY; 3];
    for point in positions_m {
        for ((minimum, maximum), coordinate) in bounds_min
            .iter_mut()
            .zip(bounds_max.iter_mut())
            .zip(point.iter().copied())
        {
            *minimum = minimum.min(coordinate);
            *maximum = maximum.max(coordinate);
        }
    }
    let reference = [
        0.5 * (bounds_min[0] + bounds_max[0]),
        0.5 * (bounds_min[1] + bounds_max[1]),
        0.5 * (bounds_min[2] + bounds_max[2]),
    ];

    let mut volume = CompensatedSum::default();
    let mut first_moment = [CompensatedSum::default(); 3];
    // Symmetric second moment order: xx, yy, zz, xy, xz, yz.
    let mut second_moment = [CompensatedSum::default(); 6];

    for triangle in indices.chunks_exact(3) {
        let a = subtract(positions_m[triangle[0] as usize], reference);
        let b = subtract(positions_m[triangle[1] as usize], reference);
        let c = subtract(positions_m[triangle[2] as usize], reference);
        let tetra_volume = dot(a, cross(b, c)) / 6.0;
        let sum = add(add(a, b), c);

        volume.add(tetra_volume);
        for (moment, coordinate) in first_moment.iter_mut().zip(sum) {
            moment.add(tetra_volume * coordinate / 4.0);
        }

        let q = [
            sum[0] * sum[0] + a[0] * a[0] + b[0] * b[0] + c[0] * c[0],
            sum[1] * sum[1] + a[1] * a[1] + b[1] * b[1] + c[1] * c[1],
            sum[2] * sum[2] + a[2] * a[2] + b[2] * b[2] + c[2] * c[2],
            sum[0] * sum[1] + a[0] * a[1] + b[0] * b[1] + c[0] * c[1],
            sum[0] * sum[2] + a[0] * a[2] + b[0] * b[2] + c[0] * c[2],
            sum[1] * sum[2] + a[1] * a[2] + b[1] * b[2] + c[1] * c[2],
        ];
        for (accumulator, value) in second_moment.iter_mut().zip(q) {
            accumulator.add(tetra_volume * value / 20.0);
        }

        if !tetra_volume.is_finite() {
            return Err(MeshValidationError::NonFiniteResult);
        }
    }

    let signed_volume = volume.value();
    let minimum_volume = (scale * scale * scale).max(f64::MIN_POSITIVE) * 1.0e-14;
    if !signed_volume.is_finite() || signed_volume.abs() <= minimum_volume {
        return Err(MeshValidationError::ZeroOrNonFiniteVolume);
    }

    // A consistent global winding reversal changes only the common sign.
    let orientation_sign = signed_volume.signum();
    let volume_m3 = signed_volume.abs();
    let local_center = [
        first_moment[0].value() * orientation_sign / volume_m3,
        first_moment[1].value() * orientation_sign / volume_m3,
        first_moment[2].value() * orientation_sign / volume_m3,
    ];
    let center_of_mass_m = add(local_center, reference);
    let mass_kg = density_kg_m3 * volume_m3;

    let q = second_moment.map(|sum| sum.value() * orientation_sign * density_kg_m3);
    let q_matrix = [[q[0], q[3], q[4]], [q[3], q[1], q[5]], [q[4], q[5], q[2]]];
    let trace_q = q[0] + q[1] + q[2];
    let inertia_origin = [
        [trace_q - q_matrix[0][0], -q_matrix[0][1], -q_matrix[0][2]],
        [-q_matrix[1][0], trace_q - q_matrix[1][1], -q_matrix[1][2]],
        [-q_matrix[2][0], -q_matrix[2][1], trace_q - q_matrix[2][2]],
    ];

    let center_squared = dot(local_center, local_center);
    let mut inertia_tensor_com_kg_m2 = inertia_origin;
    for (row, inertia_row) in inertia_tensor_com_kg_m2.iter_mut().enumerate() {
        for (column, entry) in inertia_row.iter_mut().enumerate() {
            let parallel_axis = mass_kg
                * (if row == column { center_squared } else { 0.0 }
                    - local_center[row] * local_center[column]);
            *entry -= parallel_axis;
        }
    }

    if !mass_kg.is_finite()
        || !center_of_mass_m.iter().all(|value| value.is_finite())
        || !inertia_tensor_com_kg_m2
            .iter()
            .flatten()
            .all(|value| value.is_finite())
    {
        return Err(MeshValidationError::NonFiniteResult);
    }
    if !inertia_tensor_is_positive_semidefinite(&inertia_tensor_com_kg_m2) {
        return Err(MeshValidationError::InvalidInertiaTensor);
    }

    Ok(MassProperties {
        volume_m3,
        mass_kg,
        center_of_mass_m,
        inertia_tensor_com_kg_m2,
        self_intersection_check: "NOT_RUN".to_owned(),
    })
}

fn validate_triangle_mesh(
    positions: &[[f64; 3]],
    indices: &[u32],
) -> Result<f64, MeshValidationError> {
    if positions.is_empty() {
        return Err(MeshValidationError::EmptyVertices);
    }
    if indices.is_empty() {
        return Err(MeshValidationError::EmptyIndices);
    }
    if !indices.len().is_multiple_of(3) {
        return Err(MeshValidationError::IndexCountNotTriangleList);
    }

    let mut bounds_min = [f64::INFINITY; 3];
    let mut bounds_max = [f64::NEG_INFINITY; 3];
    for (vertex, point) in positions.iter().enumerate() {
        if !point.iter().all(|coordinate| coordinate.is_finite()) {
            return Err(MeshValidationError::NonFinitePosition { vertex });
        }
        for ((minimum, maximum), coordinate) in bounds_min
            .iter_mut()
            .zip(bounds_max.iter_mut())
            .zip(point.iter().copied())
        {
            *minimum = (*minimum).min(coordinate);
            *maximum = (*maximum).max(coordinate);
        }
    }
    let extent = subtract(bounds_max, bounds_min);
    let scale = dot(extent, extent).sqrt();
    if !scale.is_finite() || scale <= 0.0 {
        return Err(MeshValidationError::DegenerateTriangle { triangle: 0 });
    }
    let twice_area_tolerance = scale * scale * 1.0e-12;

    let mut referenced = vec![false; positions.len()];
    for (triangle_index, triangle) in indices.chunks_exact(3).enumerate() {
        let [a, b, c] = [triangle[0], triangle[1], triangle[2]];
        for index in [a, b, c] {
            if index as usize >= positions.len() {
                return Err(MeshValidationError::IndexOutOfBounds {
                    index,
                    vertex_count: positions.len(),
                });
            }
            referenced[index as usize] = true;
        }
        if a == b || b == c || c == a {
            return Err(MeshValidationError::RepeatedTriangleIndex {
                triangle: triangle_index,
            });
        }
        let ab = subtract(positions[b as usize], positions[a as usize]);
        let ac = subtract(positions[c as usize], positions[a as usize]);
        let area_vector = cross(ab, ac);
        if dot(area_vector, area_vector).sqrt() <= twice_area_tolerance {
            return Err(MeshValidationError::DegenerateTriangle {
                triangle: triangle_index,
            });
        }
    }

    if let Some(vertex) = referenced.iter().position(|used| !used) {
        return Err(MeshValidationError::UnusedVertex { vertex });
    }
    Ok(scale)
}

fn add_vertex_link_edge(link: &mut BTreeMap<u32, BTreeSet<u32>>, a: u32, b: u32) {
    link.entry(a).or_default().insert(b);
    link.entry(b).or_default().insert(a);
}

fn validate_closed_connected_shell(
    vertex_count: usize,
    indices: &[u32],
) -> Result<(), MeshValidationError> {
    let mut edges: BTreeMap<(u32, u32), (usize, i32)> = BTreeMap::new();
    let mut adjacency = vec![Vec::<usize>::new(); vertex_count];
    let mut vertex_links = vec![BTreeMap::<u32, BTreeSet<u32>>::new(); vertex_count];

    for triangle in indices.chunks_exact(3) {
        let a = triangle[0];
        let b = triangle[1];
        let c = triangle[2];
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let key = if from < to { (from, to) } else { (to, from) };
            let direction = if from < to { 1 } else { -1 };
            let entry = edges.entry(key).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += direction;
            adjacency[from as usize].push(to as usize);
            adjacency[to as usize].push(from as usize);
        }
        add_vertex_link_edge(&mut vertex_links[a as usize], b, c);
        add_vertex_link_edge(&mut vertex_links[b as usize], c, a);
        add_vertex_link_edge(&mut vertex_links[c as usize], a, b);
    }

    for ((a, b), (incidence, orientation_sum)) in edges {
        if incidence != 2 {
            return Err(MeshValidationError::OpenOrNonManifoldEdge { a, b, incidence });
        }
        if orientation_sum != 0 {
            return Err(MeshValidationError::InconsistentEdgeOrientation { a, b });
        }
    }

    for (vertex, link) in vertex_links.iter().enumerate() {
        if link.is_empty() || link.values().any(|neighbors| neighbors.len() != 2) {
            return Err(MeshValidationError::NonManifoldVertex { vertex });
        }
        let start_neighbor = *link
            .keys()
            .next()
            .ok_or(MeshValidationError::NonManifoldVertex { vertex })?;
        let mut link_visited = BTreeSet::new();
        let mut link_queue = VecDeque::new();
        link_queue.push_back(start_neighbor);
        link_visited.insert(start_neighbor);
        while let Some(neighbor) = link_queue.pop_front() {
            if let Some(next_neighbors) = link.get(&neighbor) {
                for next in next_neighbors {
                    if link_visited.insert(*next) {
                        link_queue.push_back(*next);
                    }
                }
            }
        }
        if link_visited.len() != link.len() {
            return Err(MeshValidationError::NonManifoldVertex { vertex });
        }
    }

    let start = indices[0] as usize;
    let mut visited = vec![false; vertex_count];
    let mut queue = VecDeque::new();
    visited[start] = true;
    queue.push_back(start);
    while let Some(vertex) = queue.pop_front() {
        for &neighbor in &adjacency[vertex] {
            if !visited[neighbor] {
                visited[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }
    if visited.iter().any(|was_visited| !was_visited) {
        return Err(MeshValidationError::DisconnectedShell);
    }
    Ok(())
}

/// Check all principal minors of a symmetric 3x3 matrix within a
/// scale-relative floating-point tolerance. For a symmetric matrix this is
/// the positive-semidefinite criterion.
fn inertia_tensor_is_positive_semidefinite(matrix: &[[f64; 3]; 3]) -> bool {
    let scale = matrix
        .iter()
        .flatten()
        .fold(0.0_f64, |maximum, value| maximum.max(value.abs()));
    if !scale.is_finite() {
        return false;
    }
    let scale = scale.max(f64::MIN_POSITIVE);
    let tolerance_1 = scale * 1.0e-10;
    let tolerance_2 = scale * scale * 1.0e-10;
    let tolerance_3 = scale * scale * scale * 1.0e-10;

    let a = matrix[0][0];
    let d = matrix[1][1];
    let f = matrix[2][2];
    let b = matrix[0][1];
    let c = matrix[0][2];
    let e = matrix[1][2];

    let principal_minors_2 = [a * d - b * b, a * f - c * c, d * f - e * e];
    let determinant = a * (d * f - e * e) - b * (b * f - c * e) + c * (b * e - c * d);

    a >= -tolerance_1
        && d >= -tolerance_1
        && f >= -tolerance_1
        && principal_minors_2
            .iter()
            .all(|minor| *minor >= -tolerance_2)
        && determinant >= -tolerance_3
}

#[derive(Clone, Copy, Debug, Default)]
struct CompensatedSum {
    sum: f64,
    correction: f64,
}

impl CompensatedSum {
    fn add(&mut self, value: f64) {
        let adjusted = value - self.correction;
        let next = self.sum + adjusted;
        self.correction = (next - self.sum) - adjusted;
        self.sum = next;
    }

    fn value(self) -> f64 {
        self.sum
    }
}

fn positions_f64(vertices: &[MultiPhysicsVertex]) -> Vec<[f64; 3]> {
    vertices
        .iter()
        .map(|vertex| {
            [
                vertex.position[0] as f64,
                vertex.position[1] as f64,
                vertex.position[2] as f64,
            ]
        })
        .collect()
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn subtract(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_tetrahedron() -> (Vec<[f64; 3]>, Vec<u32>) {
        (
            vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
            ],
            vec![0, 3, 2, 0, 1, 3, 0, 2, 1, 1, 2, 3],
        )
    }

    fn test_vertex(position: [f32; 3]) -> MultiPhysicsVertex {
        MultiPhysicsVertex {
            position,
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            mass_density: 1000.0,
            elastic_modulus: 70.0e9,
            thermal_conductivity: 200.0,
            acoustic_impedance: 17.0e6,
        }
    }

    #[test]
    fn unit_tetrahedron_matches_analytic_mass_properties() {
        let (positions, indices) = unit_tetrahedron();
        let result = integrate_closed_shell_uniform_density(&positions, &indices, 1000.0)
            .expect("closed tetrahedron should integrate");

        assert!((result.volume_m3 - 1.0 / 6.0).abs() < 1.0e-12);
        assert!((result.mass_kg - 1000.0 / 6.0).abs() < 1.0e-10);
        for coordinate in result.center_of_mass_m {
            assert!((coordinate - 0.25).abs() < 1.0e-12);
        }

        let expected_diagonal = 1000.0 / 80.0;
        let expected_off_diagonal = 1000.0 / 480.0;
        for (axis, row) in result.inertia_tensor_com_kg_m2.iter().enumerate() {
            assert!((row[axis] - expected_diagonal).abs() < 1.0e-10);
        }
        for (row_index, row) in result.inertia_tensor_com_kg_m2.iter().enumerate() {
            for (column_index, value) in row.iter().enumerate() {
                assert!(
                    (value - result.inertia_tensor_com_kg_m2[column_index][row_index]).abs()
                        < 1.0e-12
                );
                if row_index != column_index {
                    assert!((*value - expected_off_diagonal).abs() < 1.0e-10);
                }
            }
        }
        assert_eq!(result.self_intersection_check, "NOT_RUN");
    }

    #[test]
    fn translated_mesh_preserves_local_mass_properties() {
        let (positions, indices) = unit_tetrahedron();
        let baseline =
            integrate_closed_shell_uniform_density(&positions, &indices, 1000.0).unwrap();
        let offset = [1.0e6, -2.0e6, 3.0e6];
        let translated: Vec<[f64; 3]> = positions.iter().map(|point| add(*point, offset)).collect();
        let moved = integrate_closed_shell_uniform_density(&translated, &indices, 1000.0).unwrap();

        assert!((moved.volume_m3 - baseline.volume_m3).abs() < 1.0e-12);
        for ((moved_coordinate, baseline_coordinate), offset_coordinate) in moved
            .center_of_mass_m
            .iter()
            .zip(baseline.center_of_mass_m)
            .zip(offset)
        {
            assert!((moved_coordinate - (baseline_coordinate + offset_coordinate)).abs() < 1.0e-9);
        }
        for (moved_row, baseline_row) in moved
            .inertia_tensor_com_kg_m2
            .iter()
            .zip(baseline.inertia_tensor_com_kg_m2)
        {
            for (moved_value, baseline_value) in moved_row.iter().zip(baseline_row) {
                assert!((moved_value - baseline_value).abs() < 1.0e-8);
            }
        }
    }

    #[test]
    fn rotated_geometry_transforms_center_and_inertia_tensor() {
        let (positions, indices) = unit_tetrahedron();
        let baseline =
            integrate_closed_shell_uniform_density(&positions, &indices, 1000.0).unwrap();

        // +90 degrees around Z: (x, y, z) -> (-y, x, z).
        let rotated: Vec<[f64; 3]> = positions
            .iter()
            .map(|point| [-point[1], point[0], point[2]])
            .collect();
        let result = integrate_closed_shell_uniform_density(&rotated, &indices, 1000.0).unwrap();

        assert!((result.volume_m3 - baseline.volume_m3).abs() < 1.0e-12);
        assert!((result.mass_kg - baseline.mass_kg).abs() < 1.0e-10);
        let expected_center = [-0.25, 0.25, 0.25];
        for (actual, expected) in result.center_of_mass_m.iter().zip(expected_center) {
            assert!((actual - expected).abs() < 1.0e-12);
        }
        // R I R^T for a +90-degree Z rotation.
        let expected_inertia = [
            [
                baseline.inertia_tensor_com_kg_m2[1][1],
                -baseline.inertia_tensor_com_kg_m2[1][0],
                -baseline.inertia_tensor_com_kg_m2[1][2],
            ],
            [
                -baseline.inertia_tensor_com_kg_m2[0][1],
                baseline.inertia_tensor_com_kg_m2[0][0],
                baseline.inertia_tensor_com_kg_m2[0][2],
            ],
            [
                -baseline.inertia_tensor_com_kg_m2[2][1],
                baseline.inertia_tensor_com_kg_m2[2][0],
                baseline.inertia_tensor_com_kg_m2[2][2],
            ],
        ];
        for (actual_row, expected_row) in
            result.inertia_tensor_com_kg_m2.iter().zip(expected_inertia)
        {
            for (actual, expected) in actual_row.iter().zip(expected_row) {
                assert!((actual - expected).abs() < 1.0e-10);
            }
        }
    }

    #[test]
    fn mass_and_inertia_scale_linearly_with_uniform_density() {
        let (positions, indices) = unit_tetrahedron();
        let baseline =
            integrate_closed_shell_uniform_density(&positions, &indices, 1000.0).unwrap();
        let doubled = integrate_closed_shell_uniform_density(&positions, &indices, 2000.0).unwrap();

        assert!((doubled.volume_m3 - baseline.volume_m3).abs() < 1.0e-12);
        assert!((doubled.mass_kg - 2.0 * baseline.mass_kg).abs() < 1.0e-10);
        for (doubled_row, baseline_row) in doubled
            .inertia_tensor_com_kg_m2
            .iter()
            .zip(baseline.inertia_tensor_com_kg_m2)
        {
            for (doubled_value, baseline_value) in doubled_row.iter().zip(baseline_row) {
                assert!((doubled_value - 2.0 * baseline_value).abs() < 1.0e-10);
            }
        }
    }

    #[test]
    fn globally_reversed_winding_preserves_integrals() {
        let (positions, mut indices) = unit_tetrahedron();
        let baseline =
            integrate_closed_shell_uniform_density(&positions, &indices, 1000.0).unwrap();
        for triangle in indices.chunks_exact_mut(3) {
            triangle.swap(1, 2);
        }
        let reversed =
            integrate_closed_shell_uniform_density(&positions, &indices, 1000.0).unwrap();
        assert!((reversed.volume_m3 - baseline.volume_m3).abs() < 1.0e-12);
        assert!((reversed.mass_kg - baseline.mass_kg).abs() < 1.0e-10);
        assert_eq!(reversed.center_of_mass_m, baseline.center_of_mass_m);
        assert_eq!(
            reversed.inertia_tensor_com_kg_m2,
            baseline.inertia_tensor_com_kg_m2
        );
    }

    #[test]
    fn vertex_with_two_disconnected_face_fans_is_rejected() {
        let positions = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, 0.0, 2.0],
        ];
        let indices = vec![
            0, 3, 2, 0, 1, 3, 0, 2, 1, 1, 2, 3, 0, 6, 5, 0, 4, 6, 0, 5, 4, 4, 5, 6,
        ];

        assert_eq!(
            integrate_closed_shell_uniform_density(&positions, &indices, 1000.0),
            Err(MeshValidationError::NonManifoldVertex { vertex: 0 })
        );
    }

    #[test]
    fn open_shell_and_invalid_density_are_rejected() {
        let (positions, indices) = unit_tetrahedron();
        assert!(matches!(
            integrate_closed_shell_uniform_density(&positions, &indices[..9], 1000.0),
            Err(MeshValidationError::OpenOrNonManifoldEdge { .. })
        ));
        assert_eq!(
            integrate_closed_shell_uniform_density(&positions, &indices, 0.0),
            Err(MeshValidationError::InvalidDensity)
        );
    }

    #[test]
    fn u32_indices_preserve_vertices_above_u8_range() {
        let vertices: Vec<MultiPhysicsVertex> = (0..300)
            .map(|index| {
                let triangle = (index / 3) as f32 * 2.0;
                let position = match index % 3 {
                    0 => [triangle, 0.0, 0.0],
                    1 => [triangle + 1.0, 0.0, 0.0],
                    _ => [triangle, 1.0, 0.0],
                };
                test_vertex(position)
            })
            .collect();
        let indices: Vec<u32> = (0..300).collect();
        let mesh = MultiPhysicsMeshletMesh::try_build(vertices, indices)
            .expect("u32 indices above 255 must remain valid");
        assert_eq!(&mesh.indices[256..259], &[256, 257, 258]);
    }

    #[test]
    fn non_finite_positions_and_degenerate_triangles_are_rejected() {
        let (mut positions, indices) = unit_tetrahedron();
        positions[0][0] = f64::NAN;
        assert_eq!(
            validate_triangle_mesh(&positions, &indices),
            Err(MeshValidationError::NonFinitePosition { vertex: 0 })
        );

        let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        assert_eq!(
            validate_triangle_mesh(&positions, &[0, 1, 2]),
            Err(MeshValidationError::DegenerateTriangle { triangle: 0 })
        );
    }

    #[test]
    fn out_of_range_and_non_triangle_indices_are_rejected() {
        let vertices = vec![
            test_vertex([0.0, 0.0, 0.0]),
            test_vertex([1.0, 0.0, 0.0]),
            test_vertex([0.0, 1.0, 0.0]),
        ];
        assert!(matches!(
            MultiPhysicsMeshletMesh::try_build(vertices.clone(), vec![0, 1, 300]),
            Err(MeshValidationError::IndexOutOfBounds { .. })
        ));
        assert_eq!(
            MultiPhysicsMeshletMesh::try_build(vertices, vec![0, 1]),
            Err(MeshValidationError::IndexCountNotTriangleList)
        );
    }
}
