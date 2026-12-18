//! Geometry-agnostic compact U(1) topological charge on closed oriented surfaces.
//!
//! The Chern number is obtained from principal plaquette holonomies:
//! Q = sum_f Arg(U_f)/(2 pi). On a closed oriented surface the product of all
//! plaquette holonomies is one, so the sum of principal angles is an integer
//! multiple of 2 pi, up to floating-point tolerance.
//!
//! This is a 2D U(1) toy gauge system. It is not 4D SU(3) QCD, and it does not
//! define a QCD vacuum energy or a cosmological stress tensor.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error as StdError;
use std::f64::consts::PI;
use std::fmt;

const TAU: f64 = 2.0 * PI;
const CHARGE_TOLERANCE: f64 = 1.0e-8;

pub type Edge = (usize, usize);
pub type Triangle = [usize; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopologyError {
    InvalidSide,
    SectorOutOfRange,
    InvalidVertexCount,
    InvalidTriangle,
    DuplicateTriangle,
    BoundaryOrNonManifoldEdge(Edge),
    InconsistentOrientation(Edge),
    InvalidLinkFieldLength,
    NonFiniteLinkAngle,
    InvalidGaugeTransformation,
    NonIntegralCharge,
    InvalidHeatKernelParameters,
}

impl fmt::Display for TopologyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSide => write!(f, "torus side must be at least four"),
            Self::SectorOutOfRange => write!(f, "absolute topological sector must be smaller than side squared"),
            Self::InvalidVertexCount => write!(f, "vertex count must be positive"),
            Self::InvalidTriangle => write!(f, "triangle contains an invalid or repeated vertex"),
            Self::DuplicateTriangle => write!(f, "duplicate triangle"),
            Self::BoundaryOrNonManifoldEdge(edge) => {
                write!(f, "edge {edge:?} does not have exactly two incident faces")
            }
            Self::InconsistentOrientation(edge) => {
                write!(f, "edge {edge:?} has equal induced face orientations")
            }
            Self::InvalidLinkFieldLength => write!(f, "one link angle is required per oriented edge"),
            Self::NonFiniteLinkAngle => write!(f, "link angle must be finite"),
            Self::InvalidGaugeTransformation => {
                write!(f, "one finite gauge phase is required per vertex")
            }
            Self::NonIntegralCharge => write!(f, "total principal plaquette angle is not quantized"),
            Self::InvalidHeatKernelParameters => write!(f, "heat-kernel beta, face count and sector cutoff must be positive and finite"),
        }
    }
}

impl StdError for TopologyError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedOrientedSurface2D {
    vertex_count: usize,
    edges: Vec<Edge>,
    faces: Vec<Triangle>,
}

fn canonical_edge(a: usize, b: usize) -> Edge {
    if a < b { (a, b) } else { (b, a) }
}

impl ClosedOrientedSurface2D {
    pub fn periodic_square_torus(side: usize) -> Result<Self, TopologyError> {
        if side < 4 {
            return Err(TopologyError::InvalidSide);
        }
        let vertex_count = side
            .checked_mul(side)
            .ok_or(TopologyError::InvalidVertexCount)?;
        let mut faces = Vec::with_capacity(2 * vertex_count);
        let vertex = |x: usize, y: usize| (x % side) * side + (y % side);

        for x in 0..side {
            for y in 0..side {
                let a = vertex(x, y);
                let b = vertex(x + 1, y);
                let c = vertex(x + 1, y + 1);
                let d = vertex(x, y + 1);
                faces.push([a, b, c]);
                faces.push([a, c, d]);
            }
        }
        Self::from_oriented_triangles(vertex_count, faces)
    }

    pub fn from_oriented_triangles(
        vertex_count: usize,
        faces: Vec<Triangle>,
    ) -> Result<Self, TopologyError> {
        if vertex_count == 0 {
            return Err(TopologyError::InvalidVertexCount);
        }
        let mut unique_faces = BTreeSet::new();
        let mut edge_set = BTreeSet::new();
        let mut orientations = BTreeMap::<Edge, Vec<i8>>::new();

        for face in &faces {
            if face.iter().any(|vertex| *vertex >= vertex_count)
                || face[0] == face[1]
                || face[1] == face[2]
                || face[2] == face[0]
            {
                return Err(TopologyError::InvalidTriangle);
            }
            let mut key = *face;
            key.sort_unstable();
            if !unique_faces.insert(key) {
                return Err(TopologyError::DuplicateTriangle);
            }

            for (tail, head) in [
                (face[0], face[1]),
                (face[1], face[2]),
                (face[2], face[0]),
            ] {
                let edge = canonical_edge(tail, head);
                let sign = if tail < head { 1 } else { -1 };
                edge_set.insert(edge);
                orientations.entry(edge).or_default().push(sign);
            }
        }

        for (edge, signs) in &orientations {
            if signs.len() != 2 {
                return Err(TopologyError::BoundaryOrNonManifoldEdge(*edge));
            }
            if signs[0] + signs[1] != 0 {
                return Err(TopologyError::InconsistentOrientation(*edge));
            }
        }

        Ok(Self {
            vertex_count,
            edges: edge_set.into_iter().collect(),
            faces,
        })
    }

