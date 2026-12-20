// Copyright (C) 2026 Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Independent state-space and characteristic-polynomial reference for the
//! linearized Carvallo-Whipple bicycle model.
//!
//! The crate begins from canonical matrices M, C1, K0 and K2. It does not yet
//! derive those matrices from the 24 physical bicycle parameters and does not
//! model nonlinear contact, rider feedback, cargo-specific multibody geometry,
//! tire behavior, brake dynamics or obstacle interaction.
//!
//! Model:
//!   M q_ddot + v C1 q_dot + (g K0 + v^2 K2) q = F
//!
//! State ordering:
//!   x = [roll, steer, roll_rate, steer_rate]
//!
//! Input ordering:
//!   u = [roll_torque, steer_torque]

pub mod load_composition;

use std::error::Error;
use std::fmt;

/// A dense 2-by-2 real matrix in row-major order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix2 {
    pub values: [[f64; 2]; 2],
}

impl Matrix2 {
    pub const fn new(values: [[f64; 2]; 2]) -> Self {
        Self { values }
    }

    fn all_finite(self) -> bool {
        self.values.iter().flatten().all(|value| value.is_finite())
    }

    fn max_abs(self) -> f64 {
        self.values
            .iter()
            .flatten()
            .map(|value| value.abs())
            .fold(0.0_f64, f64::max)
    }

    fn determinant(self) -> f64 {
        self.values[0][0] * self.values[1][1] - self.values[0][1] * self.values[1][0]
    }

    fn inverse(self) -> Result<Self, ModelError> {
        let determinant = self.determinant();
        let scale = self.max_abs();

        if !determinant.is_finite() {
            return Err(ModelError::NonFinite("mass_matrix_determinant"));
        }

        if scale == 0.0 || determinant.abs() <= f64::EPSILON * scale * scale * 16.0 {
            return Err(ModelError::SingularMassMatrix);
        }

        let reciprocal = 1.0 / determinant;
        let inverse = Self::new([
            [
                self.values[1][1] * reciprocal,
                -self.values[0][1] * reciprocal,
            ],
            [
                -self.values[1][0] * reciprocal,
                self.values[0][0] * reciprocal,
            ],
        ]);

        if inverse.all_finite() {
            Ok(inverse)
        } else {
            Err(ModelError::NonFinite("inverse_mass_matrix"))
        }
    }

    fn scaled(self, scalar: f64) -> Self {
        Self::new([
            [self.values[0][0] * scalar, self.values[0][1] * scalar],
            [self.values[1][0] * scalar, self.values[1][1] * scalar],
        ])
    }

    fn add(self, other: Self) -> Self {
        Self::new([
            [
                self.values[0][0] + other.values[0][0],
                self.values[0][1] + other.values[0][1],
            ],
            [
                self.values[1][0] + other.values[1][0],
                self.values[1][1] + other.values[1][1],
            ],
        ])
    }

    fn multiply(self, other: Self) -> Self {
        let a = self.values;
        let b = other.values;

        Self::new([
            [
                a[0][0] * b[0][0] + a[0][1] * b[1][0],
                a[0][0] * b[0][1] + a[0][1] * b[1][1],
            ],
            [
                a[1][0] * b[0][0] + a[1][1] * b[1][0],
                a[1][0] * b[0][1] + a[1][1] * b[1][1],
            ],
        ])
    }
}

/// Four canonical coefficient matrices and gravitational acceleration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanonicalMatrices {
    pub mass: Matrix2,
    pub damping: Matrix2,
    pub gravity_stiffness: Matrix2,
    pub speed_stiffness: Matrix2,
    pub gravity_mps2: f64,
}

/// A 4-state / 2-input continuous-time linear system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateSpace {
    /// Rows and columns use [roll, steer, roll_rate, steer_rate].
    pub a: [[f64; 4]; 4],
    /// Rows use the state ordering; columns are [roll_torque, steer_torque].
    pub b: [[f64; 2]; 4],
}

