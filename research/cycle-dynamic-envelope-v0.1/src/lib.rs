// Copyright (C) 2026 Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Analytic screening primitives for cargo-cycle longitudinal load and braking.
//!
//! This crate is a transparent reference oracle, not a multibody simulator or
//! a product safety qualification. Positive road grade means downhill.
//! Deceleration is the positive magnitude of net vehicle deceleration along
//! the road plane. Longitudinal CG position is measured forward from the rear
//! contact patch; CG height is measured normal to the road plane.
//!
//! The model assumes a rigid planar vehicle, quasi-static pitch equilibrium,
//! constant net deceleration, no suspension geometry effects, no tire load
//! sensitivity, no transient brake dynamics, and no lateral/steering dynamics.
//! It deliberately exposes negative axle normal loads instead of hiding wheel
//! lift by clamping the reported result.

use std::error::Error;
use std::f64::consts::FRAC_PI_2;
use std::fmt;

pub const STANDARD_GRAVITY_MPS2: f64 = 9.806_65;
const FORCE_EPSILON_N: f64 = 1.0e-9;

/// Errors caused by invalid or unsupported input values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    EmptyMassPoints,
    ZeroMassPoint,
    IntegerOverflow,
    NonFinite(&'static str),
    NotPositive(&'static str),
    Negative(&'static str),
    FractionOutOfRange(&'static str),
    InvalidGeometry(&'static str),
    ZeroAttempts,
    CompletedExceedsAttempts,
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyMassPoints => write!(f, "mass point set is empty"),
            Self::ZeroMassPoint => write!(f, "mass point has zero mass"),
            Self::IntegerOverflow => write!(f, "integer accumulation overflow"),
            Self::NonFinite(field) => write!(f, "{field} must be finite"),
            Self::NotPositive(field) => write!(f, "{field} must be greater than zero"),
            Self::Negative(field) => write!(f, "{field} must be non-negative"),
            Self::FractionOutOfRange(field) => {
                write!(f, "{field} must be in the inclusive interval [0, 1]")
            }
            Self::InvalidGeometry(field) => write!(f, "invalid geometry: {field}"),
            Self::ZeroAttempts => write!(f, "attempted task count must be greater than zero"),
            Self::CompletedExceedsAttempts => {
                write!(f, "completed task count cannot exceed attempted task count")
            }
        }
    }
}

impl Error for ModelError {}

fn finite(value: f64, field: &'static str) -> Result<(), ModelError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ModelError::NonFinite(field))
    }
}

fn positive(value: f64, field: &'static str) -> Result<(), ModelError> {
    finite(value, field)?;
    if value > 0.0 {
        Ok(())
    } else {
        Err(ModelError::NotPositive(field))
    }
}

fn non_negative(value: f64, field: &'static str) -> Result<(), ModelError> {
    finite(value, field)?;
    if value >= 0.0 {
        Ok(())
    } else {
        Err(ModelError::Negative(field))
    }
}

fn unit_fraction(value: f64, field: &'static str) -> Result<(), ModelError> {
    finite(value, field)?;
    if (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(ModelError::FractionOutOfRange(field))
    }
}

/// An exact integer mass point for deterministic load-map accumulation.
///
/// Longitudinal coordinates may be negative or beyond the wheelbase so that
/// overhang placements are represented rather than silently clipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MassPoint {
    pub mass_g: u64,
    pub x_from_rear_mm: i64,
    pub height_above_road_mm: u32,
}

/// Result of integer mass-point aggregation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassCentroid {
    pub total_mass_g: u128,
    pub total_mass_kg: f64,
    pub x_from_rear_m: f64,
    pub height_above_road_m: f64,
}

/// Aggregate integer mass and first moments before converting to SI units.
///
/// Integer accumulation makes the result invariant to input ordering, subject
/// to explicit overflow rejection. A mass point is not proof of a measured
/// mass or coordinate; source and calibration evidence belong to the caller.
pub fn mass_centroid(points: &[MassPoint]) -> Result<MassCentroid, ModelError> {
    if points.is_empty() {
        return Err(ModelError::EmptyMassPoints);
    }

    let mut total_mass_g: u128 = 0;
    let mut x_moment_g_mm: i128 = 0;
    let mut height_moment_g_mm: u128 = 0;

    for point in points {
        if point.mass_g == 0 {
            return Err(ModelError::ZeroMassPoint);
        }

        let mass_g_u128 = u128::from(point.mass_g);
        total_mass_g = total_mass_g
            .checked_add(mass_g_u128)
            .ok_or(ModelError::IntegerOverflow)?;

        let x_term = i128::from(point.mass_g)
            .checked_mul(i128::from(point.x_from_rear_mm))
            .ok_or(ModelError::IntegerOverflow)?;
        x_moment_g_mm = x_moment_g_mm
            .checked_add(x_term)
            .ok_or(ModelError::IntegerOverflow)?;

        let height_term = mass_g_u128
            .checked_mul(u128::from(point.height_above_road_mm))
            .ok_or(ModelError::IntegerOverflow)?;
        height_moment_g_mm = height_moment_g_mm
            .checked_add(height_term)
            .ok_or(ModelError::IntegerOverflow)?;
    }

    let total_mass_as_f64 = total_mass_g as f64;
    let x_from_rear_m = (x_moment_g_mm as f64 / total_mass_as_f64) / 1_000.0;
    let height_above_road_m = (height_moment_g_mm as f64 / total_mass_as_f64) / 1_000.0;
    let total_mass_kg = total_mass_as_f64 / 1_000.0;

    finite(total_mass_kg, "total_mass_kg")?;
    finite(x_from_rear_m, "x_from_rear_m")?;
    finite(height_above_road_m, "height_above_road_m")?;

    Ok(MassCentroid {
        total_mass_g,
        total_mass_kg,
        x_from_rear_m,
        height_above_road_m,
    })
}

/// Inputs for an MGVW and component-rating payload screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PayloadBudgetInput {
    pub max_gross_vehicle_mass_kg: f64,
    /// Ready-to-ride mass, including the installed battery.
    pub ready_vehicle_mass_kg: f64,
    pub rider_mass_kg: f64,
    pub passenger_mass_kg: f64,
    pub accessory_mass_kg: f64,
    /// Applicable carrier/rack/container rating for this specific placement.
    pub component_payload_limit_kg: f64,
}

/// Payload headroom with gross-mass and component limits kept separate.
///
/// A negative MGVW headroom means the declared non-cargo configuration already
/// exceeds the gross rating. It is intentionally not clamped to zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PayloadBudget {
    pub non_cargo_mass_kg: f64,
    pub gross_mass_headroom_kg: f64,
    pub component_payload_limit_kg: f64,
    pub maximum_payload_allowance_kg: f64,
    pub gross_limit_compliant_before_cargo: bool,
}

pub fn payload_budget(input: PayloadBudgetInput) -> Result<PayloadBudget, ModelError> {
    positive(input.max_gross_vehicle_mass_kg, "max_gross_vehicle_mass_kg")?;
    for (value, field) in [
        (input.ready_vehicle_mass_kg, "ready_vehicle_mass_kg"),
        (input.rider_mass_kg, "rider_mass_kg"),
        (input.passenger_mass_kg, "passenger_mass_kg"),
        (input.accessory_mass_kg, "accessory_mass_kg"),
        (
            input.component_payload_limit_kg,
            "component_payload_limit_kg",
        ),
    ] {
        non_negative(value, field)?;
    }

    let non_cargo_mass_kg = input.ready_vehicle_mass_kg
        + input.rider_mass_kg
        + input.passenger_mass_kg
        + input.accessory_mass_kg;
    finite(non_cargo_mass_kg, "non_cargo_mass_kg")?;

    let gross_mass_headroom_kg = input.max_gross_vehicle_mass_kg - non_cargo_mass_kg;
    let maximum_payload_allowance_kg = gross_mass_headroom_kg.min(input.component_payload_limit_kg);

    Ok(PayloadBudget {
        non_cargo_mass_kg,
        gross_mass_headroom_kg,
        component_payload_limit_kg: input.component_payload_limit_kg,
        maximum_payload_allowance_kg,
        gross_limit_compliant_before_cargo: gross_mass_headroom_kg >= 0.0,
    })
}

