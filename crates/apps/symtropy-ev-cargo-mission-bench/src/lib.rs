pub mod cargo_layout;
pub mod design_space;
pub mod energy_evidence;
pub mod truck_loading_source_audit;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fmt::Write as FmtWrite;

pub const SCHEMA_VERSION: &str = "ev-cargo-mission-v0.1";
const BASIS_POINTS: u128 = 10_000;
const PPM: u128 = 1_000_000;
const ENERGY_CHANNELS: [EnergyChannelKind; 6] = [
    EnergyChannelKind::Traction,
    EnergyChannelKind::CabinHvac,
    EnergyChannelKind::CargoThermal,
    EnergyChannelKind::LiftgatePto,
    EnergyChannelKind::BodyAuxiliary,
    EnergyChannelKind::Standby,
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionInput {
    pub schema_version: String,
    pub identity: MissionIdentity,
    pub battery: BatteryEnvelope,
    pub mass: MassModel,
    pub route_segments: Vec<PayloadSegment>,
    pub energy_channels: Vec<EnergyChannel>,
    pub outcomes: MissionOutcomes,
    pub costs: MissionCosts,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionIdentity {
    pub mission_cohort_id: String,
    pub vehicle_id: String,
    pub variant_id: String,
    pub body_id: String,
    pub battery_pack_id: String,
    pub software_revision: String,
    pub tyre_configuration_id: String,
    pub configuration_sha256: String,
    pub route_manifest_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BatteryEnvelope {
    pub nominal_capacity_wh: u64,
    pub usable_factor_bps: u16,
    pub departure_soc_bps: u16,
    pub reserve_soc_bps: u16,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceTier {
    Synthetic,
    Modelled,
    SupplierDeclared,
    Laboratory,
    InstrumentedPrototype,
    FleetOperational,
    CertifiedTest,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EnergyChannelKind {
    Traction,
    CabinHvac,
    CargoThermal,
    LiftgatePto,
    BodyAuxiliary,
    Standby,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyChannel {
    pub channel: EnergyChannelKind,
    pub upper_bound_wh: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MassModel {
    pub gvm_limit_g: u64,
    pub front_axle_limit_g: u64,
    pub rear_axle_limit_g: u64,
    pub wheelbase_mm: u64,
    pub front_overhang_limit_mm: u64,
    pub rear_overhang_limit_mm: u64,
    pub base_mass_g: u64,
    pub base_front_axle_load_g: u64,
    pub base_rear_axle_load_g: u64,
    pub base_evidence_tier: EvidenceTier,
    pub base_evidence_ref: String,
    pub loads: Vec<PointLoad>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadKind {
    Occupant,
    ConversionEquipment,
    Option,
    CargoPayload,
    Other,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PointLoad {
    pub id: String,
    pub kind: LoadKind,
    pub mass_g: u64,
    /// Longitudinal load centroid measured from the front axle.
    /// Signed centroid position from the front axle; positive toward the rear.
    /// Static reactions support only the declared front/rear overhang envelope.
    pub x_from_front_axle_mm: i64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadSegment {
    pub sequence_index: u32,
    pub segment_id: String,
    pub distance_m: u64,
    pub cargo_payload_mass_g: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionOutcomes {
    pub committed: u64,
    pub completed_on_time: u64,
    pub completed_late: u64,
    pub cancelled: u64,
    pub unserved: u64,
    pub unresolved: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionCosts {
    pub currency: String,
    /// Human-readable boundary, e.g. "operational-only" or "full-lifecycle".
    /// The evaluator does not infer completeness from this label.
    pub scope: String,
    pub mission_cohort_id: String,
    pub total_cost_cents: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Feasibility {
    Feasible,
    Infeasible,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RationalMass {
    pub numerator_g_mm: i64,
    pub denominator_mm: u64,
    pub rounded_up_g: i64,
    pub limit_g: u64,
    pub within_limit: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MassReport {
    pub status: Feasibility,
    pub total_mass_g: u64,
    pub gvm_limit_g: u64,
    pub within_gvm: bool,
    pub actual_cargo_payload_g: u64,
    /// Remaining payload allowed by GVM arithmetic only; axle/tyre limits may be tighter.
    pub gvm_based_cargo_capacity_remaining_g: Option<u64>,
    pub gvm_based_cargo_payload_excess_g: u64,
    pub front_axle: RationalMass,
    pub rear_axle: RationalMass,
    pub evidence_tiers: Vec<EvidenceTier>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyChannelResult {
    pub channel: EnergyChannelKind,
    pub upper_bound_wh: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyReport {
    pub battery_evidence_tier: EvidenceTier,
    pub battery_evidence_ref: String,
    pub status: Feasibility,
    pub available_trip_energy_wh: u64,
    pub required_upper_bound_wh: u64,
    pub surplus_wh: u64,
    pub shortfall_wh: u64,
    pub channels: Vec<EnergyChannelResult>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadSegmentResult {
    pub sequence_index: u32,
    pub segment_id: String,
    pub distance_m: u64,
    pub cargo_payload_mass_g: u64,
    pub payload_distance_numerator_g_m: String,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadWorkReport {
    pub segment_count: u64,
    pub total_route_distance_m: u64,
    /// Exact sum of segment_payload_mass_g * segment_distance_m.
    /// Divide by 1,000,000,000 to obtain payload tonne-kilometres.
    pub payload_distance_numerator_g_m: String,
    pub payload_tonne_km_denominator_g_m: u64,
    /// Exact finite decimal derived from integer gram-metre inputs; never rounded.
    pub payload_tonne_km_exact: String,
    pub maximum_segment_payload_g: u64,
    /// Capacity derived from GVM only; this does not prove axle/tyre/CG compliance.
    pub gvm_based_payload_capacity_g: Option<u64>,
    pub every_segment_within_gvm_payload_capacity: bool,
    pub gvm_payload_status: Feasibility,
    pub segments: Vec<PayloadSegmentResult>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceReport {
    pub committed: u64,
    pub completed_on_time: u64,
    pub completed_late: u64,
    pub cancelled: u64,
    pub unserved: u64,
    pub unresolved: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
    /// Descriptive cohort rate in parts per million, not a population reliability claim.
    pub on_time_rate_ppm: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CostRatio {
    pub currency: String,
    pub scope: String,
    pub total_cost_cents: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
    pub completed_on_time_missions: u64,
    /// Exact ratio: total_cost_cents / completed_on_time_missions.
    /// No floating-point rounding is applied.
    pub cents_per_completed_on_time_mission: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorityFlags {
    pub actuation_authority: bool,
    pub road_use_approval_claim: bool,
    pub homologation_claim: bool,
    pub field_validation_claim: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BenchmarkReport {
    pub schema_version: String,
    pub input_sha256: String,
    pub identity: MissionIdentity,
    /// Conjunction of static mass/axle and energy-window checks only.
    /// It does not mean the service cohort met its delivery commitments.
    pub resource_envelope_status: Feasibility,
    pub mass: MassReport,
    pub energy: EnergyReport,
    pub payload_work: PayloadWorkReport,
    pub service: ServiceReport,
    pub cost_per_on_time_delivery: Option<CostRatio>,
    pub authority: AuthorityFlags,
    /// Hash of the compact report JSON with this field set to an empty string.
    pub report_sha256: String,
}

/// Parse, normalize, validate and evaluate one mission-cohort input.
/// All calculations use integer/fixed-point arithmetic; no probabilities are inferred.
pub fn evaluate_json(raw: &str) -> Result<BenchmarkReport, String> {
    let mut input: MissionInput =
        serde_json::from_str(raw).map_err(|error| format!("invalid input JSON: {error}"))?;

    normalize_input(&mut input);
    validate_input(&input)?;

    let normalized_bytes = serde_json::to_vec(&input)
        .map_err(|error| format!("cannot canonicalize input: {error}"))?;
    let input_sha256 = sha256_hex(&normalized_bytes);

    let mass = evaluate_mass(&input.mass)?;
    let energy = evaluate_energy(&input.battery, &input.energy_channels)?;
    let payload_work = evaluate_payload_work(
        &input.route_segments,
        mass.gvm_based_cargo_capacity_remaining_g,
    )?;
    let service = evaluate_service(&input.outcomes)?;
    let cost_per_on_time_delivery = if input.outcomes.completed_on_time == 0 {
        None
    } else {
        Some(CostRatio {
            currency: input.costs.currency.clone(),
            scope: input.costs.scope.clone(),
            total_cost_cents: input.costs.total_cost_cents,
            evidence_tier: input.costs.evidence_tier,
            evidence_ref: input.costs.evidence_ref.clone(),
            completed_on_time_missions: input.outcomes.completed_on_time,
            cents_per_completed_on_time_mission: format!(
                "{}/{}",
                input.costs.total_cost_cents, input.outcomes.completed_on_time
            ),
        })
    };

    let resource_envelope_status = if mass.status == Feasibility::Feasible
        && energy.status == Feasibility::Feasible
        && payload_work.gvm_payload_status == Feasibility::Feasible
    {
        Feasibility::Feasible
    } else {
        Feasibility::Infeasible
    };

    let mut report = BenchmarkReport {
        schema_version: SCHEMA_VERSION.to_string(),
        input_sha256,
        identity: input.identity,
        resource_envelope_status,
        mass,
        energy,
        payload_work,
        service,
        cost_per_on_time_delivery,
        authority: AuthorityFlags {
            actuation_authority: false,
            road_use_approval_claim: false,
            homologation_claim: false,
            field_validation_claim: false,
        },
        report_sha256: String::new(),
    };

    let report_bytes =
        serde_json::to_vec(&report).map_err(|error| format!("cannot serialize report: {error}"))?;
    report.report_sha256 = sha256_hex(&report_bytes);
    Ok(report)
}

fn normalize_input(input: &mut MissionInput) {
    input
        .mass
        .loads
        .sort_by(|left, right| left.id.cmp(&right.id));
    input.energy_channels.sort_by_key(|channel| channel.channel);
    input
        .route_segments
        .sort_by_key(|segment| segment.sequence_index);
}

fn validate_input(input: &MissionInput) -> Result<(), String> {
    if input.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema_version: expected {SCHEMA_VERSION}"
        ));
    }
    validate_text("mission_cohort_id", &input.identity.mission_cohort_id)?;
    validate_text("vehicle_id", &input.identity.vehicle_id)?;
    validate_text("variant_id", &input.identity.variant_id)?;
    validate_text("body_id", &input.identity.body_id)?;
    validate_text("battery_pack_id", &input.identity.battery_pack_id)?;
    validate_text("software_revision", &input.identity.software_revision)?;
    validate_text(
        "tyre_configuration_id",
        &input.identity.tyre_configuration_id,
    )?;
    validate_sha256("configuration_sha256", &input.identity.configuration_sha256)?;
    validate_sha256(
        "route_manifest_sha256",
        &input.identity.route_manifest_sha256,
    )?;

    if input.battery.nominal_capacity_wh == 0 {
        return Err("battery nominal_capacity_wh must be positive".to_string());
    }
    if !(1..=10_000).contains(&input.battery.usable_factor_bps) {
        return Err("battery usable_factor_bps must be in 1..=10000".to_string());
    }
    if input.battery.departure_soc_bps > 10_000
        || input.battery.reserve_soc_bps > 10_000
        || input.battery.departure_soc_bps <= input.battery.reserve_soc_bps
    {
        return Err("SOC window must satisfy 0 <= reserve < departure <= 10000".to_string());
    }
    validate_text("battery evidence_ref", &input.battery.evidence_ref)?;

    let mass = &input.mass;
    if mass.gvm_limit_g == 0
        || mass.front_axle_limit_g == 0
        || mass.rear_axle_limit_g == 0
        || mass.wheelbase_mm == 0
    {
        return Err("GVM, axle limits and wheelbase must be positive".to_string());
    }
    let base_axles = mass
        .base_front_axle_load_g
        .checked_add(mass.base_rear_axle_load_g)
        .ok_or_else(|| "base axle-load sum overflow".to_string())?;
    if base_axles != mass.base_mass_g {
        return Err("base front + rear axle loads must equal base_mass_g".to_string());
    }
    validate_text("base mass evidence_ref", &mass.base_evidence_ref)?;

    let mut load_ids = BTreeSet::new();
    let wheelbase_i64 = i64::try_from(mass.wheelbase_mm)
        .map_err(|_| "wheelbase does not fit signed geometry coordinates".to_string())?;
    let front_overhang_i64 = i64::try_from(mass.front_overhang_limit_mm)
        .map_err(|_| "front overhang limit does not fit signed coordinates".to_string())?;
    let rear_overhang_i64 = i64::try_from(mass.rear_overhang_limit_mm)
        .map_err(|_| "rear overhang limit does not fit signed coordinates".to_string())?;
    let minimum_x = front_overhang_i64
        .checked_neg()
        .ok_or_else(|| "front overhang coordinate overflow".to_string())?;
    let maximum_x = wheelbase_i64
        .checked_add(rear_overhang_i64)
        .ok_or_else(|| "rear overhang coordinate overflow".to_string())?;
    for load in &mass.loads {
        validate_text("load id", &load.id)?;
        validate_text("load evidence_ref", &load.evidence_ref)?;
        if !load_ids.insert(load.id.as_str()) {
            return Err(format!("duplicate load id: {}", load.id));
        }
        if load.mass_g == 0 {
            return Err(format!("load {} mass_g must be positive", load.id));
        }
        if load.x_from_front_axle_mm < minimum_x || load.x_from_front_axle_mm > maximum_x {
            return Err(format!(
                "load {} lies outside the declared front/rear overhang envelope",
                load.id
            ));
        }
    }

    if input.energy_channels.len() != ENERGY_CHANNELS.len() {
        return Err("exactly six independently accounted energy channels are required".to_string());
    }
    if input.route_segments.is_empty() {
        return Err(
            "at least one route segment is required to calculate payload tonne-km".to_string(),
        );
    }
    let mut segment_ids = BTreeSet::new();
    let mut sequence_indices = BTreeSet::new();
    for segment in &input.route_segments {
        validate_text("route segment id", &segment.segment_id)?;
        validate_text("route segment evidence_ref", &segment.evidence_ref)?;
        if !segment_ids.insert(segment.segment_id.as_str()) {
            return Err(format!(
                "duplicate route segment id: {}",
                segment.segment_id
            ));
        }
        if !sequence_indices.insert(segment.sequence_index) {
            return Err(format!(
                "duplicate route sequence_index: {}",
                segment.sequence_index
            ));
        }
        if segment.distance_m == 0 {
            return Err(format!(
                "route segment {} distance_m must be positive",
                segment.segment_id
            ));
        }
    }
    for (expected, actual) in sequence_indices.iter().enumerate() {
        if *actual as usize != expected {
            return Err("route sequence_index values must be contiguous from zero".to_string());
        }
    }
    let initial_cargo_mass_g = mass
        .loads
        .iter()
        .filter(|load| load.kind == LoadKind::CargoPayload)
        .try_fold(0_u64, |sum, load| sum.checked_add(load.mass_g))
        .ok_or_else(|| "initial cargo payload mass overflow".to_string())?;
    let first_segment = input
        .route_segments
        .first()
        .ok_or_else(|| "at least one route segment is required".to_string())?;
    if first_segment.cargo_payload_mass_g != initial_cargo_mass_g {
        return Err(
            "first route segment cargo mass must equal the mass-model initial cargo payload"
                .to_string(),
        );
    }

    let mut seen_channels = BTreeSet::new();
    for channel in &input.energy_channels {
        if !seen_channels.insert(channel.channel) {
            return Err(format!("duplicate energy channel: {:?}", channel.channel));
        }
        validate_text("energy channel evidence_ref", &channel.evidence_ref)?;
    }
    for expected in ENERGY_CHANNELS {
        if !seen_channels.contains(&expected) {
            return Err(format!("missing energy channel: {:?}", expected));
        }
    }

    let outcomes = &input.outcomes;
    validate_text("outcome evidence_ref", &outcomes.evidence_ref)?;
    if outcomes.committed == 0 {
        return Err("outcomes.committed must be positive".to_string());
    }
    let accounted = outcomes
        .completed_on_time
        .checked_add(outcomes.completed_late)
        .and_then(|value| value.checked_add(outcomes.cancelled))
        .and_then(|value| value.checked_add(outcomes.unserved))
        .and_then(|value| value.checked_add(outcomes.unresolved))
        .ok_or_else(|| "mission outcome count overflow".to_string())?;
    if accounted != outcomes.committed {
        return Err("mission outcome classes must sum exactly to committed".to_string());
    }

    validate_text("cost currency", &input.costs.currency)?;
    if input.costs.currency.len() != 3
        || !input
            .costs
            .currency
            .bytes()
            .all(|byte| byte.is_ascii_uppercase())
    {
        return Err("currency must be a three-letter uppercase code (e.g. ZAR)".to_string());
    }
    validate_text("cost scope", &input.costs.scope)?;
    validate_text("cost evidence_ref", &input.costs.evidence_ref)?;
    if input.costs.mission_cohort_id != input.identity.mission_cohort_id {
        return Err("cost mission_cohort_id must match the evaluated cohort".to_string());
    }
    Ok(())
}

fn evaluate_mass(model: &MassModel) -> Result<MassReport, String> {
    let wheelbase = model.wheelbase_mm as i128;
    let mut total_mass = model.base_mass_g;
    let mut non_cargo_mass = model.base_mass_g;
    let mut cargo_mass = 0_u64;

    let mut front_numerator = (model.base_front_axle_load_g as i128)
        .checked_mul(wheelbase)
        .ok_or_else(|| "front axle numerator overflow".to_string())?;
    let mut rear_numerator = (model.base_rear_axle_load_g as i128)
        .checked_mul(wheelbase)
        .ok_or_else(|| "rear axle numerator overflow".to_string())?;

    let mut evidence_tiers = vec![model.base_evidence_tier];
    for load in &model.loads {
        total_mass = total_mass
            .checked_add(load.mass_g)
            .ok_or_else(|| "total mass overflow".to_string())?;
        if load.kind == LoadKind::CargoPayload {
            cargo_mass = cargo_mass
                .checked_add(load.mass_g)
                .ok_or_else(|| "cargo payload mass overflow".to_string())?;
        } else {
            non_cargo_mass = non_cargo_mass
                .checked_add(load.mass_g)
                .ok_or_else(|| "non-cargo mass overflow".to_string())?;
        }

        let x = load.x_from_front_axle_mm as i128;
        let front_arm = wheelbase - x;
        front_numerator = front_numerator
            .checked_add(
                (load.mass_g as i128)
                    .checked_mul(front_arm)
                    .ok_or_else(|| "front point-load moment overflow".to_string())?,
            )
            .ok_or_else(|| "front axle moment sum overflow".to_string())?;
        rear_numerator = rear_numerator
            .checked_add(
                (load.mass_g as i128)
                    .checked_mul(x)
                    .ok_or_else(|| "rear point-load moment overflow".to_string())?,
            )
            .ok_or_else(|| "rear axle moment sum overflow".to_string())?;
        evidence_tiers.push(load.evidence_tier);
    }

    let front_limit_numerator = (model.front_axle_limit_g as i128)
        .checked_mul(wheelbase)
        .ok_or_else(|| "front axle limit overflow".to_string())?;
    let rear_limit_numerator = (model.rear_axle_limit_g as i128)
        .checked_mul(wheelbase)
        .ok_or_else(|| "rear axle limit overflow".to_string())?;

    let within_gvm = total_mass <= model.gvm_limit_g;
    // A negative static axle reaction means the simplified two-axle model predicts wheel lift.
    let front_within = front_numerator >= 0 && front_numerator <= front_limit_numerator;
    let rear_within = rear_numerator >= 0 && rear_numerator <= rear_limit_numerator;
    let cargo_capacity_remaining = model.gvm_limit_g.checked_sub(non_cargo_mass);
    let cargo_payload_excess = cargo_capacity_remaining
        .map(|capacity| cargo_mass.saturating_sub(capacity))
        .unwrap_or(cargo_mass);
    let within_payload = cargo_capacity_remaining
        .map(|capacity| cargo_mass <= capacity)
        .unwrap_or(false);

    let status = if within_gvm && front_within && rear_within && within_payload {
        Feasibility::Feasible
    } else {
        Feasibility::Infeasible
    };

    Ok(MassReport {
        status,
        total_mass_g: total_mass,
        gvm_limit_g: model.gvm_limit_g,
        within_gvm,
        actual_cargo_payload_g: cargo_mass,
        gvm_based_cargo_capacity_remaining_g: cargo_capacity_remaining,
        gvm_based_cargo_payload_excess_g: cargo_payload_excess,
        front_axle: rational_mass(
            front_numerator,
            model.wheelbase_mm,
            model.front_axle_limit_g,
            front_within,
        )?,
        rear_axle: rational_mass(
            rear_numerator,
            model.wheelbase_mm,
            model.rear_axle_limit_g,
            rear_within,
        )?,
        evidence_tiers,
    })
}

fn rational_mass(
    numerator: i128,
    denominator: u64,
    limit_g: u64,
    within_limit: bool,
) -> Result<RationalMass, String> {
    let divisor = denominator as i128;
    // Rust signed division truncates toward zero: that is ceiling for negative reactions.
    let rounded = if numerator >= 0 {
        numerator
            .checked_add(divisor - 1)
            .ok_or_else(|| "axle rounding numerator overflow".to_string())?
            / divisor
    } else {
        numerator / divisor
    };
    Ok(RationalMass {
        numerator_g_mm: i64::try_from(numerator)
            .map_err(|_| "axle rational numerator does not fit i64".to_string())?,
        denominator_mm: denominator,
        rounded_up_g: i64::try_from(rounded)
            .map_err(|_| "rounded axle mass does not fit i64".to_string())?,
        limit_g,
        within_limit,
    })
}

fn evaluate_energy(
    battery: &BatteryEnvelope,
    channels: &[EnergyChannel],
) -> Result<EnergyReport, String> {
    let soc_window_bps = (battery.departure_soc_bps - battery.reserve_soc_bps) as u128;
    let available_numerator = (battery.nominal_capacity_wh as u128)
        .checked_mul(battery.usable_factor_bps as u128)
        .and_then(|value| value.checked_mul(soc_window_bps))
        .ok_or_else(|| "available trip energy numerator overflow".to_string())?;
    let available = available_numerator / (BASIS_POINTS * BASIS_POINTS);
    let available_trip_energy_wh = u64::try_from(available)
        .map_err(|_| "available trip energy does not fit u64".to_string())?;

    let mut required = 0_u64;
    let mut results = Vec::with_capacity(channels.len());
    for channel in channels {
        required = required
            .checked_add(channel.upper_bound_wh)
            .ok_or_else(|| "mission energy sum overflow".to_string())?;
        results.push(EnergyChannelResult {
            channel: channel.channel,
            upper_bound_wh: channel.upper_bound_wh,
            evidence_tier: channel.evidence_tier,
            evidence_ref: channel.evidence_ref.clone(),
        });
    }
    let feasible = required <= available_trip_energy_wh;
    Ok(EnergyReport {
        battery_evidence_tier: battery.evidence_tier,
        battery_evidence_ref: battery.evidence_ref.clone(),
        status: if feasible {
            Feasibility::Feasible
        } else {
            Feasibility::Infeasible
        },
        available_trip_energy_wh,
        required_upper_bound_wh: required,
        surplus_wh: available_trip_energy_wh.saturating_sub(required),
        shortfall_wh: required.saturating_sub(available_trip_energy_wh),
        channels: results,
    })
}

fn evaluate_payload_work(
    segments: &[PayloadSegment],
    gvm_based_payload_capacity_g: Option<u64>,
) -> Result<PayloadWorkReport, String> {
    let mut total_route_distance_m = 0_u64;
    let mut payload_distance_numerator = 0_u128;
    let mut maximum_segment_payload_g = 0_u64;
    let mut every_segment_within_gvm_payload_capacity = gvm_based_payload_capacity_g.is_some();
    let mut segment_results = Vec::with_capacity(segments.len());

    for segment in segments {
        total_route_distance_m = total_route_distance_m
            .checked_add(segment.distance_m)
            .ok_or_else(|| "total route distance overflow".to_string())?;
        let segment_work = (segment.cargo_payload_mass_g as u128)
            .checked_mul(segment.distance_m as u128)
            .ok_or_else(|| "segment payload-distance multiplication overflow".to_string())?;
        payload_distance_numerator = payload_distance_numerator
            .checked_add(segment_work)
            .ok_or_else(|| "payload-distance sum overflow".to_string())?;
        maximum_segment_payload_g = maximum_segment_payload_g.max(segment.cargo_payload_mass_g);
        if gvm_based_payload_capacity_g
            .map(|capacity| segment.cargo_payload_mass_g > capacity)
            .unwrap_or(true)
        {
            every_segment_within_gvm_payload_capacity = false;
        }
        segment_results.push(PayloadSegmentResult {
            sequence_index: segment.sequence_index,
            segment_id: segment.segment_id.clone(),
            distance_m: segment.distance_m,
            cargo_payload_mass_g: segment.cargo_payload_mass_g,
            payload_distance_numerator_g_m: segment_work.to_string(),
            evidence_tier: segment.evidence_tier,
            evidence_ref: segment.evidence_ref.clone(),
        });
    }

    const DENOMINATOR: u128 = 1_000_000_000;
    let whole = payload_distance_numerator / DENOMINATOR;
    let remainder = payload_distance_numerator % DENOMINATOR;
    let exact_decimal = if remainder == 0 {
        whole.to_string()
    } else {
        let fractional = format!("{remainder:09}");
        format!("{whole}.{}", fractional.trim_end_matches('0'))
    };

    Ok(PayloadWorkReport {
        segment_count: u64::try_from(segments.len())
            .map_err(|_| "route segment count does not fit u64".to_string())?,
        total_route_distance_m,
        payload_distance_numerator_g_m: payload_distance_numerator.to_string(),
        payload_tonne_km_denominator_g_m: DENOMINATOR as u64,
        payload_tonne_km_exact: exact_decimal,
        maximum_segment_payload_g,
        gvm_based_payload_capacity_g,
        every_segment_within_gvm_payload_capacity,
        gvm_payload_status: if every_segment_within_gvm_payload_capacity {
            Feasibility::Feasible
        } else {
            Feasibility::Infeasible
        },
        segments: segment_results,
    })
}

fn evaluate_service(outcomes: &MissionOutcomes) -> Result<ServiceReport, String> {
    let rate = (outcomes.completed_on_time as u128)
        .checked_mul(PPM)
        .ok_or_else(|| "service rate numerator overflow".to_string())?
        / outcomes.committed as u128;
    Ok(ServiceReport {
        committed: outcomes.committed,
        completed_on_time: outcomes.completed_on_time,
        completed_late: outcomes.completed_late,
        cancelled: outcomes.cancelled,
        unserved: outcomes.unserved,
        unresolved: outcomes.unresolved,
        evidence_tier: outcomes.evidence_tier,
        evidence_ref: outcomes.evidence_ref.clone(),
        on_time_rate_ppm: u32::try_from(rate)
            .map_err(|_| "service rate does not fit u32".to_string())?,
    })
}

fn validate_text(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{name} must not be empty"));
    }
    Ok(())
}

fn validate_sha256(name: &str, value: &str) -> Result<(), String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("{name} must be 64 hexadecimal characters"));
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut encoded = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut encoded, "{byte:02x}");
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const FIXTURE: &str = include_str!("../fixtures/lc02_panel_van_synthetic.json");

    fn fixture_value() -> Value {
        serde_json::from_str(FIXTURE).expect("fixture JSON must parse")
    }

    #[test]
    fn synthetic_lc02_known_answer_is_exact_and_not_a_field_claim() {
        let report = evaluate_json(FIXTURE).expect("valid synthetic fixture");
        assert_eq!(report.energy.available_trip_energy_wh, 48_300);
        assert_eq!(report.energy.required_upper_bound_wh, 37_400);
        assert_eq!(report.energy.surplus_wh, 10_900);
        assert_eq!(report.mass.total_mass_g, 3_450_000);
        assert_eq!(report.mass.actual_cargo_payload_g, 700_000);
        assert_eq!(
            report.mass.gvm_based_cargo_capacity_remaining_g,
            Some(750_000)
        );
        assert_eq!(report.mass.gvm_based_cargo_payload_excess_g, 0);
        assert_eq!(report.payload_work.total_route_distance_m, 30_000);
        assert_eq!(report.payload_work.payload_tonne_km_exact, "11.5");
        assert_eq!(report.payload_work.segments.len(), 3);
        assert_eq!(
            report.payload_work.segments[0].payload_distance_numerator_g_m,
            "7000000000"
        );
        assert_eq!(
            report.payload_work.segments[0].evidence_ref,
            "synthetic:route-load-state-001"
        );
        assert!(
            report
                .payload_work
                .every_segment_within_gvm_payload_capacity
        );
        assert_eq!(report.mass.front_axle.rounded_up_g, 1_625_000);
        assert_eq!(report.mass.rear_axle.rounded_up_g, 1_825_000);
        assert_eq!(report.service.on_time_rate_ppm, 960_000);
        assert_eq!(
            report
                .cost_per_on_time_delivery
                .as_ref()
                .expect("nonzero on-time denominator")
                .cents_per_completed_on_time_mission,
            "17500000/96"
        );
        assert_eq!(report.resource_envelope_status, Feasibility::Feasible);
        assert!(!report.authority.actuation_authority);
        assert!(!report.authority.road_use_approval_claim);
        assert!(!report.authority.homologation_claim);
        assert!(!report.authority.field_validation_claim);
    }

    #[test]
    fn input_order_permutations_have_identical_digest_and_report() {
        let first = evaluate_json(FIXTURE).unwrap();
        for shift in 0..100 {
            let mut value = fixture_value();
            value["mass"]["loads"]
                .as_array_mut()
                .unwrap()
                .rotate_left(shift % 3);
            value["energy_channels"]
                .as_array_mut()
                .unwrap()
                .rotate_left(shift % 6);
            value["route_segments"]
                .as_array_mut()
                .unwrap()
                .rotate_left(shift % 3);
            if shift % 2 == 1 {
                value["mass"]["loads"].as_array_mut().unwrap().reverse();
                value["energy_channels"].as_array_mut().unwrap().reverse();
                value["route_segments"].as_array_mut().unwrap().reverse();
            }
            let permuted = serde_json::to_string(&value).unwrap();
            let second = evaluate_json(&permuted).unwrap();
            assert_eq!(
                first.input_sha256, second.input_sha256,
                "input permutation {shift}"
            );
            assert_eq!(
                first.report_sha256, second.report_sha256,
                "report permutation {shift}"
            );
        }
    }

    #[test]
    fn route_payload_above_gvm_based_capacity_makes_envelope_infeasible() {
        let mut value = fixture_value();
        value["route_segments"][1]["cargo_payload_mass_g"] = serde_json::json!(750_001);
        let input = serde_json::to_string(&value).unwrap();
        let report = evaluate_json(&input).unwrap();
        assert!(
            !report
                .payload_work
                .every_segment_within_gvm_payload_capacity
        );
        assert_eq!(
            report.payload_work.gvm_payload_status,
            Feasibility::Infeasible
        );
        assert_eq!(report.resource_envelope_status, Feasibility::Infeasible);
    }

    #[test]
    fn zero_distance_and_duplicate_route_segments_are_rejected() {
        let mut value = fixture_value();
        value["route_segments"][0]["distance_m"] = serde_json::json!(0);
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("distance_m must be positive")
        );

        let mut value = fixture_value();
        value["route_segments"][1]["segment_id"] = serde_json::json!("segment-001");
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("duplicate route segment id")
        );
    }

    #[test]
    fn initial_segment_payload_must_match_mass_model() {
        let mut value = fixture_value();
        value["route_segments"][0]["cargo_payload_mass_g"] = serde_json::json!(699_999);
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("first route segment cargo mass must equal")
        );
    }

    #[test]
    fn route_sequence_indices_must_be_unique_and_contiguous() {
        let mut value = fixture_value();
        value["route_segments"][2]["sequence_index"] = serde_json::json!(1);
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("duplicate route sequence_index")
        );

        let mut value = fixture_value();
        value["route_segments"][2]["sequence_index"] = serde_json::json!(4);
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("contiguous from zero")
        );
    }

    #[test]
    fn energy_upper_bound_equal_to_available_budget_passes() {
        let mut value = fixture_value();
        let channels = value["energy_channels"].as_array_mut().unwrap();
        for channel in channels.iter_mut() {
            channel["upper_bound_wh"] = serde_json::json!(0);
        }
        channels[0]["upper_bound_wh"] = serde_json::json!(48_300);
        let input = serde_json::to_string(&value).unwrap();
        let report = evaluate_json(&input).unwrap();
        assert_eq!(report.energy.status, Feasibility::Feasible);
        assert_eq!(report.energy.surplus_wh, 0);
    }

    #[test]
    fn one_wh_over_energy_budget_is_infeasible() {
        let mut value = fixture_value();
        let channels = value["energy_channels"].as_array_mut().unwrap();
        for channel in channels.iter_mut() {
            channel["upper_bound_wh"] = serde_json::json!(0);
        }
        channels[0]["upper_bound_wh"] = serde_json::json!(48_301);
        let input = serde_json::to_string(&value).unwrap();
        let report = evaluate_json(&input).unwrap();
        assert_eq!(report.energy.status, Feasibility::Infeasible);
        assert_eq!(report.energy.shortfall_wh, 1);
        assert_eq!(report.resource_envelope_status, Feasibility::Infeasible);
    }

    #[test]
    fn rear_axle_violation_is_not_hidden_by_gvm_pass() {
        let mut value = fixture_value();
        value["mass"]["loads"][2]["x_from_front_axle_mm"] = serde_json::json!(2_900);
        let input = serde_json::to_string(&value).unwrap();
        let report = evaluate_json(&input).unwrap();
        assert!(report.mass.within_gvm);
        assert!(!report.mass.rear_axle.within_limit);
        assert_eq!(report.mass.status, Feasibility::Infeasible);
    }

    #[test]
    fn gvm_overload_fails_even_when_energy_is_feasible() {
        let mut value = fixture_value();
        value["mass"]["loads"][2]["mass_g"] = serde_json::json!(800_000);
        value["route_segments"][0]["cargo_payload_mass_g"] = serde_json::json!(800_000);
        let input = serde_json::to_string(&value).unwrap();
        let report = evaluate_json(&input).unwrap();
        assert!(!report.mass.within_gvm);
        assert_eq!(report.resource_envelope_status, Feasibility::Infeasible);
    }

    #[test]
    fn base_axle_mass_must_reconcile() {
        let mut value = fixture_value();
        value["mass"]["base_front_axle_load_g"] = serde_json::json!(1_199_999);
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("must equal base_mass_g")
        );
    }

    #[test]
    fn missing_or_duplicate_energy_channel_is_rejected() {
        let mut value = fixture_value();
        value["energy_channels"].as_array_mut().unwrap().pop();
        let input = serde_json::to_string(&value).unwrap();
        assert!(evaluate_json(&input).unwrap_err().contains("exactly six"));

        let mut value = fixture_value();
        value["energy_channels"][1]["channel"] = serde_json::json!("traction");
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("duplicate energy channel")
        );
    }

    #[test]
    fn static_rear_overhang_load_uses_signed_axle_reactions() {
        let mut value = fixture_value();
        value["mass"]["loads"][2]["mass_g"] = serde_json::json!(300_000);
        value["mass"]["loads"][2]["x_from_front_axle_mm"] = serde_json::json!(3_500);
        value["route_segments"][0]["cargo_payload_mass_g"] = serde_json::json!(300_000);
        let input = serde_json::to_string(&value).unwrap();
        let report = evaluate_json(&input).unwrap();
        assert_eq!(report.mass.status, Feasibility::Feasible);
        assert_eq!(report.mass.total_mass_g, 3_050_000);
        assert_eq!(report.mass.front_axle.rounded_up_g, 1_318_334);
        assert_eq!(report.mass.rear_axle.rounded_up_g, 1_731_667);
    }

    #[test]
    fn load_beyond_declared_overhang_is_rejected() {
        let mut value = fixture_value();
        value["mass"]["loads"][2]["x_from_front_axle_mm"] = serde_json::json!(3_701);
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("outside the declared front/rear overhang envelope")
        );
    }

    #[test]
    fn outcome_denominator_must_include_every_committed_mission() {
        let mut value = fixture_value();
        value["outcomes"]["unserved"] = serde_json::json!(0);
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("sum exactly to committed")
        );
    }

    #[test]
    fn zero_on_time_deliveries_do_not_produce_a_cost_ratio() {
        let mut value = fixture_value();
        value["outcomes"]["completed_late"] = serde_json::json!(98);
        value["outcomes"]["completed_on_time"] = serde_json::json!(0);
        let input = serde_json::to_string(&value).unwrap();
        let report = evaluate_json(&input).unwrap();
        assert!(report.cost_per_on_time_delivery.is_none());
        assert_eq!(report.service.on_time_rate_ppm, 0);
    }

    #[test]
    fn cohort_mismatch_and_invalid_hash_fail_closed() {
        let mut value = fixture_value();
        value["costs"]["mission_cohort_id"] = serde_json::json!("other-cohort");
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("must match the evaluated cohort")
        );

        let mut value = fixture_value();
        value["identity"]["configuration_sha256"] = serde_json::json!("not-a-hash");
        let input = serde_json::to_string(&value).unwrap();
        assert!(
            evaluate_json(&input)
                .unwrap_err()
                .contains("64 hexadecimal")
        );
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let mut value = fixture_value();
        value["mass"]["unreviewed_payload_override"] = serde_json::json!(true);
        let input = serde_json::to_string(&value).unwrap();
        assert!(evaluate_json(&input).unwrap_err().contains("unknown field"));
    }
}