/// Input or numerical failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    NonFinite(&'static str),
    NonPositive(&'static str),
    Negative(&'static str),
    SingularMassMatrix,
    InvalidInertia(&'static str),
    EmptyBodyId,
    DuplicateBodyId(String),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite(field) => write!(f, "{field} must be finite"),
            Self::NonPositive(field) => write!(f, "{field} must be greater than zero"),
            Self::Negative(field) => write!(f, "{field} must be non-negative"),
            Self::SingularMassMatrix => {
                write!(f, "mass matrix is singular or numerically non-invertible")
            }
            Self::InvalidInertia(field) => {
                write!(f, "{field} inertia tensor is not positive semidefinite")
            }
            Self::EmptyBodyId => write!(f, "fixed rear-frame body ID must not be empty"),
            Self::DuplicateBodyId(id) => write!(f, "duplicate fixed rear-frame body ID: {id}"),
        }
    }
}

impl Error for ModelError {}

/// Physical parameter set used to derive the canonical Meijaard bicycle matrices.
///
/// Units: kg, m, kg m^2, radians, and m/s^2. The 24 fields are the values
/// consumed by the canonical parameter conversion for the idealized rear
/// wheel, rear frame, front assembly and front wheel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WhippleBenchmarkParameters24 {
    pub gravity_mps2: f64,
    pub trail_m: f64,
    pub wheelbase_m: f64,
    pub steer_axis_tilt_rad: f64,
    pub rear_wheel_radius_m: f64,
    pub front_wheel_radius_m: f64,
    pub rear_frame_mass_kg: f64,
    pub front_wheel_mass_kg: f64,
    pub front_assembly_mass_kg: f64,
    pub rear_wheel_mass_kg: f64,
    pub rear_frame_com_x_m: f64,
    pub rear_frame_com_z_m: f64,
    pub front_assembly_com_x_m: f64,
    pub front_assembly_com_z_m: f64,
    pub rear_frame_ixx_kg_m2: f64,
    pub rear_frame_ixz_kg_m2: f64,
    pub rear_frame_izz_kg_m2: f64,
    pub front_wheel_ixx_kg_m2: f64,
    pub front_wheel_iyy_kg_m2: f64,
    pub front_assembly_ixx_kg_m2: f64,
    pub front_assembly_ixz_kg_m2: f64,
    pub front_assembly_izz_kg_m2: f64,
    pub rear_wheel_ixx_kg_m2: f64,
    pub rear_wheel_iyy_kg_m2: f64,
}

impl WhippleBenchmarkParameters24 {
    /// Meijaard 2007 benchmark physical parameters, rounded to 3 decimals.
    pub const fn meijaard_2007_benchmark() -> Self {
        Self {
            gravity_mps2: 9.81,
            trail_m: 0.080,
            wheelbase_m: 1.020,
            steer_axis_tilt_rad: 0.314,
            rear_wheel_radius_m: 0.300,
            front_wheel_radius_m: 0.350,
            rear_frame_mass_kg: 85.000,
            front_wheel_mass_kg: 3.000,
            front_assembly_mass_kg: 4.000,
            rear_wheel_mass_kg: 2.000,
            rear_frame_com_x_m: 0.300,
            rear_frame_com_z_m: -0.900,
            front_assembly_com_x_m: 0.900,
            front_assembly_com_z_m: -0.700,
            rear_frame_ixx_kg_m2: 9.200,
            rear_frame_ixz_kg_m2: 2.400,
            rear_frame_izz_kg_m2: 2.800,
            front_wheel_ixx_kg_m2: 0.141,
            front_wheel_iyy_kg_m2: 0.280,
            front_assembly_ixx_kg_m2: 0.059,
            front_assembly_ixz_kg_m2: -0.008,
            front_assembly_izz_kg_m2: 0.007,
            rear_wheel_ixx_kg_m2: 0.060,
            rear_wheel_iyy_kg_m2: 0.120,
        }
    }