    pub fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    pub fn faces(&self) -> &[Triangle] {
        &self.faces
    }

    pub fn reversed_orientation(&self) -> Result<Self, TopologyError> {
        let reversed = self
            .faces
            .iter()
            .map(|face| [face[0], face[2], face[1]])
            .collect();
        Self::from_oriented_triangles(self.vertex_count, reversed)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct U1LinkField2D {
    surface: ClosedOrientedSurface2D,
    /// Principal link angles oriented from the lower to the higher vertex ID.
    edge_angles: Vec<f64>,
}

fn principal_angle(angle: f64) -> f64 {
    let wrapped = (angle + PI).rem_euclid(TAU) - PI;
    if wrapped <= -PI {
        PI
    } else {
        wrapped
    }
}

impl U1LinkField2D {
    pub fn new(
        surface: ClosedOrientedSurface2D,
        edge_angles: Vec<f64>,
    ) -> Result<Self, TopologyError> {
        if edge_angles.len() != surface.edges.len() {
            return Err(TopologyError::InvalidLinkFieldLength);
        }
        if edge_angles.iter().any(|angle| !angle.is_finite()) {
            return Err(TopologyError::NonFiniteLinkAngle);
        }
        Ok(Self {
            surface,
            edge_angles: edge_angles
                .into_iter()
                .map(principal_angle)
                .collect(),
        })
    }

    /// A smooth unit-flux configuration with one unit of first Chern number.
    ///
    /// This is a discrete U(1) bundle fixture on the periodic square torus.
    /// Plaquette flux is 2 pi / side^2, split as 0 and 2 pi / side^2 across
    /// the two triangles in each square. The link assignment includes the
    /// periodic-boundary twist needed for a globally consistent flux sector.
    pub fn uniform_unit_flux_torus(side: usize) -> Result<Self, TopologyError> {
        Self::uniform_flux_sector(side, 1)
    }

    /// Construct a uniform integer-flux sector Q on a periodic square torus.
    ///
    /// Every triangular plaquette carries principal flux pi*Q/side^2. The
    /// sector is restricted so that each plaquette lies strictly inside the
    /// principal branch and the geometric Chern number is unambiguous.
    pub fn uniform_flux_sector(
        side: usize,
        charge: i64,
    ) -> Result<Self, TopologyError> {
        if side < 4 {
            return Err(TopologyError::InvalidSide);
        }
        let face_count_per_square = side.checked_mul(side).ok_or(TopologyError::InvalidSide)?;
        if charge.unsigned_abs() as u128 >= face_count_per_square as u128 {
            return Err(TopologyError::SectorOutOfRange);
        }

        let surface = ClosedOrientedSurface2D::periodic_square_torus(side)?;
        let vertex = |x: usize, y: usize| (x % side) * side + (y % side);
        let flux_per_square =
            TAU * charge as f64 / face_count_per_square as f64;
        let flux_per_triangle = 0.5 * flux_per_square;
        let theta_x = |y: usize| -flux_per_square * y as f64;
        let theta_y = |x: usize, y: usize| {
            if y + 1 == side {
                TAU * charge as f64 * (x % side) as f64 / side as f64
            } else {
                0.0
            }
        };

        let mut directed_angles = BTreeMap::<Edge, f64>::new();
        let mut insert_directed = |tail: usize, head: usize, angle: f64| {
            let edge = canonical_edge(tail, head);
            let canonical_angle = if tail < head { angle } else { -angle };
            directed_angles.insert(edge, principal_angle(canonical_angle));
        };

        for x in 0..side {
            for y in 0..side {
                let a = vertex(x, y);
                let b = vertex(x + 1, y);
                let c = vertex(x + 1, y + 1);
                let d = vertex(x, y + 1);

                insert_directed(a, b, theta_x(y));
                insert_directed(a, d, theta_y(x, y));
                insert_directed(
                    a,
                    c,
                    theta_x(y) + theta_y(x + 1, y) - flux_per_triangle,
                );
            }
        }

        let edge_angles = surface
            .edges
            .iter()
            .map(|edge| directed_angles.get(edge).copied())
            .collect::<Option<Vec<_>>>()
            .ok_or(TopologyError::InvalidLinkFieldLength)?;
        let field = Self::new(surface, edge_angles)?;
        if field.topological_charge()? != charge {
            return Err(TopologyError::NonIntegralCharge);
        }
        Ok(field)
    }

    pub fn surface(&self) -> &ClosedOrientedSurface2D {
        &self.surface
    }

    pub fn edge_angles(&self) -> &[f64] {
        &self.edge_angles
    }

    fn directed_angle(&self, tail: usize, head: usize) -> f64 {
        let edge = canonical_edge(tail, head);
        let index = self
            .surface
            .edges
            .binary_search(&edge)
            .expect("validated face edges are indexed");
        if tail < head {
            self.edge_angles[index]
        } else {
            -self.edge_angles[index]
        }
    }

    pub fn plaquette_angles(&self) -> Vec<f64> {
        self.surface
            .faces
            .iter()
            .map(|face| {
                let [a, b, c] = *face;
                principal_angle(
                    self.directed_angle(a, b)
                        + self.directed_angle(b, c)
                        + self.directed_angle(c, a),
                )
            })
            .collect()
    }

    /// The first Chern number from principal plaquette holonomies.
    pub fn topological_charge(&self) -> Result<i64, TopologyError> {
        let total_angle: f64 = self.plaquette_angles().iter().sum();
        let charge = (total_angle / TAU).round();
        if !charge.is_finite()
            || (total_angle / TAU - charge).abs() > CHARGE_TOLERANCE
        {
            return Err(TopologyError::NonIntegralCharge);
        }
        Ok(charge as i64)
    }

    /// Apply vertex phases g_v = exp(i alpha_v): U_ab -> g_a U_ab g_b^{-1}.
    pub fn gauge_transform(&self, vertex_phases: &[f64]) -> Result<Self, TopologyError> {
        if vertex_phases.len() != self.surface.vertex_count
            || vertex_phases.iter().any(|phase| !phase.is_finite())
        {
            return Err(TopologyError::InvalidGaugeTransformation);
        }
        let transformed = self
            .surface
            .edges
            .iter()
            .zip(&self.edge_angles)
            .map(|((tail, head), angle)| {
                principal_angle(angle + vertex_phases[*tail] - vertex_phases[*head])
            })
            .collect();
        Self::new(self.surface.clone(), transformed)
    }
}


/// Finite-sector heat-kernel toy partition function for compact 2D U(1).
///
/// For F equal-weight faces, the uniform-flux sector Q has the quadratic
/// action S(Q) = 2 pi^2 beta Q^2 / F. The finite-sector partition function is
///
/// ```text
/// Z(theta) = sum_{Q=-Qmax}^{Qmax} exp[-S(Q)] exp[i theta Q].
/// ```
///
/// Its dimensionless topological susceptibility per face is
///
/// ```text
/// chi_t = <Q^2> / F = -1/F * d^2 ln Z / d theta^2 at theta=0.
/// ```
///
/// This is an explicit finite-volume heat-kernel/Villain-like toy measure.
/// It is not the Wilson-action transfer function in PR #8094 and is not 4D
/// SU(3) QCD. The sector cutoff is an explicit part of the finite model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatKernelU1SectorModel {
    face_count: usize,
    beta: f64,
    max_abs_sector: u32,
}

impl HeatKernelU1SectorModel {
    pub fn new(
        face_count: usize,
        beta: f64,
        max_abs_sector: u32,
    ) -> Result<Self, TopologyError> {
        if face_count == 0
            || !beta.is_finite()
            || beta <= 0.0
            || max_abs_sector == 0
        {
            return Err(TopologyError::InvalidHeatKernelParameters);
        }
        Ok(Self {
            face_count,
            beta,
            max_abs_sector,
        })
    }

