#![forbid(unsafe_code)]
//! Preliminary NEREID screening equations. Not a flight-control, stability,
//! certification, manufacturing, or vehicle-design tool.

use std::fmt;

pub mod robust;
pub use robust::{evaluate_corner_envelope, RobustEnvelope, RobustInputBounds, ScalarBounds};
pub mod slosh;
pub use slosh::{step_ballonet_slosh_mode, BallonetSloshMode};
pub mod coupled6dof;
pub use coupled6dof::{solve_coupled_6dof_accelerations, BallonetCoupledMode, CoupledAcceleration, MAX_BALLONET_MODES};

const R_UNIVERSAL: f64 = 8.314_462_618;
const M_DRY_AIR: f64 = 0.028_965_46;
const M_WATER: f64 = 0.018_015_28;
const M_HELIUM: f64 = 0.004_002_602;
const G0: f64 = 9.806_65;

#[derive(Debug, Clone, PartialEq)]
pub enum ModelError {
    NonFinite(&'static str),
    NonPositive(&'static str),
    OutOfRange(&'static str),
    NonPhysical(&'static str),
    EmptyMassSet,
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite(name) => write!(f, "{name} must be finite"),
            Self::NonPositive(name) => write!(f, "{name} must be positive"),
            Self::OutOfRange(name) => write!(f, "{name} is outside its supported range"),
            Self::NonPhysical(name) => write!(f, "{name} produces a non-physical result"),
            Self::EmptyMassSet => write!(f, "mass-property set must contain positive total mass"),
        }
    }
}

impl std::error::Error for ModelError {}

fn finite(value: f64, name: &'static str) -> Result<(), ModelError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ModelError::NonFinite(name))
    }
}

fn positive(value: f64, name: &'static str) -> Result<(), ModelError> {
    finite(value, name)?;
    if value > 0.0 {
        Ok(())
    } else {
        Err(ModelError::NonPositive(name))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AtmosphereInput {
    pub ambient_pressure_pa: f64,
    pub ambient_temperature_k: f64,
    pub relative_humidity: f64,
    pub cell_overpressure_pa: f64,
    pub cell_temperature_k: f64,
    /// Helium mole fraction; remaining gas is approximated as dry air.
    pub helium_mole_fraction: f64,
}

impl Default for AtmosphereInput {
    fn default() -> Self {
        Self {
            ambient_pressure_pa: 101_325.0,
            ambient_temperature_k: 288.15,
            relative_humidity: 0.50,
            cell_overpressure_pa: 200.0,
            cell_temperature_k: 288.15,
            helium_mole_fraction: 0.995,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AtmosphereState {
    pub saturation_vapour_pressure_pa: f64,
    pub water_vapour_partial_pressure_pa: f64,
    pub dry_air_density_kg_m3: f64,
    pub water_vapour_density_kg_m3: f64,
    pub ambient_moist_air_density_kg_m3: f64,
    pub cell_pressure_pa: f64,
    pub cell_mixture_molar_mass_kg_mol: f64,
    pub cell_gas_density_kg_m3: f64,
    pub net_support_density_kg_m3: f64,
}

/// Buck saturation-vapour-pressure approximation over liquid water; -20..50 C.
pub fn saturation_vapour_pressure_pa(temperature_k: f64) -> Result<f64, ModelError> {
    positive(temperature_k, "temperature_k")?;
    let celsius = temperature_k - 273.15;
    if !(-20.0..=50.0).contains(&celsius) {
        return Err(ModelError::OutOfRange("Buck equation temperature (-20..50 C)"));
    }
    let exponent = (18.678 - celsius / 234.5) * (celsius / (257.14 + celsius));
    Ok(611.21 * exponent.exp())
}

/// Ideal-gas moist-air and helium/air cell mixture densities.
/// Real-gas effects, stratification, pressure gradients and thermal transients omitted.
pub fn atmosphere(input: AtmosphereInput) -> Result<AtmosphereState, ModelError> {
    positive(input.ambient_pressure_pa, "ambient_pressure_pa")?;
    positive(input.ambient_temperature_k, "ambient_temperature_k")?;
    positive(input.cell_temperature_k, "cell_temperature_k")?;
    finite(input.cell_overpressure_pa, "cell_overpressure_pa")?;
    if input.cell_overpressure_pa < 0.0 {
        return Err(ModelError::OutOfRange("negative cell_overpressure_pa"));
    }
    if !(0.0..=1.0).contains(&input.relative_humidity) {
        return Err(ModelError::OutOfRange("relative_humidity"));
    }
    if !(0.0..=1.0).contains(&input.helium_mole_fraction)
        || input.helium_mole_fraction == 0.0
    {
        return Err(ModelError::OutOfRange("helium_mole_fraction"));
    }

    let p_sat = saturation_vapour_pressure_pa(input.ambient_temperature_k)?;
    let p_vapour = input.relative_humidity * p_sat;
    if p_vapour >= input.ambient_pressure_pa {
        return Err(ModelError::NonPhysical("vapour partial pressure >= ambient pressure"));
    }
    let p_dry = input.ambient_pressure_pa - p_vapour;
    let rho_dry = p_dry * M_DRY_AIR / (R_UNIVERSAL * input.ambient_temperature_k);
    let rho_vapour = p_vapour * M_WATER / (R_UNIVERSAL * input.ambient_temperature_k);
    let rho_air = rho_dry + rho_vapour;

    let p_cell = input.ambient_pressure_pa + input.cell_overpressure_pa;
    let molar_mass = input.helium_mole_fraction * M_HELIUM
        + (1.0 - input.helium_mole_fraction) * M_DRY_AIR;
    let rho_cell = p_cell * molar_mass / (R_UNIVERSAL * input.cell_temperature_k);
    let net_density = rho_air - rho_cell;
    if net_density <= 0.0 {
        return Err(ModelError::NonPhysical("net support density <= 0"));
    }

    Ok(AtmosphereState {
        saturation_vapour_pressure_pa: p_sat,
        water_vapour_partial_pressure_pa: p_vapour,
        dry_air_density_kg_m3: rho_dry,
        water_vapour_density_kg_m3: rho_vapour,
        ambient_moist_air_density_kg_m3: rho_air,
        cell_pressure_pa: p_cell,
        cell_mixture_molar_mass_kg_mol: molar_mass,
        cell_gas_density_kg_m3: rho_cell,
        net_support_density_kg_m3: net_density,
    })
}

/// Required helium volume for a support fraction of dry vehicle mass.
/// A value of 1.0 is neutral static buoyancy in this idealized model.
pub fn required_helium_volume_m3(
    dry_mass_kg: f64,
    support_fraction: f64,
    net_support_density_kg_m3: f64,
) -> Result<f64, ModelError> {
    positive(dry_mass_kg, "dry_mass_kg")?;
    positive(net_support_density_kg_m3, "net_support_density_kg_m3")?;
    finite(support_fraction, "support_fraction")?;
    if !(0.0..=1.5).contains(&support_fraction) {
        return Err(ModelError::OutOfRange("support_fraction (0..1.5)"));
    }
    Ok(support_fraction * dry_mass_kg / net_support_density_kg_m3)
}

#[derive(Debug, Clone, Copy)]
pub struct StaticSupportState {
    pub helium_volume_m3: f64,
    pub ballonet_air_volume_m3: f64,
    pub external_displacement_volume_m3: f64,
    pub gas_mass_kg: f64,
    pub ballonet_air_mass_kg: f64,
    pub gross_mass_kg: f64,
    pub displaced_air_mass_kg: f64,
    pub net_aerostatic_support_kg: f64,
    pub support_fraction_of_dry_mass: f64,
    /// Positive = residual weight; negative = a free-lift tendency.
    pub residual_heaviness_kg: f64,
    pub ground_reaction_n: f64,
    pub free_lift_n: f64,
}

/// Ballonet-aware static support screen.
///
/// The simplified envelope is assumed to be filled by helium plus ballonet air.
/// Ballonet air mass is included in gross mass. If its density equals ambient
/// density, its mass cancels its contribution to displaced-air mass in the
/// net-support calculation, although its volume and inertia still matter.
/// Slosh, pressure-control dynamics, structural displacement and cell geometry
/// are not modelled here.
pub fn static_support_state_with_ballonets(
    dry_mass_kg: f64,
    helium_volume_m3: f64,
    ballonet_air_volume_m3: f64,
    ambient_density_kg_m3: f64,
    cell_density_kg_m3: f64,
    ballonet_air_density_kg_m3: f64,
) -> Result<StaticSupportState, ModelError> {
    positive(dry_mass_kg, "dry_mass_kg")?;
    positive(helium_volume_m3, "helium_volume_m3")?;
    finite(ballonet_air_volume_m3, "ballonet_air_volume_m3")?;
    if ballonet_air_volume_m3 < 0.0 {
        return Err(ModelError::OutOfRange("negative ballonet_air_volume_m3"));
    }
    positive(ambient_density_kg_m3, "ambient_density_kg_m3")?;
    positive(cell_density_kg_m3, "cell_density_kg_m3")?;
    positive(ballonet_air_density_kg_m3, "ballonet_air_density_kg_m3")?;

    let external_volume = helium_volume_m3 + ballonet_air_volume_m3;
    finite(external_volume, "external_displacement_volume_m3")?;
    let gas_mass = cell_density_kg_m3 * helium_volume_m3;
    let ballonet_mass = ballonet_air_density_kg_m3 * ballonet_air_volume_m3;
    let gross_mass = dry_mass_kg + gas_mass + ballonet_mass;
    let displaced_air = ambient_density_kg_m3 * external_volume;
    let net_support = displaced_air - gas_mass - ballonet_mass;
    let support_fraction = net_support / dry_mass_kg;
    let residual = dry_mass_kg - net_support;
    let ground_reaction = residual.max(0.0) * G0;
    let free_lift = (-residual).max(0.0) * G0;
    finite(gas_mass, "helium gas mass")?;
    finite(ballonet_mass, "ballonet air mass")?;
    finite(gross_mass, "gross mass")?;
    finite(displaced_air, "displaced air mass")?;
    finite(net_support, "net static support")?;
    finite(support_fraction, "support fraction")?;
    finite(residual, "residual heaviness")?;
    finite(ground_reaction, "ground reaction")?;
    finite(free_lift, "free lift")?;

    Ok(StaticSupportState {
        helium_volume_m3,
        ballonet_air_volume_m3,
        external_displacement_volume_m3: external_volume,
        gas_mass_kg: gas_mass,
        ballonet_air_mass_kg: ballonet_mass,
        gross_mass_kg: gross_mass,
        displaced_air_mass_kg: displaced_air,
        net_aerostatic_support_kg: net_support,
        support_fraction_of_dry_mass: support_fraction,
        residual_heaviness_kg: residual,
        ground_reaction_n: ground_reaction,
        free_lift_n: free_lift,
    })
}

/// Helium-only special case retained for simple screening and backward compatibility.
pub fn static_support_state(
    dry_mass_kg: f64,
    helium_volume_m3: f64,
    ambient_density_kg_m3: f64,
    cell_density_kg_m3: f64,
) -> Result<StaticSupportState, ModelError> {
    static_support_state_with_ballonets(
        dry_mass_kg,
        helium_volume_m3,
        0.0,
        ambient_density_kg_m3,
        cell_density_kg_m3,
        ambient_density_kg_m3,
    )
}

#[derive(Debug, Clone, Copy)]
pub struct ProlateSpheroid {
    pub internal_gas_volume_m3: f64,
    pub envelope_volume_m3: f64,
    pub length_m: f64,
    pub diameter_m: f64,
    pub surface_area_m2: f64,
}

/// Prolate-spheroid geometry proxy; not a loft, aero model, or structure.
pub fn prolate_spheroid_from_gas_volume(
    gas_volume_m3: f64,
    volume_utilization: f64,
    length_to_diameter: f64,
) -> Result<ProlateSpheroid, ModelError> {
    positive(gas_volume_m3, "gas_volume_m3")?;
    finite(volume_utilization, "volume_utilization")?;
    finite(length_to_diameter, "length_to_diameter")?;
    if !(0.0 < volume_utilization && volume_utilization <= 1.0) {
        return Err(ModelError::OutOfRange("volume_utilization (0,1]"));
    }
    if length_to_diameter < 1.0 {
        return Err(ModelError::OutOfRange("length_to_diameter >= 1"));
    }
    let envelope_volume = gas_volume_m3 / volume_utilization;
    let diameter = (6.0 * envelope_volume
        / (std::f64::consts::PI * length_to_diameter)).cbrt();
    let length = length_to_diameter * diameter;
    let semi_major = 0.5 * length;
    let semi_minor = 0.5 * diameter;
    let eccentricity = (1.0 - semi_minor.powi(2) / semi_major.powi(2)).sqrt();
    let surface_area = if eccentricity < 1.0e-12 {
        4.0 * std::f64::consts::PI * semi_major.powi(2)
    } else {
        2.0 * std::f64::consts::PI * semi_minor.powi(2)
            * (1.0 + (semi_major / (semi_minor * eccentricity)) * eccentricity.asin())
    };
    Ok(ProlateSpheroid {
        internal_gas_volume_m3: gas_volume_m3,
        envelope_volume_m3: envelope_volume,
        length_m: length,
        diameter_m: diameter,
        surface_area_m2: surface_area,
    })
}

/// First-order reference area for L = 0.5*rho*V^2*CL*S.
/// This is not a wing-area prediction and ignores body lift/drag interactions.
pub fn aerodynamic_reference_area_m2(
    residual_heaviness_kg: f64,
    ambient_density_kg_m3: f64,
    speed_m_s: f64,
    lift_coefficient: f64,
) -> Result<f64, ModelError> {
    finite(residual_heaviness_kg, "residual_heaviness_kg")?;
    positive(ambient_density_kg_m3, "ambient_density_kg_m3")?;
    positive(speed_m_s, "speed_m_s")?;
    positive(lift_coefficient, "lift_coefficient")?;
    if residual_heaviness_kg <= 0.0 {
        return Ok(0.0);
    }
    Ok(residual_heaviness_kg * G0
        / (0.5 * ambient_density_kg_m3 * speed_m_s.powi(2) * lift_coefficient))
}

#[derive(Debug, Clone, Copy)]
pub struct MassElement {
    pub mass_kg: f64,
    pub position_m: [f64; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct MassProperties {
    pub total_mass_kg: f64,
    pub center_of_gravity_m: [f64; 3],
    pub inertia_kg_m2: [[f64; 3]; 3],
}

/// Point-mass CG and inertia about CG. Add component intrinsic inertia,
/// flexibility, liquid slosh and distributed structure separately.
pub fn mass_properties(elements: &[MassElement]) -> Result<MassProperties, ModelError> {
    if elements.is_empty() {
        return Err(ModelError::EmptyMassSet);
    }
    let mut total = 0.0;
    let mut first_moment = [0.0; 3];
    for element in elements {
        finite(element.mass_kg, "element mass")?;
        if element.mass_kg < 0.0 {
            return Err(ModelError::OutOfRange("negative element mass"));
        }
        for axis in 0..3 {
            finite(element.position_m[axis], "element position")?;
        }
        total += element.mass_kg;
        for axis in 0..3 {
            first_moment[axis] += element.mass_kg * element.position_m[axis];
        }
        finite(total, "mass-property total mass")?;
        for axis in 0..3 {
            finite(first_moment[axis], "mass-property first moment")?;
        }
    }
    if !total.is_finite() || total <= 0.0 {
        return Err(ModelError::EmptyMassSet);
    }
    let cg = [
        first_moment[0] / total,
        first_moment[1] / total,
        first_moment[2] / total,
    ];
    for coordinate in cg {
        finite(coordinate, "mass-property centre of gravity")?;
    }
    let mut inertia = [[0.0; 3]; 3];
    for element in elements {
        let d = [
            element.position_m[0] - cg[0],
            element.position_m[1] - cg[1],
            element.position_m[2] - cg[2],
        ];
        let m = element.mass_kg;
        inertia[0][0] += m * (d[1].powi(2) + d[2].powi(2));
        inertia[1][1] += m * (d[0].powi(2) + d[2].powi(2));
        inertia[2][2] += m * (d[0].powi(2) + d[1].powi(2));
        inertia[0][1] -= m * d[0] * d[1];
        inertia[1][0] -= m * d[0] * d[1];
        inertia[0][2] -= m * d[0] * d[2];
        inertia[2][0] -= m * d[0] * d[2];
        inertia[1][2] -= m * d[1] * d[2];
        inertia[2][1] -= m * d[1] * d[2];
    }
    for row in &inertia {
        for value in row {
            finite(*value, "mass-property inertia tensor")?;
        }
    }
    Ok(MassProperties {
        total_mass_kg: total,
        center_of_gravity_m: cg,
        inertia_kg_m2: inertia,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual:.12}, expected {expected:.12}, tolerance {tolerance}"
        );
    }

    #[test]
    fn reference_atmosphere_matches_independent_screening_values() {
        let state = atmosphere(AtmosphereInput::default()).unwrap();
        approx(state.ambient_moist_air_density_kg_m3, 1.221126, 2.0e-5);
        approx(state.cell_gas_density_kg_m3, 0.1749035, 2.0e-6);
        approx(state.net_support_density_kg_m3, 1.046223, 2.0e-5);
    }

    #[test]
    fn humidity_reduces_ambient_density_at_fixed_pressure_and_temperature() {
        let dry = atmosphere(AtmosphereInput { relative_humidity: 0.0, ..AtmosphereInput::default() }).unwrap();
        let humid = atmosphere(AtmosphereInput { relative_humidity: 0.9, ..AtmosphereInput::default() }).unwrap();
        assert!(humid.ambient_moist_air_density_kg_m3 < dry.ambient_moist_air_density_kg_m3);
        assert!(humid.net_support_density_kg_m3 < dry.net_support_density_kg_m3);
    }

    #[test]
    fn cell_overpressure_reduces_net_support_density() {
        let standard = atmosphere(AtmosphereInput::default()).unwrap();
        let higher = atmosphere(AtmosphereInput { cell_overpressure_pa: 500.0, ..AtmosphereInput::default() }).unwrap();
        assert!(higher.cell_gas_density_kg_m3 > standard.cell_gas_density_kg_m3);
        assert!(higher.net_support_density_kg_m3 < standard.net_support_density_kg_m3);
    }

    #[test]
    fn lower_helium_purity_reduces_net_support_density() {
        let pure = atmosphere(AtmosphereInput { helium_mole_fraction: 1.0, ..AtmosphereInput::default() }).unwrap();
        let impure = atmosphere(AtmosphereInput { helium_mole_fraction: 0.98, ..AtmosphereInput::default() }).unwrap();
        assert!(impure.cell_gas_density_kg_m3 > pure.cell_gas_density_kg_m3);
        assert!(impure.net_support_density_kg_m3 < pure.net_support_density_kg_m3);
    }

    #[test]
    fn support_fraction_uses_dry_mass_and_does_not_double_count_gas() {
        let a = atmosphere(AtmosphereInput::default()).unwrap();
        let volume = required_helium_volume_m3(100_000.0, 0.8, a.net_support_density_kg_m3).unwrap();
        let state = static_support_state(100_000.0, volume, a.ambient_moist_air_density_kg_m3, a.cell_gas_density_kg_m3).unwrap();
        approx(state.support_fraction_of_dry_mass, 0.8, 1.0e-12);
        approx(state.residual_heaviness_kg, 20_000.0, 1.0e-7);
        approx(state.gross_mass_kg, 100_000.0 + state.gas_mass_kg, 1.0e-9);
    }

    #[test]
    fn unity_support_is_neutral_static_buoyancy() {
        let a = atmosphere(AtmosphereInput::default()).unwrap();
        let volume = required_helium_volume_m3(100_000.0, 1.0, a.net_support_density_kg_m3).unwrap();
        let state = static_support_state(100_000.0, volume, a.ambient_moist_air_density_kg_m3, a.cell_gas_density_kg_m3).unwrap();
        approx(state.residual_heaviness_kg, 0.0, 1.0e-8);
    }

    #[test]
    fn over_support_is_reported_as_free_lift() {
        let a = atmosphere(AtmosphereInput::default()).unwrap();
        let volume = required_helium_volume_m3(100_000.0, 1.1, a.net_support_density_kg_m3).unwrap();
        let state = static_support_state(100_000.0, volume, a.ambient_moist_air_density_kg_m3, a.cell_gas_density_kg_m3).unwrap();
        assert!(state.free_lift_n > 0.0);
        approx(state.ground_reaction_n, 0.0, 1.0e-12);
    }

    #[test]
    fn spheroid_volume_is_reconstructed() {
        let shape = prolate_spheroid_from_gas_volume(80_000.0, 0.9, 5.0).unwrap();
        let reconstructed = std::f64::consts::PI / 6.0 * shape.length_m * shape.diameter_m.powi(2);
        approx(reconstructed, shape.envelope_volume_m3, 1.0e-7);
    }

    #[test]
    fn spherical_limit_is_finite() {
        let shape = prolate_spheroid_from_gas_volume(1_000.0, 1.0, 1.0).unwrap();
        assert!(shape.surface_area_m2.is_finite());
    }

    #[test]
    fn aerodynamic_area_scales_with_inverse_speed_squared() {
        let a40 = aerodynamic_reference_area_m2(20_000.0, 1.2, 40.0, 0.8).unwrap();
        let a80 = aerodynamic_reference_area_m2(20_000.0, 1.2, 80.0, 0.8).unwrap();
        approx(a40 / a80, 4.0, 1.0e-12);
    }

    #[test]
    fn three_dimensional_cg_and_inertia_are_calculated() {
        let items = [
            MassElement { mass_kg: 1.0, position_m: [0.0, 0.0, 0.0] },
            MassElement { mass_kg: 3.0, position_m: [2.0, 0.0, 0.0] },
        ];
        let p = mass_properties(&items).unwrap();
        approx(p.total_mass_kg, 4.0, 1.0e-12);
        approx(p.center_of_gravity_m[0], 1.5, 1.0e-12);
        approx(p.inertia_kg_m2[1][1], 3.0, 1.0e-12);
    }

    #[test]
    fn point_mass_inertia_is_translation_invariant() {
        let base = [
            MassElement { mass_kg: 2.0, position_m: [-1.0, 0.0, 0.0] },
            MassElement { mass_kg: 2.0, position_m: [1.0, 0.0, 0.0] },
        ];
        let shifted = [
            MassElement { mass_kg: 2.0, position_m: [9.0, 3.0, -4.0] },
            MassElement { mass_kg: 2.0, position_m: [11.0, 3.0, -4.0] },
        ];
        let a = mass_properties(&base).unwrap();
        let b = mass_properties(&shifted).unwrap();
        approx(a.inertia_kg_m2[1][1], b.inertia_kg_m2[1][1], 1.0e-12);
        approx(a.inertia_kg_m2[2][2], b.inertia_kg_m2[2][2], 1.0e-12);
    }

    #[test]
    fn invalid_weather_and_gas_inputs_fail_closed() {
        assert!(atmosphere(AtmosphereInput { relative_humidity: 1.2, ..AtmosphereInput::default() }).is_err());
        assert!(atmosphere(AtmosphereInput { cell_overpressure_pa: -1.0, ..AtmosphereInput::default() }).is_err());
        assert!(atmosphere(AtmosphereInput { helium_mole_fraction: 0.0, ..AtmosphereInput::default() }).is_err());
        assert!(atmosphere(AtmosphereInput { ambient_pressure_pa: f64::NAN, ..AtmosphereInput::default() }).is_err());
    }

    #[test]
    fn invalid_support_and_geometry_fail_closed() {
        assert!(required_helium_volume_m3(100_000.0, -0.1, 1.0).is_err());
        assert!(required_helium_volume_m3(100_000.0, 0.8, -1.0).is_err());
        assert!(prolate_spheroid_from_gas_volume(1_000.0, 0.0, 5.0).is_err());
        assert!(prolate_spheroid_from_gas_volume(1_000.0, 0.9, 0.5).is_err());
    }

    #[test]
    fn negative_zero_and_empty_mass_sets_fail_closed() {
        assert!(mass_properties(&[]).is_err());
        assert!(mass_properties(&[MassElement { mass_kg: -1.0, position_m: [0.0; 3] }]).is_err());
        assert!(mass_properties(&[MassElement { mass_kg: 0.0, position_m: [0.0; 3] }]).is_err());
    }

    #[test]
    fn ambient_density_ballonet_air_adds_gross_mass_but_cancels_in_net_support() {
        let ambient = 1.20;
        let cell = 0.18;
        let base = static_support_state(100_000.0, 80_000.0, ambient, cell).unwrap();
        let with_ballonet = static_support_state_with_ballonets(
            100_000.0, 80_000.0, 5_000.0, ambient, cell, ambient,
        ).unwrap();
        approx(with_ballonet.net_aerostatic_support_kg, base.net_aerostatic_support_kg, 1.0e-8);
        approx(with_ballonet.gross_mass_kg - base.gross_mass_kg, ambient * 5_000.0, 1.0e-8);
        approx(with_ballonet.external_displacement_volume_m3, 85_000.0, 1.0e-12);
        approx(with_ballonet.ballonet_air_mass_kg, ambient * 5_000.0, 1.0e-12);
    }

    #[test]
    fn denser_ballonet_air_reduces_net_support_and_increases_residual_heaviness() {
        let ambient = 1.20;
        let cell = 0.18;
        let neutral = static_support_state_with_ballonets(
            100_000.0, 80_000.0, 5_000.0, ambient, cell, ambient,
        ).unwrap();
        let denser = static_support_state_with_ballonets(
            100_000.0, 80_000.0, 5_000.0, ambient, cell, 1.25,
        ).unwrap();
        assert!(denser.net_aerostatic_support_kg < neutral.net_aerostatic_support_kg);
        assert!(denser.residual_heaviness_kg > neutral.residual_heaviness_kg);
    }

    #[test]
    fn invalid_ballonet_volume_or_density_fails_closed() {
        assert!(static_support_state_with_ballonets(
            100_000.0, 80_000.0, -1.0, 1.2, 0.18, 1.2,
        ).is_err());
        assert!(static_support_state_with_ballonets(
            100_000.0, 80_000.0, 1_000.0, 1.2, 0.18, 0.0,
        ).is_err());
    }

    #[test]
    fn ballonet_overflow_fails_closed() {
        assert!(static_support_state_with_ballonets(
            100_000.0, 80_000.0, f64::MAX, 1.2, 0.18, 1.2,
        ).is_err());
    }

    #[test]
    fn mass_property_overflow_fails_closed() {
        let items = [
            MassElement { mass_kg: 1.0e308, position_m: [0.0, 0.0, 0.0] },
            MassElement { mass_kg: 1.0e308, position_m: [0.0, 0.0, 0.0] },
        ];
        assert!(mass_properties(&items).is_err());
    }
}