    fn validate(self) -> Result<(), ModelError> {
        let all = [
            self.gravity_mps2,
            self.trail_m,
            self.wheelbase_m,
            self.steer_axis_tilt_rad,
            self.rear_wheel_radius_m,
            self.front_wheel_radius_m,
            self.rear_frame_mass_kg,
            self.front_wheel_mass_kg,
            self.front_assembly_mass_kg,
            self.rear_wheel_mass_kg,
            self.rear_frame_com_x_m,
            self.rear_frame_com_z_m,
            self.front_assembly_com_x_m,
            self.front_assembly_com_z_m,
            self.rear_frame_ixx_kg_m2,
            self.rear_frame_ixz_kg_m2,
            self.rear_frame_izz_kg_m2,
            self.front_wheel_ixx_kg_m2,
            self.front_wheel_iyy_kg_m2,
            self.front_assembly_ixx_kg_m2,
            self.front_assembly_ixz_kg_m2,
            self.front_assembly_izz_kg_m2,
            self.rear_wheel_ixx_kg_m2,
            self.rear_wheel_iyy_kg_m2,
        ];
        if all.iter().any(|value| !value.is_finite()) {
            return Err(ModelError::NonFinite("physical_benchmark_parameters"));
        }

        for (value, name) in [
            (self.gravity_mps2, "gravity_mps2"),
            (self.wheelbase_m, "wheelbase_m"),
            (self.rear_wheel_radius_m, "rear_wheel_radius_m"),
            (self.front_wheel_radius_m, "front_wheel_radius_m"),
            (self.rear_frame_mass_kg, "rear_frame_mass_kg"),
            (self.front_wheel_mass_kg, "front_wheel_mass_kg"),
            (self.front_assembly_mass_kg, "front_assembly_mass_kg"),
            (self.rear_wheel_mass_kg, "rear_wheel_mass_kg"),
            (self.rear_frame_ixx_kg_m2, "rear_frame_ixx_kg_m2"),
            (self.rear_frame_izz_kg_m2, "rear_frame_izz_kg_m2"),
            (self.front_wheel_ixx_kg_m2, "front_wheel_ixx_kg_m2"),
            (self.front_wheel_iyy_kg_m2, "front_wheel_iyy_kg_m2"),
            (self.front_assembly_ixx_kg_m2, "front_assembly_ixx_kg_m2"),
            (self.front_assembly_izz_kg_m2, "front_assembly_izz_kg_m2"),
            (self.rear_wheel_ixx_kg_m2, "rear_wheel_ixx_kg_m2"),
            (self.rear_wheel_iyy_kg_m2, "rear_wheel_iyy_kg_m2"),
        ] {
            if value <= 0.0 {
                return Err(ModelError::NonPositive(name));
            }
        }
        if self.steer_axis_tilt_rad <= 0.0
            || self.steer_axis_tilt_rad >= std::f64::consts::FRAC_PI_2
        {
            return Err(ModelError::NonPositive(
                "steer_axis_tilt_rad_in_valid_interval",
            ));
        }

        for (ixx, ixz, izz, name) in [
            (
                self.rear_frame_ixx_kg_m2,
                self.rear_frame_ixz_kg_m2,
                self.rear_frame_izz_kg_m2,
                "rear_frame",
            ),
            (
                self.front_assembly_ixx_kg_m2,
                self.front_assembly_ixz_kg_m2,
                self.front_assembly_izz_kg_m2,
                "front_assembly",
            ),
        ] {
            if ixx * izz < ixz * ixz {
                return Err(ModelError::InvalidInertia(name));
            }
        }
        Ok(())
    }