/// Longitudinal geometry for a two-contact-patch single-track screening model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxleGeometry {
    pub wheelbase_m: f64,
    /// CG coordinate measured forward from the rear contact patch.
    pub cg_x_from_rear_m: f64,
    /// CG height measured normal to the road plane.
    pub cg_height_m: f64,
}

/// Calculated front/rear road-normal forces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxleNormalLoads {
    pub total_normal_force_n: f64,
    pub front_normal_force_n: f64,
    pub rear_normal_force_n: f64,
    pub front_contact_retained: bool,
    pub rear_contact_retained: bool,
    /// None when CG height is zero; otherwise threshold for rear normal force
    /// reaching zero under this geometry and road grade.
    pub rear_lift_deceleration_limit_mps2: Option<f64>,
}

/// Quasi-static longitudinal axle-load screen.
///
/// Road grade is positive downhill. The model includes the gravity component
/// normal/parallel to the road and longitudinal load transfer m*a*h/L. It does
/// not model suspension kinematics, pitch transients, tire load sensitivity,
/// wheel hop, braking transients or lateral dynamics.
pub fn axle_normal_loads(
    total_mass_kg: f64,
    geometry: AxleGeometry,
    grade_angle_rad: f64,
    net_deceleration_mps2: f64,
) -> Result<AxleNormalLoads, ModelError> {
    positive(total_mass_kg, "total_mass_kg")?;
    positive(geometry.wheelbase_m, "wheelbase_m")?;
    non_negative(geometry.cg_height_m, "cg_height_m")?;
    finite(geometry.cg_x_from_rear_m, "cg_x_from_rear_m")?;
    finite(grade_angle_rad, "grade_angle_rad")?;
    non_negative(net_deceleration_mps2, "net_deceleration_mps2")?;

    if grade_angle_rad.abs() >= FRAC_PI_2 {
        return Err(ModelError::InvalidGeometry(
            "grade angle must have positive road-normal cosine",
        ));
    }

    let cos_grade = grade_angle_rad.cos();
    let sin_grade = grade_angle_rad.sin();
    let wheelbase = geometry.wheelbase_m;
    let cg_height = geometry.cg_height_m;
    let cg_x = geometry.cg_x_from_rear_m;

    let total_normal_force_n = total_mass_kg * STANDARD_GRAVITY_MPS2 * cos_grade;
    let front_normal_force_n =
        total_mass_kg * STANDARD_GRAVITY_MPS2 * (cg_x * cos_grade + cg_height * sin_grade)
            / wheelbase
            + total_mass_kg * net_deceleration_mps2 * cg_height / wheelbase;
    let rear_normal_force_n = total_normal_force_n - front_normal_force_n;

    let rear_lift_deceleration_limit_mps2 = if cg_height > 0.0 {
        Some(STANDARD_GRAVITY_MPS2 * ((wheelbase - cg_x) * cos_grade / cg_height - sin_grade))
    } else {
        None
    };

    finite(total_normal_force_n, "total_normal_force_n")?;
    finite(front_normal_force_n, "front_normal_force_n")?;
    finite(rear_normal_force_n, "rear_normal_force_n")?;

    Ok(AxleNormalLoads {
        total_normal_force_n,
        front_normal_force_n,
        rear_normal_force_n,
        front_contact_retained: front_normal_force_n > 0.0,
        rear_contact_retained: rear_normal_force_n > 0.0,
        rear_lift_deceleration_limit_mps2,
    })
}

/// Inputs for an axle-specific braking feasibility screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrakingCase {
    pub total_mass_kg: f64,
    pub geometry: AxleGeometry,
    /// Positive is downhill; negative is uphill.
    pub grade_angle_rad: f64,
    /// Positive magnitude of net deceleration along the road plane.
    pub net_deceleration_mps2: f64,
    /// Fraction of total required tire braking force assigned to the front axle.
    pub front_brake_share: f64,
    pub front_tire_friction_coefficient: f64,
    pub rear_tire_friction_coefficient: f64,
    pub initial_speed_mps: f64,
    pub rider_reaction_time_s: f64,
}

/// Result of the simplified braking screen.
///
/// The stopping distance is kinematic for the requested net deceleration. It
/// is not an observed stopping distance and is not physically achievable when
/// the axle-specific friction feasibility result is false.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrakingScreen {
    pub axle_loads: AxleNormalLoads,
    pub required_total_tire_brake_force_n: f64,
    pub requested_front_brake_force_n: f64,
    pub requested_rear_brake_force_n: f64,
    pub front_friction_capacity_n: f64,
    pub rear_friction_capacity_n: f64,
    pub front_force_margin_n: f64,
    pub rear_force_margin_n: f64,
    pub friction_feasible: bool,
    pub reaction_distance_m: f64,
    pub kinematic_braking_distance_m: f64,
    pub kinematic_total_stopping_distance_m: f64,
}

/// Evaluate a requested deceleration and declared front/rear brake-force split.
///
/// Required tire braking force is m*(a + g*sin(grade)) for the positive-downhill
/// convention. Axle capacities use mu*max(normal_load, 0), while the original
/// possibly-negative normal load remains visible in axle_loads.
pub fn braking_screen(case: BrakingCase) -> Result<BrakingScreen, ModelError> {
    positive(case.total_mass_kg, "total_mass_kg")?;
    positive(case.net_deceleration_mps2, "net_deceleration_mps2")?;
    unit_fraction(case.front_brake_share, "front_brake_share")?;
    non_negative(
        case.front_tire_friction_coefficient,
        "front_tire_friction_coefficient",
    )?;
    non_negative(
        case.rear_tire_friction_coefficient,
        "rear_tire_friction_coefficient",
    )?;
    non_negative(case.initial_speed_mps, "initial_speed_mps")?;
    non_negative(case.rider_reaction_time_s, "rider_reaction_time_s")?;

    let axle_loads = axle_normal_loads(
        case.total_mass_kg,
        case.geometry,
        case.grade_angle_rad,
        case.net_deceleration_mps2,
    )?;

    let grade_gravity_mps2 = STANDARD_GRAVITY_MPS2 * case.grade_angle_rad.sin();
    let required_deceleration_from_brakes =
        (case.net_deceleration_mps2 + grade_gravity_mps2).max(0.0);
    let required_total_tire_brake_force_n = case.total_mass_kg * required_deceleration_from_brakes;
    let requested_front_brake_force_n = required_total_tire_brake_force_n * case.front_brake_share;
    let requested_rear_brake_force_n =
        required_total_tire_brake_force_n - requested_front_brake_force_n;

    let front_friction_capacity_n =
        case.front_tire_friction_coefficient * axle_loads.front_normal_force_n.max(0.0);
    let rear_friction_capacity_n =
        case.rear_tire_friction_coefficient * axle_loads.rear_normal_force_n.max(0.0);
    let front_force_margin_n = front_friction_capacity_n - requested_front_brake_force_n;
    let rear_force_margin_n = rear_friction_capacity_n - requested_rear_brake_force_n;

    let friction_feasible = axle_loads.front_contact_retained
        && axle_loads.rear_contact_retained
        && front_force_margin_n >= -FORCE_EPSILON_N
        && rear_force_margin_n >= -FORCE_EPSILON_N;

    let reaction_distance_m = case.initial_speed_mps * case.rider_reaction_time_s;
    let kinematic_braking_distance_m =
        case.initial_speed_mps.powi(2) / (2.0 * case.net_deceleration_mps2);
    let kinematic_total_stopping_distance_m = reaction_distance_m + kinematic_braking_distance_m;

    Ok(BrakingScreen {
        axle_loads,
        required_total_tire_brake_force_n,
        requested_front_brake_force_n,
        requested_rear_brake_force_n,
        front_friction_capacity_n,
        rear_friction_capacity_n,
        front_force_margin_n,
        rear_force_margin_n,
        friction_feasible,
        reaction_distance_m,
        kinematic_braking_distance_m,
        kinematic_total_stopping_distance_m,
    })
}

