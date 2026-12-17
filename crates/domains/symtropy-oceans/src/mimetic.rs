// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Two-dimensional oriented cell-complex conservation operators.
//!
//! This is a topology/metric kernel for depth-integrated water transport. It
//! is not a complete C-grid momentum scheme, wetting/drying algorithm, or ocean
//! PDE solver. Face transports are normal transports integrated vertically;
//! multiplying by face length yields volume flow rate.

use core::fmt;

/// Errors from constructing or advancing an oriented 2-D cell complex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MimeticError {
    EmptyCellSet,
    InvalidCellArea,
    InvalidFaceLength,
    InvalidFaceIncidenceCount,
    InvalidIncidenceSign,
    IncidenceCellOutOfRange,
    DuplicateCellIncidence,
    InteriorIncidenceDoesNotCancel,
    FaceTransportCountMismatch,
    CellDepthCountMismatch,
    NonFiniteInput,
    InvalidTimeStep,
    NegativeWaterDepth,
    NegativeUpdatedWaterDepth,
    NonFiniteResult,
    InvalidRectilinearCoordinates,
    GridSizeOverflow,
    FaceIndexOutOfRange,
}

impl fmt::Display for MimeticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyCellSet => "a cell complex must contain at least one cell",
            Self::InvalidCellArea => "cell areas must be finite and strictly positive",
            Self::InvalidFaceLength => "face lengths must be finite and strictly positive",
            Self::InvalidFaceIncidenceCount => {
                "a face must have one boundary incidence or two interior incidences"
            }
            Self::InvalidIncidenceSign => "cell-face incidence signs must be -1 or +1",
            Self::IncidenceCellOutOfRange => "face incidence references a cell outside the mesh",
            Self::DuplicateCellIncidence => "a face cannot reference the same cell more than once",
            Self::InteriorIncidenceDoesNotCancel => {
                "the two incidences of an interior face must have opposite signs"
            }
            Self::FaceTransportCountMismatch => "one signed normal transport is required per face",
            Self::CellDepthCountMismatch => "water depths must have one value per cell",
            Self::NonFiniteInput => "mesh, state, transport or time input is non-finite",
            Self::InvalidTimeStep => "time step must be finite and strictly positive",
            Self::NegativeWaterDepth => "initial water depth cannot be negative",
            Self::NegativeUpdatedWaterDepth => {
                "the flux update would produce negative water depth; no limiter is applied"
            }
            Self::NonFiniteResult => "the update produced a non-finite inventory or state",
            Self::InvalidRectilinearCoordinates => {
                "rectilinear coordinate edges must be finite, strictly increasing and have finite widths"
            }
            Self::GridSizeOverflow => "rectilinear grid dimensions overflow the addressable mesh size",
            Self::FaceIndexOutOfRange => "face index is outside the rectilinear mesh",
        };
        f.write_str(message)
    }
}

impl std::error::Error for MimeticError {}

/// One signed incidence of a cell on a face.
///
/// sign = -1 is the cell losing positive-oriented transport; sign = +1 is
/// the cell gaining it. An interior face has one of each. A boundary face
/// has one incidence, whose sign declares whether positive transport enters
/// (+1) or leaves (-1) the modelled domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceIncidence2d {
    pub cell_index: usize,
    pub sign: i8,
}

/// Geometric and topological data for one face.
#[derive(Debug, Clone, PartialEq)]
pub struct OrientedFace2d {
    /// Face length in metres.
    pub length_m: f64,
    /// One incidence for a boundary face; two for an interior face.
    pub incidences: Vec<FaceIncidence2d>,
}

impl OrientedFace2d {
    pub fn boundary(length_m: f64, cell_index: usize, sign: i8) -> Self {
        Self {
            length_m,
            incidences: vec![FaceIncidence2d { cell_index, sign }],
        }
    }

    pub fn interior(length_m: f64, losing_cell: usize, gaining_cell: usize) -> Self {
        Self {
            length_m,
            incidences: vec![
                FaceIncidence2d {
                    cell_index: losing_cell,
                    sign: -1,
                },
                FaceIncidence2d {
                    cell_index: gaining_cell,
                    sign: 1,
                },
            ],
        }
    }
}

/// Minimal oriented 2-D cell complex with explicit cell areas and face lengths.
///
/// Constructor validation ensures every face is either a boundary face with
/// one incidence or an interior face with two distinct, oppositely-signed
/// incidences. It does not prove that supplied coordinates form a valid
/// polygonal tessellation; geometric embedding and metric consistency remain
/// a separate mesh-import obligation.
#[derive(Debug, Clone, PartialEq)]
pub struct CellComplex2d {
    cell_areas_m2: Vec<f64>,
    faces: Vec<OrientedFace2d>,
}

impl CellComplex2d {
    pub fn new(cell_areas_m2: Vec<f64>, faces: Vec<OrientedFace2d>) -> Result<Self, MimeticError> {
        if cell_areas_m2.is_empty() {
            return Err(MimeticError::EmptyCellSet);
        }
        if cell_areas_m2
            .iter()
            .any(|area| !area.is_finite() || *area <= 0.0)
        {
            return Err(MimeticError::InvalidCellArea);
        }

        for face in &faces {
            if !face.length_m.is_finite() || face.length_m <= 0.0 {
                return Err(MimeticError::InvalidFaceLength);
            }
            if !(1..=2).contains(&face.incidences.len()) {
                return Err(MimeticError::InvalidFaceIncidenceCount);
            }

            let mut seen = Vec::with_capacity(face.incidences.len());
            for incidence in &face.incidences {
                if incidence.sign != -1 && incidence.sign != 1 {
                    return Err(MimeticError::InvalidIncidenceSign);
                }
                if incidence.cell_index >= cell_areas_m2.len() {
                    return Err(MimeticError::IncidenceCellOutOfRange);
                }
                if seen.contains(&incidence.cell_index) {
                    return Err(MimeticError::DuplicateCellIncidence);
                }
                seen.push(incidence.cell_index);
            }
            if face.incidences.len() == 2 && face.incidences[0].sign + face.incidences[1].sign != 0
            {
                return Err(MimeticError::InteriorIncidenceDoesNotCancel);
            }
        }

        Ok(Self {
            cell_areas_m2,
            faces,
        })
    }