    /// Reconstruct canonical M, C1, K0 and K2 matrices from physical parameters.
    ///
    /// This reproduces the idealized benchmark's rear-wheel, rear-frame,
    /// front-assembly and front-wheel rigid-body mapping. Cargo bodies, rider
    /// inertia, trailers, nonlinear tire/contact dynamics and frame flexibility
    /// are not included.
    pub fn to_canonical_matrices(self) -> Result<CanonicalMatrices, ModelError> {
        self.validate()?;

        let m_t = self.rear_wheel_mass_kg
            + self.rear_frame_mass_kg
            + self.front_assembly_mass_kg
            + self.front_wheel_mass_kg;
        let x_t = (self.rear_frame_com_x_m * self.rear_frame_mass_kg
            + self.front_assembly_com_x_m * self.front_assembly_mass_kg
            + self.wheelbase_m * self.front_wheel_mass_kg)
            / m_t;
        let z_t = (-self.rear_wheel_radius_m * self.rear_wheel_mass_kg
            + self.rear_frame_com_z_m * self.rear_frame_mass_kg
            + self.front_assembly_com_z_m * self.front_assembly_mass_kg
            - self.front_wheel_radius_m * self.front_wheel_mass_kg)
            / m_t;

        let i_t_xx = self.rear_wheel_ixx_kg_m2
            + self.rear_frame_ixx_kg_m2
            + self.front_assembly_ixx_kg_m2
            + self.front_wheel_ixx_kg_m2
            + self.rear_wheel_mass_kg * self.rear_wheel_radius_m.powi(2)
            + self.rear_frame_mass_kg * self.rear_frame_com_z_m.powi(2)
            + self.front_assembly_mass_kg * self.front_assembly_com_z_m.powi(2)
            + self.front_wheel_mass_kg * self.front_wheel_radius_m.powi(2);
        let i_t_xz = self.rear_frame_ixz_kg_m2 + self.front_assembly_ixz_kg_m2
            - self.rear_frame_mass_kg * self.rear_frame_com_x_m * self.rear_frame_com_z_m
            - self.front_assembly_mass_kg
                * self.front_assembly_com_x_m
                * self.front_assembly_com_z_m
            + self.front_wheel_mass_kg * self.wheelbase_m * self.front_wheel_radius_m;
        let i_t_zz = self.rear_wheel_ixx_kg_m2
            + self.rear_frame_izz_kg_m2
            + self.front_assembly_izz_kg_m2
            + self.front_wheel_ixx_kg_m2
            + self.rear_frame_mass_kg * self.rear_frame_com_x_m.powi(2)
            + self.front_assembly_mass_kg * self.front_assembly_com_x_m.powi(2)
            + self.front_wheel_mass_kg * self.wheelbase_m.powi(2);

        let m_a = self.front_assembly_mass_kg + self.front_wheel_mass_kg;
        let x_a = (self.front_assembly_com_x_m * self.front_assembly_mass_kg
            + self.wheelbase_m * self.front_wheel_mass_kg)
            / m_a;
        let z_a = (self.front_assembly_com_z_m * self.front_assembly_mass_kg
            - self.front_wheel_radius_m * self.front_wheel_mass_kg)
            / m_a;

        let i_a_xx = self.front_assembly_ixx_kg_m2
            + self.front_wheel_ixx_kg_m2
            + self.front_assembly_mass_kg * (self.front_assembly_com_z_m - z_a).powi(2)
            + self.front_wheel_mass_kg * (self.front_wheel_radius_m + z_a).powi(2);
        let i_a_xz = self.front_assembly_ixz_kg_m2
            - self.front_assembly_mass_kg
                * (self.front_assembly_com_x_m - x_a)
                * (self.front_assembly_com_z_m - z_a)
            + self.front_wheel_mass_kg
                * (self.wheelbase_m - x_a)
                * (self.front_wheel_radius_m + z_a);
        let i_a_zz = self.front_assembly_izz_kg_m2
            + self.front_wheel_ixx_kg_m2
            + self.front_assembly_mass_kg * (self.front_assembly_com_x_m - x_a).powi(2)
            + self.front_wheel_mass_kg * (self.wheelbase_m - x_a).powi(2);

        let sin_lam = self.steer_axis_tilt_rad.sin();
        let cos_lam = self.steer_axis_tilt_rad.cos();
        let u_a = (x_a - self.wheelbase_m - self.trail_m) * cos_lam - z_a * sin_lam;
        let i_a_ll = m_a * u_a.powi(2)
            + i_a_xx * sin_lam.powi(2)
            + 2.0 * i_a_xz * sin_lam * cos_lam
            + i_a_zz * cos_lam.powi(2);
        let i_a_lx = -m_a * u_a * z_a + i_a_xx * sin_lam + i_a_xz * cos_lam;
        let i_a_lz = m_a * u_a * x_a + i_a_xz * sin_lam + i_a_zz * cos_lam;

        let mu = self.trail_m / self.wheelbase_m * cos_lam;
        let s_r = self.rear_wheel_iyy_kg_m2 / self.rear_wheel_radius_m;
        let s_f = self.front_wheel_iyy_kg_m2 / self.front_wheel_radius_m;
        let s_t = s_r + s_f;
        let s_a = m_a * u_a + mu * m_t * x_t;

        let mass = Matrix2::new([
            [i_t_xx, i_a_lx + mu * i_t_xz],
            [
                i_a_lx + mu * i_t_xz,
                i_a_ll + 2.0 * mu * i_a_lz + mu.powi(2) * i_t_zz,
            ],
        ]);
        let gravity_stiffness = Matrix2::new([[m_t * z_t, -s_a], [-s_a, -s_a * sin_lam]]);
        let speed_stiffness = Matrix2::new([
            [0.0, (s_t - m_t * z_t) / self.wheelbase_m * cos_lam],
            [0.0, (s_a + s_f * sin_lam) / self.wheelbase_m * cos_lam],
        ]);

        let damping_factor = mu * s_t + s_f * cos_lam;
        let damping = Matrix2::new([
            [
                0.0,
                damping_factor + i_t_xz / self.wheelbase_m * cos_lam - mu * m_t * z_t,
            ],
            [
                -damping_factor,
                i_a_lz / self.wheelbase_m * cos_lam
                    + mu * (s_a + i_t_zz / self.wheelbase_m * cos_lam),
            ],
        ]);

        let matrices = CanonicalMatrices {
            mass,
            damping,
            gravity_stiffness,
            speed_stiffness,
            gravity_mps2: self.gravity_mps2,
        };
        matrices.validate()?;
        Ok(matrices)
    }
}

