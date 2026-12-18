//! Exact combinatorial Kähler-Dirac reference on small closed oriented surfaces.
//!
//! This crate deliberately uses the unweighted combinatorial cochain inner
//! product. It validates incidence, homology, chirality and spectral identities;
//! it is NOT a metric DEC discretisation, a gauge-covariant QCD Dirac operator,
//! or a production fermion determinant.

#![allow(clippy::needless_range_loop)] // Explicit row/column indexing is intentional for dense incidence algebra.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

pub type Edge = (usize, usize);

pub type Triangle = [usize; 3];

/// Minimal complex scalar used by the exact-shape U(1) gauge-covariance fixture.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Complex64 {
    re: f64,
    im: f64,
}

#[cfg(test)]
impl Complex64 {
    fn one() -> Self {
        Self { re: 1.0, im: 0.0 }
    }

    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }

    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }

    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }

    fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    fn unit_phase(angle: f64) -> Self {
        Self {
            re: angle.cos(),
            im: angle.sin(),
        }
    }

    fn approx_eq(self, rhs: Self, tolerance: f64) -> bool {
        (self.re - rhs.re).abs() <= tolerance
            && (self.im - rhs.im).abs() <= tolerance
    }
}

/// Edge parallel transports are oriented a->b, b->c, c->a.
/// Vertex fields transform at their vertex; edge cochains transform at
/// the tail vertex of their chosen oriented edge.
#[cfg(test)]
type U1TriangleLinks = [Complex64; 3];

#[cfg(test)]
fn covariant_d0_triangle(
    links: U1TriangleLinks,
    vertex_field: [Complex64; 3],
) -> [Complex64; 3] {
    [
        links[0].mul(vertex_field[1]).sub(vertex_field[0]),
        links[1].mul(vertex_field[2]).sub(vertex_field[1]),
        links[2].mul(vertex_field[0]).sub(vertex_field[2]),
    ]
}

#[cfg(test)]
fn covariant_d1_triangle(
    links: U1TriangleLinks,
    edge_field: [Complex64; 3],
) -> Complex64 {
    edge_field[0]
        .add(links[0].mul(edge_field[1]))
        .add(links[0].mul(links[1]).mul(edge_field[2]))
}

#[cfg(test)]
fn triangle_holonomy(links: U1TriangleLinks) -> Complex64 {
    links[0].mul(links[1]).mul(links[2])
}