    pub fn cell_count(&self) -> usize {
        self.cell_areas_m2.len()
    }

    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    pub fn cell_areas_m2(&self) -> &[f64] {
        &self.cell_areas_m2
    }

    pub fn faces(&self) -> &[OrientedFace2d] {
        &self.faces
    }
}

/// Geometric metadata for a face in a rectilinear Cartesian grid.
///
/// The normal is a unit vector in the canonical positive transport direction:
/// +x for vertical faces and +y for horizontal faces. It is global, not an
/// outward normal tied to either adjacent cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceGeometry2d {
    pub center_m: [f64; 2],
    pub normal_xy: [f64; 2],
    pub length_m: f64,
}

/// A nonuniform Cartesian 2-D grid with metrics derived from its coordinate
/// edges. Cells are ordered row-major (y index first, then x index).
///
/// Faces are ordered as all vertical faces (row-major, including west/east
/// boundaries) followed by all horizontal faces (y-edge-major, then x).
/// Positive normal transport points along +x for vertical faces and +y for
/// horizontal faces. This constructor guarantees that cell areas, face
/// lengths, face centres, normals and incidence topology agree with the
/// supplied rectilinear coordinates. It is not a curvilinear or polygon mesh
/// importer.
#[derive(Debug, Clone, PartialEq)]
pub struct RectilinearGrid2d {
    x_edges_m: Vec<f64>,
    y_edges_m: Vec<f64>,
    mesh: CellComplex2d,
    face_geometry: Vec<FaceGeometry2d>,
}

impl RectilinearGrid2d {
    pub fn new(x_edges_m: Vec<f64>, y_edges_m: Vec<f64>) -> Result<Self, MimeticError> {
        validate_rectilinear_edges(&x_edges_m)?;
        validate_rectilinear_edges(&y_edges_m)?;

        let nx = x_edges_m.len() - 1;
        let ny = y_edges_m.len() - 1;
        let cell_count = nx.checked_mul(ny).ok_or(MimeticError::GridSizeOverflow)?;
        let vertical_count = nx
            .checked_add(1)
            .and_then(|count| count.checked_mul(ny))
            .ok_or(MimeticError::GridSizeOverflow)?;
        let horizontal_count = ny
            .checked_add(1)
            .and_then(|count| count.checked_mul(nx))
            .ok_or(MimeticError::GridSizeOverflow)?;
        let face_count = vertical_count
            .checked_add(horizontal_count)
            .ok_or(MimeticError::GridSizeOverflow)?;

        let mut cell_areas_m2 = Vec::with_capacity(cell_count);
        for y_pair in y_edges_m.windows(2) {
            let dy = y_pair[1] - y_pair[0];
            for x_pair in x_edges_m.windows(2) {
                let dx = x_pair[1] - x_pair[0];
                cell_areas_m2.push(dx * dy);
            }
        }

        let mut faces = Vec::with_capacity(face_count);
        let mut face_geometry = Vec::with_capacity(face_count);

        // Canonically oriented vertical faces: positive transport points +x.
        for row in 0..ny {
            let y0 = y_edges_m[row];
            let dy = y_edges_m[row + 1] - y0;
            for column in 0..=nx {
                let x = x_edges_m[column];
                let face = if column == 0 {
                    OrientedFace2d::boundary(dy, row * nx, 1)
                } else if column == nx {
                    OrientedFace2d::boundary(dy, row * nx + nx - 1, -1)
                } else {
                    OrientedFace2d::interior(
                        dy,
                        row * nx + column - 1,
                        row * nx + column,
                    )
                };
                faces.push(face);
                face_geometry.push(FaceGeometry2d {
                    center_m: [x, y0 + dy * 0.5],
                    normal_xy: [1.0, 0.0],
                    length_m: dy,
                });
            }
        }

        // Canonically oriented horizontal faces: positive transport points +y.
        for row in 0..=ny {
            let y = y_edges_m[row];
            for column in 0..nx {
                let x0 = x_edges_m[column];
                let dx = x_edges_m[column + 1] - x0;
                let face = if row == 0 {
                    OrientedFace2d::boundary(dx, column, 1)
                } else if row == ny {
                    OrientedFace2d::boundary(dx, (ny - 1) * nx + column, -1)
                } else {
                    OrientedFace2d::interior(
                        dx,
                        (row - 1) * nx + column,
                        row * nx + column,
                    )
                };
                faces.push(face);
                face_geometry.push(FaceGeometry2d {
                    center_m: [x0 + dx * 0.5, y],
                    normal_xy: [0.0, 1.0],
                    length_m: dx,
                });
            }
        }

        if faces.len() != face_count || face_geometry.len() != face_count {
            return Err(MimeticError::GridSizeOverflow);
        }

        let mesh = CellComplex2d::new(cell_areas_m2, faces)?;
        Ok(Self {
            x_edges_m,
            y_edges_m,
            mesh,
            face_geometry,
        })
    }

    pub fn x_edges_m(&self) -> &[f64] {
        &self.x_edges_m
    }

    pub fn y_edges_m(&self) -> &[f64] {
        &self.y_edges_m
    }

    pub fn mesh(&self) -> &CellComplex2d {
        &self.mesh
    }

    pub fn face_geometry(&self) -> &[FaceGeometry2d] {
        &self.face_geometry
    }

    /// Reverse one face's global orientation. The corresponding transport
    /// component must also be negated to preserve the physical flow.
    pub fn reverse_face_orientation(&mut self, face_index: usize) -> Result<(), MimeticError> {
        let face = self
            .mesh
            .faces
            .get_mut(face_index)
            .ok_or(MimeticError::FaceIndexOutOfRange)?;
        for incidence in &mut face.incidences {
            incidence.sign = -incidence.sign;
        }
        let geometry = &mut self.face_geometry[face_index];
        geometry.normal_xy[0] = -geometry.normal_xy[0];
        geometry.normal_xy[1] = -geometry.normal_xy[1];
        Ok(())
    }
}

fn validate_rectilinear_edges(edges: &[f64]) -> Result<(), MimeticError> {
    if edges.len() < 2 {
        return Err(MimeticError::InvalidRectilinearCoordinates);
    }
    if edges.iter().any(|edge| !edge.is_finite()) {
        return Err(MimeticError::NonFiniteInput);
    }
    for pair in edges.windows(2) {
        let width = pair[1] - pair[0];
        if !width.is_finite() || width <= 0.0 {
            return Err(MimeticError::InvalidRectilinearCoordinates);
        }
    }
    Ok(())
}