    pub fn sector_action(&self, charge: i64) -> f64 {
        2.0 * PI.powi(2) * self.beta * (charge as f64).powi(2)
            / self.face_count as f64
    }

    pub fn partition_theta(&self, theta: f64) -> Result<f64, TopologyError> {
        if !theta.is_finite() {
            return Err(TopologyError::InvalidHeatKernelParameters);
        }
        let mut sum = 0.0_f64;
        for charge in -(self.max_abs_sector as i64)..=(self.max_abs_sector as i64) {
            let weight = (-self.sector_action(charge)).exp();
            sum += weight * (charge as f64 * theta).cos();
        }
        if sum.is_finite() && sum > 0.0 {
            Ok(sum)
        } else {
            Err(TopologyError::InvalidHeatKernelParameters)
        }
    }

    /// Normalized theta=0 probability of one integer topological sector.
    pub fn sector_probability(&self, charge: i64) -> Result<f64, TopologyError> {
        if charge.unsigned_abs() > u64::from(self.max_abs_sector) {
            return Err(TopologyError::SectorOutOfRange);
        }
        let weight = (-self.sector_action(charge)).exp();
        let partition = self.partition_theta(0.0)?;
        let probability = weight / partition;
        if probability.is_finite() && probability >= 0.0 {
            Ok(probability)
        } else {
            Err(TopologyError::InvalidHeatKernelParameters)
        }
    }