/// Braking conditions independent of the vehicle's measured mass-point layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrakingParameters {
    pub grade_angle_rad: f64,
    pub net_deceleration_mps2: f64,
    pub front_brake_share: f64,
    pub front_tire_friction_coefficient: f64,
    pub rear_tire_friction_coefficient: f64,
    pub initial_speed_mps: f64,
    pub rider_reaction_time_s: f64,
}

/// Result connecting an exact mass-point load map to the braking screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassLoadedBrakingScreen {
    pub centroid: MassCentroid,
    pub braking: BrakingScreen,
}

/// Evaluate braking directly from a declared point-mass layout.
///
/// This prevents callers from calculating mass and CG from one load map while
/// accidentally supplying braking geometry from another. A separate call is
/// required for every materially different route-segment load state.
pub fn braking_screen_from_mass_points(
    points: &[MassPoint],
    wheelbase_m: f64,
    parameters: BrakingParameters,
) -> Result<MassLoadedBrakingScreen, ModelError> {
    let centroid = mass_centroid(points)?;
    let braking = braking_screen(BrakingCase {
        total_mass_kg: centroid.total_mass_kg,
        geometry: AxleGeometry {
            wheelbase_m,
            cg_x_from_rear_m: centroid.x_from_rear_m,
            cg_height_m: centroid.height_above_road_m,
        },
        grade_angle_rad: parameters.grade_angle_rad,
        net_deceleration_mps2: parameters.net_deceleration_mps2,
        front_brake_share: parameters.front_brake_share,
        front_tire_friction_coefficient: parameters.front_tire_friction_coefficient,
        rear_tire_friction_coefficient: parameters.rear_tire_friction_coefficient,
        initial_speed_mps: parameters.initial_speed_mps,
        rider_reaction_time_s: parameters.rider_reaction_time_s,
    })?;

    Ok(MassLoadedBrakingScreen { centroid, braking })
}

/// Inputs for a declared downhill potential-energy allocation scenario.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DescentEnergyInput {
    pub total_mass_kg: f64,
    pub vertical_drop_m: f64,
    /// Share of gravitational potential energy assumed dissipated outside the
    /// brakes (e.g. aerodynamic and rolling losses). Must be evidenced or
    /// explicitly labelled an assumption.
    pub non_braking_dissipation_fraction: f64,
    /// Share of brake work assumed recoverable electrically. This does not
    /// model battery acceptance power, SOC headroom, thermal limits or losses.
    pub regenerative_capture_fraction_of_brake_work: f64,
}

/// Potential-energy and brake-work allocation for a declared descent scenario.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DescentEnergyBudget {
    pub gravitational_potential_energy_j: f64,
    pub non_braking_dissipation_j: f64,
    pub brake_work_j: f64,
    pub regenerative_energy_j: f64,
    pub friction_brake_heat_j: f64,
    pub brake_work_wh: f64,
    pub regenerative_energy_wh: f64,
    pub friction_brake_heat_wh: f64,
}

pub fn descent_energy_budget(input: DescentEnergyInput) -> Result<DescentEnergyBudget, ModelError> {
    positive(input.total_mass_kg, "total_mass_kg")?;
    non_negative(input.vertical_drop_m, "vertical_drop_m")?;
    unit_fraction(
        input.non_braking_dissipation_fraction,
        "non_braking_dissipation_fraction",
    )?;
    unit_fraction(
        input.regenerative_capture_fraction_of_brake_work,
        "regenerative_capture_fraction_of_brake_work",
    )?;

    let potential = input.total_mass_kg * STANDARD_GRAVITY_MPS2 * input.vertical_drop_m;
    let non_braking = potential * input.non_braking_dissipation_fraction;
    let brake_work = potential - non_braking;
    let regenerative = brake_work * input.regenerative_capture_fraction_of_brake_work;
    let friction_heat = brake_work - regenerative;

    Ok(DescentEnergyBudget {
        gravitational_potential_energy_j: potential,
        non_braking_dissipation_j: non_braking,
        brake_work_j: brake_work,
        regenerative_energy_j: regenerative,
        friction_brake_heat_j: friction_heat,
        brake_work_wh: brake_work / 3_600.0,
        regenerative_energy_wh: regenerative / 3_600.0,
        friction_brake_heat_wh: friction_heat / 3_600.0,
    })
}

/// Inputs for service-normalized energy accounting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MissionEnergyInput {
    /// Total battery-terminal energy over all attempts, including failed or
    /// aborted attempts and any explicitly included mission overhead.
    pub total_battery_terminal_energy_wh: f64,
    pub attempted_tasks: u64,
    pub completed_tasks: u64,
}

/// Mission energy summary. A zero-success sample has no finite per-completion
/// denominator and therefore returns None rather than zero or infinity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MissionEnergySummary {
    pub total_battery_terminal_energy_wh: f64,
    pub attempted_tasks: u64,
    pub completed_tasks: u64,
    pub failed_or_uncompleted_tasks: u64,
    pub completion_rate: f64,
    pub battery_terminal_wh_per_completed_task: Option<f64>,
}

pub fn mission_energy_summary(
    input: MissionEnergyInput,
) -> Result<MissionEnergySummary, ModelError> {
    non_negative(
        input.total_battery_terminal_energy_wh,
        "total_battery_terminal_energy_wh",
    )?;
    if input.attempted_tasks == 0 {
        return Err(ModelError::ZeroAttempts);
    }
    if input.completed_tasks > input.attempted_tasks {
        return Err(ModelError::CompletedExceedsAttempts);
    }

    let failed_or_uncompleted_tasks = input.attempted_tasks - input.completed_tasks;
    let completion_rate = input.completed_tasks as f64 / input.attempted_tasks as f64;
    let battery_terminal_wh_per_completed_task = if input.completed_tasks == 0 {
        None
    } else {
        Some(input.total_battery_terminal_energy_wh / input.completed_tasks as f64)
    };

    Ok(MissionEnergySummary {
        total_battery_terminal_energy_wh: input.total_battery_terminal_energy_wh,
        attempted_tasks: input.attempted_tasks,
        completed_tasks: input.completed_tasks,
        failed_or_uncompleted_tasks,
        completion_rate,
        battery_terminal_wh_per_completed_task,
    })
}

/// Deterministic finite-corpus stress evaluation for loaded braking.
///
/// This is intentionally a finite declared-scenario screen. It is not a
/// continuous robust optimization certificate, a probability-of-failure
/// estimate, or a substitute for physical tests. Corner scenarios do not
/// prove all interior points of a parameter box.
pub mod scenario_envelope {
    use super::{BrakingCase, BrakingScreen, ModelError, braking_screen};
    use std::error::Error;
    use std::fmt;