#[derive(Debug, Default, Clone, Copy)]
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

/// Conservation diagnostics from one 2-D depth-integrated water update.
#[derive(Debug, Clone, PartialEq)]
pub struct MimeticStepReport2d {
    pub water_depths_after_m: Vec<f64>,
    pub inventory_before_m3: f64,
    pub inventory_after_m3: f64,
    /// Net water entering through one-incidence boundary faces.
    pub boundary_exchange_m3: f64,
    /// after - before - boundary_exchange; internal face transports cancel.
    pub closure_residual_m3: f64,
}

/// Compute cell-centred divergence for signed depth-integrated face transports.
///
/// Face transport has units m2/s; multiplying by face length yields m3/s.
/// Incidence sign +1 denotes inflow to a cell and -1 denotes outflow.
/// Divergence is therefore negative net inward transport divided by cell area,
/// with units m/s. This is a metric divergence for the supplied cell complex,
/// not a proof that the geometry is a valid polygonal tessellation.
pub fn divergence_mimetic_2d(
    mesh: &CellComplex2d,
    face_transport_m2_per_s: &[f64],
) -> Result<Vec<f64>, MimeticError> {
    if face_transport_m2_per_s.len() != mesh.face_count() {
        return Err(MimeticError::FaceTransportCountMismatch);
    }
    if face_transport_m2_per_s
        .iter()
        .any(|value| !value.is_finite())
    {
        return Err(MimeticError::NonFiniteInput);
    }

    let mut outward_rates = vec![CompensatedSum::default(); mesh.cell_count()];
    for (face, transport) in mesh.faces.iter().zip(face_transport_m2_per_s) {
        let rate = transport * face.length_m;
        if !rate.is_finite() {
            return Err(MimeticError::NonFiniteResult);
        }
        for incidence in &face.incidences {
            outward_rates[incidence.cell_index].add(-f64::from(incidence.sign) * rate);
        }
    }

    let divergence: Vec<f64> = outward_rates
        .iter()
        .zip(&mesh.cell_areas_m2)
        .map(|(rate, area)| rate.value() / area)
        .collect();
    if divergence.iter().any(|value| !value.is_finite()) {
        return Err(MimeticError::NonFiniteResult);
    }
    Ok(divergence)
}