impl CanonicalMatrices {
    /// Published Meijaard et al. standard benchmark matrices.
    ///
    /// Entries are rounded to three decimal places in the public
    /// BicycleParameters benchmark example. Tests therefore account for the
    /// source's published precision rather than claiming hidden precision.
    pub const fn meijaard_2007_benchmark() -> Self {
        Self {
            mass: Matrix2::new([[80.817, 2.319], [2.319, 0.298]]),
            damping: Matrix2::new([[0.0, 33.866], [-0.850, 1.685]]),
            gravity_stiffness: Matrix2::new([[-80.950, -2.600], [-2.600, -0.803]]),
            speed_stiffness: Matrix2::new([[0.0, 76.597], [0.0, 2.654]]),
            gravity_mps2: 9.81,
        }
    }

    fn validate(self) -> Result<Matrix2, ModelError> {
        for (matrix, name) in [
            (self.mass, "mass_matrix"),
            (self.damping, "damping_matrix"),
            (self.gravity_stiffness, "gravity_stiffness_matrix"),
            (self.speed_stiffness, "speed_stiffness_matrix"),
        ] {
            if !matrix.all_finite() {
                return Err(ModelError::NonFinite(name));
            }
        }

        if !self.gravity_mps2.is_finite() {
            return Err(ModelError::NonFinite("gravity_mps2"));
        }
        if self.gravity_mps2 <= 0.0 {
            return Err(ModelError::NonPositive("gravity_mps2"));
        }

        self.mass.inverse()
    }

