//! Deterministic corner-envelope analysis for preliminary buoyancy sizing.
//!
//! Enumerates 2^7 corners of bounded scalar inputs. This is not probabilistic
//! reliability analysis and does not prove every physical worst case is at a corner.

use super::{
    atmosphere, required_helium_volume_m3, static_support_state, AtmosphereInput,
    AtmosphereState, ModelError, StaticSupportState,
};

#[derive(Debug, Clone, Copy)]
pub struct ScalarBounds {
    pub min: f64,
    pub max: f64,
}

impl ScalarBounds {
    fn validate(self, name: &'static str, allow_zero: bool) -> Result<(), ModelError> {
        if !self.min.is_finite() || !self.max.is_finite() {
            return Err(ModelError::NonFinite(name));
        }
        let min_ok = if allow_zero { self.min >= 0.0 } else { self.min > 0.0 };
        if !min_ok || self.max < self.min {
            return Err(ModelError::OutOfRange(name));
        }
        Ok(())
    }

    fn choose(self, upper: bool) -> f64 {
        if upper { self.max } else { self.min }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RobustInputBounds {
    pub dry_mass_kg: ScalarBounds,
    pub ambient_pressure_pa: ScalarBounds,
    pub ambient_temperature_k: ScalarBounds,
    pub relative_humidity: ScalarBounds,
    pub cell_overpressure_pa: ScalarBounds,
    pub cell_temperature_k: ScalarBounds,
    pub helium_mole_fraction: ScalarBounds,
    pub target_support_fraction: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct RobustCase {
    pub dry_mass_kg: f64,
    pub atmosphere_input: AtmosphereInput,
    pub atmosphere: AtmosphereState,
    pub required_helium_volume_m3: f64,
    pub state_at_robust_volume: StaticSupportState,
}

#[derive(Debug, Clone, Copy)]
pub struct RobustEnvelope {
    pub corner_cases_evaluated: usize,
    pub design_helium_volume_m3: f64,
    pub worst_required_volume_case: RobustCase,
    pub min_net_support_density_kg_m3: f64,
    pub max_gross_mass_at_design_volume_kg: f64,
    pub min_residual_heaviness_at_design_volume_kg: f64,
    pub max_free_lift_at_design_volume_n: f64,
    pub max_ground_reaction_at_design_volume_n: f64,
    pub min_achieved_support_fraction: f64,
    pub max_achieved_support_fraction: f64,
}

fn validate_bounds(b: RobustInputBounds) -> Result<(), ModelError> {
    b.dry_mass_kg.validate("dry_mass_kg bounds", false)?;
    b.ambient_pressure_pa.validate("ambient_pressure_pa bounds", false)?;
    b.ambient_temperature_k.validate("ambient_temperature_k bounds", false)?;
    b.relative_humidity.validate("relative_humidity bounds", true)?;
    b.cell_overpressure_pa.validate("cell_overpressure_pa bounds", true)?;
    b.cell_temperature_k.validate("cell_temperature_k bounds", false)?;
    b.helium_mole_fraction.validate("helium_mole_fraction bounds", false)?;
    if b.relative_humidity.max > 1.0 {
        return Err(ModelError::OutOfRange("relative_humidity max > 1"));
    }
    if b.helium_mole_fraction.max > 1.0 {
        return Err(ModelError::OutOfRange("helium_mole_fraction max > 1"));
    }
    if !b.target_support_fraction.is_finite()
        || !(0.0 < b.target_support_fraction && b.target_support_fraction <= 1.5)
    {
        return Err(ModelError::OutOfRange("target_support_fraction (0,1.5]"));
    }
    Ok(())
}

/// Enumerate all 128 corners; size one fixed helium volume to the largest
/// corner requirement, then evaluate support/free-lift/ground reaction across
/// all corners at that same volume.
pub fn evaluate_corner_envelope(b: RobustInputBounds) -> Result<RobustEnvelope, ModelError> {
    validate_bounds(b)?;
    let mut worst: Option<RobustCase> = None;
    let mut design_volume = 0.0_f64;
    let mut min_density = f64::INFINITY;

    for mask in 0_u32..128 {
        let choose = |bit: u32, range: ScalarBounds| range.choose(mask & (1 << bit) != 0);
        let dry_mass = choose(0, b.dry_mass_kg);
        let env_input = AtmosphereInput {
            ambient_pressure_pa: choose(1, b.ambient_pressure_pa),
            ambient_temperature_k: choose(2, b.ambient_temperature_k),
            relative_humidity: choose(3, b.relative_humidity),
            cell_overpressure_pa: choose(4, b.cell_overpressure_pa),
            cell_temperature_k: choose(5, b.cell_temperature_k),
            helium_mole_fraction: choose(6, b.helium_mole_fraction),
        };
        let env = atmosphere(env_input)?;
        let required = required_helium_volume_m3(
            dry_mass,
            b.target_support_fraction,
            env.net_support_density_kg_m3,
        )?;
        min_density = min_density.min(env.net_support_density_kg_m3);
        if required > design_volume {
            design_volume = required;
            worst = Some(RobustCase {
                dry_mass_kg: dry_mass,
                atmosphere_input: env_input,
                atmosphere: env,
                required_helium_volume_m3: required,
                state_at_robust_volume: static_support_state(
                    dry_mass,
                    required,
                    env.ambient_moist_air_density_kg_m3,
                    env.cell_gas_density_kg_m3,
                )?,
            });
        }
    }

    let worst_case = worst.ok_or(ModelError::EmptyMassSet)?;
    let mut max_gross = 0.0_f64;
    let mut min_residual = f64::INFINITY;
    let mut max_free_lift = 0.0_f64;
    let mut max_ground_reaction = 0.0_f64;
    let mut min_fraction = f64::INFINITY;
    let mut max_fraction = f64::NEG_INFINITY;

    for mask in 0_u32..128 {
        let choose = |bit: u32, range: ScalarBounds| range.choose(mask & (1 << bit) != 0);
        let dry_mass = choose(0, b.dry_mass_kg);
        let env_input = AtmosphereInput {
            ambient_pressure_pa: choose(1, b.ambient_pressure_pa),
            ambient_temperature_k: choose(2, b.ambient_temperature_k),
            relative_humidity: choose(3, b.relative_humidity),
            cell_overpressure_pa: choose(4, b.cell_overpressure_pa),
            cell_temperature_k: choose(5, b.cell_temperature_k),
            helium_mole_fraction: choose(6, b.helium_mole_fraction),
        };
        let env = atmosphere(env_input)?;
        let state = static_support_state(
            dry_mass,
            design_volume,
            env.ambient_moist_air_density_kg_m3,
            env.cell_gas_density_kg_m3,
        )?;
        max_gross = max_gross.max(state.gross_mass_kg);
        min_residual = min_residual.min(state.residual_heaviness_kg);
        max_free_lift = max_free_lift.max(state.free_lift_n);
        max_ground_reaction = max_ground_reaction.max(state.ground_reaction_n);
        min_fraction = min_fraction.min(state.support_fraction_of_dry_mass);
        max_fraction = max_fraction.max(state.support_fraction_of_dry_mass);
    }

    let worst_case = RobustCase {
        state_at_robust_volume: static_support_state(
            worst_case.dry_mass_kg,
            design_volume,
            worst_case.atmosphere.ambient_moist_air_density_kg_m3,
            worst_case.atmosphere.cell_gas_density_kg_m3,
        )?,
        ..worst_case
    };

    Ok(RobustEnvelope {
        corner_cases_evaluated: 128,
        design_helium_volume_m3: design_volume,
        worst_required_volume_case: worst_case,
        min_net_support_density_kg_m3: min_density,
        max_gross_mass_at_design_volume_kg: max_gross,
        min_residual_heaviness_at_design_volume_kg: min_residual,
        max_free_lift_at_design_volume_n: max_free_lift,
        max_ground_reaction_at_design_volume_n: max_ground_reaction,
        min_achieved_support_fraction: min_fraction,
        max_achieved_support_fraction: max_fraction,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(x: f64) -> ScalarBounds {
        ScalarBounds { min: x, max: x }
    }

    fn nominal() -> RobustInputBounds {
        RobustInputBounds {
            dry_mass_kg: fixed(100_000.0),
            ambient_pressure_pa: fixed(101_325.0),
            ambient_temperature_k: fixed(288.15),
            relative_humidity: fixed(0.50),
            cell_overpressure_pa: fixed(200.0),
            cell_temperature_k: fixed(288.15),
            helium_mole_fraction: fixed(0.995),
            target_support_fraction: 0.80,
        }
    }

    #[test]
    fn fixed_bounds_reproduce_nominal_support() {
        let r = evaluate_corner_envelope(nominal()).unwrap();
        assert_eq!(r.corner_cases_evaluated, 128);
        assert!((r.min_achieved_support_fraction - 0.8).abs() < 1.0e-12);
        assert!((r.max_achieved_support_fraction - 0.8).abs() < 1.0e-12);
    }

    #[test]
    fn wider_environment_bounds_do_not_reduce_required_design_volume() {
        let narrow = evaluate_corner_envelope(nominal()).unwrap();
        let wide = RobustInputBounds {
            ambient_temperature_k: ScalarBounds { min: 283.15, max: 308.15 },
            relative_humidity: ScalarBounds { min: 0.0, max: 0.95 },
            cell_temperature_k: ScalarBounds { min: 283.15, max: 308.15 },
            ..nominal()
        };
        let result = evaluate_corner_envelope(wide).unwrap();
        assert!(result.design_helium_volume_m3 >= narrow.design_helium_volume_m3);
    }

    #[test]
    fn robust_fixed_volume_reports_free_lift_in_favourable_conditions() {
        let bounds = RobustInputBounds {
            dry_mass_kg: ScalarBounds { min: 95_000.0, max: 105_000.0 },
            ambient_temperature_k: ScalarBounds { min: 278.15, max: 308.15 },
            relative_humidity: ScalarBounds { min: 0.0, max: 0.95 },
            cell_temperature_k: ScalarBounds { min: 278.15, max: 308.15 },
            ..nominal()
        };
        let result = evaluate_corner_envelope(bounds).unwrap();
        assert!(result.max_free_lift_at_design_volume_n > 0.0);
        assert!(result.max_achieved_support_fraction > result.min_achieved_support_fraction);
    }

    #[test]
    fn invalid_ranges_fail_closed() {
        let bounds = RobustInputBounds {
            relative_humidity: ScalarBounds { min: 0.0, max: 1.1 },
            ..nominal()
        };
        assert!(evaluate_corner_envelope(bounds).is_err());
    }

    #[test]
    fn robust_sweep_matches_independent_python_golden_vector() {
        let bounds = RobustInputBounds {
            dry_mass_kg: ScalarBounds { min: 95_000.0, max: 105_000.0 },
            ambient_pressure_pa: ScalarBounds { min: 95_000.0, max: 103_000.0 },
            ambient_temperature_k: ScalarBounds { min: 278.15, max: 308.15 },
            relative_humidity: ScalarBounds { min: 0.10, max: 0.95 },
            cell_overpressure_pa: ScalarBounds { min: 100.0, max: 300.0 },
            cell_temperature_k: ScalarBounds { min: 278.15, max: 308.15 },
            helium_mole_fraction: ScalarBounds { min: 0.98, max: 0.999 },
            target_support_fraction: 0.80,
        };
        let result = evaluate_corner_envelope(bounds).unwrap();
        assert!((result.design_helium_volume_m3 - 97_036.81926303737).abs() < 0.01);
        assert!((result.max_free_lift_at_design_volume_n - 141_360.99645506352).abs() < 0.1);
        assert!((result.max_achieved_support_fraction - 1.1517348420715197).abs() < 1.0e-9);
    }

}