#[cfg(test)]
fn gauge_transform_triangle(
    links: U1TriangleLinks,
    vertex_field: [Complex64; 3],
    gauge: [Complex64; 3],
) -> (U1TriangleLinks, [Complex64; 3]) {
    let transformed_links = [
        gauge[0].mul(links[0]).mul(gauge[1].conj()),
        gauge[1].mul(links[1]).mul(gauge[2].conj()),
        gauge[2].mul(links[2]).mul(gauge[0].conj()),
    ];
    let transformed_field = [
        gauge[0].mul(vertex_field[0]),
        gauge[1].mul(vertex_field[1]),
        gauge[2].mul(vertex_field[2]),
    ];
    (transformed_links, transformed_field)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidSide,
    InvalidDiagonalMask,
    InvalidCdtFoliation,
    InvalidHodgeStars,
    InvalidMass,
    InvalidVertexCount,
    InvalidTriangle,
    DuplicateTriangle,
    NonManifoldEdge(Edge),
    InconsistentOrientation(Edge),
    InvalidVertexLink(usize),
    InvalidPermutation,
    IllegalFlip(Edge),
    MatrixShape,
    IntegerOverflow,
    RationalOverflow,
    BrokenChainComplex,
    NegativeBettiNumber,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSide => write!(f, "periodic torus side must be at least four"),
            Self::InvalidDiagonalMask => write!(f, "diagonal mask length must equal side squared"),
            Self::InvalidCdtFoliation => write!(f, "triangulation does not satisfy the declared fixed-profile CDT foliation"),
            Self::InvalidHodgeStars => write!(f, "metric Hodge-star weights must be positive, finite and match the complex"),
            Self::InvalidMass => write!(f, "fermion mass must be positive"),
            Self::InvalidVertexCount => write!(f, "invalid vertex count"),
            Self::InvalidTriangle => write!(f, "triangle contains an invalid or repeated vertex"),
            Self::DuplicateTriangle => write!(f, "duplicate triangle"),
            Self::NonManifoldEdge(e) => write!(f, "edge {e:?} does not have exactly two incident faces"),
            Self::InconsistentOrientation(e) => write!(f, "edge {e:?} has equal induced orientations"),
            Self::InvalidVertexLink(v) => write!(f, "vertex {v} does not have one connected circular link"),
            Self::InvalidPermutation => write!(f, "vertex map is not a permutation"),
            Self::IllegalFlip(e) => write!(f, "edge {e:?} does not admit a simplicial 2-2 flip"),
            Self::MatrixShape => write!(f, "matrix shape mismatch"),
            Self::IntegerOverflow => write!(f, "integer matrix arithmetic overflow"),
            Self::RationalOverflow => write!(f, "exact rational rank arithmetic overflow"),
            Self::BrokenChainComplex => write!(f, "boundary-of-boundary is nonzero"),
            Self::NegativeBettiNumber => write!(f, "computed a negative Betti number"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntMatrix {
    rows: usize,
    cols: usize,
    data: Vec<i64>,
}

impl IntMatrix {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self { rows, cols, data: vec![0; rows * cols] }
    }

    pub fn rows(&self) -> usize { self.rows }
    pub fn cols(&self) -> usize { self.cols }

    pub fn get(&self, row: usize, col: usize) -> i64 {
        self.data[row * self.cols + col]
    }

    fn set(&mut self, row: usize, col: usize, value: i64) {
        self.data[row * self.cols + col] = value;
    }

    fn add_at(&mut self, row: usize, col: usize, value: i64) -> Result<(), Error> {
        let idx = row * self.cols + col;
        self.data[idx] = self.data[idx].checked_add(value).ok_or(Error::IntegerOverflow)?;
        Ok(())
    }

    pub fn transpose(&self) -> Self {
        let mut out = Self::zeros(self.cols, self.rows);
        for i in 0..self.rows {
            for j in 0..self.cols {
                out.set(j, i, self.get(i, j));
            }
        }
        out
    }

    pub fn checked_mul(&self, rhs: &Self) -> Result<Self, Error> {
        if self.cols != rhs.rows { return Err(Error::MatrixShape); }
        let mut out = Self::zeros(self.rows, rhs.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let left = self.get(i, k);
                if left == 0 { continue; }
                for j in 0..rhs.cols {
                    let value = left.checked_mul(rhs.get(k, j)).ok_or(Error::IntegerOverflow)?;
                    out.add_at(i, j, value)?;
                }
            }
        }
        Ok(out)
    }

    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, Error> {
        if self.rows != rhs.rows || self.cols != rhs.cols { return Err(Error::MatrixShape); }
        let mut out = Self::zeros(self.rows, self.cols);
        for (i, (a, b)) in self.data.iter().zip(&rhs.data).enumerate() {
            out.data[i] = a.checked_sub(*b).ok_or(Error::IntegerOverflow)?;
        }
        Ok(out)
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, Error> {
        if self.rows != rhs.rows || self.cols != rhs.cols { return Err(Error::MatrixShape); }
        let mut out = Self::zeros(self.rows, self.cols);
        for (i, (a, b)) in self.data.iter().zip(&rhs.data).enumerate() {
            out.data[i] = a.checked_add(*b).ok_or(Error::IntegerOverflow)?;
        }
        Ok(out)
    }

    pub fn checked_neg(&self) -> Result<Self, Error> {
        let mut out = Self::zeros(self.rows, self.cols);
        for (i, a) in self.data.iter().enumerate() {
            out.data[i] = a.checked_neg().ok_or(Error::IntegerOverflow)?;
        }
        Ok(out)
    }

    pub fn trace(&self) -> Result<i64, Error> {
        if self.rows != self.cols { return Err(Error::MatrixShape); }
        let mut total = 0_i64;
        for i in 0..self.rows {
            total = total.checked_add(self.get(i, i)).ok_or(Error::IntegerOverflow)?;
        }
        Ok(total)
    }

    /// Exact fraction-free Bareiss determinant for a square integer matrix.
    pub fn determinant_bareiss_i128(&self) -> Result<i128, Error> {
        if self.rows != self.cols {
            return Err(Error::MatrixShape);
        }
        let n = self.rows;
        if n == 0 {
            return Ok(1);
        }
        let mut a: Vec<Vec<i128>> = (0..n)
            .map(|i| (0..n).map(|j| i128::from(self.get(i, j))).collect())
            .collect();
        if n == 1 {
            return Ok(a[0][0]);
        }

        let mut sign = 1_i128;
        let mut previous_pivot = 1_i128;
        for k in 0..(n - 1) {
            if a[k][k] == 0 {
                let Some(pivot_row) = ((k + 1)..n).find(|row| a[*row][k] != 0) else {
                    return Ok(0);
                };
                a.swap(k, pivot_row);
                sign = sign.checked_neg().ok_or(Error::IntegerOverflow)?;
            }

            let pivot = a[k][k];
            for i in (k + 1)..n {
                for j in (k + 1)..n {
                    let left = a[i][j].checked_mul(pivot).ok_or(Error::IntegerOverflow)?;
                    let right = a[i][k]
                        .checked_mul(a[k][j])
                        .ok_or(Error::IntegerOverflow)?;
                    let numerator = left.checked_sub(right).ok_or(Error::IntegerOverflow)?;
                    if numerator % previous_pivot != 0 {
                        return Err(Error::RationalOverflow);
                    }
                    a[i][j] = numerator / previous_pivot;
                }
                a[i][k] = 0;
            }
            previous_pivot = pivot;
        }

        sign.checked_mul(a[n - 1][n - 1]).ok_or(Error::IntegerOverflow)
    }

    pub fn is_zero(&self) -> bool { self.data.iter().all(|x| *x == 0) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BettiNumbers {
    pub b0: usize,
    pub b1: usize,
    pub b2: usize,
}

impl BettiNumbers {
    pub fn total_zero_modes(&self) -> usize { self.b0 + self.b1 + self.b2 }
    pub fn chiral_index(&self) -> isize {
        self.b0 as isize - self.b1 as isize + self.b2 as isize
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FVector {
    pub vertices: usize,
    pub edges: usize,
    pub faces: usize,
}

impl FVector {
    pub fn euler_characteristic(&self) -> isize {
        self.vertices as isize - self.edges as isize + self.faces as isize
    }
}

#[derive(Clone, Debug)]
pub struct KdOperators {
    /// Cochain differential D = d_0 + d_1 in C^0 ⊕ C^1 ⊕ C^2.
    pub d: IntMatrix,
    /// Real combinatorial Kähler-Dirac operator K = D - D^T.
    pub k: IntMatrix,
    /// Combinatorial Hodge Laplacian H = D^T D + D D^T = K^T K = -K^2.
    pub hodge: IntMatrix,
    pub chirality: Vec<i8>,
}

#[derive(Clone, Debug)]
pub struct SpectralMoments {
    pub dimension: usize,
    pub trace_h2: i64,
    pub trace_h3: i64,
    pub trace_h4: i64,
    pub coordination_histogram: BTreeMap<usize, usize>,
}

#[derive(Clone, Debug)]
pub struct MetricHodgeStars2D {
    pub star0: Vec<f64>,
    pub star1: Vec<f64>,
    pub star2: Vec<f64>,
}

impl MetricHodgeStars2D {
    fn uniform_equilateral_torus(
        vertices: usize,
        edges: usize,
        faces: usize,
    ) -> Self {
        // Equilateral triangles have area sqrt(3)/4. Their circumcentric
        // dual 2-cell area is sqrt(3)/2, dual-edge/primal-edge ratio is
        // 1/sqrt(3), and inverse primal face area is 4/sqrt(3).
        let root3 = 3.0_f64.sqrt();
        Self {
            star0: vec![root3 / 2.0; vertices],
            star1: vec![1.0 / root3; edges],
            star2: vec![4.0 / root3; faces],
        }
    }

    fn validate_for(&self, surface: &OrientedSurface2D) -> Result<(), Error> {
        if self.star0.len() != surface.vertex_count
            || self.star1.len() != surface.edges.len()
            || self.star2.len() != surface.faces.len()
            || self
                .star0
                .iter()
                .chain(&self.star1)
                .chain(&self.star2)
                .any(|weight| !weight.is_finite() || *weight <= 0.0)
        {
            return Err(Error::InvalidHodgeStars);
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct OrientedSurface2D {
    vertex_count: usize,
    edges: Vec<Edge>,
    faces: Vec<Triangle>,
    boundary_1: IntMatrix,
    boundary_2: IntMatrix,
}

impl OrientedSurface2D {
    /// Construct an equilateral triangular flat torus and its circumcentric DEC stars.
    ///
    /// The torus is generated by unit vectors at 60 degrees. Every primal edge
    /// has length one, every face is equilateral, and the periodic triangulation
    /// is acute/well-centered, so all diagonal circumcentric Hodge stars are
    /// positive. The stars are uniform and are returned separately from the
    /// incidence-only surface.
    pub fn periodic_equilateral_torus(
        side: usize,
    ) -> Result<(Self, MetricHodgeStars2D), Error> {
        if side < 4 {
            return Err(Error::InvalidSide);
        }
        let vertex_count = side.checked_mul(side).ok_or(Error::IntegerOverflow)?;
        let face_count = vertex_count.checked_mul(2).ok_or(Error::IntegerOverflow)?;
        let vertex = |x: usize, y: usize| (x % side) * side + (y % side);
        let mut faces = Vec::with_capacity(face_count);
        for x in 0..side {
            for y in 0..side {
                let base = vertex(x, y);
                let along_x = vertex(x + 1, y);
                let along_y = vertex(x, y + 1);
                let diagonal = vertex(x + 1, y + 1);
                faces.push([base, along_x, along_y]);
                faces.push([along_x, diagonal, along_y]);
            }
        }
        let surface = Self::from_oriented_triangles(vertex_count, faces)?;
        let stars = MetricHodgeStars2D::uniform_equilateral_torus(
            surface.vertex_count,
            surface.edges.len(),
            surface.faces.len(),
        );
        stars.validate_for(&surface)?;
        Ok((surface, stars))
    }

    /// Apply the DEC Hodge Laplacian on 0-cochains:
    /// Delta_0 = star_0^{-1} B_1 star_1 B_1^T.
    pub fn dec_scalar_laplacian_apply(
        &self,
        stars: &MetricHodgeStars2D,
        scalar: &[f64],
    ) -> Result<Vec<f64>, Error> {
        stars.validate_for(self)?;
        if scalar.len() != self.vertex_count || scalar.iter().any(|x| !x.is_finite()) {
            return Err(Error::InvalidHodgeStars);
        }
        let mut out = vec![0.0_f64; self.vertex_count];
        for (edge_index, (tail, head)) in self.edges.iter().enumerate() {
            let difference = scalar[*head] - scalar[*tail];
            let weighted = stars.star1[edge_index] * difference;
            out[*tail] -= weighted;
            out[*head] += weighted;
        }
        for (vertex, value) in out.iter_mut().enumerate() {
            *value /= stars.star0[vertex];
        }
        if out.iter().any(|x| !x.is_finite()) {
            return Err(Error::IntegerOverflow);
        }
        Ok(out)
    }

    /// A periodic square torus with every square split along its ascending diagonal.
    pub fn periodic_torus(side: usize) -> Result<Self, Error> {
        let cell_count = side.checked_mul(side).ok_or(Error::IntegerOverflow)?;
        Self::periodic_torus_with_diagonals(side, &vec![false; cell_count])
    }

    /// Build a periodic square torus with an explicit diagonal choice per square.
    ///
    /// descending_diagonals[x * side + y] == true selects the (x+1,y)-(x,y+1)
    /// diagonal; false selects the (x,y)-(x+1,y+1) diagonal. Each square is
    /// triangulated counter-clockwise, so the result has a consistent orientation.
    pub fn periodic_torus_with_diagonals(
        side: usize,
        descending_diagonals: &[bool],
    ) -> Result<Self, Error> {
        if side < 4 {
            return Err(Error::InvalidSide);
        }
        let cell_count = side.checked_mul(side).ok_or(Error::IntegerOverflow)?;
        if descending_diagonals.len() != cell_count {
            return Err(Error::InvalidDiagonalMask);
        }
        let face_capacity = cell_count.checked_mul(2).ok_or(Error::IntegerOverflow)?;
        let vertex = |x: usize, y: usize| (x % side) * side + (y % side);
        let mut faces = Vec::with_capacity(face_capacity);
        for x in 0..side {
            for y in 0..side {
                let a = vertex(x, y);
                let b = vertex(x + 1, y);
                let c = vertex(x + 1, y + 1);
                let d = vertex(x, y + 1);
                if descending_diagonals[x * side + y] {
                    faces.push([a, b, d]);
                    faces.push([b, c, d]);
                } else {
                    faces.push([a, b, c]);
                    faces.push([a, c, d]);
                }
            }
        }
        Self::from_oriented_triangles(cell_count, faces)
    }

    /// Boundary of the oriented tetrahedron, a minimal triangulation of S^2.
    pub fn tetrahedral_sphere() -> Result<Self, Error> {
        let faces = vec![[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]];
        Self::from_oriented_triangles(4, faces)
    }

    pub fn from_oriented_triangles(vertex_count: usize, faces: Vec<Triangle>) -> Result<Self, Error> {
        if vertex_count == 0 { return Err(Error::InvalidVertexCount); }
        let mut unique_faces = BTreeSet::new();
        let mut edge_set = BTreeSet::new();
        for face in &faces {
            if face.iter().any(|v| *v >= vertex_count)
                || face[0] == face[1] || face[1] == face[2] || face[2] == face[0] {
                return Err(Error::InvalidTriangle);
            }
            let mut key = *face;
            key.sort_unstable();
            if !unique_faces.insert(key) { return Err(Error::DuplicateTriangle); }
            for (a, b) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
                edge_set.insert(canonical_edge(a, b));
            }
        }
        let edges: Vec<Edge> = edge_set.into_iter().collect();
        let edge_index: BTreeMap<Edge, usize> = edges.iter().enumerate().map(|(i, e)| (*e, i)).collect();

        let mut boundary_1 = IntMatrix::zeros(vertex_count, edges.len());
        for (eid, (a, b)) in edges.iter().enumerate() {
            boundary_1.set(*a, eid, -1);
            boundary_1.set(*b, eid, 1);
        }

        let mut boundary_2 = IntMatrix::zeros(edges.len(), faces.len());
        let mut edge_face_signs: BTreeMap<Edge, Vec<i8>> = BTreeMap::new();
        let mut vertex_links: Vec<BTreeMap<usize, Vec<usize>>> = vec![BTreeMap::new(); vertex_count];
        for (fid, face) in faces.iter().enumerate() {
            let [a, b, c] = *face;
            let boundary_terms = [(b, c, 1_i64), (a, c, -1_i64), (a, b, 1_i64)];
            for (u, v, coefficient) in boundary_terms {
                let key = canonical_edge(u, v);
                let sign = coefficient * if u < v { 1 } else { -1 };
                boundary_2.add_at(edge_index[&key], fid, sign)?;
                edge_face_signs.entry(key).or_default().push(sign as i8);
            }
            for (center, u, v) in [(a, b, c), (b, c, a), (c, a, b)] {
                vertex_links[center].entry(u).or_default().push(v);
                vertex_links[center].entry(v).or_default().push(u);
            }
        }

        for (edge, signs) in &edge_face_signs {
            if signs.len() != 2 { return Err(Error::NonManifoldEdge(*edge)); }
            if signs[0] + signs[1] != 0 { return Err(Error::InconsistentOrientation(*edge)); }
        }
        validate_vertex_links(&vertex_links)?;

        let surface = Self { vertex_count, edges, faces, boundary_1, boundary_2 };
        if !surface.boundary_1.checked_mul(&surface.boundary_2)?.is_zero() {
            return Err(Error::BrokenChainComplex);
        }
        Ok(surface)
    }

    pub fn vertex_count(&self) -> usize { self.vertex_count }
    pub fn edges(&self) -> &[Edge] { &self.edges }
    pub fn faces(&self) -> &[Triangle] { &self.faces }
    pub fn f_vector(&self) -> FVector {
        FVector { vertices: self.vertex_count, edges: self.edges.len(), faces: self.faces.len() }
    }

    pub fn validate(&self) -> Result<(), Error> {
        if !self.boundary_1.checked_mul(&self.boundary_2)?.is_zero() {
            return Err(Error::BrokenChainComplex);
        }
        Ok(())
    }

    /// Validate the fixed-profile 2D CDT foliation encoded by vertex labels.
    ///
    /// Vertices are labelled as time_slice * spatial_size + spatial_index.
    /// Each spatial slice must be one periodic N-cycle, and every triangle must
    /// contain two vertices on one slice and one on the adjacent slice. Every
    /// strip must contain exactly 2*N triangles. This audits the causal strip
    /// structure of the periodic square-triangulation family; it does not add
    /// the variable spatial-volume transfer measure or full CDT move kernel.
    pub fn validate_fixed_profile_cdt_foliation(
        &self,
        time_slices: usize,
        spatial_size: usize,
    ) -> Result<(), Error> {
        if time_slices < 3 || spatial_size < 3 {
            return Err(Error::InvalidCdtFoliation);
        }
        let expected_vertices = time_slices
            .checked_mul(spatial_size)
            .ok_or(Error::IntegerOverflow)?;
        let expected_faces = expected_vertices
            .checked_mul(2)
            .ok_or(Error::IntegerOverflow)?;
        if self.vertex_count != expected_vertices || self.faces.len() != expected_faces {
            return Err(Error::InvalidCdtFoliation);
        }

        let edge_set: BTreeSet<Edge> = self.edges.iter().copied().collect();
        let mut expected_spatial_edges = BTreeSet::new();
        for time in 0..time_slices {
            for space in 0..spatial_size {
                let next_space = (space + 1) % spatial_size;
                let a = time * spatial_size + space;
                let b = time * spatial_size + next_space;
                let edge = canonical_edge(a, b);
                if !edge_set.contains(&edge) {
                    return Err(Error::InvalidCdtFoliation);
                }
                expected_spatial_edges.insert(edge);
            }
        }

        let mut actual_spatial_edges = BTreeSet::new();
        for (a, b) in &self.edges {
            let time_a = *a / spatial_size;
            let time_b = *b / spatial_size;
            if time_a == time_b {
                actual_spatial_edges.insert((*a, *b));
            } else if (time_a + 1) % time_slices != time_b
                && (time_b + 1) % time_slices != time_a
            {
                return Err(Error::InvalidCdtFoliation);
            }
        }
        if actual_spatial_edges != expected_spatial_edges {
            return Err(Error::InvalidCdtFoliation);
        }

        let mut strip_triangle_counts = vec![0_usize; time_slices];
        for face in &self.faces {
            let mut slice_counts = BTreeMap::<usize, usize>::new();
            for vertex in face {
                *slice_counts.entry(*vertex / spatial_size).or_default() += 1;
            }
            if slice_counts.len() != 2 {
                return Err(Error::InvalidCdtFoliation);
            }
            let mut iter = slice_counts.into_iter();
            let (first, first_count) = iter.next().ok_or(Error::InvalidCdtFoliation)?;
            let (second, second_count) = iter.next().ok_or(Error::InvalidCdtFoliation)?;
            if !((first_count == 2 && second_count == 1)
                || (first_count == 1 && second_count == 2))
            {
                return Err(Error::InvalidCdtFoliation);
            }
            let strip = if (first + 1) % time_slices == second {
                first
            } else if (second + 1) % time_slices == first {
                second
            } else {
                return Err(Error::InvalidCdtFoliation);
            };
            strip_triangle_counts[strip] += 1;
        }
        if strip_triangle_counts
            .iter()
            .any(|count| *count != 2 * spatial_size)
        {
            return Err(Error::InvalidCdtFoliation);
        }
        Ok(())
    }

    pub fn coordination_numbers(&self) -> Vec<usize> {
        let mut degrees = vec![0; self.vertex_count];
        for face in &self.faces {
            for v in face { degrees[*v] += 1; }
        }
        degrees
    }

    pub fn coordination_histogram(&self) -> BTreeMap<usize, usize> {
        let mut histogram = BTreeMap::new();
        for degree in self.coordination_numbers() {
            *histogram.entry(degree).or_insert(0) += 1;
        }
        histogram
    }

    pub fn boundary_1(&self) -> &IntMatrix { &self.boundary_1 }
    pub fn boundary_2(&self) -> &IntMatrix { &self.boundary_2 }

    pub fn betti_numbers(&self) -> Result<BettiNumbers, Error> {
        self.validate()?;
        let r1 = rank_over_rationals(&self.boundary_1)?;
        let r2 = rank_over_rationals(&self.boundary_2)?;
        let b0 = self.vertex_count.checked_sub(r1).ok_or(Error::NegativeBettiNumber)?;
        let b1 = self.edges.len().checked_sub(r1 + r2).ok_or(Error::NegativeBettiNumber)?;
        let b2 = self.faces.len().checked_sub(r2).ok_or(Error::NegativeBettiNumber)?;
        Ok(BettiNumbers { b0, b1, b2 })
    }

    pub fn kahler_dirac_operators(&self) -> Result<KdOperators, Error> {
        self.validate()?;
        let v = self.vertex_count;
        let e = self.edges.len();
        let f = self.faces.len();
        let n = v + e + f;
        let mut d = IntMatrix::zeros(n, n);
        // D maps p-cochains to (p+1)-cochains: coboundary matrices are ∂^T.
        for edge in 0..e {
            for vertex in 0..v {
                d.set(v + edge, vertex, self.boundary_1.get(vertex, edge));
            }
        }
        for face in 0..f {
            for edge in 0..e {
                d.set(v + e + face, v + edge, self.boundary_2.get(edge, face));
            }
        }
        let dt = d.transpose();
        let k = d.checked_sub(&dt)?;
        let hodge = dt.checked_mul(&d)?.checked_add(&d.checked_mul(&dt)?)?;
        let chirality = (0..n)
            .map(|i| if i < v { 1 } else if i < v + e { -1 } else { 1 })
            .collect();
        Ok(KdOperators { d, k, hodge, chirality })
    }

    pub fn spectral_moments(&self) -> Result<SpectralMoments, Error> {
        let operators = self.kahler_dirac_operators()?;
        let h2 = operators.hodge.checked_mul(&operators.hodge)?;
        let h3 = h2.checked_mul(&operators.hodge)?;
        let h4 = h2.checked_mul(&h2)?;
        Ok(SpectralMoments {
            dimension: operators.hodge.rows(),
            trace_h2: h2.trace()?,
            trace_h3: h3.trace()?,
            trace_h4: h4.trace()?,
            coordination_histogram: self.coordination_histogram(),
        })
    }

    /// Exact determinant of (m I + K) for a positive integer mass m.
    ///
    /// Uses the Hodge decomposition of the cochain complex. Nonzero singular
    /// values of d_0 and d_1 give the two-by-two skew blocks of K; harmonic
    /// forms contribute one factor of m each. This reduces the determinant
    /// to the smaller positive-definite matrices m^2 I + B_1 B_1^T and
    /// m^2 I + B_2^T B_2, avoiding large intermediate minors in a direct
    /// determinant of the full K matrix.
    ///
    /// This is an unweighted finite-complex determinant, not a metric DEC,
    /// gauge-covariant, or physical QCD fermion determinant.
    pub fn massive_kahler_dirac_determinant(&self, mass: i64) -> Result<i128, Error> {
        if mass <= 0 {
            return Err(Error::InvalidMass);
        }
        let mass_squared = mass.checked_mul(mass).ok_or(Error::IntegerOverflow)?;
        let betti = self.betti_numbers()?;

        let mut h0 = self.boundary_1.checked_mul(&self.boundary_1.transpose())?;
        for i in 0..h0.rows {
            let diagonal = h0
                .get(i, i)
                .checked_add(mass_squared)
                .ok_or(Error::IntegerOverflow)?;
            h0.set(i, i, diagonal);
        }

        let mut h2 = self.boundary_2.transpose().checked_mul(&self.boundary_2)?;
        for i in 0..h2.rows {
            let diagonal = h2
                .get(i, i)
                .checked_add(mass_squared)
                .ok_or(Error::IntegerOverflow)?;
            h2.set(i, i, diagonal);
        }

        let det0 = h0.determinant_bareiss_i128()?;
        let det2 = h2.determinant_bareiss_i128()?;
        let mass_squared = i128::from(mass_squared);
        let zero_mode_factor_0 = checked_pow_i128(mass_squared, betti.b0)?;
        let zero_mode_factor_2 = checked_pow_i128(mass_squared, betti.b2)?;
        if det0 % zero_mode_factor_0 != 0 || det2 % zero_mode_factor_2 != 0 {
            return Err(Error::RationalOverflow);
        }
        let exact_0 = det0 / zero_mode_factor_0;
        let exact_2 = det2 / zero_mode_factor_2;
        let harmonic_factor =
            checked_pow_i128(i128::from(mass), betti.total_zero_modes())?;
        exact_0
            .checked_mul(exact_2)
            .and_then(|value| value.checked_mul(harmonic_factor))
            .ok_or(Error::IntegerOverflow)
    }

    /// Reverse every 2-simplex orientation while retaining the same underlying complex.
    pub fn reversed_orientation(&self) -> Result<Self, Error> {
        let faces = self.faces.iter().map(|face| [face[0], face[2], face[1]]).collect();
        Self::from_oriented_triangles(self.vertex_count, faces)
    }

    /// Relabel vertices by an old-index -> new-index permutation.
    pub fn relabel_vertices(&self, permutation: &[usize]) -> Result<Self, Error> {
        if permutation.len() != self.vertex_count {
            return Err(Error::InvalidPermutation);
        }
        let mut sorted = permutation.to_vec();
        sorted.sort_unstable();
        if sorted != (0..self.vertex_count).collect::<Vec<_>>() {
            return Err(Error::InvalidPermutation);
        }
        let faces = self.faces.iter().map(|t| [permutation[t[0]], permutation[t[1]], permutation[t[2]]]).collect();
        Self::from_oriented_triangles(self.vertex_count, faces)
    }

    /// Apply a legal oriented 2-2 Pachner flip across one edge.
    pub fn flip_edge(&self, edge: Edge) -> Result<Self, Error> {
        let edge = canonical_edge(edge.0, edge.1);
        if edge.0 == edge.1 { return Err(Error::IllegalFlip(edge)); }
        let (a, b) = edge;
        let mut first: Option<(usize, usize)> = None; // (face index, opposite vertex) with a->b
        let mut second: Option<(usize, usize)> = None; // (face index, opposite vertex) with b->a
        for (fid, face) in self.faces.iter().enumerate() {
            for i in 0..3 {
                let u = face[i];
                let v = face[(i + 1) % 3];
                let opposite = face[(i + 2) % 3];
                if u == a && v == b { first = Some((fid, opposite)); }
                if u == b && v == a { second = Some((fid, opposite)); }
            }
        }
        let ((f0, c), (f1, d)) = match (first, second) {
            (Some(x), Some(y)) => (x, y),
            _ => return Err(Error::IllegalFlip(edge)),
        };
        if c == d || self.edges.binary_search(&canonical_edge(c, d)).is_ok() {
            return Err(Error::IllegalFlip(edge));
        }
        let mut faces = self.faces.clone();
        // If old faces are (a,b,c) and (b,a,d), replace with
        // (c,d,b) and (d,c,a). Shared-edge orientations remain opposite.
        faces[f0] = [c, d, b];
        faces[f1] = [d, c, a];
        Self::from_oriented_triangles(self.vertex_count, faces)
    }
}

fn canonical_edge(a: usize, b: usize) -> Edge { if a < b { (a, b) } else { (b, a) } }

fn validate_vertex_links(links: &[BTreeMap<usize, Vec<usize>>]) -> Result<(), Error> {
    for (vertex, adjacency) in links.iter().enumerate() {
        if adjacency.len() < 3 || adjacency.values().any(|neighbors| neighbors.len() != 2) {
            return Err(Error::InvalidVertexLink(vertex));
        }
        let start = *adjacency.keys().next().ok_or(Error::InvalidVertexLink(vertex))?;
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            if !seen.insert(node) { continue; }
            let Some(neighbors) = adjacency.get(&node) else { return Err(Error::InvalidVertexLink(vertex)); };
            for neighbor in neighbors {
                if !seen.contains(neighbor) { queue.push_back(*neighbor); }
            }
        }
        if seen.len() != adjacency.len() { return Err(Error::InvalidVertexLink(vertex)); }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat { num: i128, den: i128 }

impl Rat {
    fn new(mut num: i128, mut den: i128) -> Result<Self, Error> {
        if den == 0 { return Err(Error::RationalOverflow); }
        if den < 0 { num = num.checked_neg().ok_or(Error::RationalOverflow)?; den = den.checked_neg().ok_or(Error::RationalOverflow)?; }
        if num == 0 { return Ok(Self { num: 0, den: 1 }); }
        let g = gcd_i128(num.abs(), den);
        Ok(Self { num: num / g, den: den / g })
    }
    fn is_zero(self) -> bool { self.num == 0 }
    fn add(self, rhs: Self) -> Result<Self, Error> {
        let a = self.num.checked_mul(rhs.den).ok_or(Error::RationalOverflow)?;
        let b = rhs.num.checked_mul(self.den).ok_or(Error::RationalOverflow)?;
        let n = a.checked_add(b).ok_or(Error::RationalOverflow)?;
        let d = self.den.checked_mul(rhs.den).ok_or(Error::RationalOverflow)?;
        Self::new(n, d)
    }
    fn sub(self, rhs: Self) -> Result<Self, Error> {
        let neg = Self::new(rhs.num.checked_neg().ok_or(Error::RationalOverflow)?, rhs.den)?;
        self.add(neg)
    }
    fn mul(self, rhs: Self) -> Result<Self, Error> {
        let n = self.num.checked_mul(rhs.num).ok_or(Error::RationalOverflow)?;
        let d = self.den.checked_mul(rhs.den).ok_or(Error::RationalOverflow)?;
        Self::new(n, d)
    }
    fn div(self, rhs: Self) -> Result<Self, Error> {
        if rhs.num == 0 { return Err(Error::RationalOverflow); }
        let n = self.num.checked_mul(rhs.den).ok_or(Error::RationalOverflow)?;
        let d = self.den.checked_mul(rhs.num).ok_or(Error::RationalOverflow)?;
        Self::new(n, d)
    }
}

fn checked_pow_i128(base: i128, exponent: usize) -> Result<i128, Error> {
    let mut result = 1_i128;
    for _ in 0..exponent {
        result = result.checked_mul(base).ok_or(Error::IntegerOverflow)?;
    }
    Ok(result)
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 { let r = a % b; a = b; b = r; }
    a.max(1)
}

/// Exact rank over Q; incidence entries are small, and the oracle is intentionally finite.
pub fn rank_over_rationals(matrix: &IntMatrix) -> Result<usize, Error> {
    let mut a: Vec<Vec<Rat>> = (0..matrix.rows)
        .map(|i| (0..matrix.cols).map(|j| Rat { num: i128::from(matrix.get(i, j)), den: 1 }).collect())
        .collect();
    let mut pivot_row = 0;
    for col in 0..matrix.cols {
        let Some(found) = (pivot_row..matrix.rows).find(|r| !a[*r][col].is_zero()) else { continue; };
        a.swap(pivot_row, found);
        let pivot = a[pivot_row][col];
        for j in col..matrix.cols { a[pivot_row][j] = a[pivot_row][j].div(pivot)?; }
        for row in 0..matrix.rows {
            if row == pivot_row { continue; }
            let factor = a[row][col];
            if factor.is_zero() { continue; }
            for j in col..matrix.cols {
                a[row][j] = a[row][j].sub(factor.mul(a[pivot_row][j])?)?;
            }
        }
        pivot_row += 1;
        if pivot_row == matrix.rows { break; }
    }
    Ok(pivot_row)
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn gauge_covariant_simplicial_differential_transforms_covariantly() {
        let links = [
            Complex64::unit_phase(0.27),
            Complex64::unit_phase(-0.61),
            Complex64::unit_phase(0.44),
        ];
        let field = [
            Complex64 { re: 0.3, im: -0.7 },
            Complex64 { re: -0.2, im: 0.5 },
            Complex64 { re: 0.9, im: 0.1 },
        ];
        let gauge = [
            Complex64::unit_phase(0.18),
            Complex64::unit_phase(-0.39),
            Complex64::unit_phase(0.72),
        ];

        let edge_field = covariant_d0_triangle(links, field);
        let face_field = covariant_d1_triangle(links, edge_field);

        let (transformed_links, transformed_field) =
            gauge_transform_triangle(links, field, gauge);
        let transformed_edge_field =
            covariant_d0_triangle(transformed_links, transformed_field);
        let transformed_face_field =
            covariant_d1_triangle(transformed_links, transformed_edge_field);

        for edge in 0..3 {
            assert!(transformed_edge_field[edge].approx_eq(
                gauge[edge].mul(edge_field[edge]),
                1.0e-12
            ));
        }
        assert!(transformed_face_field
            .approx_eq(gauge[0].mul(face_field), 1.0e-12));
    }

    #[test]
    fn covariant_d_squared_is_plaquette_curvature_and_vanishes_when_flat() {
        let links = [
            Complex64::unit_phase(0.27),
            Complex64::unit_phase(-0.61),
            Complex64::unit_phase(0.44),
        ];
        let field = [
            Complex64 { re: 0.3, im: -0.7 },
            Complex64 { re: -0.2, im: 0.5 },
            Complex64 { re: 0.9, im: 0.1 },
        ];

        let edge_field = covariant_d0_triangle(links, field);
        let covariant_d_squared = covariant_d1_triangle(links, edge_field);
        let curvature = triangle_holonomy(links).sub(Complex64::one());
        let expected = curvature.mul(field[0]);
        assert!(covariant_d_squared.approx_eq(expected, 1.0e-12));

        let flat_links = [
            links[0],
            links[1],
            links[0].mul(links[1]).conj(),
        ];
        assert!(triangle_holonomy(flat_links)
            .approx_eq(Complex64::one(), 1.0e-12));
        let flat_edge_field = covariant_d0_triangle(flat_links, field);
        let flat_d_squared = covariant_d1_triangle(flat_links, flat_edge_field);
        assert!(flat_d_squared.approx_eq(
            Complex64 { re: 0.0, im: 0.0 },
            1.0e-12
        ));
    }

    #[test]
    fn equilateral_dec_laplacian_has_fourth_order_mode_eigenvalue_error() {
        let mut errors = Vec::new();
        for side in [6_usize, 12, 24, 48] {
            let (surface, stars) =
                OrientedSurface2D::periodic_equilateral_torus(side).unwrap();
            assert_eq!(surface.f_vector().vertices, side * side);
            assert_eq!(surface.f_vector().edges, 3 * side * side);
            assert_eq!(surface.f_vector().faces, 2 * side * side);
            assert!(stars.star0.iter().all(|w| *w > 0.0));
            assert!(stars.star1.iter().all(|w| *w > 0.0));
            assert!(stars.star2.iter().all(|w| *w > 0.0));

            let mode: Vec<f64> = (0..side * side)
                .map(|vertex| {
                    let x = vertex / side;
                    (2.0 * std::f64::consts::PI * x as f64 / side as f64).cos()
                })
                .collect();
            let applied = surface
                .dec_scalar_laplacian_apply(&stars, &mode)
                .unwrap();

            let theta = 2.0 * std::f64::consts::PI / side as f64;
            let discrete_lambda = (8.0 / 3.0) * (1.0 - theta.cos());
            let continuum_lambda =
                (16.0 * std::f64::consts::PI.powi(2)) / (3.0 * (side * side) as f64);
            let residual = applied
                .iter()
                .zip(&mode)
                .map(|(actual, basis)| (actual - discrete_lambda * basis).abs())
                .fold(0.0_f64, f64::max);
            assert!(residual < 2.0e-11, "side={side}, residual={residual}");
            errors.push((discrete_lambda - continuum_lambda).abs());
        }

        for pair in errors.windows(2) {
            assert!(pair[0] > pair[1], "errors must decrease: {errors:?}");
            let observed_order = (pair[0] / pair[1]).log2();
            assert!(observed_order > 3.7, "observed order {observed_order}, errors={errors:?}");
        }
    }

    #[test]
    fn invalid_metric_hodge_stars_fail_closed() {
        let (surface, mut stars) = OrientedSurface2D::periodic_equilateral_torus(4).unwrap();
        stars.star1[0] = 0.0;
        assert_eq!(
            surface
                .dec_scalar_laplacian_apply(&stars, &vec![0.0; surface.vertex_count()])
                .unwrap_err(),
            Error::InvalidHodgeStars
        );
    }

    #[test]
    fn periodic_torus_has_exact_chain_complex_and_expected_betti_numbers() {
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        assert_eq!(surface.f_vector(), FVector { vertices: 16, edges: 48, faces: 32 });
        assert_eq!(surface.f_vector().euler_characteristic(), 0);
        assert!(surface.boundary_1.checked_mul(&surface.boundary_2).unwrap().is_zero());
        assert_eq!(surface.betti_numbers().unwrap(), BettiNumbers { b0: 1, b1: 2, b2: 1 });
    }

    #[test]
    fn fixed_profile_cdt_foliation_accepts_both_diagonal_patterns() {
        let uniform = OrientedSurface2D::periodic_torus(4).unwrap();
        let mut stripe_mask = vec![false; 16];
        stripe_mask[..4].fill(true);
        let stripe =
            OrientedSurface2D::periodic_torus_with_diagonals(4, &stripe_mask).unwrap();
        uniform
            .validate_fixed_profile_cdt_foliation(4, 4)
            .unwrap();
        stripe
            .validate_fixed_profile_cdt_foliation(4, 4)
            .unwrap();
    }

    #[test]
    fn fixed_profile_cdt_foliation_rejects_non_cdt_surface() {
        let sphere = OrientedSurface2D::tetrahedral_sphere().unwrap();
        assert_eq!(
            sphere.validate_fixed_profile_cdt_foliation(2, 2).unwrap_err(),
            Error::InvalidCdtFoliation
        );
    }

    #[test]
    fn tetrahedral_sphere_has_euler_index_two() {
        let surface = OrientedSurface2D::tetrahedral_sphere().unwrap();
        assert_eq!(surface.f_vector(), FVector { vertices: 4, edges: 6, faces: 4 });
        assert_eq!(surface.betti_numbers().unwrap(), BettiNumbers { b0: 1, b1: 0, b2: 1 });
        assert_eq!(surface.betti_numbers().unwrap().chiral_index(), 2);
    }

    #[test]
    fn kahler_dirac_is_skew_and_squares_to_negative_hodge_laplacian() {
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        let op = surface.kahler_dirac_operators().unwrap();
        assert_eq!(op.k.transpose(), op.k.checked_neg().unwrap());
        let k2 = op.k.checked_mul(&op.k).unwrap();
        assert_eq!(k2.checked_neg().unwrap(), op.hodge);
        assert!(op.d.checked_mul(&op.d).unwrap().is_zero());
    }

    #[test]
    fn chirality_anticommutes_with_kahler_dirac_operator() {
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        let op = surface.kahler_dirac_operators().unwrap();
        for i in 0..op.k.rows() {
            for j in 0..op.k.cols() {
                let anticommutator = (i64::from(op.chirality[i]) + i64::from(op.chirality[j])) * op.k.get(i, j);
                assert_eq!(anticommutator, 0);
            }
        }
    }

    #[test]
    fn harmonic_zero_mode_count_matches_cohomology_dimension() {
        for surface in [OrientedSurface2D::periodic_torus(4).unwrap(), OrientedSurface2D::tetrahedral_sphere().unwrap()] {
            let betti = surface.betti_numbers().unwrap();
            let n = surface.vertex_count + surface.edges.len() + surface.faces.len();
            let d_rank = rank_over_rationals(&surface.kahler_dirac_operators().unwrap().d).unwrap();
            let expected_rank = 2 * d_rank;
            assert_eq!(n - expected_rank, betti.total_zero_modes());
        }
    }

    #[test]
    fn global_orientation_reversal_preserves_betti_and_hodge_spectrum() {
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        let reversed = surface.reversed_orientation().unwrap();
        assert_eq!(surface.betti_numbers().unwrap(), reversed.betti_numbers().unwrap());
        assert_eq!(surface.spectral_moments().unwrap().trace_h2, reversed.spectral_moments().unwrap().trace_h2);
        assert_eq!(surface.spectral_moments().unwrap().trace_h3, reversed.spectral_moments().unwrap().trace_h3);
    }

    #[test]
    fn vertex_relabelling_preserves_topological_and_spectral_invariants() {
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        let permutation: Vec<usize> = (0..16).map(|i| (5 * i) % 16).collect();
        let relabelled = surface.relabel_vertices(&permutation).unwrap();
        assert_eq!(surface.f_vector(), relabelled.f_vector());
        assert_eq!(surface.betti_numbers().unwrap(), relabelled.betti_numbers().unwrap());
        assert_eq!(surface.spectral_moments().unwrap().trace_h2, relabelled.spectral_moments().unwrap().trace_h2);
        assert_eq!(surface.spectral_moments().unwrap().trace_h3, relabelled.spectral_moments().unwrap().trace_h3);
    }

    #[test]
    fn coordination_histogram_does_not_determine_kahler_dirac_spectrum() {
        // Both triangulations have six incident triangles at every vertex.
        // The stripe fixture chooses descending diagonals in the first row.
        let all_ascending = OrientedSurface2D::periodic_torus(4).unwrap();
        let mut striped_mask = vec![false; 16];
        striped_mask[..4].fill(true);
        let striped =
            OrientedSurface2D::periodic_torus_with_diagonals(4, &striped_mask).unwrap();

        assert_eq!(all_ascending.f_vector(), striped.f_vector());
        assert_eq!(
            all_ascending.coordination_histogram(),
            BTreeMap::from([(6, 16)])
        );
        assert_eq!(
            all_ascending.coordination_histogram(),
            striped.coordination_histogram()
        );

        let ascending_spectrum = all_ascending.spectral_moments().unwrap();
        let striped_spectrum = striped.spectral_moments().unwrap();
        // The second and third moments agree; the fourth distinguishes
        // the adjacency arrangements exactly.
        assert_eq!(ascending_spectrum.trace_h2, 2112);
        assert_eq!(striped_spectrum.trace_h2, 2112);
        assert_eq!(ascending_spectrum.trace_h3, 13440);
        assert_eq!(striped_spectrum.trace_h3, 13440);
        assert_eq!(ascending_spectrum.trace_h4, 93312);
        assert_eq!(striped_spectrum.trace_h4, 93440);
        assert_ne!(ascending_spectrum.trace_h4, striped_spectrum.trace_h4);

        assert_eq!(
            all_ascending.massive_kahler_dirac_determinant(1).unwrap(),
            2_885_878_837_362_896_208_160_400_390_625_i128
        );
        assert_eq!(
            striped.massive_kahler_dirac_determinant(1).unwrap(),
            2_861_439_477_163_147_315_864_617_890_625_i128
        );
        assert_ne!(
            all_ascending.massive_kahler_dirac_determinant(1).unwrap(),
            striped.massive_kahler_dirac_determinant(1).unwrap()
        );
    }

    #[test]
    fn invalid_diagonal_mask_fails_closed() {
        assert_eq!(
            OrientedSurface2D::periodic_torus_with_diagonals(4, &[false; 15]).unwrap_err(),
            Error::InvalidDiagonalMask
        );
    }

    #[test]
    fn bareiss_determinant_handles_row_pivots_and_singular_matrices() {
        let mut pivoted = IntMatrix::zeros(3, 3);
        pivoted.set(0, 1, 1);
        pivoted.set(1, 0, 1);
        pivoted.set(2, 2, 2);
        assert_eq!(pivoted.determinant_bareiss_i128().unwrap(), -2);

        let mut singular = IntMatrix::zeros(2, 2);
        singular.set(0, 0, 1);
        singular.set(0, 1, 2);
        singular.set(1, 0, 2);
        singular.set(1, 1, 4);
        assert_eq!(singular.determinant_bareiss_i128().unwrap(), 0);
    }

    #[test]
    fn hodge_factorised_determinant_matches_direct_small_complex() {
        let surface = OrientedSurface2D::tetrahedral_sphere().unwrap();
        let k = surface.kahler_dirac_operators().unwrap().k;
        for mass in [1_i64, 2_i64] {
            let mut direct = k.clone();
            for i in 0..direct.rows {
                direct.set(
                    i,
                    i,
                    direct.get(i, i).checked_add(mass).unwrap(),
                );
            }
            assert_eq!(
                surface.massive_kahler_dirac_determinant(mass).unwrap(),
                direct.determinant_bareiss_i128().unwrap()
            );
        }
    }

    #[test]
    fn non_positive_fermion_mass_fails_closed() {
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        assert_eq!(
            surface.massive_kahler_dirac_determinant(0).unwrap_err(),
            Error::InvalidMass
        );
    }

    #[test]
    fn two_two_flip_preserves_topology_but_changes_fermion_spectral_moments() {
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        let flipped = surface.flip_edge((0, 4)).unwrap();
        assert_eq!(surface.f_vector(), flipped.f_vector());
        assert_eq!(surface.betti_numbers().unwrap(), flipped.betti_numbers().unwrap());
        assert_eq!(surface.betti_numbers().unwrap().chiral_index(), 0);
        let before = surface.spectral_moments().unwrap();
        let after = flipped.spectral_moments().unwrap();
        assert_eq!((before.trace_h2, before.trace_h3), (2112, 13440));
        assert_eq!((after.trace_h2, after.trace_h3), (2120, 13608));
    }

    #[test]
    fn invalid_torus_and_illegal_flip_fail_closed() {
        assert_eq!(OrientedSurface2D::periodic_torus(3).unwrap_err(), Error::InvalidSide);
        let surface = OrientedSurface2D::periodic_torus(4).unwrap();
        assert_eq!(surface.flip_edge((0, 2)).unwrap_err(), Error::IllegalFlip((0, 2)));
    }
}