    /// Convert canonical second-order matrices to first-order state space.
    ///
    /// A = [[0, I], [-M^-1 (g K0 + v^2 K2), -M^-1 v C1]]
    /// B = [[0], [M^-1]]
    ///
    /// This follows the state and input ordering documented above.
    pub fn state_space(self, speed_mps: f64) -> Result<StateSpace, ModelError> {
        if !speed_mps.is_finite() {
            return Err(ModelError::NonFinite("speed_mps"));
        }
        if speed_mps < 0.0 {
            return Err(ModelError::Negative("speed_mps"));
        }

        let inverse_mass = self.validate()?;
        let gravity_term = self.gravity_stiffness.scaled(self.gravity_mps2);
        let speed_term = self.speed_stiffness.scaled(speed_mps * speed_mps);
        let total_stiffness = gravity_term.add(speed_term);
        let speed_damping = self.damping.scaled(speed_mps);

        let lower_left = inverse_mass.multiply(total_stiffness).scaled(-1.0);
        let lower_right = inverse_mass.multiply(speed_damping).scaled(-1.0);

        let a = [
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [
                lower_left.values[0][0],
                lower_left.values[0][1],
                lower_right.values[0][0],
                lower_right.values[0][1],
            ],
            [
                lower_left.values[1][0],
                lower_left.values[1][1],
                lower_right.values[1][0],
                lower_right.values[1][1],
            ],
        ];

        let b = [
            [0.0, 0.0],
            [0.0, 0.0],
            [inverse_mass.values[0][0], inverse_mass.values[0][1]],
            [inverse_mass.values[1][0], inverse_mass.values[1][1]],
        ];

        if a.iter().flatten().any(|value| !value.is_finite())
            || b.iter().flatten().any(|value| !value.is_finite())
        {
            return Err(ModelError::NonFinite("state_space_output"));
        }

        Ok(StateSpace { a, b })
    }

    /// Coefficients of det(M λ² + v C1 λ + g K0 + v² K2).
    ///
    /// Returned in ascending order: [a0, a1, a2, a3, a4].
    /// The roots are the four eigenvalues of the linearized model.
    pub fn characteristic_polynomial(self, speed_mps: f64) -> Result<[f64; 5], ModelError> {
        if !speed_mps.is_finite() {
            return Err(ModelError::NonFinite("speed_mps"));
        }
        if speed_mps < 0.0 {
            return Err(ModelError::Negative("speed_mps"));
        }

        self.validate()?;

        let stiffness = self
            .gravity_stiffness
            .scaled(self.gravity_mps2)
            .add(self.speed_stiffness.scaled(speed_mps * speed_mps));
        let damping = self.damping.scaled(speed_mps);

        // Each entry of Q(λ) has ascending coefficients [constant, λ, λ²].
        let q00 = [
            stiffness.values[0][0],
            damping.values[0][0],
            self.mass.values[0][0],
        ];
        let q01 = [
            stiffness.values[0][1],
            damping.values[0][1],
            self.mass.values[0][1],
        ];
        let q10 = [
            stiffness.values[1][0],
            damping.values[1][0],
            self.mass.values[1][0],
        ];
        let q11 = [
            stiffness.values[1][1],
            damping.values[1][1],
            self.mass.values[1][1],
        ];

        let positive = polynomial_product(q00, q11);
        let negative = polynomial_product(q01, q10);
        let mut coefficients = [0.0; 5];

        for index in 0..5 {
            coefficients[index] = positive[index] - negative[index];
            if !coefficients[index].is_finite() {
                return Err(ModelError::NonFinite("characteristic_polynomial"));
            }
        }

        Ok(coefficients)
    }
}

