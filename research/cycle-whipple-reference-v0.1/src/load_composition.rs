// Copyright (C) 2026 Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Deterministic planar rigid-body composition for components fixed to the
//! rear/main frame of the canonical Whipple bicycle model.
//!
//! This is not a universal cargo-body attachment system. Bodies must be rigidly
//! fixed to the rear/main frame and symmetric about the bicycle centre plane.
//! It is unsuitable for front-loader boxes coupled to a separate steering
//! linkage, trailers, leaning trikes or rider body control.
//!
//! Inertia convention follows the Meijaard/BicycleParameters mapping: the
//! composite xz product term is accumulated as Ixz_i - m_i*dx_i*dz_i.

use crate::{ModelError, WhippleBenchmarkParameters24};

/// Kind of component represented by one rear-frame-fixed rigid body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedRearFrameBodyKind {
    Battery,
    CargoDeck,
    CargoBox,
    Accessory,
}

/// A single planar rigid body fixed to the rear/main bicycle frame.
///
/// x points forward from the rear contact patch; z is vertical. Inertia terms
/// are about this body's own COM and expressed in the same x-z axes.
#[derive(Debug, Clone, PartialEq)]
pub struct FixedRearFrameBody {
    pub body_id: String,
    pub kind: FixedRearFrameBodyKind,
    pub mass_kg: f64,
    pub com_x_m: f64,
    pub com_z_m: f64,
    pub ixx_kg_m2: f64,
    pub ixz_kg_m2: f64,
    pub izz_kg_m2: f64,
}

impl FixedRearFrameBody {
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.body_id.trim().is_empty() {
            return Err(ModelError::EmptyBodyId);
        }

        for (value, name) in [
            (self.mass_kg, "attached_body_mass_kg"),
            (self.com_x_m, "attached_body_com_x_m"),
            (self.com_z_m, "attached_body_com_z_m"),
            (self.ixx_kg_m2, "attached_body_ixx_kg_m2"),
            (self.ixz_kg_m2, "attached_body_ixz_kg_m2"),
            (self.izz_kg_m2, "attached_body_izz_kg_m2"),
        ] {
            if !value.is_finite() {
                return Err(ModelError::NonFinite(name));
            }
        }

        if self.mass_kg <= 0.0 {
            return Err(ModelError::NotPositive("attached_body_mass_kg"));
        }

        if self.ixx_kg_m2 <= 0.0
            || self.izz_kg_m2 <= 0.0
            || self.ixx_kg_m2 * self.izz_kg_m2 < self.ixz_kg_m2.powi(2)
        {
            return Err(ModelError::InvalidInertia("fixed_rear_frame_body"));
        }

        Ok(())
    }
}