/// Advance depth-integrated water using h_after = h_before - dt * div(T).
///
/// Boundary exchange is positive into the modelled domain. Negative updated
/// depths are rejected; no limiter or redistribution is applied.
pub fn advance_mimetic_2d(
    mesh: &CellComplex2d,
    water_depths_m: &[f64],
    face_transport_m2_per_s: &[f64],
    dt_seconds: f64,
) -> Result<MimeticStepReport2d, MimeticError> {
    if water_depths_m.len() != mesh.cell_count() {
        return Err(MimeticError::CellDepthCountMismatch);
    }
    if water_depths_m.iter().any(|depth| !depth.is_finite()) {
        return Err(MimeticError::NonFiniteInput);
    }
    if water_depths_m.iter().any(|depth| *depth < 0.0) {
        return Err(MimeticError::NegativeWaterDepth);
    }
    if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
        return Err(MimeticError::InvalidTimeStep);
    }

    let divergence = divergence_mimetic_2d(mesh, face_transport_m2_per_s)?;

    let mut before = CompensatedSum::default();
    for (depth, area) in water_depths_m.iter().zip(&mesh.cell_areas_m2) {
        before.add(depth * area);
    }
    let inventory_before_m3 = before.value();
    if !inventory_before_m3.is_finite() {
        return Err(MimeticError::NonFiniteResult);
    }

    let mut boundary_exchange = CompensatedSum::default();
    for (face, transport) in mesh.faces.iter().zip(face_transport_m2_per_s) {
        if face.incidences.len() == 1 {
            let transfer = transport * face.length_m * dt_seconds;
            if !transfer.is_finite() {
                return Err(MimeticError::NonFiniteResult);
            }
            boundary_exchange.add(f64::from(face.incidences[0].sign) * transfer);
        }
    }
    let boundary_exchange_m3 = boundary_exchange.value();
    if !boundary_exchange_m3.is_finite() {
        return Err(MimeticError::NonFiniteResult);
    }

    let mut updated_depths = Vec::with_capacity(mesh.cell_count());
    let mut after = CompensatedSum::default();
    for (index, area) in mesh.cell_areas_m2.iter().enumerate() {
        let depth_after = water_depths_m[index] - dt_seconds * divergence[index];
        if !depth_after.is_finite() {
            return Err(MimeticError::NonFiniteResult);
        }
        if depth_after < 0.0 {
            return Err(MimeticError::NegativeUpdatedWaterDepth);
        }
        updated_depths.push(depth_after);
        after.add(depth_after * area);
    }

    let inventory_after_m3 = after.value();
    let closure_residual_m3 = inventory_after_m3 - inventory_before_m3 - boundary_exchange_m3;
    if !inventory_after_m3.is_finite() || !closure_residual_m3.is_finite() {
        return Err(MimeticError::NonFiniteResult);
    }

    Ok(MimeticStepReport2d {
        water_depths_after_m: updated_depths,
        inventory_before_m3,
        inventory_after_m3,
        boundary_exchange_m3,
        closure_residual_m3,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual={actual:.16e}, expected={expected:.16e}, tolerance={tolerance:.3e}"
        );
    }

    fn grid_2x2() -> CellComplex2d {
        CellComplex2d::new(
            vec![1.0; 4],
            vec![
                OrientedFace2d::interior(1.0, 0, 1),
                OrientedFace2d::interior(1.0, 2, 3),
                OrientedFace2d::interior(1.0, 0, 2),
                OrientedFace2d::interior(1.0, 1, 3),
                OrientedFace2d::boundary(1.0, 0, -1),
                OrientedFace2d::boundary(1.0, 1, -1),
                OrientedFace2d::boundary(1.0, 2, 1),
                OrientedFace2d::boundary(1.0, 3, 1),
            ],
        )
        .unwrap()
    }

    fn nonuniform_rectangle() -> CellComplex2d {
        CellComplex2d::new(
            vec![0.5, 1.0, 1.5, 3.0],
            vec![
                OrientedFace2d::interior(0.5, 0, 1),
                OrientedFace2d::interior(1.5, 2, 3),
                OrientedFace2d::interior(1.0, 0, 2),
                OrientedFace2d::interior(2.0, 1, 3),
                OrientedFace2d::boundary(0.5, 0, 1),
                OrientedFace2d::boundary(1.5, 2, 1),
                OrientedFace2d::boundary(0.5, 1, -1),
                OrientedFace2d::boundary(1.5, 3, -1),
                OrientedFace2d::boundary(1.0, 0, 1),
                OrientedFace2d::boundary(2.0, 1, 1),
                OrientedFace2d::boundary(1.0, 2, -1),
                OrientedFace2d::boundary(2.0, 3, -1),
            ],
        )
        .unwrap()
    }

    #[test]
    fn uniform_x_throughflow_has_zero_divergence_on_nonuniform_cells() {
        let mesh = nonuniform_rectangle();
        let fluxes = [
            0.25, 0.25, 0.0, 0.0, 0.25, 0.25, 0.25, 0.25, 0.0, 0.0, 0.0, 0.0,
        ];
        let divergence = divergence_mimetic_2d(&mesh, &fluxes).unwrap();
        for value in divergence {
            close(value, 0.0, 1e-14);
        }
        let report = advance_mimetic_2d(&mesh, &[1.2; 4], &fluxes, 0.5).unwrap();
        assert_eq!(report.water_depths_after_m, vec![1.2; 4]);
        close(report.boundary_exchange_m3, 0.0, 1e-14);
    }

    #[test]
    fn uniform_y_throughflow_has_zero_divergence_on_nonuniform_cells() {
        let mesh = nonuniform_rectangle();
        let fluxes = [0.0, 0.0, 0.4, 0.4, 0.0, 0.0, 0.0, 0.0, 0.4, 0.4, 0.4, 0.4];
        let divergence = divergence_mimetic_2d(&mesh, &fluxes).unwrap();
        for value in divergence {
            close(value, 0.0, 1e-14);
        }
        let report = advance_mimetic_2d(&mesh, &[0.8; 4], &fluxes, 0.25).unwrap();
        assert_eq!(report.water_depths_after_m, vec![0.8; 4]);
    }

    #[test]
    fn streamfunction_manufactured_transport_is_discretely_divergence_free() {
        let x = [0.0_f64, 1.0, 3.0];
        let y = [0.0_f64, 0.5, 2.0];
        let dx = [1.0_f64, 2.0];
        let dy = [0.5_f64, 1.5];
        let psi = |x: f64, y: f64| {
            (std::f64::consts::PI * x / 3.0).sin() * (std::f64::consts::PI * y / 2.0).sin()
        };
        let mut faces = Vec::with_capacity(12);
        let mut transports = Vec::with_capacity(12);

        for row in 0..2 {
            let integrated = psi(x[1], y[row + 1]) - psi(x[1], y[row]);
            faces.push(OrientedFace2d::interior(dy[row], row * 2, row * 2 + 1));
            transports.push(integrated / dy[row]);
        }
        for column in 0..2 {
            let integrated = psi(x[column], y[1]) - psi(x[column + 1], y[1]);
            faces.push(OrientedFace2d::interior(dx[column], column, column + 2));
            transports.push(integrated / dx[column]);
        }
        for row in 0..2 {
            let integrated = psi(x[0], y[row + 1]) - psi(x[0], y[row]);
            faces.push(OrientedFace2d::boundary(dy[row], row * 2, 1));
            transports.push(integrated / dy[row]);

            let integrated = psi(x[2], y[row + 1]) - psi(x[2], y[row]);
            faces.push(OrientedFace2d::boundary(dy[row], row * 2 + 1, -1));
            transports.push(integrated / dy[row]);
        }
        for column in 0..2 {
            let integrated = psi(x[column], y[0]) - psi(x[column + 1], y[0]);
            faces.push(OrientedFace2d::boundary(dx[column], column, 1));
            transports.push(integrated / dx[column]);

            let integrated = psi(x[column], y[2]) - psi(x[column + 1], y[2]);
            faces.push(OrientedFace2d::boundary(dx[column], column + 2, -1));
            transports.push(integrated / dx[column]);
        }

        let mesh = CellComplex2d::new(vec![0.5, 1.0, 1.5, 3.0], faces).unwrap();
        let divergence = divergence_mimetic_2d(&mesh, &transports).unwrap();
        for value in divergence {
            close(value, 0.0, 2e-14);
        }
        let report = advance_mimetic_2d(&mesh, &[1.0; 4], &transports, 0.2).unwrap();
        for depth in report.water_depths_after_m {
            close(depth, 1.0, 2e-14);
        }
        close(report.closure_residual_m3, 0.0, 2e-14);
    }

    #[test]
    fn quadratic_streamfunction_manufactures_solid_body_rotation_without_divergence() {
        let x = [0.0_f64, 1.0, 3.0];
        let y = [0.0_f64, 0.5, 2.0];
        let dx = [1.0_f64, 2.0];
        let dy = [0.5_f64, 1.5];
        let omega = 0.12_f64;
        let psi = |x: f64, y: f64| 0.5 * omega * (x * x + y * y);
        let mut faces = Vec::with_capacity(12);
        let mut transports = Vec::with_capacity(12);

        for row in 0..2 {
            let integrated = psi(x[1], y[row + 1]) - psi(x[1], y[row]);
            faces.push(OrientedFace2d::interior(dy[row], row * 2, row * 2 + 1));
            transports.push(integrated / dy[row]);
        }
        for column in 0..2 {
            let integrated = psi(x[column], y[1]) - psi(x[column + 1], y[1]);
            faces.push(OrientedFace2d::interior(dx[column], column, column + 2));
            transports.push(integrated / dx[column]);
        }
        for row in 0..2 {
            let integrated = psi(x[0], y[row + 1]) - psi(x[0], y[row]);
            faces.push(OrientedFace2d::boundary(dy[row], row * 2, 1));
            transports.push(integrated / dy[row]);

            let integrated = psi(x[2], y[row + 1]) - psi(x[2], y[row]);
            faces.push(OrientedFace2d::boundary(dy[row], row * 2 + 1, -1));
            transports.push(integrated / dy[row]);
        }
        for column in 0..2 {
            let integrated = psi(x[column], y[0]) - psi(x[column + 1], y[0]);
            faces.push(OrientedFace2d::boundary(dx[column], column, 1));
            transports.push(integrated / dx[column]);

            let integrated = psi(x[column], y[2]) - psi(x[column + 1], y[2]);
            faces.push(OrientedFace2d::boundary(dx[column], column + 2, -1));
            transports.push(integrated / dx[column]);
        }

        let mesh = CellComplex2d::new(vec![0.5, 1.0, 1.5, 3.0], faces).unwrap();
        let divergence = divergence_mimetic_2d(&mesh, &transports).unwrap();
        for value in divergence {
            close(value, 0.0, 2e-14);
        }
        let report = advance_mimetic_2d(&mesh, &[1.3; 4], &transports, 0.25).unwrap();
        for depth in report.water_depths_after_m {
            close(depth, 1.3, 2e-14);
        }
        close(report.closure_residual_m3, 0.0, 2e-14);
    }

    #[test]
    fn linear_expansion_manufactured_field_has_constant_divergence() {
        let mesh = nonuniform_rectangle();
        let x = [0.0_f64, 1.0, 3.0];
        let y = [0.0_f64, 0.5, 2.0];
        let a = 0.02_f64;
        let b = 0.03_f64;
        let fluxes = [
            a * x[1],
            a * x[1],
            b * y[1],
            b * y[1],
            a * x[0],
            a * x[0],
            a * x[2],
            a * x[2],
            b * y[0],
            b * y[0],
            b * y[2],
            b * y[2],
        ];
        let divergence = divergence_mimetic_2d(&mesh, &fluxes).unwrap();
        for value in divergence {
            close(value, a + b, 2e-14);
        }
        let report = advance_mimetic_2d(&mesh, &[2.0; 4], &fluxes, 0.5).unwrap();
        for depth in report.water_depths_after_m {
            close(depth, 1.975, 2e-14);
        }
        close(report.closure_residual_m3, 0.0, 2e-14);
    }

    #[test]
    fn discrete_divergence_theorem_matches_oriented_boundary_flux() {
        let mesh = nonuniform_rectangle();
        let fluxes = [
            0.11, -0.17, 0.23, -0.29, 0.31, -0.37, 0.41, -0.43, 0.47, -0.53, 0.59, -0.61,
        ];
        let divergence = divergence_mimetic_2d(&mesh, &fluxes).unwrap();
        let integrated_divergence: f64 = divergence
            .iter()
            .zip(mesh.cell_areas_m2())
            .map(|(div, area)| div * area)
            .sum();
        let boundary_inflow_rate: f64 = mesh
            .faces()
            .iter()
            .zip(&fluxes)
            .filter(|(face, _)| face.incidences.len() == 1)
            .map(|(face, transport)| f64::from(face.incidences[0].sign) * transport * face.length_m)
            .sum();
        close(integrated_divergence, -boundary_inflow_rate, 2e-14);

        let report = advance_mimetic_2d(&mesh, &[1.0; 4], &fluxes, 0.01).unwrap();
        close(
            report.inventory_after_m3 - report.inventory_before_m3,
            report.boundary_exchange_m3,
            2e-14,
        );
        close(report.closure_residual_m3, 0.0, 2e-14);
    }

    #[test]
    fn manifest_fixture_matches_the_executable_oriented_mesh() {
        let value: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../docs/research/oceans/OCEANS_MIMETIC_2D_MANIFEST_V0_1.json"
        ))
        .expect("mesh/flux manifest must be valid JSON");
        let areas: Vec<f64> = value["cell_areas_m2"]
            .as_array()
            .expect("cell areas are an array")
            .iter()
            .map(|v| v.as_f64().expect("cell area is numeric"))
            .collect();
        let entries = value["faces"].as_array().expect("faces are an array");
        let mut faces = Vec::with_capacity(entries.len());
        let mut transports = Vec::with_capacity(entries.len());
        for entry in entries {
            let incidences = entry["incidences"]
                .as_array()
                .expect("face incidences are an array")
                .iter()
                .map(|incidence| FaceIncidence2d {
                    cell_index: usize::try_from(incidence["cell_index"].as_u64().unwrap())
                        .expect("cell index fits usize"),
                    sign: i8::try_from(incidence["sign"].as_i64().unwrap())
                        .expect("incidence sign fits i8"),
                })
                .collect();
            faces.push(OrientedFace2d {
                length_m: entry["length_m"].as_f64().unwrap(),
                incidences,
            });
            transports.push(entry["transport_m2_per_s"].as_f64().unwrap());
        }
        let mesh = CellComplex2d::new(areas, faces).unwrap();
        let depths: Vec<f64> = value["water_depths_before_m"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let dt = value["dt_seconds"].as_f64().unwrap();
        let report = advance_mimetic_2d(&mesh, &depths, &transports, dt).unwrap();
        let expected: Vec<f64> = value["expected"]["water_depths_after_m"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(report.water_depths_after_m, expected);
        close(
            report.inventory_before_m3,
            value["expected"]["inventory_before_m3"].as_f64().unwrap(),
            1e-14,
        );
        close(
            report.inventory_after_m3,
            value["expected"]["inventory_after_m3"].as_f64().unwrap(),
            1e-14,
        );
        close(
            report.boundary_exchange_m3,
            value["expected"]["boundary_exchange_m3"].as_f64().unwrap(),
            1e-14,
        );
        close(
            report.closure_residual_m3,
            value["expected"]["closure_residual_m3"].as_f64().unwrap(),
            1e-14,
        );
    }

    #[test]
    fn manifest_cartesian_coordinates_reproduce_area_face_metric_and_incidence() {
        let value: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../docs/research/oceans/OCEANS_MIMETIC_2D_MANIFEST_V0_1.json"
        ))
        .expect("mesh/flux manifest must be valid JSON");

        assert_eq!(value["geometry"]["kind"], "cartesian_rectilinear");
        assert_eq!(value["geometry"]["coordinate_units"], "m");

        let read_edges = |path: &[&str]| -> Vec<f64> {
            path.iter()
                .fold(&value, |node, key| &node[*key])
                .as_array()
                .expect("coordinate edges are an array")
                .iter()
                .map(|entry| entry.as_f64().expect("coordinate edge is numeric"))
                .collect()
        };
        let grid = RectilinearGrid2d::new(
            read_edges(&["geometry", "x_edges_m"]),
            read_edges(&["geometry", "y_edges_m"]),
        )
        .expect("manifest coordinates define a valid rectilinear grid");

        let declared_areas: Vec<f64> = value["cell_areas_m2"]
            .as_array()
            .expect("cell areas are an array")
            .iter()
            .map(|entry| entry.as_f64().expect("cell area is numeric"))
            .collect();
        assert_eq!(grid.mesh().cell_areas_m2().len(), declared_areas.len());
        for (derived, declared) in grid.mesh().cell_areas_m2().iter().zip(&declared_areas) {
            close(*derived, *declared, 1e-14);
        }

        let face_key = |length_m: f64, incidences: Vec<(usize, i8)>| {
            let mut incidences = incidences;
            incidences.sort_unstable();
            (length_m.to_bits(), incidences)
        };

        let mut derived_faces: Vec<_> = grid
            .mesh()
            .faces()
            .iter()
            .map(|face| {
                face_key(
                    face.length_m,
                    face.incidences
                        .iter()
                        .map(|incidence| (incidence.cell_index, incidence.sign))
                        .collect(),
                )
            })
            .collect();

        let mut declared_faces: Vec<_> = value["faces"]
            .as_array()
            .expect("manifest faces are an array")
            .iter()
            .map(|face| {
                let incidences = face["incidences"]
                    .as_array()
                    .expect("face incidences are an array")
                    .iter()
                    .map(|incidence| {
                        (
                            usize::try_from(incidence["cell_index"].as_u64().unwrap())
                                .expect("cell index fits usize"),
                            i8::try_from(incidence["sign"].as_i64().unwrap())
                                .expect("incidence sign fits i8"),
                        )
                    })
                    .collect();
                face_key(
                    face["length_m"]
                        .as_f64()
                        .expect("face length is numeric"),
                    incidences,
                )
            })
            .collect();

        derived_faces.sort_unstable();
        declared_faces.sort_unstable();
        assert_eq!(
            derived_faces, declared_faces,
            "manifest face lengths/incidences must agree with its declared coordinate geometry"
        );

        for geometry in grid.face_geometry() {
            close(
                geometry.normal_xy[0].hypot(geometry.normal_xy[1]),
                1.0,
                1e-14,
            );
            assert!(geometry.center_m.iter().all(|coordinate| coordinate.is_finite()));
            assert!(geometry.length_m.is_finite() && geometry.length_m > 0.0);
        }
    }

    #[test]
    fn internal_face_transfers_telescope_on_nonuniform_state() {
        let mesh = grid_2x2();
        let report = advance_mimetic_2d(
            &mesh,
            &[1.0, 0.0, 0.0, 0.0],
            &[0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            0.5,
        )
        .unwrap();
        close(report.water_depths_after_m[0], 0.9, 1e-14);
        close(report.water_depths_after_m[1], 0.1, 1e-14);
        close(report.inventory_after_m3, report.inventory_before_m3, 1e-14);
        close(report.boundary_exchange_m3, 0.0, 1e-14);
        close(report.closure_residual_m3, 0.0, 1e-14);
    }

    #[test]
    fn boundary_faces_account_for_net_external_exchange() {
        let mesh = CellComplex2d::new(
            vec![2.0],
            vec![
                OrientedFace2d::boundary(2.0, 0, 1),
                OrientedFace2d::boundary(1.0, 0, -1),
            ],
        )
        .unwrap();
        let report = advance_mimetic_2d(&mesh, &[1.0], &[0.5, 0.2], 2.0).unwrap();
        close(report.inventory_before_m3, 2.0, 1e-14);
        close(report.boundary_exchange_m3, 1.6, 1e-14);
        close(report.inventory_after_m3, 3.6, 1e-14);
        close(report.water_depths_after_m[0], 1.8, 1e-14);
        close(report.closure_residual_m3, 0.0, 1e-14);
    }

    #[test]
    fn periodic_cycle_preserves_constant_state() {
        let mesh = CellComplex2d::new(
            vec![3.0; 4],
            vec![
                OrientedFace2d::interior(2.0, 0, 1),
                OrientedFace2d::interior(2.0, 1, 3),
                OrientedFace2d::interior(2.0, 3, 2),
                OrientedFace2d::interior(2.0, 2, 0),
            ],
        )
        .unwrap();
        let report = advance_mimetic_2d(&mesh, &[1.25; 4], &[0.4; 4], 0.75).unwrap();
        assert_eq!(report.water_depths_after_m, vec![1.25; 4]);
        close(report.closure_residual_m3, 0.0, 1e-13);
    }

    #[test]
    fn reversing_face_orientation_and_transport_preserves_solution() {
        let mesh = grid_2x2();
        let reversed_faces = mesh
            .faces()
            .iter()
            .map(|face| OrientedFace2d {
                length_m: face.length_m,
                incidences: face
                    .incidences
                    .iter()
                    .map(|incidence| FaceIncidence2d {
                        cell_index: incidence.cell_index,
                        sign: -incidence.sign,
                    })
                    .collect(),
            })
            .collect();
        let reversed_mesh =
            CellComplex2d::new(mesh.cell_areas_m2().to_vec(), reversed_faces).unwrap();
        let fluxes = [0.1, -0.2, 0.3, -0.4, 0.05, -0.06, 0.07, -0.08];
        let reversed_fluxes = fluxes.map(|flux| -flux);
        let state = [1.0, 0.8, 0.7, 0.9];
        let original = advance_mimetic_2d(&mesh, &state, &fluxes, 0.1).unwrap();
        let reversed = advance_mimetic_2d(&reversed_mesh, &state, &reversed_fluxes, 0.1).unwrap();
        assert_eq!(original.water_depths_after_m, reversed.water_depths_after_m);
        assert_eq!(original.boundary_exchange_m3, reversed.boundary_exchange_m3);
        assert_eq!(original.closure_residual_m3, reversed.closure_residual_m3);
    }

    #[test]
    fn face_permutation_with_matching_flux_permutation_preserves_solution() {
        let mesh = grid_2x2();
        let fluxes = [0.1, -0.2, 0.3, -0.4, 0.05, -0.06, 0.07, -0.08];
        let permutation = [7, 2, 5, 0, 6, 1, 4, 3];
        let permuted_faces = permutation
            .iter()
            .map(|index| mesh.faces()[*index].clone())
            .collect();
        let permuted_fluxes = permutation.map(|index| fluxes[index]);
        let permuted = CellComplex2d::new(mesh.cell_areas_m2().to_vec(), permuted_faces).unwrap();
        let state = [1.0, 0.8, 0.7, 0.9];
        let original = advance_mimetic_2d(&mesh, &state, &fluxes, 0.1).unwrap();
        let reordered = advance_mimetic_2d(&permuted, &state, &permuted_fluxes, 0.1).unwrap();
        for (actual, expected) in original
            .water_depths_after_m
            .iter()
            .zip(&reordered.water_depths_after_m)
        {
            close(*actual, *expected, 1e-14);
        }
        close(
            original.boundary_exchange_m3,
            reordered.boundary_exchange_m3,
            1e-14,
        );
    }

    #[test]
    fn cell_permutation_preserves_physical_result() {
        let mesh = grid_2x2();
        let old_to_new = [2usize, 0, 3, 1];
        let mut new_areas = vec![0.0; 4];
        for (old, new) in old_to_new.iter().enumerate() {
            new_areas[*new] = mesh.cell_areas_m2()[old];
        }
        let new_faces = mesh
            .faces()
            .iter()
            .map(|face| OrientedFace2d {
                length_m: face.length_m,
                incidences: face
                    .incidences
                    .iter()
                    .map(|incidence| FaceIncidence2d {
                        cell_index: old_to_new[incidence.cell_index],
                        sign: incidence.sign,
                    })
                    .collect(),
            })
            .collect();
        let permuted_mesh = CellComplex2d::new(new_areas, new_faces).unwrap();
        let state = [1.0, 0.8, 0.7, 0.9];
        let fluxes = [0.1, -0.2, 0.3, -0.4, 0.05, -0.06, 0.07, -0.08];
        let mut permuted_state = vec![0.0; 4];
        for (old, new) in old_to_new.iter().enumerate() {
            permuted_state[*new] = state[old];
        }
        let original = advance_mimetic_2d(&mesh, &state, &fluxes, 0.1).unwrap();
        let permuted = advance_mimetic_2d(&permuted_mesh, &permuted_state, &fluxes, 0.1).unwrap();
        for (old, expected) in original.water_depths_after_m.iter().enumerate() {
            close(
                *expected,
                permuted.water_depths_after_m[old_to_new[old]],
                1e-14,
            );
        }
    }

    #[test]
    fn face_length_is_used_in_the_physical_integral() {
        let mesh =
            CellComplex2d::new(vec![2.0], vec![OrientedFace2d::boundary(3.0, 0, 1)]).unwrap();
        let report = advance_mimetic_2d(&mesh, &[1.0], &[0.2], 0.5).unwrap();
        close(report.boundary_exchange_m3, 0.3, 1e-14);
        close(report.water_depths_after_m[0], 1.15, 1e-14);
    }

    #[test]
    fn nonmanifold_face_is_rejected() {
        let result = CellComplex2d::new(
            vec![1.0; 3],
            vec![OrientedFace2d {
                length_m: 1.0,
                incidences: vec![
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: -1,
                    },
                    FaceIncidence2d {
                        cell_index: 1,
                        sign: 1,
                    },
                    FaceIncidence2d {
                        cell_index: 2,
                        sign: 1,
                    },
                ],
            }],
        );
        assert_eq!(result.unwrap_err(), MimeticError::InvalidFaceIncidenceCount);
    }

    #[test]
    fn invalid_interior_orientation_is_rejected() {
        let result = CellComplex2d::new(
            vec![1.0; 2],
            vec![OrientedFace2d {
                length_m: 1.0,
                incidences: vec![
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: 1,
                    },
                    FaceIncidence2d {
                        cell_index: 1,
                        sign: 1,
                    },
                ],
            }],
        );
        assert_eq!(
            result.unwrap_err(),
            MimeticError::InteriorIncidenceDoesNotCancel
        );
    }

    #[test]
    fn duplicate_incidence_and_out_of_range_cell_are_rejected() {
        let duplicate = CellComplex2d::new(
            vec![1.0],
            vec![OrientedFace2d {
                length_m: 1.0,
                incidences: vec![
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: -1,
                    },
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: 1,
                    },
                ],
            }],
        );
        assert_eq!(duplicate.unwrap_err(), MimeticError::DuplicateCellIncidence);

        let out_of_range = CellComplex2d::new(vec![1.0], vec![OrientedFace2d::boundary(1.0, 1, 1)]);
        assert_eq!(
            out_of_range.unwrap_err(),
            MimeticError::IncidenceCellOutOfRange
        );
    }

    #[test]
    fn degenerate_metrics_and_invalid_signs_are_rejected() {
        assert_eq!(
            CellComplex2d::new(vec![0.0], vec![]).unwrap_err(),
            MimeticError::InvalidCellArea
        );
        assert_eq!(
            CellComplex2d::new(vec![1.0], vec![OrientedFace2d::boundary(0.0, 0, 1)]).unwrap_err(),
            MimeticError::InvalidFaceLength
        );
        assert_eq!(
            CellComplex2d::new(vec![1.0], vec![OrientedFace2d::boundary(1.0, 0, 0)]).unwrap_err(),
            MimeticError::InvalidIncidenceSign
        );
    }

    #[test]
    fn rejects_mismatched_inputs_and_nonpositive_time() {
        let mesh = grid_2x2();
        assert_eq!(
            advance_mimetic_2d(&mesh, &[1.0], &[0.0; 8], 0.1).unwrap_err(),
            MimeticError::CellDepthCountMismatch
        );
        assert_eq!(
            advance_mimetic_2d(&mesh, &[1.0; 4], &[0.0; 7], 0.1).unwrap_err(),
            MimeticError::FaceTransportCountMismatch
        );
        assert_eq!(
            advance_mimetic_2d(&mesh, &[1.0; 4], &[0.0; 8], 0.0).unwrap_err(),
            MimeticError::InvalidTimeStep
        );
        assert_eq!(
            advance_mimetic_2d(&mesh, &[-0.1, 1.0, 1.0, 1.0], &[0.0; 8], 0.1).unwrap_err(),
            MimeticError::NegativeWaterDepth
        );
    }

    #[test]
    fn update_that_would_make_a_cell_negative_is_rejected_not_limited() {
        let mesh =
            CellComplex2d::new(vec![1.0, 1.0], vec![OrientedFace2d::interior(1.0, 0, 1)]).unwrap();
        assert_eq!(
            advance_mimetic_2d(&mesh, &[0.1, 0.0], &[1.0], 0.2).unwrap_err(),
            MimeticError::NegativeUpdatedWaterDepth
        );
    }

    #[test]
    fn rectilinear_builder_derives_nonuniform_metrics_and_canonical_normals() {
        let grid =
            RectilinearGrid2d::new(vec![0.0, 1.0, 3.0], vec![0.0, 0.5, 2.0]).unwrap();
        assert_eq!(grid.mesh().cell_areas_m2(), &[0.5, 1.0, 1.5, 3.0]);
        assert_eq!(grid.mesh().cell_count(), 4);
        assert_eq!(grid.mesh().face_count(), 12);
        assert_eq!(grid.face_geometry().len(), 12);

        let west_lower = grid.face_geometry()[0];
        assert_eq!(west_lower.center_m, [0.0, 0.25]);
        assert_eq!(west_lower.normal_xy, [1.0, 0.0]);
        assert_eq!(west_lower.length_m, 0.5);

        let east_upper = grid.face_geometry()[5];
        assert_eq!(east_upper.center_m, [3.0, 1.25]);
        assert_eq!(east_upper.normal_xy, [1.0, 0.0]);
        assert_eq!(east_upper.length_m, 1.5);

        let south_left = grid.face_geometry()[6];
        assert_eq!(south_left.center_m, [0.5, 0.0]);
        assert_eq!(south_left.normal_xy, [0.0, 1.0]);
        assert_eq!(south_left.length_m, 1.0);

        let total_area: f64 = grid.mesh().cell_areas_m2().iter().sum();
        close(total_area, 6.0, 1e-14);
    }

    #[test]
    fn rectilinear_builder_produces_uniform_x_throughflow_on_nonuniform_cells() {
        let grid =
            RectilinearGrid2d::new(vec![0.0, 1.0, 3.0], vec![0.0, 0.5, 2.0]).unwrap();
        let mut transports = vec![0.25; 6];
        transports.extend([0.0; 6]);
        let divergence = divergence_mimetic_2d(grid.mesh(), &transports).unwrap();
        for value in divergence {
            close(value, 0.0, 1e-14);
        }
        let report =
            advance_mimetic_2d(grid.mesh(), &[1.2; 4], &transports, 0.5).unwrap();
        assert_eq!(report.water_depths_after_m, vec![1.2; 4]);
        close(report.closure_residual_m3, 0.0, 1e-14);
    }

    #[test]
    fn rectilinear_geometry_orientation_reversal_preserves_solution() {
        let original = RectilinearGrid2d::new(
            vec![0.0, 1.0, 3.0],
            vec![0.0, 0.5, 2.0],
        )
        .unwrap();
        let mut reversed = original.clone();
        let face_index = 1;
        let original_normal = original.face_geometry()[face_index].normal_xy;
        reversed
            .reverse_face_orientation(face_index)
            .unwrap();
        assert_eq!(
            reversed.face_geometry()[face_index].normal_xy,
            [-original_normal[0], -original_normal[1]]
        );

        let mut transports = vec![0.0; original.mesh().face_count()];
        transports[face_index] = 0.2;
        let mut reversed_transports = transports.clone();
        reversed_transports[face_index] = -reversed_transports[face_index];

        let state = [1.0, 0.8, 0.7, 0.9];
        let original_report =
            advance_mimetic_2d(original.mesh(), &state, &transports, 0.1).unwrap();
        let reversed_report =
            advance_mimetic_2d(reversed.mesh(), &state, &reversed_transports, 0.1).unwrap();
        assert_eq!(
            original_report.water_depths_after_m,
            reversed_report.water_depths_after_m
        );
        assert_eq!(
            original_report.boundary_exchange_m3,
            reversed_report.boundary_exchange_m3
        );
        assert_eq!(
            original_report.closure_residual_m3,
            reversed_report.closure_residual_m3
        );
    }

    #[test]
    fn rectilinear_builder_rejects_invalid_coordinate_edges() {
        assert_eq!(
            RectilinearGrid2d::new(vec![0.0], vec![0.0, 1.0]).unwrap_err(),
            MimeticError::InvalidRectilinearCoordinates
        );
        assert_eq!(
            RectilinearGrid2d::new(vec![0.0, 1.0], vec![0.0, 0.0]).unwrap_err(),
            MimeticError::InvalidRectilinearCoordinates
        );
        assert_eq!(
            RectilinearGrid2d::new(vec![0.0, f64::NAN], vec![0.0, 1.0]).unwrap_err(),
            MimeticError::NonFiniteInput
        );
    }

    #[test]
    fn rectilinear_builder_rejects_face_orientation_index_out_of_range() {
        let mut grid =
            RectilinearGrid2d::new(vec![0.0, 1.0], vec![0.0, 1.0]).unwrap();
        assert_eq!(
            grid.reverse_face_orientation(grid.mesh().face_count())
                .unwrap_err(),
            MimeticError::FaceIndexOutOfRange
        );
    }

    #[test]
    fn deterministic_irregular_graph_closes_to_its_boundary_budget() {
        let cells = 17usize;
        let mut faces = Vec::new();
        for cell in 0..cells {
            faces.push(OrientedFace2d::interior(
                0.75 + (cell as f64 * 0.07),
                cell,
                (cell + 1) % cells,
            ));
        }
        faces.push(OrientedFace2d::boundary(1.25, 0, 1));
        faces.push(OrientedFace2d::boundary(0.9, cells - 1, -1));
        let areas: Vec<f64> = (0..cells).map(|cell| 1.0 + cell as f64 * 0.1).collect();
        let depths: Vec<f64> = (0..cells).map(|cell| 0.5 + cell as f64 * 0.03).collect();
        let transports: Vec<f64> = (0..cells)
            .map(|face| ((face * 13 + 5) as f64).sin() * 0.001)
            .chain([0.002, -0.001])
            .collect();
        let mesh = CellComplex2d::new(areas, faces).unwrap();
        let report = advance_mimetic_2d(&mesh, &depths, &transports, 0.01).unwrap();
        assert!(report.closure_residual_m3.abs() < 1e-12);
        close(
            report.inventory_after_m3 - report.inventory_before_m3,
            report.boundary_exchange_m3,
            1e-12,
        );
    }
}