fn polynomial_product(left: [f64; 3], right: [f64; 3]) -> [f64; 5] {
    let mut result = [0.0; 5];
    for left_index in 0..3 {
        for right_index in 0..3 {
            result[left_index + right_index] += left[left_index] * right[right_index];
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual={actual:.12}, expected={expected:.12}, tolerance={tolerance}"
        );
    }

    fn benchmark() -> CanonicalMatrices {
        CanonicalMatrices::meijaard_2007_benchmark()
    }

    #[test]
    fn physical_parameters_reconstruct_canonical_matrices() {
        let model = WhippleBenchmarkParameters24::meijaard_2007_benchmark()
            .to_canonical_matrices()
            .unwrap();

        for (actual, expected, name) in [
            (model.mass, [[80.817, 2.319], [2.319, 0.298]], "M"),
            (model.damping, [[0.0, 33.866], [-0.850, 1.685]], "C1"),
            (
                model.gravity_stiffness,
                [[-80.950, -2.600], [-2.600, -0.803]],
                "K0",
            ),
            (model.speed_stiffness, [[0.0, 76.597], [0.0, 2.654]], "K2"),
        ] {
            for (row, expected_row) in expected.iter().enumerate() {
                for (column, expected_value) in expected_row.iter().enumerate() {
                    assert!(
                        (actual.values[row][column] - expected_value).abs() <= 0.005,
                        "{name}[{row},{column}] actual={} expected={}",
                        actual.values[row][column],
                        expected_value
                    );
                }
            }
        }
    }

    #[test]
    fn physical_parameter_matrices_produce_expected_state_space() {
        let model = WhippleBenchmarkParameters24::meijaard_2007_benchmark()
            .to_canonical_matrices()
            .unwrap();
        let state = model.state_space(5.0).unwrap();

        approx(state.a[2][0], 9.489_934_483_649, 1.0e-6);
        approx(state.a[2][1], -22.852_527_184_057, 1.0e-6);
        approx(state.a[2][2], -0.527_193_718_309, 1.0e-6);
        approx(state.a[2][3], -1.653_010_161_885, 1.0e-6);
        approx(state.a[3][0], 11.715_661_027_641, 1.0e-6);
        approx(state.a[3][1], -18.393_845_351_102, 1.0e-6);
        approx(state.a[3][2], 18.374_064_300_745, 1.0e-6);
        approx(state.a[3][3], -15.415_751_377_448, 1.0e-6);
    }

    #[test]
    fn physical_parameter_conversion_rejects_non_finite_values() {
        let mut parameters = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        parameters.rear_frame_mass_kg = f64::NAN;

        assert_eq!(
            parameters.to_canonical_matrices(),
            Err(ModelError::NonFinite("physical_benchmark_parameters"))
        );
    }

    #[test]
    fn physical_parameter_conversion_rejects_invalid_inertia_tensor() {
        let mut parameters = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        parameters.rear_frame_ixz_kg_m2 = 1_000.0;

        assert_eq!(
            parameters.to_canonical_matrices(),
            Err(ModelError::InvalidInertia("rear_frame"))
        );
    }

    #[test]
    fn standard_benchmark_canonical_matrices_match_published_values() {
        let model = benchmark();

        assert_eq!(model.mass.values, [[80.817, 2.319], [2.319, 0.298]]);
        assert_eq!(model.damping.values, [[0.0, 33.866], [-0.850, 1.685]]);
        assert_eq!(
            model.gravity_stiffness.values,
            [[-80.950, -2.600], [-2.600, -0.803]]
        );
        assert_eq!(model.speed_stiffness.values, [[0.0, 76.597], [0.0, 2.654]]);
        approx(model.gravity_mps2, 9.81, 0.0);
    }

    #[test]
    fn state_ordering_has_identity_kinematics_in_upper_right_block() {
        let state = benchmark().state_space(5.0).unwrap();

        assert_eq!(state.a[0], [0.0, 0.0, 1.0, 0.0]);
        assert_eq!(state.a[1], [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn state_space_at_five_metres_per_second_matches_independent_reference() {
        let state = benchmark().state_space(5.0).unwrap();

        approx(state.a[2][0], 9.489040749867, 1.0e-9);
        approx(state.a[2][1], -22.851262337880, 1.0e-9);
        approx(state.a[2][2], -0.526884712445, 1.0e-9);
        approx(state.a[2][3], -1.653119462752, 1.0e-9);
        approx(state.a[3][0], 11.748035238447, 1.0e-9);
        approx(state.a[3][1], -18.390914894146, 1.0e-9);
        approx(state.a[3][2], 18.361898148185, 1.0e-9);
        approx(state.a[3][3], -15.407436127107, 1.0e-9);

        approx(state.b[2][0], 0.015930968654, 1.0e-9);
        approx(state.b[2][1], -0.123972873516, 1.0e-9);
        approx(state.b[3][0], -0.123972873516, 1.0e-9);
        approx(state.b[3][1], 4.320446623102, 1.0e-9);
    }

    #[test]
    fn zero_speed_has_zero_speed_dependent_terms() {
        let state = benchmark().state_space(0.0).unwrap();

        for row in 2..4 {
            for column in 2..4 {
                approx(state.a[row][column], 0.0, 1.0e-12);
            }
        }
    }

    #[test]
    fn characteristic_polynomial_at_five_metres_per_second_matches_reference() {
        let coefficients = benchmark().characteristic_polynomial(5.0).unwrap();
        let expected = [
            1_757.312961885014,
            5_658.5049425,
            886.16833169,
            298.062705,
            18.705705,
        ];

        for index in 0..5 {
            approx(coefficients[index], expected[index], 1.0e-8);
        }
    }

    #[test]
    fn determinant_of_mass_matrix_is_the_quartic_leading_coefficient() {
        let model = benchmark();
        let coefficients = model.characteristic_polynomial(2.0).unwrap();
        let determinant = model.mass.determinant();

        approx(coefficients[4], determinant, 1.0e-12);
    }

    #[test]
    fn state_space_rejects_singular_mass_matrix() {
        let mut model = benchmark();
        model.mass = Matrix2::new([[1.0, 2.0], [2.0, 4.0]]);

        assert_eq!(model.state_space(5.0), Err(ModelError::SingularMassMatrix));
        assert_eq!(
            model.characteristic_polynomial(5.0),
            Err(ModelError::SingularMassMatrix)
        );
    }

    #[test]
    fn state_space_rejects_negative_speed_and_non_finite_values() {
        assert_eq!(
            benchmark().state_space(-0.1),
            Err(ModelError::Negative("speed_mps"))
        );
        assert_eq!(
            benchmark().characteristic_polynomial(f64::NAN),
            Err(ModelError::NonFinite("speed_mps"))
        );

        let mut model = benchmark();
        model.speed_stiffness.values[0][1] = f64::INFINITY;
        assert_eq!(
            model.state_space(5.0),
            Err(ModelError::NonFinite("speed_stiffness_matrix"))
        );
    }

    #[test]
    fn state_space_satisfies_the_original_second_order_equation() {
        let model = benchmark();
        let speed = 3.7;
        let state = model.state_space(speed).unwrap();

        let stiffness = model
            .gravity_stiffness
            .scaled(model.gravity_mps2)
            .add(model.speed_stiffness.scaled(speed * speed));
        let damping = model.damping.scaled(speed);
        let identity = model.mass.multiply(Matrix2::new([
            [state.a[2][0], state.a[2][1]],
            [state.a[3][0], state.a[3][1]],
        ]));
        let damping_identity = model.mass.multiply(Matrix2::new([
            [state.a[2][2], state.a[2][3]],
            [state.a[3][2], state.a[3][3]],
        ]));

        let summed_stiffness = identity.add(stiffness);
        let summed_damping = damping_identity.add(damping);

        for row in 0..2 {
            for column in 0..2 {
                approx(summed_stiffness.values[row][column], 0.0, 1.0e-9);
                approx(summed_damping.values[row][column], 0.0, 1.0e-9);
            }
        }
    }
}