    pub fn topological_susceptibility(&self) -> Result<f64, TopologyError> {
        let mut partition = 0.0_f64;
        let mut second_moment = 0.0_f64;
        for charge in -(self.max_abs_sector as i64)..=(self.max_abs_sector as i64) {
            let q = charge as f64;
            let weight = (-self.sector_action(charge)).exp();
            partition += weight;
            second_moment += q * q * weight;
        }
        let susceptibility = second_moment / partition / self.face_count as f64;
        if susceptibility.is_finite() && susceptibility >= 0.0 {
            Ok(susceptibility)
        } else {
            Err(TopologyError::InvalidHeatKernelParameters)
        }
    }

    pub fn face_count(&self) -> usize {
        self.face_count
    }

    pub fn max_abs_sector(&self) -> u32 {
        self.max_abs_sector
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periodic_torus_is_closed_and_oriented() {
        let surface = ClosedOrientedSurface2D::periodic_square_torus(4).unwrap();
        assert_eq!(surface.vertex_count(), 16);
        assert_eq!(surface.edges().len(), 48);
        assert_eq!(surface.faces().len(), 32);
    }

    #[test]
    fn uniform_flux_fixture_has_unit_first_chern_number() {
        let field = U1LinkField2D::uniform_unit_flux_torus(4).unwrap();
        assert_eq!(field.topological_charge().unwrap(), 1);
        assert!(field
            .plaquette_angles()
            .iter()
            .all(|angle| (*angle - PI / 16.0).abs() < 1.0e-12));
    }

    #[test]
    fn integer_flux_sectors_are_quantized_with_uniform_plaquettes() {
        for charge in [-2_i64, -1, 0, 1, 2] {
            let field = U1LinkField2D::uniform_flux_sector(4, charge).unwrap();
            assert_eq!(field.topological_charge().unwrap(), charge);
            let expected = PI * charge as f64 / 16.0;
            assert!(field
                .plaquette_angles()
                .iter()
                .all(|angle| (*angle - expected).abs() < 1.0e-12));
        }
    }

    #[test]
    fn out_of_range_flux_sector_fails_closed() {
        assert_eq!(
            U1LinkField2D::uniform_flux_sector(4, 16).unwrap_err(),
            TopologyError::SectorOutOfRange
        );
    }

    #[test]
    fn topological_charge_is_invariant_under_local_gauge_transformations() {
        let field = U1LinkField2D::uniform_unit_flux_torus(4).unwrap();
        let phases: Vec<f64> = (0..field.surface().vertex_count())
            .map(|vertex| 0.37 * (vertex as f64 + 0.5).sin())
            .collect();
        let transformed = field.gauge_transform(&phases).unwrap();

        assert_eq!(field.topological_charge().unwrap(), 1);
        assert_eq!(transformed.topological_charge().unwrap(), 1);
        for (before, after) in field
            .plaquette_angles()
            .iter()
            .zip(transformed.plaquette_angles())
        {
            assert!((before - after).abs() < 1.0e-12);
        }
    }

    #[test]
    fn orientation_reversal_flips_the_chern_number() {
        let field = U1LinkField2D::uniform_unit_flux_torus(4).unwrap();
        let reversed_surface = field.surface().reversed_orientation().unwrap();
        let reversed =
            U1LinkField2D::new(reversed_surface, field.edge_angles().to_vec()).unwrap();
        assert_eq!(field.topological_charge().unwrap(), 1);
        assert_eq!(reversed.topological_charge().unwrap(), -1);
    }

    #[test]
    fn trivial_connection_has_zero_topological_charge() {
        let surface = ClosedOrientedSurface2D::periodic_square_torus(4).unwrap();
        let field = U1LinkField2D::new(surface, vec![0.0; 48]).unwrap();
        assert_eq!(field.topological_charge().unwrap(), 0);
    }



    #[test]
    fn heat_kernel_sector_probabilities_normalize_and_respect_cp() {
        let model = HeatKernelU1SectorModel::new(32, 1.5, 15).unwrap();
        let probabilities: Vec<f64> = (-15_i64..=15)
            .map(|charge| model.sector_probability(charge).unwrap())
            .collect();
        assert!((probabilities.iter().sum::<f64>() - 1.0).abs() < 1.0e-14);
        for charge in 0_i64..=15 {
            assert!(
                (model.sector_probability(charge).unwrap()
                    - model.sector_probability(-charge).unwrap())
                .abs()
                    < 1.0e-15
            );
        }
        assert_eq!(
            model.sector_probability(16).unwrap_err(),
            TopologyError::SectorOutOfRange
        );
    }

    #[test]
    fn finite_volume_susceptibility_approaches_heat_kernel_limit() {
        let beta = 1.5_f64;
        let infinite_volume_limit = 1.0 / (4.0 * PI.powi(2) * beta);
        let mut errors = Vec::new();

        for side in [4_usize, 6, 8] {
            let face_count = 2 * side * side;
            let model = HeatKernelU1SectorModel::new(
                face_count,
                beta,
                (side * side - 1) as u32,
            )
            .unwrap();
            let measured = model.topological_susceptibility().unwrap();
            errors.push((measured - infinite_volume_limit).abs());
        }

        assert!(errors[1] < errors[0], "finite-volume errors: {errors:?}");
        assert!(errors[2] < errors[1], "finite-volume errors: {errors:?}");
        assert!(errors[1] < 1.0e-10, "finite-volume errors: {errors:?}");
        assert!(errors[2] < 1.0e-13, "finite-volume errors: {errors:?}");
    }

    #[test]
    fn heat_kernel_partition_is_even_in_theta() {
        let model = HeatKernelU1SectorModel::new(32, 1.5, 12).unwrap();
        let plus = model.partition_theta(0.23).unwrap();
        let minus = model.partition_theta(-0.23).unwrap();
        assert!((plus - minus).abs() < 1.0e-14);
    }

    #[test]
    fn heat_kernel_susceptibility_matches_theta_curvature() {
        let model = HeatKernelU1SectorModel::new(32, 1.5, 12).unwrap();
        let step = 1.0e-3;
        let ln_z_plus = model.partition_theta(step).unwrap().ln();
        let ln_z_zero = model.partition_theta(0.0).unwrap().ln();
        let ln_z_minus = model.partition_theta(-step).unwrap().ln();
        let second_derivative =
            (ln_z_plus - 2.0 * ln_z_zero + ln_z_minus) / step.powi(2);
        let from_theta = -second_derivative / model.face_count() as f64;
        assert!(
            (from_theta - model.topological_susceptibility().unwrap()).abs() < 2.0e-6
        );
    }

    #[test]
    fn heat_kernel_susceptibility_decreases_with_beta() {
        let weak = HeatKernelU1SectorModel::new(32, 0.5, 20).unwrap();
        let strong = HeatKernelU1SectorModel::new(32, 2.0, 20).unwrap();
        assert!(
            weak.topological_susceptibility().unwrap()
                > strong.topological_susceptibility().unwrap()
        );
    }

    #[test]
    fn heat_kernel_sector_action_matches_uniform_flux_fixture() {
        let side = 4_usize;
        let charge = 2_i64;
        let field = U1LinkField2D::uniform_flux_sector(side, charge).unwrap();
        let direct_action = 0.5
            * 1.25
            * field
                .plaquette_angles()
                .iter()
                .map(|angle| angle * angle)
                .sum::<f64>();
        let sector_model = HeatKernelU1SectorModel::new(2 * side * side, 1.25, 8).unwrap();
        assert!(
            (direct_action - sector_model.sector_action(charge)).abs() < 1.0e-12
        );
    }

    #[test]
    fn open_or_inconsistently_oriented_complexes_fail_closed() {
        let open_faces = vec![[0, 1, 2], [0, 2, 3]];
        assert!(matches!(
            ClosedOrientedSurface2D::from_oriented_triangles(4, open_faces),
            Err(TopologyError::BoundaryOrNonManifoldEdge(_))
        ));

        let inconsistent = vec![[0, 1, 2], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
        assert!(matches!(
            ClosedOrientedSurface2D::from_oriented_triangles(4, inconsistent),
            Err(TopologyError::InconsistentOrientation(_))
                | Err(TopologyError::BoundaryOrNonManifoldEdge(_))
        ));
    }
}