    /// Evidence maturity for one scenario input family.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum EvidenceClass {
        Synthetic,
        Assumption,
        VendorPublished,
        Measured,
        IndependentTest,
    }

    impl EvidenceClass {
        fn requires_reference(self) -> bool {
            matches!(
                self,
                Self::VendorPublished | Self::Measured | Self::IndependentTest
            )
        }
    }

    /// Evidence declaration for one scenario input family.
    ///
    /// A reference identifies the source artifact. It does not authenticate
    /// that source or establish that the source's value is correct.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct InputEvidence {
        pub class: EvidenceClass,
        pub reference: Option<String>,
    }

    impl InputEvidence {
        pub fn synthetic() -> Self {
            Self {
                class: EvidenceClass::Synthetic,
                reference: None,
            }
        }

        pub fn assumption() -> Self {
            Self {
                class: EvidenceClass::Assumption,
                reference: None,
            }
        }

        pub fn vendor_published(reference: impl Into<String>) -> Self {
            Self {
                class: EvidenceClass::VendorPublished,
                reference: Some(reference.into()),
            }
        }

        pub fn measured(reference: impl Into<String>) -> Self {
            Self {
                class: EvidenceClass::Measured,
                reference: Some(reference.into()),
            }
        }

        pub fn independent_test(reference: impl Into<String>) -> Self {
            Self {
                class: EvidenceClass::IndependentTest,
                reference: Some(reference.into()),
            }
        }
    }

    /// Evidence is separate for gradient, friction, mass/CG and brake split.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ScenarioEvidence {
        pub grade: InputEvidence,
        pub friction: InputEvidence,
        pub mass_and_cg: InputEvidence,
        pub brake_split: InputEvidence,
    }

    impl ScenarioEvidence {
        pub fn synthetic() -> Self {
            Self {
                grade: InputEvidence::synthetic(),
                friction: InputEvidence::synthetic(),
                mass_and_cg: InputEvidence::synthetic(),
                brake_split: InputEvidence::synthetic(),
            }
        }
    }

    /// One named and fully specified braking stress scenario.
    #[derive(Debug, Clone, PartialEq)]
    pub struct NamedBrakingScenario {
        pub scenario_id: String,
        pub case: BrakingCase,
        pub evidence: ScenarioEvidence,
    }

    impl NamedBrakingScenario {
        pub fn new(
            scenario_id: impl Into<String>,
            case: BrakingCase,
            evidence: ScenarioEvidence,
        ) -> Self {
            Self {
                scenario_id: scenario_id.into(),
                case,
                evidence,
            }
        }
    }

    /// Input field whose published/measured evidence reference is absent.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EvidenceField {
        Grade,
        Friction,
        MassAndCg,
        BrakeSplit,
    }

    impl fmt::Display for EvidenceField {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::Grade => write!(f, "grade"),
                Self::Friction => write!(f, "friction"),
                Self::MassAndCg => write!(f, "mass_and_cg"),
                Self::BrakeSplit => write!(f, "brake_split"),
            }
        }
    }

    /// Scenario corpus or model-input validation failure.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ScenarioEnvelopeError {
        EmptyScenarioSet,
        EmptyScenarioId,
        DuplicateScenarioId(String),
        MissingEvidenceReference {
            scenario_id: String,
            field: EvidenceField,
        },
        EmptyEvidenceReference {
            scenario_id: String,
            field: EvidenceField,
        },
        InvalidScenario {
            scenario_id: String,
            source: ModelError,
        },
    }

    impl fmt::Display for ScenarioEnvelopeError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::EmptyScenarioSet => write!(f, "scenario set is empty"),
                Self::EmptyScenarioId => write!(f, "scenario ID must not be empty"),
                Self::DuplicateScenarioId(id) => {
                    write!(f, "duplicate scenario ID: {id}")
                }
                Self::MissingEvidenceReference { scenario_id, field } => {
                    write!(f, "scenario {scenario_id} has no reference for {field}")
                }
                Self::EmptyEvidenceReference { scenario_id, field } => {
                    write!(
                        f,
                        "scenario {scenario_id} has an empty reference for {field}"
                    )
                }
                Self::InvalidScenario {
                    scenario_id,
                    source,
                } => {
                    write!(f, "scenario {scenario_id} is invalid: {source}")
                }
            }
        }
    }

    impl Error for ScenarioEnvelopeError {}

    /// The complete result for one scenario. Infeasible outcomes are retained.
    #[derive(Debug, Clone, PartialEq)]
    pub struct ScenarioOutcome {
        pub scenario_id: String,
        pub evidence: ScenarioEvidence,
        pub screen: BrakingScreen,
        pub hard_gate_pass: bool,
    }

    /// Worst-case summary over the supplied finite scenario corpus.
    ///
    /// Minimum margins may be negative. Scenario IDs identify the exact
    /// supplied cases that attain each minimum. No probability is inferred.
    #[derive(Debug, Clone, PartialEq)]
    pub struct ScenarioEnvelopeReport {
        pub scenario_count: usize,
        pub feasible_scenario_count: usize,
        pub infeasible_scenario_count: usize,
        pub all_scenarios_feasible: bool,
        pub minimum_front_normal_force_n: f64,
        pub minimum_rear_normal_force_n: f64,
        pub minimum_front_brake_margin_n: f64,
        pub minimum_rear_brake_margin_n: f64,
        pub minimum_front_normal_scenario_id: String,
        pub minimum_rear_normal_scenario_id: String,
        pub minimum_front_margin_scenario_id: String,
        pub minimum_rear_margin_scenario_id: String,
        pub outcomes: Vec<ScenarioOutcome>,
    }

    fn validate_evidence(
        scenario_id: &str,
        evidence: &ScenarioEvidence,
    ) -> Result<(), ScenarioEnvelopeError> {
        let fields = [
            (EvidenceField::Grade, &evidence.grade),
            (EvidenceField::Friction, &evidence.friction),
            (EvidenceField::MassAndCg, &evidence.mass_and_cg),
            (EvidenceField::BrakeSplit, &evidence.brake_split),
        ];

        for (field, input) in fields {
            if let Some(reference) = input.reference.as_deref() {
                if reference.trim().is_empty() {
                    return Err(ScenarioEnvelopeError::EmptyEvidenceReference {
                        scenario_id: scenario_id.to_owned(),
                        field,
                    });
                }
            } else if input.class.requires_reference() {
                return Err(ScenarioEnvelopeError::MissingEvidenceReference {
                    scenario_id: scenario_id.to_owned(),
                    field,
                });
            }
        }

        Ok(())
    }

    /// Evaluate all named scenarios in stable identifier order.
    ///
    /// Any invalid scenario rejects the entire report; no row is silently
    /// dropped. A single hard-gate failure makes the complete finite-corpus
    /// result fail. This function does not extrapolate beyond supplied cases.
    pub fn evaluate_scenarios(
        scenarios: &[NamedBrakingScenario],
    ) -> Result<ScenarioEnvelopeReport, ScenarioEnvelopeError> {
        if scenarios.is_empty() {
            return Err(ScenarioEnvelopeError::EmptyScenarioSet);
        }

        let mut ordered: Vec<&NamedBrakingScenario> = scenarios.iter().collect();
        if ordered
            .iter()
            .any(|scenario| scenario.scenario_id.trim().is_empty())
        {
            return Err(ScenarioEnvelopeError::EmptyScenarioId);
        }

        ordered.sort_by_key(|scenario| scenario.scenario_id.clone());
        for pair in ordered.windows(2) {
            if pair[0].scenario_id == pair[1].scenario_id {
                return Err(ScenarioEnvelopeError::DuplicateScenarioId(
                    pair[0].scenario_id.clone(),
                ));
            }
        }

        let mut outcomes = Vec::with_capacity(ordered.len());
        for scenario in ordered {
            validate_evidence(&scenario.scenario_id, &scenario.evidence)?;
            let screen = braking_screen(scenario.case).map_err(|source| {
                ScenarioEnvelopeError::InvalidScenario {
                    scenario_id: scenario.scenario_id.clone(),
                    source,
                }
            })?;
            let hard_gate_pass = screen.friction_feasible
                && screen.axle_loads.front_contact_retained
                && screen.axle_loads.rear_contact_retained;

            outcomes.push(ScenarioOutcome {
                scenario_id: scenario.scenario_id.clone(),
                evidence: scenario.evidence.clone(),
                screen,
                hard_gate_pass,
            });
        }

        let first = outcomes
            .first()
            .expect("non-empty input has at least one outcome");
        let mut minimum_front_normal_force_n = first.screen.axle_loads.front_normal_force_n;
        let mut minimum_rear_normal_force_n = first.screen.axle_loads.rear_normal_force_n;
        let mut minimum_front_brake_margin_n = first.screen.front_force_margin_n;
        let mut minimum_rear_brake_margin_n = first.screen.rear_force_margin_n;
        let mut minimum_front_normal_scenario_id = first.scenario_id.clone();
        let mut minimum_rear_normal_scenario_id = first.scenario_id.clone();
        let mut minimum_front_margin_scenario_id = first.scenario_id.clone();
        let mut minimum_rear_margin_scenario_id = first.scenario_id.clone();

        for outcome in outcomes.iter().skip(1) {
            let screen = outcome.screen;

            if screen.axle_loads.front_normal_force_n < minimum_front_normal_force_n {
                minimum_front_normal_force_n = screen.axle_loads.front_normal_force_n;
                minimum_front_normal_scenario_id = outcome.scenario_id.clone();
            }
            if screen.axle_loads.rear_normal_force_n < minimum_rear_normal_force_n {
                minimum_rear_normal_force_n = screen.axle_loads.rear_normal_force_n;
                minimum_rear_normal_scenario_id = outcome.scenario_id.clone();
            }
            if screen.front_force_margin_n < minimum_front_brake_margin_n {
                minimum_front_brake_margin_n = screen.front_force_margin_n;
                minimum_front_margin_scenario_id = outcome.scenario_id.clone();
            }
            if screen.rear_force_margin_n < minimum_rear_brake_margin_n {
                minimum_rear_brake_margin_n = screen.rear_force_margin_n;
                minimum_rear_margin_scenario_id = outcome.scenario_id.clone();
            }
        }

        let feasible_scenario_count = outcomes
            .iter()
            .filter(|outcome| outcome.hard_gate_pass)
            .count();
        let scenario_count = outcomes.len();
        let infeasible_scenario_count = scenario_count - feasible_scenario_count;

        Ok(ScenarioEnvelopeReport {
            scenario_count,
            feasible_scenario_count,
            infeasible_scenario_count,
            all_scenarios_feasible: infeasible_scenario_count == 0,
            minimum_front_normal_force_n,
            minimum_rear_normal_force_n,
            minimum_front_brake_margin_n,
            minimum_rear_brake_margin_n,
            minimum_front_normal_scenario_id,
            minimum_rear_normal_scenario_id,
            minimum_front_margin_scenario_id,
            minimum_rear_margin_scenario_id,
            outcomes,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn baseline_case() -> BrakingCase {
            BrakingCase {
                total_mass_kg: 180.0,
                geometry: super::super::AxleGeometry {
                    wheelbase_m: 1.35,
                    cg_x_from_rear_m: 0.72,
                    cg_height_m: 0.75,
                },
                grade_angle_rad: 0.0,
                net_deceleration_mps2: 2.5,
                front_brake_share: 0.65,
                front_tire_friction_coefficient: 0.8,
                rear_tire_friction_coefficient: 0.8,
                initial_speed_mps: 25.0 / 3.6,
                rider_reaction_time_s: 1.0,
            }
        }

        fn scenario(id: &str, case: BrakingCase) -> NamedBrakingScenario {
            NamedBrakingScenario::new(id, case, ScenarioEvidence::synthetic())
        }

        fn wet_downhill_case() -> BrakingCase {
            BrakingCase {
                total_mass_kg: 190.0,
                geometry: super::super::AxleGeometry {
                    wheelbase_m: 1.35,
                    cg_x_from_rear_m: 0.78,
                    cg_height_m: 0.85,
                },
                grade_angle_rad: 0.08,
                net_deceleration_mps2: 2.0,
                front_brake_share: 0.60,
                front_tire_friction_coefficient: 0.35,
                rear_tire_friction_coefficient: 0.30,
                initial_speed_mps: 6.0,
                rider_reaction_time_s: 1.0,
            }
        }

        #[test]
        fn finite_scenario_corpus_retains_failures_and_exact_binding_ids() {
            let scenarios = [
                scenario("dry-nominal", baseline_case()),
                scenario("wet-downhill", wet_downhill_case()),
            ];
            let report = evaluate_scenarios(&scenarios).unwrap();

            assert_eq!(report.scenario_count, 2);
            assert_eq!(report.feasible_scenario_count, 1);
            assert_eq!(report.infeasible_scenario_count, 1);
            assert!(!report.all_scenarios_feasible);
            assert_eq!(report.outcomes.len(), 2);
            assert_eq!(report.outcomes[0].scenario_id, "dry-nominal");
            assert_eq!(report.outcomes[1].scenario_id, "wet-downhill");
            assert!(!report.outcomes[1].hard_gate_pass);
            assert_eq!(report.minimum_rear_margin_scenario_id, "wet-downhill");
        }

        #[test]
        fn input_order_does_not_change_report_or_binding_scenarios() {
            let first = [
                scenario("wet-downhill", wet_downhill_case()),
                scenario("dry-nominal", baseline_case()),
            ];
            let second = [
                scenario("dry-nominal", baseline_case()),
                scenario("wet-downhill", wet_downhill_case()),
            ];

            assert_eq!(
                evaluate_scenarios(&first).unwrap(),
                evaluate_scenarios(&second).unwrap()
            );
        }

        #[test]
        fn duplicate_scenario_ids_reject_the_entire_corpus() {
            let scenarios = [
                scenario("same-id", baseline_case()),
                scenario("same-id", wet_downhill_case()),
            ];
            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::DuplicateScenarioId(
                    "same-id".to_owned()
                ))
            );
        }

        #[test]
        fn empty_corpus_and_blank_ids_are_rejected() {
            assert_eq!(
                evaluate_scenarios(&[]),
                Err(ScenarioEnvelopeError::EmptyScenarioSet)
            );
            let blank = [scenario("  ", baseline_case())];
            assert_eq!(
                evaluate_scenarios(&blank),
                Err(ScenarioEnvelopeError::EmptyScenarioId)
            );
        }

        #[test]
        fn measured_and_independent_inputs_require_source_references() {
            let mut evidence = ScenarioEvidence::synthetic();
            evidence.friction = InputEvidence {
                class: EvidenceClass::Measured,
                reference: None,
            };
            let scenarios = [NamedBrakingScenario::new(
                "missing-friction-reference",
                baseline_case(),
                evidence,
            )];

            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::MissingEvidenceReference {
                    scenario_id: "missing-friction-reference".to_owned(),
                    field: EvidenceField::Friction,
                })
            );
        }

        #[test]
        fn evidence_reference_must_not_be_blank() {
            let mut evidence = ScenarioEvidence::synthetic();
            evidence.grade = InputEvidence::vendor_published("   ");
            let scenarios = [NamedBrakingScenario::new(
                "blank-grade-reference",
                baseline_case(),
                evidence,
            )];

            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::EmptyEvidenceReference {
                    scenario_id: "blank-grade-reference".to_owned(),
                    field: EvidenceField::Grade,
                })
            );
        }

        #[test]
        fn invalid_scenario_rejects_whole_report_instead_of_being_dropped() {
            let mut invalid = baseline_case();
            invalid.front_tire_friction_coefficient = f64::NAN;
            let scenarios = [
                scenario("valid", baseline_case()),
                scenario("invalid", invalid),
            ];

            assert_eq!(
                evaluate_scenarios(&scenarios),
                Err(ScenarioEnvelopeError::InvalidScenario {
                    scenario_id: "invalid".to_owned(),
                    source: ModelError::NonFinite("front_tire_friction_coefficient"),
                })
            );
        }

        #[test]
        fn a_single_rear_contact_loss_fails_the_complete_corpus() {
            let rear_lift = BrakingCase {
                total_mass_kg: 180.0,
                geometry: super::super::AxleGeometry {
                    wheelbase_m: 1.2,
                    cg_x_from_rear_m: 0.95,
                    cg_height_m: 1.0,
                },
                grade_angle_rad: 0.0,
                net_deceleration_mps2: 6.0,
                front_brake_share: 0.70,
                front_tire_friction_coefficient: 0.8,
                rear_tire_friction_coefficient: 0.8,
                initial_speed_mps: 5.0,
                rider_reaction_time_s: 1.0,
            };
            let scenarios = [
                scenario("dry-nominal", baseline_case()),
                scenario("rear-contact-loss", rear_lift),
            ];
            let report = evaluate_scenarios(&scenarios).unwrap();

            assert!(!report.all_scenarios_feasible);
            assert_eq!(report.infeasible_scenario_count, 1);
            assert!(report.minimum_rear_normal_force_n < 0.0);
            assert_eq!(report.minimum_rear_normal_scenario_id, "rear-contact-loss");
        }

        #[test]
        fn independent_evidence_is_carried_without_promoting_the_result() {
            let evidence = ScenarioEvidence {
                grade: InputEvidence::independent_test("test://grade/001"),
                friction: InputEvidence::independent_test("test://surface/001"),
                mass_and_cg: InputEvidence::measured("test://mass-cg/001"),
                brake_split: InputEvidence::measured("test://brake-split/001"),
            };
            let scenarios = [NamedBrakingScenario::new(
                "instrument-labelled",
                baseline_case(),
                evidence.clone(),
            )];
            let report = evaluate_scenarios(&scenarios).unwrap();

            assert_eq!(report.outcomes[0].evidence, evidence);
            assert_eq!(
                report.outcomes[0].evidence.friction.class,
                EvidenceClass::IndependentTest
            );
            // Evidence labels are metadata; a passing analytic screen is not
            // an independent physical test or a product certification.
            assert!(report.all_scenarios_feasible);
        }
    }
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

    fn flat_dry_case() -> BrakingCase {
        BrakingCase {
            total_mass_kg: 180.0,
            geometry: AxleGeometry {
                wheelbase_m: 1.35,
                cg_x_from_rear_m: 0.72,
                cg_height_m: 0.75,
            },
            grade_angle_rad: 0.0,
            net_deceleration_mps2: 2.5,
            front_brake_share: 0.65,
            front_tire_friction_coefficient: 0.8,
            rear_tire_friction_coefficient: 0.8,
            initial_speed_mps: 25.0 / 3.6,
            rider_reaction_time_s: 1.0,
        }
    }

    #[test]
    fn integer_centroid_is_invariant_to_input_order() {
        let points = [
            MassPoint {
                mass_g: 38_000,
                x_from_rear_mm: 600,
                height_above_road_mm: 600,
            },
            MassPoint {
                mass_g: 85_000,
                x_from_rear_mm: 700,
                height_above_road_mm: 900,
            },
            MassPoint {
                mass_g: 35_000,
                x_from_rear_mm: 1_100,
                height_above_road_mm: 550,
            },
        ];
        let mut reversed = points;
        reversed.reverse();

        let a = mass_centroid(&points).unwrap();
        let b = mass_centroid(&reversed).unwrap();

        assert_eq!(a.total_mass_g, 158_000);
        assert_eq!(a.total_mass_g, b.total_mass_g);
        assert_eq!(a.x_from_rear_m.to_bits(), b.x_from_rear_m.to_bits());
        assert_eq!(
            a.height_above_road_m.to_bits(),
            b.height_above_road_m.to_bits()
        );
        approx(a.total_mass_kg, 158.0, 1.0e-12);
        approx(a.x_from_rear_m, 0.764_556_962_025_316_4, 1.0e-12);
        approx(a.height_above_road_m, 0.750_316_455_696_202_5, 1.0e-12);
    }

    #[test]
    fn payload_budget_keeps_gross_and_component_limits_separate() {
        let result = payload_budget(PayloadBudgetInput {
            max_gross_vehicle_mass_kg: 210.0,
            ready_vehicle_mass_kg: 38.0,
            rider_mass_kg: 85.0,
            passenger_mass_kg: 30.0,
            accessory_mass_kg: 5.0,
            component_payload_limit_kg: 100.0,
        })
        .unwrap();

        approx(result.gross_mass_headroom_kg, 52.0, 1.0e-12);
        approx(result.maximum_payload_allowance_kg, 52.0, 1.0e-12);
        assert!(result.gross_limit_compliant_before_cargo);
    }

    #[test]
    fn component_limit_can_bind_before_gross_limit() {
        let result = payload_budget(PayloadBudgetInput {
            max_gross_vehicle_mass_kg: 250.0,
            ready_vehicle_mass_kg: 55.6,
            rider_mass_kg: 90.0,
            passenger_mass_kg: 0.0,
            accessory_mass_kg: 4.0,
            component_payload_limit_kg: 50.0,
        })
        .unwrap();

        approx(result.gross_mass_headroom_kg, 100.4, 1.0e-12);
        approx(result.maximum_payload_allowance_kg, 50.0, 1.0e-12);
    }

    #[test]
    fn already_over_gross_limit_is_not_clamped_away() {
        let result = payload_budget(PayloadBudgetInput {
            max_gross_vehicle_mass_kg: 200.0,
            ready_vehicle_mass_kg: 40.0,
            rider_mass_kg: 120.0,
            passenger_mass_kg: 45.0,
            accessory_mass_kg: 5.0,
            component_payload_limit_kg: 80.0,
        })
        .unwrap();

        approx(result.gross_mass_headroom_kg, -10.0, 1.0e-12);
        approx(result.maximum_payload_allowance_kg, -10.0, 1.0e-12);
        assert!(!result.gross_limit_compliant_before_cargo);
    }

    #[test]
    fn static_level_axle_loads_match_first_principles() {
        let loads = axle_normal_loads(
            180.0,
            AxleGeometry {
                wheelbase_m: 1.35,
                cg_x_from_rear_m: 0.72,
                cg_height_m: 0.75,
            },
            0.0,
            0.0,
        )
        .unwrap();

        approx(loads.front_normal_force_n, 941.438_4, 1.0e-6);
        approx(loads.rear_normal_force_n, 823.758_6, 1.0e-6);
        approx(
            loads.front_normal_force_n + loads.rear_normal_force_n,
            loads.total_normal_force_n,
            1.0e-9,
        );
    }

    #[test]
    fn braking_load_transfer_matches_m_a_h_over_l() {
        let geometry = AxleGeometry {
            wheelbase_m: 1.35,
            cg_x_from_rear_m: 0.72,
            cg_height_m: 0.75,
        };
        let static_loads = axle_normal_loads(180.0, geometry, 0.0, 0.0).unwrap();
        let braking_loads = axle_normal_loads(180.0, geometry, 0.0, 2.5).unwrap();
        let expected_transfer = 180.0 * 2.5 * 0.75 / 1.35;

        approx(
            braking_loads.front_normal_force_n - static_loads.front_normal_force_n,
            expected_transfer,
            1.0e-9,
        );
        approx(
            static_loads.rear_normal_force_n - braking_loads.rear_normal_force_n,
            expected_transfer,
            1.0e-9,
        );
    }

    #[test]
    fn static_downhill_grade_shifts_normal_load_toward_front_contact() {
        let geometry = AxleGeometry {
            wheelbase_m: 1.35,
            cg_x_from_rear_m: 0.72,
            cg_height_m: 0.75,
        };
        let flat = axle_normal_loads(180.0, geometry, 0.0, 0.0).unwrap();
        let downhill = axle_normal_loads(180.0, geometry, 0.08, 0.0).unwrap();

        assert!(downhill.front_normal_force_n > flat.front_normal_force_n);
        assert!(downhill.rear_normal_force_n < flat.rear_normal_force_n);
        approx(
            downhill.front_normal_force_n,
            180.0 * STANDARD_GRAVITY_MPS2 * (0.72 * 0.08_f64.cos() + 0.75 * 0.08_f64.sin()) / 1.35,
            1.0e-9,
        );
    }

    #[test]
    fn static_uphill_grade_shifts_normal_load_away_from_front_contact() {
        let geometry = AxleGeometry {
            wheelbase_m: 1.35,
            cg_x_from_rear_m: 0.72,
            cg_height_m: 0.75,
        };
        let flat = axle_normal_loads(180.0, geometry, 0.0, 0.0).unwrap();
        let uphill = axle_normal_loads(180.0, geometry, -0.08, 0.0).unwrap();

        assert!(uphill.front_normal_force_n < flat.front_normal_force_n);
        assert!(uphill.rear_normal_force_n > flat.rear_normal_force_n);
    }

    #[test]
    fn downhill_rear_lift_limit_matches_zero_rear_normal_force() {
        let geometry = AxleGeometry {
            wheelbase_m: 1.35,
            cg_x_from_rear_m: 0.72,
            cg_height_m: 0.75,
        };
        let static_loads = axle_normal_loads(180.0, geometry, 0.08, 0.0).unwrap();
        let limit = static_loads.rear_lift_deceleration_limit_mps2.unwrap();
        let at_limit = axle_normal_loads(180.0, geometry, 0.08, limit).unwrap();
        let beyond_limit = axle_normal_loads(180.0, geometry, 0.08, limit + 0.01).unwrap();

        approx(at_limit.rear_normal_force_n, 0.0, 1.0e-9);
        assert!(beyond_limit.rear_normal_force_n < 0.0);
    }

    #[test]
    fn downhill_grade_increases_required_tire_brake_force() {
        let mut case = flat_dry_case();
        case.grade_angle_rad = 0.08;
        let result = braking_screen(case).unwrap();
        let expected = case.total_mass_kg
            * (case.net_deceleration_mps2 + STANDARD_GRAVITY_MPS2 * 0.08_f64.sin());

        approx(result.required_total_tire_brake_force_n, expected, 1.0e-9);
    }

    #[test]
    fn dry_reference_case_passes_both_axles() {
        let result = braking_screen(flat_dry_case()).unwrap();

        approx(result.axle_loads.front_normal_force_n, 1_191.438_4, 1.0e-6);
        approx(result.axle_loads.rear_normal_force_n, 573.758_6, 1.0e-6);
        approx(result.required_total_tire_brake_force_n, 450.0, 1.0e-9);
        approx(result.front_friction_capacity_n, 953.150_72, 1.0e-6);
        approx(result.rear_friction_capacity_n, 459.006_88, 1.0e-6);
        assert!(result.friction_feasible);
    }

    #[test]
    fn wet_downhill_case_detects_rear_axle_friction_shortfall() {
        let result = braking_screen(BrakingCase {
            total_mass_kg: 190.0,
            geometry: AxleGeometry {
                wheelbase_m: 1.35,
                cg_x_from_rear_m: 0.78,
                cg_height_m: 0.85,
            },
            grade_angle_rad: 0.08,
            net_deceleration_mps2: 2.0,
            front_brake_share: 0.60,
            front_tire_friction_coefficient: 0.35,
            rear_tire_friction_coefficient: 0.30,
            initial_speed_mps: 6.0,
            rider_reaction_time_s: 1.0,
        })
        .unwrap();

        approx(
            result.axle_loads.front_normal_force_n,
            1_406.121_567_910_926,
            1.0e-6,
        );
        approx(
            result.axle_loads.rear_normal_force_n,
            451.182_668_180_464_6,
            1.0e-6,
        );
        approx(
            result.required_total_tire_brake_force_n,
            528.902_132_386_429_6,
            1.0e-6,
        );
        approx(
            result.front_friction_capacity_n,
            492.142_548_768_824_04,
            1.0e-6,
        );
        approx(
            result.rear_friction_capacity_n,
            135.354_800_454_139_37,
            1.0e-6,
        );
        assert!(result.front_force_margin_n > 0.0);
        assert!(result.rear_force_margin_n < 0.0);
        assert!(!result.friction_feasible);
    }

    #[test]
    fn rear_wheel_lift_remains_visible_as_negative_normal_force() {
        let result = braking_screen(BrakingCase {
            total_mass_kg: 180.0,
            geometry: AxleGeometry {
                wheelbase_m: 1.2,
                cg_x_from_rear_m: 0.95,
                cg_height_m: 1.0,
            },
            grade_angle_rad: 0.0,
            net_deceleration_mps2: 6.0,
            front_brake_share: 0.70,
            front_tire_friction_coefficient: 0.8,
            rear_tire_friction_coefficient: 0.8,
            initial_speed_mps: 5.0,
            rider_reaction_time_s: 1.0,
        })
        .unwrap();

        assert!(result.axle_loads.front_normal_force_n > 0.0);
        assert!(result.axle_loads.rear_normal_force_n < 0.0);
        assert!(!result.axle_loads.rear_contact_retained);
        assert!(!result.friction_feasible);
    }

    #[test]
    fn stopping_distance_separates_reaction_and_braking_distance() {
        let result = braking_screen(flat_dry_case()).unwrap();

        approx(result.reaction_distance_m, 6.944_444_444_444_445, 1.0e-9);
        approx(
            result.kinematic_braking_distance_m,
            9.645_061_728_395_062,
            1.0e-9,
        );
        approx(
            result.kinematic_total_stopping_distance_m,
            16.589_506_172_839_506,
            1.0e-9,
        );
    }

    #[test]
    fn descent_energy_allocation_conserves_potential_energy() {
        let result = descent_energy_budget(DescentEnergyInput {
            total_mass_kg: 180.0,
            vertical_drop_m: 100.0,
            non_braking_dissipation_fraction: 0.25,
            regenerative_capture_fraction_of_brake_work: 0.50,
        })
        .unwrap();

        approx(result.gravitational_potential_energy_j, 176_519.7, 1.0e-6);
        approx(
            result.non_braking_dissipation_j
                + result.regenerative_energy_j
                + result.friction_brake_heat_j,
            result.gravitational_potential_energy_j,
            1.0e-8,
        );
        approx(result.brake_work_wh, 36.774_937_5, 1.0e-9);
        approx(result.regenerative_energy_wh, 18.387_468_75, 1.0e-9);
        approx(result.friction_brake_heat_wh, 18.387_468_75, 1.0e-9);
    }

    #[test]
    fn energy_per_success_uses_all_attempt_energy() {
        let result = mission_energy_summary(MissionEnergyInput {
            total_battery_terminal_energy_wh: 900.0,
            attempted_tasks: 10,
            completed_tasks: 8,
        })
        .unwrap();

        assert_eq!(result.failed_or_uncompleted_tasks, 2);
        approx(result.completion_rate, 0.8, 1.0e-12);
        approx(
            result.battery_terminal_wh_per_completed_task.unwrap(),
            112.5,
            1.0e-12,
        );
    }

    #[test]
    fn zero_successes_produce_no_finite_per_success_metric() {
        let result = mission_energy_summary(MissionEnergyInput {
            total_battery_terminal_energy_wh: 900.0,
            attempted_tasks: 10,
            completed_tasks: 0,
        })
        .unwrap();

        assert_eq!(result.failed_or_uncompleted_tasks, 10);
        assert_eq!(result.battery_terminal_wh_per_completed_task, None);
    }

    #[test]
    fn mass_point_layout_flows_directly_into_braking_screen() {
        let points = [
            MassPoint {
                mass_g: 38_000,
                x_from_rear_mm: 600,
                height_above_road_mm: 600,
            },
            MassPoint {
                mass_g: 90_000,
                x_from_rear_mm: 700,
                height_above_road_mm: 900,
            },
            MassPoint {
                mass_g: 30_000,
                x_from_rear_mm: 1_050,
                height_above_road_mm: 750,
            },
        ];
        let loaded = braking_screen_from_mass_points(
            &points,
            1.35,
            BrakingParameters {
                grade_angle_rad: 0.0,
                net_deceleration_mps2: 2.0,
                front_brake_share: 0.65,
                front_tire_friction_coefficient: 0.8,
                rear_tire_friction_coefficient: 0.8,
                initial_speed_mps: 5.0,
                rider_reaction_time_s: 1.0,
            },
        )
        .unwrap();

        assert_eq!(loaded.centroid.total_mass_g, 158_000);
        approx(
            loaded.braking.axle_loads.total_normal_force_n,
            158.0 * STANDARD_GRAVITY_MPS2,
            1.0e-9,
        );
        assert!(loaded.braking.axle_loads.front_contact_retained);
        assert!(loaded.braking.axle_loads.rear_contact_retained);
    }

    #[test]
    fn moving_the_same_cargo_rearward_changes_braking_load_transfer() {
        let base = [
            MassPoint {
                mass_g: 38_000,
                x_from_rear_mm: 600,
                height_above_road_mm: 600,
            },
            MassPoint {
                mass_g: 90_000,
                x_from_rear_mm: 700,
                height_above_road_mm: 900,
            },
        ];
        let forward_cargo = MassPoint {
            mass_g: 30_000,
            x_from_rear_mm: 1_050,
            height_above_road_mm: 750,
        };
        let rearward_cargo = MassPoint {
            mass_g: 30_000,
            x_from_rear_mm: 250,
            height_above_road_mm: 750,
        };
        let mut forward = base.to_vec();
        forward.push(forward_cargo);
        let mut rearward = base.to_vec();
        rearward.push(rearward_cargo);
        let parameters = BrakingParameters {
            grade_angle_rad: 0.0,
            net_deceleration_mps2: 2.0,
            front_brake_share: 0.65,
            front_tire_friction_coefficient: 0.8,
            rear_tire_friction_coefficient: 0.8,
            initial_speed_mps: 5.0,
            rider_reaction_time_s: 1.0,
        };

        let forward_screen = braking_screen_from_mass_points(&forward, 1.35, parameters).unwrap();
        let rearward_screen = braking_screen_from_mass_points(&rearward, 1.35, parameters).unwrap();

        assert_eq!(
            forward_screen.centroid.total_mass_g,
            rearward_screen.centroid.total_mass_g
        );
        assert!(
            forward_screen.braking.axle_loads.front_normal_force_n
                > rearward_screen.braking.axle_loads.front_normal_force_n
        );
        assert!(
            forward_screen.braking.axle_loads.rear_normal_force_n
                < rearward_screen.braking.axle_loads.rear_normal_force_n
        );
    }

    #[test]
    fn loaded_braking_screen_is_invariant_to_mass_point_order() {
        let points = [
            MassPoint {
                mass_g: 38_000,
                x_from_rear_mm: 600,
                height_above_road_mm: 600,
            },
            MassPoint {
                mass_g: 90_000,
                x_from_rear_mm: 700,
                height_above_road_mm: 900,
            },
            MassPoint {
                mass_g: 30_000,
                x_from_rear_mm: 1_050,
                height_above_road_mm: 750,
            },
        ];
        let mut reversed = points;
        reversed.reverse();
        let parameters = BrakingParameters {
            grade_angle_rad: 0.06,
            net_deceleration_mps2: 2.0,
            front_brake_share: 0.65,
            front_tire_friction_coefficient: 0.8,
            rear_tire_friction_coefficient: 0.8,
            initial_speed_mps: 5.0,
            rider_reaction_time_s: 1.0,
        };

        assert_eq!(
            braking_screen_from_mass_points(&points, 1.35, parameters).unwrap(),
            braking_screen_from_mass_points(&reversed, 1.35, parameters).unwrap()
        );
    }

    #[test]
    fn rejects_empty_and_zero_mass_point_sets() {
        assert_eq!(mass_centroid(&[]), Err(ModelError::EmptyMassPoints));
        assert_eq!(
            mass_centroid(&[MassPoint {
                mass_g: 0,
                x_from_rear_mm: 0,
                height_above_road_mm: 0,
            }]),
            Err(ModelError::ZeroMassPoint)
        );
    }

    #[test]
    fn rejects_non_finite_and_invalid_grade_inputs() {
        let mut case = flat_dry_case();
        case.initial_speed_mps = f64::NAN;
        assert_eq!(
            braking_screen(case),
            Err(ModelError::NonFinite("initial_speed_mps"))
        );

        let error = axle_normal_loads(
            180.0,
            AxleGeometry {
                wheelbase_m: 1.35,
                cg_x_from_rear_m: 0.72,
                cg_height_m: 0.75,
            },
            FRAC_PI_2,
            2.0,
        )
        .unwrap_err();
        assert_eq!(
            error,
            ModelError::InvalidGeometry("grade angle must have positive road-normal cosine")
        );
    }

    #[test]
    fn mission_accounting_rejects_invalid_denominators() {
        assert_eq!(
            mission_energy_summary(MissionEnergyInput {
                total_battery_terminal_energy_wh: 10.0,
                attempted_tasks: 0,
                completed_tasks: 0,
            }),
            Err(ModelError::ZeroAttempts)
        );
        assert_eq!(
            mission_energy_summary(MissionEnergyInput {
                total_battery_terminal_energy_wh: 10.0,
                attempted_tasks: 2,
                completed_tasks: 3,
            }),
            Err(ModelError::CompletedExceedsAttempts)
        );
    }
}