/// Compose fixed rear-frame bodies into the base rear-frame group.
///
/// Bodies are sorted by stable ID before floating-point accumulation, making
/// input-order permutations bit-identical on the same target/toolchain.
/// Duplicate IDs fail closed instead of silently double-counting.
///
/// The composite COM is the mass-weighted mean. The inertia terms use the
/// parallel-axis theorem with the sign convention used in the canonical
/// Meijaard mapping:
///
/// Ixx = sum(Ixx_i + m_i*(z_i-z_bar)^2)
/// Ixz = sum(Ixz_i - m_i*(x_i-x_bar)*(z_i-z_bar))
/// Izz = sum(Izz_i + m_i*(x_i-x_bar)^2)
///
/// Only the four rear-frame mass/COM/inertia fields change. All wheel,
/// front-assembly, geometry and gravity fields remain exactly as supplied.
pub fn compose_fixed_rear_frame_bodies(
    base: &WhippleBenchmarkParameters24,
    bodies: &[FixedRearFrameBody],
) -> Result<WhippleBenchmarkParameters24, ModelError> {
    base.to_canonical_matrices()?;

    if bodies.is_empty() {
        return Ok(*base);
    }

    let mut ordered: Vec<&FixedRearFrameBody> = bodies.iter().collect();
    for body in &ordered {
        body.validate()?;
    }
    ordered.sort_by_key(|body| body.body_id.clone());

    for pair in ordered.windows(2) {
        if pair[0].body_id == pair[1].body_id {
            return Err(ModelError::DuplicateBodyId(pair[0].body_id.clone()));
        }
    }

    let base_mass = base.rear_frame_mass_kg;
    let mut total_mass = base_mass;
    let mut first_moment_x = base_mass * base.rear_frame_com_x_m;
    let mut first_moment_z = base_mass * base.rear_frame_com_z_m;

    for body in &ordered {
        total_mass += body.mass_kg;
        first_moment_x += body.mass_kg * body.com_x_m;
        first_moment_z += body.mass_kg * body.com_z_m;
    }

    if !total_mass.is_finite() || total_mass <= 0.0 {
        return Err(ModelError::NonFinite("composite_rear_frame_mass"));
    }

    let composite_x = first_moment_x / total_mass;
    let composite_z = first_moment_z / total_mass;

    let mut composite_ixx =
        base.rear_frame_ixx_kg_m2 + base_mass * (base.rear_frame_com_z_m - composite_z).powi(2);
    let mut composite_ixz = base.rear_frame_ixz_kg_m2
        - base_mass
            * (base.rear_frame_com_x_m - composite_x)
            * (base.rear_frame_com_z_m - composite_z);
    let mut composite_izz =
        base.rear_frame_izz_kg_m2 + base_mass * (base.rear_frame_com_x_m - composite_x).powi(2);

    for body in ordered {
        let dx = body.com_x_m - composite_x;
        let dz = body.com_z_m - composite_z;
        composite_ixx += body.ixx_kg_m2 + body.mass_kg * dz.powi(2);
        composite_ixz += body.ixz_kg_m2 - body.mass_kg * dx * dz;
        composite_izz += body.izz_kg_m2 + body.mass_kg * dx.powi(2);
    }

    for (value, name) in [
        (composite_x, "composite_rear_frame_com_x_m"),
        (composite_z, "composite_rear_frame_com_z_m"),
        (composite_ixx, "composite_rear_frame_ixx_kg_m2"),
        (composite_ixz, "composite_rear_frame_ixz_kg_m2"),
        (composite_izz, "composite_rear_frame_izz_kg_m2"),
    ] {
        if !value.is_finite() {
            return Err(ModelError::NonFinite(name));
        }
    }

    let mut result = *base;
    result.rear_frame_mass_kg = total_mass;
    result.rear_frame_com_x_m = composite_x;
    result.rear_frame_com_z_m = composite_z;
    result.rear_frame_ixx_kg_m2 = composite_ixx;
    result.rear_frame_ixz_kg_m2 = composite_ixz;
    result.rear_frame_izz_kg_m2 = composite_izz;

    result.to_canonical_matrices()?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battery() -> FixedRearFrameBody {
        FixedRearFrameBody {
            body_id: "battery-main-01".to_owned(),
            kind: FixedRearFrameBodyKind::Battery,
            mass_kg: 15.0,
            com_x_m: 0.75,
            com_z_m: -0.45,
            ixx_kg_m2: 0.2,
            ixz_kg_m2: 0.015,
            izz_kg_m2: 0.6,
        }
    }

    fn cargo_box() -> FixedRearFrameBody {
        FixedRearFrameBody {
            body_id: "cargo-box-rear-01".to_owned(),
            kind: FixedRearFrameBodyKind::CargoBox,
            mass_kg: 10.0,
            com_x_m: 0.85,
            com_z_m: -0.55,
            ixx_kg_m2: 0.25,
            ixz_kg_m2: -0.01,
            izz_kg_m2: 0.5,
        }
    }

    #[test]
    fn empty_body_set_reproduces_base_parameters_exactly() {
        let base = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        assert_eq!(compose_fixed_rear_frame_bodies(&base, &[]).unwrap(), base);
    }

    #[test]
    fn one_fixed_body_uses_parallel_axis_known_answer() {
        let base = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        let composed = compose_fixed_rear_frame_bodies(&base, &[battery()]).unwrap();

        assert_eq!(composed.rear_frame_mass_kg, 100.0);
        assert!((composed.rear_frame_com_x_m - 0.3675).abs() < 1.0e-12);
        assert!((composed.rear_frame_com_z_m + 0.8325).abs() < 1.0e-12);
        assert!((composed.rear_frame_ixx_kg_m2 - 11.981875).abs() < 1.0e-12);
        assert!((composed.rear_frame_ixz_kg_m2 + 0.166875).abs() < 1.0e-12);
        assert!((composed.rear_frame_izz_kg_m2 - 5.981875).abs() < 1.0e-12);
    }

    #[test]
    fn fixed_body_permutations_produce_bit_identical_parameters() {
        let base = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        let first = [battery(), cargo_box()];
        let second = [cargo_box(), battery()];

        assert_eq!(
            compose_fixed_rear_frame_bodies(&base, &first).unwrap(),
            compose_fixed_rear_frame_bodies(&base, &second).unwrap()
        );
    }

    #[test]
    fn derived_canonical_matrices_change_when_a_battery_is_added() {
        let base = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        let baseline = base.to_canonical_matrices().unwrap();
        let loaded_parameters = compose_fixed_rear_frame_bodies(&base, &[battery()]).unwrap();
        let loaded = loaded_parameters.to_canonical_matrices().unwrap();

        assert!(loaded.mass.values[0][0] > baseline.mass.values[0][0]);
        assert_ne!(loaded.gravity_stiffness, baseline.gravity_stiffness);
        assert_ne!(loaded.speed_stiffness, baseline.speed_stiffness);
    }

    #[test]
    fn fixed_battery_reproduces_independent_canonical_matrix_known_answer() {
        let base = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        let loaded_parameters = compose_fixed_rear_frame_bodies(&base, &[battery()]).unwrap();
        let loaded = loaded_parameters.to_canonical_matrices().unwrap();

        let expected_mass = [
            [84.055, 2.697_601_856_014_159],
            [2.697_601_856_014_159, 0.348_236_445_370_148_86],
        ];
        let expected_damping = [
            [0.0, 39.105_830_623_053_68],
            [-0.850_400_408_412_913_3, 2.376_457_682_360_477_3],
        ];
        let expected_gravity = [
            [-87.7, -3.438_217_543_051_882],
            [-3.438_217_543_051_882, -1.061_946_849_647_992_2],
        ];
        let expected_speed = [[0.0, 82.895_390_688_495_58], [0.0, 3.436_391_550_847_809_6]];

        for (actual, expected) in [
            (loaded.mass, expected_mass),
            (loaded.damping, expected_damping),
            (loaded.gravity_stiffness, expected_gravity),
            (loaded.speed_stiffness, expected_speed),
        ] {
            for (row, expected_row) in expected.iter().enumerate() {
                for (column, expected_value) in expected_row.iter().enumerate() {
                    assert!(
                        (actual.values[row][column] - expected_value).abs() < 1.0e-9,
                        "matrix [{row},{column}] actual={} expected={}",
                        actual.values[row][column],
                        expected_value
                    );
                }
            }
        }
    }

    #[test]
    fn duplicate_and_blank_body_ids_fail_closed() {
        let base = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        let duplicate = [battery(), battery()];
        assert_eq!(
            compose_fixed_rear_frame_bodies(&base, &duplicate),
            Err(ModelError::DuplicateBodyId("battery-main-01".to_owned()))
        );

        let mut blank = battery();
        blank.body_id = "  ".to_owned();
        assert_eq!(
            compose_fixed_rear_frame_bodies(&base, &[blank]),
            Err(ModelError::EmptyBodyId)
        );
    }

    #[test]
    fn invalid_mass_or_inertia_fails_closed() {
        let base = WhippleBenchmarkParameters24::meijaard_2007_benchmark();
        let mut bad_mass = battery();
        bad_mass.mass_kg = 0.0;
        assert_eq!(
            compose_fixed_rear_frame_bodies(&base, &[bad_mass]),
            Err(ModelError::NotPositive("attached_body_mass_kg"))
        );

        let mut bad_inertia = battery();
        bad_inertia.ixz_kg_m2 = 100.0;
        assert_eq!(
            compose_fixed_rear_frame_bodies(&base, &[bad_inertia]),
            Err(ModelError::InvalidInertia("fixed_rear_frame_body"))
        );
    }
}
