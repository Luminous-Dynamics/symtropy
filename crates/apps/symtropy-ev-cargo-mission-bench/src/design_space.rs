use super::{
    BatteryEnvelope, EnergyChannel, EnergyChannelKind, EnergyReport, EvidenceTier, Feasibility,
    LoadKind, MassModel, MassReport, PointLoad, evaluate_energy, evaluate_mass, sha256_hex,
};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeSet;

pub const DESIGN_SPACE_SCHEMA_VERSION: &str = "ev-design-space-v0.3";
pub const LEGACY_DESIGN_SPACE_SCHEMA_VERSION: &str = "ev-design-space-v0.2";
pub const MAX_DESIGN_SPACE_INPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_TEXT_BYTES: usize = 512;
const PAYLOAD_TONNE_KM_DENOMINATOR: u128 = 1_000_000_000;
const REQUIRED_CHANNELS: [EnergyChannelKind; 6] = [
    EnergyChannelKind::Traction,
    EnergyChannelKind::CabinHvac,
    EnergyChannelKind::CargoThermal,
    EnergyChannelKind::LiftgatePto,
    EnergyChannelKind::BodyAuxiliary,
    EnergyChannelKind::Standby,
];
const MAX_CANDIDATES: usize = 64;
const MAX_ROUTE_SEGMENTS: usize = 10_000;
const MAX_FIXED_LOADS_PER_CANDIDATE: usize = 256;
const MAX_CARGO_PLACEMENTS_PER_SEGMENT: usize = 256;
const MAX_POINTS_PER_CANDIDATE: u64 = 10_001;
const MAX_TOTAL_POINTS: u64 = 100_000;

/// Declares whether the route profile is normalized to each candidate's
/// own payload capacity or fixes one absolute payload mission for all candidates.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PayloadProfileBasis {
    CandidateRelative,
    FixedMission,
}

/// A shared route profile. Candidate-relative profiles declare fractions;
/// fixed-mission profiles declare exact integer gram payload states.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadProfileSegment {
    pub sequence_index: u32,
    pub segment_id: String,
    pub distance_m: u64,
    pub payload_fraction_bps: Option<u16>,
    pub payload_mass_g: Option<u64>,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

/// Base mass and fixed loads for one exact candidate. base_mass_g is the
/// mass not represented by fixed_loads; fixed_loads should explicitly include
/// pack, finished body, occupants and options in the candidate ledger.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateMassConfiguration {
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
    pub fixed_loads: Vec<PointLoad>,
    /// Legacy single-centroid fields used only by v0.2 inputs.
    pub cargo_position_from_front_axle_mm: i64,
    pub cargo_evidence_tier: EvidenceTier,
    pub cargo_evidence_ref: String,
    /// Candidate-specific usable cargo-bay interval from the front axle datum.
    #[serde(default)]
    pub cargo_bay_start_x_mm: Option<i64>,
    #[serde(default)]
    pub cargo_bay_end_x_mm: Option<i64>,
    /// Segment-specific cargo placements. Required for v0.3; omitted in v0.2.
    #[serde(default)]
    pub route_load_distributions: Vec<RouteLoadDistribution>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RouteLoadDistribution {
    pub segment_id: String,
    pub placements: Vec<CargoPlacement>,
    /// Required only when placements is empty (the explicit empty-cargo state).
    pub empty_state_evidence_ref: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoPlacement {
    pub placement_id: String,
    pub mass_fraction_bps: u16,
    pub x_from_front_axle_mm: i64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoPlacementResult {
    pub placement_id: String,
    pub mass_fraction_bps: u16,
    pub allocated_mass_g: u64,
    pub x_from_front_axle_mm: i64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadSearch {
    pub minimum_payload_g: u64,
    pub maximum_payload_g: u64,
    pub step_payload_g: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DesignCandidate {
    pub candidate_id: String,
    pub configuration_sha256: String,
    pub mass: CandidateMassConfiguration,
    pub battery: BatteryEnvelope,
    /// Six candidate-specific battery-terminal upper-bound channels.
    /// They must come from a declared model or admitted measurement; this
    /// evaluator does not predict consumption from battery mass or payload.
    pub energy_channels: Vec<EnergyChannel>,
    pub payload_search: PayloadSearch,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DesignSpaceInput {
    pub schema_version: String,
    pub payload_basis: PayloadProfileBasis,
    pub route_profile: Vec<PayloadProfileSegment>,
    pub candidates: Vec<DesignCandidate>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadInterval {
    pub first_feasible_payload_g: u64,
    pub last_feasible_payload_g: u64,
    pub step_payload_g: u64,
    pub feasible_grid_points: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExactRatio {
    /// Interpret as numerator / denominator in the stated unit.
    pub numerator: String,
    pub denominator: String,
    pub unit: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadWorkReport {
    /// Exact payload tonne-km = numerator / 1,000,000,000.
    pub payload_tonne_km_numerator: String,
    pub payload_tonne_km_denominator: String,
    /// Exact battery-terminal Wh per payload tonne-km.
    pub battery_wh_per_payload_tonne_km: ExactRatio,
}

/// Static mass/axle result for one segment's derived payload state.
/// Fractional grams are rounded upward so this screening layer never
/// understates a segment's declared payload.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadSegmentMassReport {
    pub sequence_index: u32,
    pub segment_id: String,
    pub distance_m: u64,
    pub payload_fraction_bps: Option<u16>,
    pub declared_payload_mass_g: Option<u64>,
    pub evaluated_payload_mass_g: u64,
    pub cargo_distribution_sha256: String,
    pub cargo_placements: Vec<CargoPlacementResult>,
    pub mass: MassReport,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DesignCandidateReport {
    pub candidate_id: String,
    pub configuration_sha256: String,
    pub payload_search: PayloadSearch,
    pub payload_profile_basis: PayloadProfileBasis,
    pub grid_points_evaluated: u64,
    pub feasible_grid_points: u64,
    /// Multiple intervals are retained because overhang loads can make
    /// static axle feasibility non-monotonic as payload increases.
    pub feasible_payload_intervals: Vec<PayloadInterval>,
    pub maximum_feasible_payload_g: Option<u64>,
    pub mass_at_maximum_payload: Option<MassReport>,
    pub route_payload_mass_states: Vec<PayloadSegmentMassReport>,
    pub route_payload_states_status: Feasibility,
    pub battery_energy: EnergyReport,
    pub payload_work_for_declared_profile: Option<PayloadWorkReport>,
    pub combined_static_mass_and_energy_status: Feasibility,
    pub claim_ceiling: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DesignSpaceAuthority {
    pub actuation_authority: bool,
    pub road_use_approval_claim: bool,
    pub homologation_claim: bool,
    pub field_validation_claim: bool,
    pub structural_qualification_claim: bool,
    pub wheel_load_qualification_claim: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DesignSpaceReport {
    pub schema_version: String,
    pub input_sha256: String,
    pub payload_profile_basis: PayloadProfileBasis,
    pub candidate_reports: Vec<DesignCandidateReport>,
    /// Non-dominated candidates among those with a feasible static mass,
    /// energy and positive payload-work envelope. No weighted score is used.
    pub pareto_candidate_ids: Vec<String>,
    pub authority: DesignSpaceAuthority,
    pub report_sha256: String,
}

/// Canonicalize, validate and evaluate a bounded package design-space sweep.
///
/// This is a static two-axle mass/energy study. It does not calculate
/// individual wheel loads, dynamics, tyres, braking, CG, fatigue, structure,
/// range, handling, homologation or physical test outcomes.
pub fn evaluate_design_space_json(raw: &str) -> Result<DesignSpaceReport, String> {
    if raw.len() > MAX_DESIGN_SPACE_INPUT_BYTES {
        return Err(format!(
            "design-space input exceeds {} bytes",
            MAX_DESIGN_SPACE_INPUT_BYTES
        ));
    }
    let mut input: DesignSpaceInput =
        serde_json::from_str(raw).map_err(|error| format!("invalid design-space JSON: {error}"))?;
    normalize_design_space(&mut input);
    validate_design_space(&input)?;

    let normalized = serde_json::to_vec(&input)
        .map_err(|error| format!("cannot canonicalize design space: {error}"))?;
    let input_sha256 = sha256_hex(&normalized);

    let mut total_points = 0_u64;
    let mut candidate_reports = Vec::with_capacity(input.candidates.len());
    for candidate in &input.candidates {
        let points = (candidate.payload_search.maximum_payload_g
            - candidate.payload_search.minimum_payload_g)
            / candidate.payload_search.step_payload_g
            + 1;
        total_points = total_points
            .checked_add(points)
            .ok_or_else(|| "total payload-grid point count overflow".to_string())?;
        if total_points > MAX_TOTAL_POINTS {
            return Err(format!(
                "total payload-grid points exceed limit {MAX_TOTAL_POINTS}"
            ));
        }
        candidate_reports.push(evaluate_candidate(
            candidate,
            input.payload_basis,
            &input.route_profile,
        )?);
    }

    let pareto_candidate_ids = calculate_pareto_frontier(&candidate_reports)?;
    let mut report = DesignSpaceReport {
        schema_version: DESIGN_SPACE_SCHEMA_VERSION.to_string(),
        input_sha256,
        payload_profile_basis: input.payload_basis,
        candidate_reports,
        pareto_candidate_ids,
        authority: DesignSpaceAuthority {
            actuation_authority: false,
            road_use_approval_claim: false,
            homologation_claim: false,
            field_validation_claim: false,
            structural_qualification_claim: false,
            wheel_load_qualification_claim: false,
        },
        report_sha256: String::new(),
    };

    let report_bytes = serde_json::to_vec(&report)
        .map_err(|error| format!("cannot serialize design-space report: {error}"))?;
    report.report_sha256 = sha256_hex(&report_bytes);
    Ok(report)
}

fn normalize_design_space(input: &mut DesignSpaceInput) {
    input
        .route_profile
        .sort_by_key(|segment| segment.sequence_index);
    input
        .candidates
        .sort_by_cached_key(|candidate| candidate.candidate_id.clone());
    for candidate in &mut input.candidates {
        candidate
            .mass
            .fixed_loads
            .sort_by_cached_key(|load| load.id.clone());
        candidate
            .mass
            .route_load_distributions
            .sort_by_cached_key(|distribution| distribution.segment_id.clone());
        for distribution in &mut candidate.mass.route_load_distributions {
            distribution
                .placements
                .sort_by_cached_key(|placement| placement.placement_id.clone());
        }
        candidate
            .energy_channels
            .sort_by_key(|channel| channel.channel);
    }
}

fn validate_design_space(input: &DesignSpaceInput) -> Result<(), String> {
    if input.schema_version != DESIGN_SPACE_SCHEMA_VERSION
        && input.schema_version != LEGACY_DESIGN_SPACE_SCHEMA_VERSION
    {
        return Err(format!(
            "unsupported schema_version: expected {DESIGN_SPACE_SCHEMA_VERSION} or {LEGACY_DESIGN_SPACE_SCHEMA_VERSION}"
        ));
    }
    if input.candidates.is_empty() || input.candidates.len() > MAX_CANDIDATES {
        return Err(format!("candidate count must be in 1..={MAX_CANDIDATES}"));
    }
    if input.route_profile.is_empty() || input.route_profile.len() > MAX_ROUTE_SEGMENTS {
        return Err(format!(
            "route_profile count must be in 1..={MAX_ROUTE_SEGMENTS}"
        ));
    }

    let mut candidate_ids = BTreeSet::new();
    for candidate in &input.candidates {
        validate_text("candidate_id", &candidate.candidate_id)?;
        if !candidate_ids.insert(candidate.candidate_id.as_str()) {
            return Err(format!(
                "duplicate candidate_id: {}",
                candidate.candidate_id
            ));
        }
        validate_sha256(
            "candidate configuration_sha256",
            &candidate.configuration_sha256,
        )?;
        validate_candidate(candidate)?;
        validate_candidate_route_distributions(
            candidate,
            &input.route_profile,
            &input.schema_version,
        )?;
    }

    let mut sequence_indices = BTreeSet::new();
    let mut segment_ids = BTreeSet::new();
    let mut total_distance_m = 0_u64;
    let mut has_positive_fixed_payload = false;
    for segment in &input.route_profile {
        validate_text("route segment_id", &segment.segment_id)?;
        validate_text("route segment evidence_ref", &segment.evidence_ref)?;
        if segment.distance_m == 0 {
            return Err(format!(
                "route segment {} distance_m must be positive",
                segment.segment_id
            ));
        }
        match (
            input.payload_basis,
            segment.payload_fraction_bps,
            segment.payload_mass_g,
        ) {
            (PayloadProfileBasis::CandidateRelative, Some(fraction), None)
                if fraction <= 10_000 => {}
            (PayloadProfileBasis::CandidateRelative, Some(_), None) => {
                return Err(format!(
                    "route segment {} payload_fraction_bps must be <= 10000",
                    segment.segment_id
                ));
            }
            (PayloadProfileBasis::FixedMission, None, Some(mass_g)) => {
                has_positive_fixed_payload |= mass_g > 0;
            }
            (PayloadProfileBasis::CandidateRelative, _, _) => {
                return Err(format!(
                    "route segment {} must declare only payload_fraction_bps in candidate_relative mode",
                    segment.segment_id
                ));
            }
            (PayloadProfileBasis::FixedMission, _, _) => {
                return Err(format!(
                    "route segment {} must declare only payload_mass_g in fixed_mission mode",
                    segment.segment_id
                ));
            }
        }
        if !sequence_indices.insert(segment.sequence_index) {
            return Err(format!(
                "duplicate route sequence_index: {}",
                segment.sequence_index
            ));
        }
        if !segment_ids.insert(segment.segment_id.as_str()) {
            return Err(format!(
                "duplicate route segment_id: {}",
                segment.segment_id
            ));
        }
        total_distance_m = total_distance_m
            .checked_add(segment.distance_m)
            .ok_or_else(|| "route profile distance overflow".to_string())?;
    }
    for (expected, actual) in sequence_indices.iter().enumerate() {
        if *actual as usize != expected {
            return Err("route profile sequence indices must be contiguous from zero".to_string());
        }
    }
    if total_distance_m == 0 {
        return Err("route profile total distance must be positive".to_string());
    }
    if input.payload_basis == PayloadProfileBasis::FixedMission && !has_positive_fixed_payload {
        return Err("fixed_mission route profile must contain positive payload work".to_string());
    }
    if input.payload_basis == PayloadProfileBasis::CandidateRelative
        && input.route_profile[0].payload_fraction_bps != Some(10_000)
    {
        return Err("first candidate_relative route segment must start at 10000 basis points of searched payload".to_string());
    }
    Ok(())
}

fn validate_candidate(candidate: &DesignCandidate) -> Result<(), String> {
    let mass = &candidate.mass;
    if mass.gvm_limit_g == 0
        || mass.front_axle_limit_g == 0
        || mass.rear_axle_limit_g == 0
        || mass.wheelbase_mm == 0
        || mass.base_mass_g == 0
    {
        return Err(format!(
            "candidate {} has zero mass limit, base mass or wheelbase",
            candidate.candidate_id
        ));
    }
    let base_axles = mass
        .base_front_axle_load_g
        .checked_add(mass.base_rear_axle_load_g)
        .ok_or_else(|| {
            format!(
                "candidate {} base axle sum overflow",
                candidate.candidate_id
            )
        })?;
    if base_axles != mass.base_mass_g {
        return Err(format!(
            "candidate {} base axle loads must sum to base_mass_g",
            candidate.candidate_id
        ));
    }
    validate_text("candidate base_evidence_ref", &mass.base_evidence_ref)?;
    validate_text("candidate cargo_evidence_ref", &mass.cargo_evidence_ref)?;

    let wheelbase = i64::try_from(mass.wheelbase_mm).map_err(|_| {
        format!(
            "candidate {} wheelbase exceeds signed geometry range",
            candidate.candidate_id
        )
    })?;
    let front_overhang = i64::try_from(mass.front_overhang_limit_mm).map_err(|_| {
        format!(
            "candidate {} front overhang exceeds signed geometry range",
            candidate.candidate_id
        )
    })?;
    let rear_overhang = i64::try_from(mass.rear_overhang_limit_mm).map_err(|_| {
        format!(
            "candidate {} rear overhang exceeds signed geometry range",
            candidate.candidate_id
        )
    })?;
    let min_x = front_overhang
        .checked_neg()
        .ok_or_else(|| "front overhang geometry overflow".to_string())?;
    let max_x = wheelbase
        .checked_add(rear_overhang)
        .ok_or_else(|| "rear overhang geometry overflow".to_string())?;
    if mass.cargo_position_from_front_axle_mm < min_x
        || mass.cargo_position_from_front_axle_mm > max_x
    {
        return Err(format!(
            "candidate {} cargo position outside declared overhang envelope",
            candidate.candidate_id
        ));
    }

    if mass.fixed_loads.len() > MAX_FIXED_LOADS_PER_CANDIDATE {
        return Err(format!(
            "candidate {} fixed load count exceeds {MAX_FIXED_LOADS_PER_CANDIDATE}",
            candidate.candidate_id
        ));
    }
    let mut load_ids = BTreeSet::new();
    for load in &mass.fixed_loads {
        validate_text("fixed load id", &load.id)?;
        validate_text("fixed load evidence_ref", &load.evidence_ref)?;
        if load.id.starts_with("__design_space_payload__") {
            return Err(format!(
                "candidate {} fixed load id uses a reserved payload prefix",
                candidate.candidate_id
            ));
        }
        if !load_ids.insert(load.id.as_str()) {
            return Err(format!(
                "candidate {} duplicate fixed load id {}",
                candidate.candidate_id, load.id
            ));
        }
        if load.kind == LoadKind::CargoPayload {
            return Err(format!(
                "candidate {} fixed_loads must not contain cargo_payload; payload is swept separately",
                candidate.candidate_id
            ));
        }
        if load.mass_g == 0 {
            return Err(format!(
                "candidate {} fixed load {} has zero mass",
                candidate.candidate_id, load.id
            ));
        }
        if load.x_from_front_axle_mm < min_x || load.x_from_front_axle_mm > max_x {
            return Err(format!(
                "candidate {} fixed load {} outside declared overhang envelope",
                candidate.candidate_id, load.id
            ));
        }
    }

    let search = &candidate.payload_search;
    if search.minimum_payload_g == 0
        || search.maximum_payload_g < search.minimum_payload_g
        || search.step_payload_g == 0
    {
        return Err(format!(
            "candidate {} has invalid payload search bounds",
            candidate.candidate_id
        ));
    }
    let span = search.maximum_payload_g - search.minimum_payload_g;
    if span % search.step_payload_g != 0 {
        return Err(format!(
            "candidate {} payload search range must divide evenly by step_payload_g",
            candidate.candidate_id
        ));
    }
    let point_count = span / search.step_payload_g + 1;
    if point_count > MAX_POINTS_PER_CANDIDATE {
        return Err(format!(
            "candidate {} payload grid exceeds {MAX_POINTS_PER_CANDIDATE} points",
            candidate.candidate_id
        ));
    }

    let battery = &candidate.battery;
    if battery.nominal_capacity_wh == 0
        || !(1..=10_000).contains(&battery.usable_factor_bps)
        || battery.departure_soc_bps > 10_000
        || battery.reserve_soc_bps >= battery.departure_soc_bps
    {
        return Err(format!(
            "candidate {} has invalid battery energy window",
            candidate.candidate_id
        ));
    }
    validate_text("candidate battery evidence_ref", &battery.evidence_ref)?;

    if candidate.energy_channels.len() != REQUIRED_CHANNELS.len() {
        return Err(format!(
            "candidate {} must declare exactly six energy channels",
            candidate.candidate_id
        ));
    }
    let mut channels = BTreeSet::new();
    for channel in &candidate.energy_channels {
        validate_text("candidate energy evidence_ref", &channel.evidence_ref)?;
        if !channels.insert(channel.channel) {
            return Err(format!(
                "candidate {} duplicate energy channel {:?}",
                candidate.candidate_id, channel.channel
            ));
        }
    }
    for expected in REQUIRED_CHANNELS {
        if !channels.contains(&expected) {
            return Err(format!(
                "candidate {} missing energy channel {:?}",
                candidate.candidate_id, expected
            ));
        }
    }
    Ok(())
}

fn validate_candidate_route_distributions(
    candidate: &DesignCandidate,
    route_profile: &[PayloadProfileSegment],
    schema_version: &str,
) -> Result<(), String> {
    let mass = &candidate.mass;
    if schema_version == LEGACY_DESIGN_SPACE_SCHEMA_VERSION {
        if !mass.route_load_distributions.is_empty()
            || mass.cargo_bay_start_x_mm.is_some()
            || mass.cargo_bay_end_x_mm.is_some()
        {
            return Err(format!(
                "candidate {} v0.2 input must not include v0.3 cargo-bay or route-load distribution fields",
                candidate.candidate_id
            ));
        }
        return Ok(());
    }

    let bay_start = mass.cargo_bay_start_x_mm.ok_or_else(|| {
        format!(
            "candidate {} missing cargo_bay_start_x_mm",
            candidate.candidate_id
        )
    })?;
    let bay_end = mass.cargo_bay_end_x_mm.ok_or_else(|| {
        format!(
            "candidate {} missing cargo_bay_end_x_mm",
            candidate.candidate_id
        )
    })?;
    if bay_start > bay_end {
        return Err(format!(
            "candidate {} cargo-bay start exceeds end",
            candidate.candidate_id
        ));
    }

    let wheelbase = i64::try_from(mass.wheelbase_mm).map_err(|_| {
        format!(
            "candidate {} wheelbase exceeds signed geometry range",
            candidate.candidate_id
        )
    })?;
    let front_overhang = i64::try_from(mass.front_overhang_limit_mm).map_err(|_| {
        format!(
            "candidate {} front overhang exceeds signed geometry range",
            candidate.candidate_id
        )
    })?;
    let rear_overhang = i64::try_from(mass.rear_overhang_limit_mm).map_err(|_| {
        format!(
            "candidate {} rear overhang exceeds signed geometry range",
            candidate.candidate_id
        )
    })?;
    let geometry_min = front_overhang
        .checked_neg()
        .ok_or_else(|| "front overhang geometry overflow".to_string())?;
    let geometry_max = wheelbase
        .checked_add(rear_overhang)
        .ok_or_else(|| "rear overhang geometry overflow".to_string())?;
    if bay_start < geometry_min || bay_end > geometry_max {
        return Err(format!(
            "candidate {} cargo-bay interval exceeds declared overhang envelope",
            candidate.candidate_id
        ));
    }
    if mass.route_load_distributions.len() != route_profile.len() {
        return Err(format!(
            "candidate {} must provide exactly one route load distribution for every route segment",
            candidate.candidate_id
        ));
    }

    let mut distributions = BTreeSet::new();
    for distribution in &mass.route_load_distributions {
        validate_text(
            "route load distribution segment_id",
            &distribution.segment_id,
        )?;
        if !distributions.insert(distribution.segment_id.as_str()) {
            return Err(format!(
                "candidate {} duplicate load distribution for segment {}",
                candidate.candidate_id, distribution.segment_id
            ));
        }
        let segment = route_profile
            .iter()
            .find(|segment| segment.segment_id == distribution.segment_id)
            .ok_or_else(|| {
                format!(
                    "candidate {} load distribution references unknown segment {}",
                    candidate.candidate_id, distribution.segment_id
                )
            })?;
        let declared_empty = match (segment.payload_fraction_bps, segment.payload_mass_g) {
            (Some(0), None) | (None, Some(0)) => true,
            _ => false,
        };

        if distribution.placements.len() > MAX_CARGO_PLACEMENTS_PER_SEGMENT {
            return Err(format!(
                "candidate {} segment {} cargo placement count exceeds {}",
                candidate.candidate_id, distribution.segment_id, MAX_CARGO_PLACEMENTS_PER_SEGMENT
            ));
        }
        if distribution.placements.is_empty() {
            if !declared_empty {
                return Err(format!(
                    "candidate {} segment {} has positive payload but no cargo placements",
                    candidate.candidate_id, distribution.segment_id
                ));
            }
            validate_text(
                "empty_state_evidence_ref",
                distribution
                    .empty_state_evidence_ref
                    .as_deref()
                    .unwrap_or(""),
            )?;
            continue;
        }

        if declared_empty {
            return Err(format!(
                "candidate {} segment {} declares empty payload but contains cargo placements",
                candidate.candidate_id, distribution.segment_id
            ));
        }
        if distribution.empty_state_evidence_ref.is_some() {
            return Err(format!(
                "candidate {} segment {} must not provide empty_state_evidence_ref with non-empty placements",
                candidate.candidate_id, distribution.segment_id
            ));
        }

        let mut placement_ids = BTreeSet::new();
        let mut fraction_sum = 0_u32;
        for placement in &distribution.placements {
            validate_text("cargo placement_id", &placement.placement_id)?;
            validate_text("cargo placement evidence_ref", &placement.evidence_ref)?;
            if !placement_ids.insert(placement.placement_id.as_str()) {
                return Err(format!(
                    "candidate {} segment {} duplicate placement_id {}",
                    candidate.candidate_id, distribution.segment_id, placement.placement_id
                ));
            }
            if placement.mass_fraction_bps == 0 {
                return Err(format!(
                    "candidate {} segment {} placement {} has zero mass fraction",
                    candidate.candidate_id, distribution.segment_id, placement.placement_id
                ));
            }
            fraction_sum = fraction_sum
                .checked_add(placement.mass_fraction_bps as u32)
                .ok_or_else(|| "cargo placement fraction sum overflow".to_string())?;
            if placement.x_from_front_axle_mm < bay_start
                || placement.x_from_front_axle_mm > bay_end
            {
                return Err(format!(
                    "candidate {} segment {} placement {} lies outside cargo-bay interval",
                    candidate.candidate_id, distribution.segment_id, placement.placement_id
                ));
            }
        }
        if fraction_sum != 10_000 {
            return Err(format!(
                "candidate {} segment {} placement mass fractions sum to {fraction_sum}, expected 10000",
                candidate.candidate_id, distribution.segment_id
            ));
        }
    }
    for segment in route_profile {
        if !distributions.contains(segment.segment_id.as_str()) {
            return Err(format!(
                "candidate {} missing cargo distribution for segment {}",
                candidate.candidate_id, segment.segment_id
            ));
        }
    }
    Ok(())
}

fn evaluate_candidate(
    candidate: &DesignCandidate,
    payload_basis: PayloadProfileBasis,
    route_profile: &[PayloadProfileSegment],
) -> Result<DesignCandidateReport, String> {
    let search = &candidate.payload_search;
    let point_count =
        (search.maximum_payload_g - search.minimum_payload_g) / search.step_payload_g + 1;
    let mut feasible_intervals: Vec<PayloadInterval> = Vec::new();
    let mut active_start: Option<u64> = None;
    let mut active_end: Option<u64> = None;
    let mut feasible_grid_points = 0_u64;
    let mut maximum_feasible_payload_g: Option<u64> = None;
    let mut mass_at_maximum_payload: Option<MassReport> = None;

    for point_index in 0..point_count {
        let payload_g = search
            .minimum_payload_g
            .checked_add(
                point_index
                    .checked_mul(search.step_payload_g)
                    .ok_or_else(|| "payload grid multiplication overflow".to_string())?,
            )
            .ok_or_else(|| "payload grid value overflow".to_string())?;
        let (mass_report, _) = evaluate_candidate_mass(candidate, payload_g, &route_profile[0])?;
        if mass_report.status == Feasibility::Feasible {
            feasible_grid_points += 1;
            maximum_feasible_payload_g = Some(payload_g);
            mass_at_maximum_payload = Some(mass_report);
            if active_start.is_none() {
                active_start = Some(payload_g);
            }
            active_end = Some(payload_g);
        } else if let (Some(start), Some(end)) = (active_start.take(), active_end.take()) {
            feasible_intervals.push(PayloadInterval {
                first_feasible_payload_g: start,
                last_feasible_payload_g: end,
                step_payload_g: search.step_payload_g,
                feasible_grid_points: (end - start) / search.step_payload_g + 1,
            });
        }
    }
    if let (Some(start), Some(end)) = (active_start, active_end) {
        feasible_intervals.push(PayloadInterval {
            first_feasible_payload_g: start,
            last_feasible_payload_g: end,
            step_payload_g: search.step_payload_g,
            feasible_grid_points: (end - start) / search.step_payload_g + 1,
        });
    }

    // Candidate-relative profiles need a maximum feasible payload as their
    // scaling reference. Fixed missions have absolute gram loads and must be
    // evaluated independently of the selected capacity-search grid.
    let profile_reference_payload_g = match (payload_basis, maximum_feasible_payload_g) {
        (PayloadProfileBasis::CandidateRelative, Some(payload_g)) => Some(payload_g),
        (PayloadProfileBasis::CandidateRelative, None) => None,
        (PayloadProfileBasis::FixedMission, _) => Some(search.maximum_payload_g),
    };
    let route_payload_mass_states = match profile_reference_payload_g {
        Some(reference_payload_g) => evaluate_route_payload_states(
            candidate,
            payload_basis,
            route_profile,
            reference_payload_g,
        )?,
        None => Vec::new(),
    };
    let route_payload_states_status = if !route_payload_mass_states.is_empty()
        && route_payload_mass_states
            .iter()
            .all(|segment| segment.mass.status == Feasibility::Feasible)
    {
        Feasibility::Feasible
    } else {
        Feasibility::Infeasible
    };

    let battery_energy = evaluate_energy(&candidate.battery, &candidate.energy_channels)?;
    let payload_work_for_declared_profile = match profile_reference_payload_g {
        Some(reference_payload_g) => Some(evaluate_payload_profile(
            reference_payload_g,
            payload_basis,
            route_profile,
            battery_energy.required_upper_bound_wh,
        )?),
        None => None,
    };
    let has_positive_work = payload_work_for_declared_profile
        .as_ref()
        .map(|work| work.payload_tonne_km_numerator != "0")
        .unwrap_or(false);
    let capacity_frontier_available =
        payload_basis == PayloadProfileBasis::FixedMission || maximum_feasible_payload_g.is_some();
    let combined_status = if capacity_frontier_available
        && route_payload_states_status == Feasibility::Feasible
        && battery_energy.status == Feasibility::Feasible
        && has_positive_work
    {
        Feasibility::Feasible
    } else {
        Feasibility::Infeasible
    };

    Ok(DesignCandidateReport {
        candidate_id: candidate.candidate_id.clone(),
        configuration_sha256: candidate.configuration_sha256.clone(),
        payload_search: candidate.payload_search.clone(),
        payload_profile_basis: payload_basis,
        grid_points_evaluated: point_count,
        feasible_grid_points,
        feasible_payload_intervals: feasible_intervals,
        maximum_feasible_payload_g,
        mass_at_maximum_payload,
        route_payload_mass_states,
        route_payload_states_status,
        battery_energy,
        payload_work_for_declared_profile,
        combined_static_mass_and_energy_status: combined_status,
        claim_ceiling: "Static longitudinal two-axle mass/axle and caller-supplied battery energy-window comparison only. No individual wheel/tyre, CG, dynamic, structural, braking, handling, range, safety, homologation or field claim.".to_string(),
    })
}

fn resolve_cargo_placements(
    candidate: &DesignCandidate,
    segment: &PayloadProfileSegment,
    payload_g: u64,
) -> Result<Vec<CargoPlacementResult>, String> {
    // Backward-compatible v0.2 path: one fixed centroid for all route states.
    if candidate.mass.route_load_distributions.is_empty() {
        return Ok(vec![CargoPlacementResult {
            placement_id: "legacy-single-centroid".to_string(),
            mass_fraction_bps: 10_000,
            allocated_mass_g: payload_g,
            x_from_front_axle_mm: candidate.mass.cargo_position_from_front_axle_mm,
            evidence_tier: candidate.mass.cargo_evidence_tier,
            evidence_ref: candidate.mass.cargo_evidence_ref.clone(),
        }]);
    }

    let distribution = candidate
        .mass
        .route_load_distributions
        .iter()
        .find(|distribution| distribution.segment_id == segment.segment_id)
        .ok_or_else(|| {
            format!(
                "candidate {} missing cargo placement distribution for segment {}",
                candidate.candidate_id, segment.segment_id
            )
        })?;
    if distribution.placements.is_empty() {
        if payload_g != 0 {
            return Err(format!(
                "candidate {} segment {} has payload but an empty cargo distribution",
                candidate.candidate_id, segment.segment_id
            ));
        }
        return Ok(Vec::new());
    }

    struct Allocation {
        index: usize,
        base_g: u64,
        remainder: u128,
        placement_id: String,
    }

    let mut allocations = Vec::with_capacity(distribution.placements.len());
    let mut allocated_base_g = 0_u64;
    for (index, placement) in distribution.placements.iter().enumerate() {
        let product = (payload_g as u128)
            .checked_mul(placement.mass_fraction_bps as u128)
            .ok_or_else(|| "cargo placement mass multiplication overflow".to_string())?;
        let base_g = u64::try_from(product / 10_000)
            .map_err(|_| "cargo placement base mass does not fit u64".to_string())?;
        allocated_base_g = allocated_base_g
            .checked_add(base_g)
            .ok_or_else(|| "cargo placement base mass sum overflow".to_string())?;
        allocations.push(Allocation {
            index,
            base_g,
            remainder: product % 10_000,
            placement_id: placement.placement_id.clone(),
        });
    }
    let unallocated_g = payload_g
        .checked_sub(allocated_base_g)
        .ok_or_else(|| "cargo placement base mass exceeds segment payload".to_string())?;
    if unallocated_g as usize > allocations.len() {
        return Err(
            "largest-remainder cargo allocation has an impossible remainder count".to_string(),
        );
    }

    let mut remainder_order: Vec<usize> = (0..allocations.len()).collect();
    remainder_order.sort_by(|left, right| {
        allocations[*right]
            .remainder
            .cmp(&allocations[*left].remainder)
            .then_with(|| {
                allocations[*left]
                    .placement_id
                    .cmp(&allocations[*right].placement_id)
            })
    });
    for index in remainder_order.into_iter().take(unallocated_g as usize) {
        allocations[index].base_g = allocations[index]
            .base_g
            .checked_add(1)
            .ok_or_else(|| "cargo placement largest-remainder increment overflow".to_string())?;
    }

    let mut results = Vec::with_capacity(distribution.placements.len());
    for allocation in allocations {
        let placement = &distribution.placements[allocation.index];
        results.push(CargoPlacementResult {
            placement_id: placement.placement_id.clone(),
            mass_fraction_bps: placement.mass_fraction_bps,
            allocated_mass_g: allocation.base_g,
            x_from_front_axle_mm: placement.x_from_front_axle_mm,
            evidence_tier: placement.evidence_tier,
            evidence_ref: placement.evidence_ref.clone(),
        });
    }
    results.sort_by_cached_key(|placement| placement.placement_id.clone());
    let reconciled_g = results.iter().try_fold(0_u64, |sum, placement| {
        sum.checked_add(placement.allocated_mass_g)
            .ok_or_else(|| "resolved cargo placement mass sum overflow".to_string())
    })?;
    if reconciled_g != payload_g {
        return Err(format!(
            "resolved cargo placements sum to {reconciled_g} g, expected {payload_g} g"
        ));
    }
    Ok(results)
}

fn evaluate_candidate_mass(
    candidate: &DesignCandidate,
    payload_g: u64,
    segment: &PayloadProfileSegment,
) -> Result<(MassReport, Vec<CargoPlacementResult>), String> {
    let cargo_placements = resolve_cargo_placements(candidate, segment, payload_g)?;
    let mut loads = candidate.mass.fixed_loads.clone();
    for placement in &cargo_placements {
        if placement.allocated_mass_g == 0 {
            continue;
        }
        loads.push(PointLoad {
            id: format!("__design_space_payload__{}", placement.placement_id),
            kind: LoadKind::CargoPayload,
            mass_g: placement.allocated_mass_g,
            x_from_front_axle_mm: placement.x_from_front_axle_mm,
            evidence_tier: placement.evidence_tier,
            evidence_ref: placement.evidence_ref.clone(),
        });
    }
    let model = MassModel {
        gvm_limit_g: candidate.mass.gvm_limit_g,
        front_axle_limit_g: candidate.mass.front_axle_limit_g,
        rear_axle_limit_g: candidate.mass.rear_axle_limit_g,
        wheelbase_mm: candidate.mass.wheelbase_mm,
        front_overhang_limit_mm: candidate.mass.front_overhang_limit_mm,
        rear_overhang_limit_mm: candidate.mass.rear_overhang_limit_mm,
        base_mass_g: candidate.mass.base_mass_g,
        base_front_axle_load_g: candidate.mass.base_front_axle_load_g,
        base_rear_axle_load_g: candidate.mass.base_rear_axle_load_g,
        base_evidence_tier: candidate.mass.base_evidence_tier,
        base_evidence_ref: candidate.mass.base_evidence_ref.clone(),
        loads,
    };
    Ok((evaluate_mass(&model)?, cargo_placements))
}

fn resolve_segment_payload_mass(
    segment: &PayloadProfileSegment,
    payload_basis: PayloadProfileBasis,
    maximum_payload_g: u64,
) -> Result<u64, String> {
    match (
        payload_basis,
        segment.payload_fraction_bps,
        segment.payload_mass_g,
    ) {
        (PayloadProfileBasis::CandidateRelative, Some(fraction), None) => {
            let scaled = (maximum_payload_g as u128)
                .checked_mul(fraction as u128)
                .ok_or_else(|| "route segment payload mass multiplication overflow".to_string())?;
            let rounded = scaled
                .checked_add(9_999)
                .ok_or_else(|| "route segment payload mass rounding overflow".to_string())?
                / 10_000;
            u64::try_from(rounded)
                .map_err(|_| "route segment payload mass does not fit u64".to_string())
        }
        (PayloadProfileBasis::FixedMission, None, Some(mass_g)) => Ok(mass_g),
        _ => Err(format!(
            "route segment {} payload fields do not match declared basis",
            segment.segment_id
        )),
    }
}

fn evaluate_route_payload_states(
    candidate: &DesignCandidate,
    payload_basis: PayloadProfileBasis,
    route_profile: &[PayloadProfileSegment],
    maximum_payload_g: u64,
) -> Result<Vec<PayloadSegmentMassReport>, String> {
    let mut reports = Vec::with_capacity(route_profile.len());
    for segment in route_profile {
        let evaluated_payload_mass_g =
            resolve_segment_payload_mass(segment, payload_basis, maximum_payload_g)?;
        let (mass, cargo_placements) =
            evaluate_candidate_mass(candidate, evaluated_payload_mass_g, segment)?;
        let cargo_distribution_bytes = serde_json::to_vec(&cargo_placements)
            .map_err(|error| format!("cannot canonicalize cargo placement report: {error}"))?;
        let cargo_distribution_sha256 = sha256_hex(&cargo_distribution_bytes);
        reports.push(PayloadSegmentMassReport {
            sequence_index: segment.sequence_index,
            segment_id: segment.segment_id.clone(),
            distance_m: segment.distance_m,
            payload_fraction_bps: segment.payload_fraction_bps,
            declared_payload_mass_g: segment.payload_mass_g,
            evaluated_payload_mass_g,
            cargo_distribution_sha256,
            cargo_placements,
            mass,
        });
    }
    Ok(reports)
}

fn evaluate_payload_profile(
    maximum_payload_g: u64,
    payload_basis: PayloadProfileBasis,
    route_profile: &[PayloadProfileSegment],
    battery_energy_wh: u64,
) -> Result<PayloadWorkReport, String> {
    let mut work_numerator = 0_u128;
    for segment in route_profile {
        let payload_mass_g =
            resolve_segment_payload_mass(segment, payload_basis, maximum_payload_g)?;
        let segment_numerator = (payload_mass_g as u128)
            .checked_mul(segment.distance_m as u128)
            .ok_or_else(|| "payload profile gram-metre numerator overflow".to_string())?;
        work_numerator = work_numerator
            .checked_add(segment_numerator)
            .ok_or_else(|| "payload profile gram-metre sum overflow".to_string())?;
    }
    let energy_numerator = (battery_energy_wh as u128)
        .checked_mul(PAYLOAD_TONNE_KM_DENOMINATOR)
        .ok_or_else(|| "energy intensity numerator overflow".to_string())?;
    Ok(PayloadWorkReport {
        payload_tonne_km_numerator: work_numerator.to_string(),
        payload_tonne_km_denominator: PAYLOAD_TONNE_KM_DENOMINATOR.to_string(),
        battery_wh_per_payload_tonne_km: ExactRatio {
            numerator: energy_numerator.to_string(),
            denominator: work_numerator.to_string(),
            unit: "battery_terminal_Wh_per_payload_tonne_km".to_string(),
        },
    })
}

fn calculate_pareto_frontier(reports: &[DesignCandidateReport]) -> Result<Vec<String>, String> {
    let eligible: Vec<&DesignCandidateReport> = reports
        .iter()
        .filter(|report| {
            report.combined_static_mass_and_energy_status == Feasibility::Feasible
                && report.maximum_feasible_payload_g.is_some()
                && report.payload_work_for_declared_profile.is_some()
        })
        .collect();
    let mut frontier = Vec::new();
    for candidate in &eligible {
        let mut dominated = false;
        for other in &eligible {
            if candidate.candidate_id == other.candidate_id {
                continue;
            }
            if dominates(other, candidate)? {
                dominated = true;
                break;
            }
        }
        if !dominated {
            frontier.push(candidate.candidate_id.clone());
        }
    }
    frontier.sort();
    Ok(frontier)
}

/// Pareto objectives: maximize feasible payload and energy surplus; minimize
/// exact Wh per payload tonne-km. There is no weighted composite score.
fn dominates(left: &DesignCandidateReport, right: &DesignCandidateReport) -> Result<bool, String> {
    let left_payload = left.maximum_feasible_payload_g.unwrap_or(0);
    let right_payload = right.maximum_feasible_payload_g.unwrap_or(0);
    let left_surplus = left.battery_energy.surplus_wh;
    let right_surplus = right.battery_energy.surplus_wh;
    let left_ratio = left
        .payload_work_for_declared_profile
        .as_ref()
        .ok_or_else(|| "eligible candidate missing left profile intensity".to_string())?;
    let right_ratio = right
        .payload_work_for_declared_profile
        .as_ref()
        .ok_or_else(|| "eligible candidate missing right profile intensity".to_string())?;
    let ratio_order = compare_positive_fractions(
        left_ratio
            .battery_wh_per_payload_tonne_km
            .numerator
            .parse::<u128>()
            .map_err(|_| "invalid left energy-intensity numerator".to_string())?,
        left_ratio
            .battery_wh_per_payload_tonne_km
            .denominator
            .parse::<u128>()
            .map_err(|_| "invalid left energy-intensity denominator".to_string())?,
        right_ratio
            .battery_wh_per_payload_tonne_km
            .numerator
            .parse::<u128>()
            .map_err(|_| "invalid right energy-intensity numerator".to_string())?,
        right_ratio
            .battery_wh_per_payload_tonne_km
            .denominator
            .parse::<u128>()
            .map_err(|_| "invalid right energy-intensity denominator".to_string())?,
    )?;
    let no_worse = left_payload >= right_payload
        && left_surplus >= right_surplus
        && ratio_order != Ordering::Greater;
    let strictly_better = left_payload > right_payload
        || left_surplus > right_surplus
        || ratio_order == Ordering::Less;
    Ok(no_worse && strictly_better)
}

/// Compare non-negative fractions without multiplication, avoiding u128
/// cross-product overflow on large but valid exact integer inputs.
fn compare_positive_fractions(
    mut left_num: u128,
    mut left_den: u128,
    mut right_num: u128,
    mut right_den: u128,
) -> Result<Ordering, String> {
    if left_den == 0 || right_den == 0 {
        return Err("fraction denominator must be positive".to_string());
    }
    let mut reverse = false;
    loop {
        let left_q = left_num / left_den;
        let right_q = right_num / right_den;
        if left_q != right_q {
            let order = left_q.cmp(&right_q);
            return Ok(if reverse { order.reverse() } else { order });
        }
        let left_r = left_num % left_den;
        let right_r = right_num % right_den;
        match (left_r == 0, right_r == 0) {
            (true, true) => return Ok(Ordering::Equal),
            (true, false) => {
                return Ok(if reverse {
                    Ordering::Greater
                } else {
                    Ordering::Less
                });
            }
            (false, true) => {
                return Ok(if reverse {
                    Ordering::Less
                } else {
                    Ordering::Greater
                });
            }
            (false, false) => {
                left_num = left_den;
                left_den = left_r;
                right_num = right_den;
                right_den = right_r;
                reverse = !reverse;
            }
        }
    }
}

fn validate_text(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{name} must not be empty"));
    }
    if value.len() > MAX_TEXT_BYTES {
        return Err(format!("{name} exceeds {MAX_TEXT_BYTES} UTF-8 bytes"));
    }
    Ok(())
}

fn validate_sha256(name: &str, value: &str) -> Result<(), String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("{name} must be 64 hexadecimal characters"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const FIXTURE: &str = include_str!("../fixtures/lc02_design_space_synthetic_v0_2.json");
    const FIXED_MISSION_FIXTURE: &str =
        include_str!("../fixtures/lc02_design_space_fixed_mission_synthetic_v0_2.json");

    fn fixture_value() -> Value {
        serde_json::from_str(FIXTURE).expect("design-space fixture must parse")
    }

    #[test]
    fn synthetic_package_tournament_has_known_frontier_and_claim_ceiling() {
        let report = evaluate_design_space_json(FIXTURE).expect("valid synthetic design space");
        assert_eq!(
            report.payload_profile_basis,
            PayloadProfileBasis::CandidateRelative
        );
        let by_id = |id: &str| {
            report
                .candidate_reports
                .iter()
                .find(|candidate| candidate.candidate_id == id)
                .expect("candidate exists")
        };
        assert_eq!(
            by_id("lc02-3150-55").maximum_feasible_payload_g,
            Some(900_000)
        );
        assert_eq!(
            by_id("lc02-3500-50").maximum_feasible_payload_g,
            Some(1_290_000)
        );
        assert_eq!(
            by_id("lc02-3500-55").maximum_feasible_payload_g,
            Some(1_250_000)
        );
        assert_eq!(
            by_id("lc02-3500-70").maximum_feasible_payload_g,
            Some(1_170_000)
        );
        assert_eq!(
            by_id("lc02-3500-50").battery_energy.status,
            Feasibility::Infeasible
        );
        assert_eq!(by_id("lc02-3500-55").battery_energy.surplus_wh, 550);
        assert_eq!(by_id("lc02-3500-70").battery_energy.surplus_wh, 10_900);
        assert_eq!(
            by_id("lc02-3500-55").route_payload_states_status,
            Feasibility::Feasible
        );
        assert_eq!(
            by_id("lc02-3500-70").route_payload_states_status,
            Feasibility::Feasible
        );
        assert_eq!(
            by_id("lc02-3500-55").combined_static_mass_and_energy_status,
            Feasibility::Feasible
        );
        assert_eq!(
            report.pareto_candidate_ids,
            vec!["lc02-3500-55".to_string(), "lc02-3500-70".to_string()]
        );
        assert!(!report.authority.actuation_authority);
        assert!(!report.authority.structural_qualification_claim);
        assert!(!report.authority.wheel_load_qualification_claim);
    }

    #[test]
    fn fixed_mission_holds_absolute_payload_states_identical_across_candidates() {
        let report = evaluate_design_space_json(FIXED_MISSION_FIXTURE).unwrap();
        assert_eq!(
            report.payload_profile_basis,
            PayloadProfileBasis::FixedMission
        );
        let by_id = |id: &str| {
            report
                .candidate_reports
                .iter()
                .find(|candidate| candidate.candidate_id == id)
                .unwrap()
        };

        let expected = vec![1_100_000_u64, 550_000_u64, 0_u64];
        for candidate in &report.candidate_reports {
            let actual: Vec<u64> = candidate
                .route_payload_mass_states
                .iter()
                .map(|segment| segment.evaluated_payload_mass_g)
                .collect();
            assert_eq!(actual, expected, "candidate {}", candidate.candidate_id);
            let work = candidate
                .payload_work_for_declared_profile
                .as_ref()
                .unwrap();
            assert_eq!(work.payload_tonne_km_numerator, "15400000000");
            assert_eq!(work.payload_tonne_km_denominator, "1000000000");
        }
        assert_eq!(
            by_id("lc02-3150-55").maximum_feasible_payload_g,
            Some(900_000)
        );
        assert_eq!(
            by_id("lc02-3150-55").route_payload_states_status,
            Feasibility::Infeasible
        );
        assert_eq!(
            by_id("lc02-3150-55").combined_static_mass_and_energy_status,
            Feasibility::Infeasible
        );
        assert_eq!(
            by_id("lc02-3500-55").route_payload_states_status,
            Feasibility::Feasible
        );
        assert_eq!(
            by_id("lc02-3500-55").combined_static_mass_and_energy_status,
            Feasibility::Feasible
        );
    }

    #[test]
    fn v0_3_uses_candidate_specific_segment_load_maps_and_exact_mass_reconciliation() {
        let report = evaluate_design_space_json(PLACEMENT_FIXED_FIXTURE).unwrap();
        assert_eq!(report.schema_version, DESIGN_SPACE_SCHEMA_VERSION);
        assert_eq!(
            report.payload_profile_basis,
            PayloadProfileBasis::FixedMission
        );
        let expected = [1_100_000_u64, 550_000_u64, 0_u64];
        for candidate in &report.candidate_reports {
            for (segment, expected_mass) in candidate.route_payload_mass_states.iter().zip(expected)
            {
                assert_eq!(segment.evaluated_payload_mass_g, expected_mass);
                let allocated = segment
                    .cargo_placements
                    .iter()
                    .map(|placement| placement.allocated_mass_g)
                    .sum::<u64>();
                assert_eq!(allocated, expected_mass);
                assert_eq!(segment.cargo_distribution_sha256.len(), 64);
                assert!(
                    segment
                        .cargo_distribution_sha256
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit())
                );
                if expected_mass == 0 {
                    assert!(segment.cargo_placements.is_empty());
                } else {
                    assert_eq!(segment.cargo_placements.len(), 3);
                }
            }
        }
        let by_id = |id: &str| {
            report
                .candidate_reports
                .iter()
                .find(|candidate| candidate.candidate_id == id)
                .unwrap()
        };
        let left = &by_id("lc02-3500-55").route_payload_mass_states[0]
            .mass
            .front_axle;
        let right = &by_id("lc02-3500-70").route_payload_mass_states[0]
            .mass
            .front_axle;
        assert_ne!(left.rounded_up_g, right.rounded_up_g);
    }

    #[test]
    fn v0_3_largest_remainder_allocation_is_exact_and_deterministic() {
        let mut value: Value = serde_json::from_str(PLACEMENT_FIXED_FIXTURE).unwrap();
        value["route_profile"][0]["payload_mass_g"] = serde_json::json!(1001);
        value["route_profile"][1]["payload_mass_g"] = serde_json::json!(0);
        for candidate in value["candidates"].as_array_mut().unwrap() {
            let dist = candidate["mass"]["route_load_distributions"]
                .as_array_mut()
                .unwrap();
            dist[0]["placements"] = serde_json::json!([
                {"placement_id":"a","mass_fraction_bps":3333,"x_from_front_axle_mm":1500,"evidence_tier":"synthetic","evidence_ref":"synthetic:a"},
                {"placement_id":"b","mass_fraction_bps":3333,"x_from_front_axle_mm":1800,"evidence_tier":"synthetic","evidence_ref":"synthetic:b"},
                {"placement_id":"c","mass_fraction_bps":3334,"x_from_front_axle_mm":2100,"evidence_tier":"synthetic","evidence_ref":"synthetic:c"}
            ]);
            dist[1]["placements"] = serde_json::json!([]);
            dist[1]["empty_state_evidence_ref"] = serde_json::json!("synthetic:empty-segment");
        }
        let report = evaluate_design_space_json(&serde_json::to_string(&value).unwrap()).unwrap();
        for candidate in &report.candidate_reports {
            let placements = &candidate.route_payload_mass_states[0].cargo_placements;
            let allocations: Vec<(String, u64)> = placements
                .iter()
                .map(|placement| (placement.placement_id.clone(), placement.allocated_mass_g))
                .collect();
            assert_eq!(
                allocations,
                vec![
                    ("a".to_string(), 334),
                    ("b".to_string(), 333),
                    ("c".to_string(), 334),
                ]
            );
            assert_eq!(
                placements
                    .iter()
                    .map(|placement| placement.allocated_mass_g)
                    .sum::<u64>(),
                1001
            );
        }
    }

    #[test]
    fn v0_3_missing_distribution_bad_fractions_and_out_of_bay_positions_fail_closed() {
        let mut value: Value = serde_json::from_str(PLACEMENT_RELATIVE_FIXTURE).unwrap();
        value["candidates"][0]["mass"]["route_load_distributions"]
            .as_array_mut()
            .unwrap()
            .pop();
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("exactly one route load distribution")
        );

        let mut value: Value = serde_json::from_str(PLACEMENT_RELATIVE_FIXTURE).unwrap();
        value["candidates"][0]["mass"]["route_load_distributions"][0]["placements"][0]["mass_fraction_bps"] =
            serde_json::json!(3000);
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("fractions sum to")
        );

        let mut value: Value = serde_json::from_str(PLACEMENT_RELATIVE_FIXTURE).unwrap();
        value["candidates"][0]["mass"]["route_load_distributions"][0]["placements"][0]["x_from_front_axle_mm"] =
            serde_json::json!(300);
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("outside cargo-bay interval")
        );

        let mut value: Value = serde_json::from_str(PLACEMENT_RELATIVE_FIXTURE).unwrap();
        let duplicate_id = value["candidates"][0]["mass"]["route_load_distributions"][0]["placements"][1]["placement_id"].clone();
        value["candidates"][0]["mass"]["route_load_distributions"][0]["placements"][0]["placement_id"] =
            duplicate_id;
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("duplicate placement_id")
        );
    }

    #[test]
    fn v0_3_cargo_placement_resource_limit_fails_closed() {
        let mut value: Value = serde_json::from_str(PLACEMENT_RELATIVE_FIXTURE).unwrap();
        let placements: Vec<Value> = (0..=MAX_CARGO_PLACEMENTS_PER_SEGMENT)
            .map(|index| {
                serde_json::json!({
                    "placement_id": format!("bin-{index:03}"),
                    "mass_fraction_bps": 1,
                    "x_from_front_axle_mm": 1500,
                    "evidence_tier": "synthetic",
                    "evidence_ref": "synthetic:resource-bound"
                })
            })
            .collect();
        value["candidates"][0]["mass"]["route_load_distributions"][0]["placements"] =
            serde_json::Value::Array(placements);
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("cargo placement count exceeds 256")
        );
    }

    #[test]
    fn v0_3_payload_mass_and_centroid_changes_change_axle_reactions() {
        let mut value: Value = serde_json::from_str(PLACEMENT_FIXED_FIXTURE).unwrap();
        let candidate = value["candidates"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|candidate| candidate["candidate_id"].as_str() == Some("lc02-3500-55"))
            .unwrap();
        let placements = candidate["mass"]["route_load_distributions"][0]["placements"]
            .as_array_mut()
            .unwrap();
        for placement in placements {
            placement["x_from_front_axle_mm"] = serde_json::json!(2650);
        }
        let candidate = value["candidates"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|candidate| candidate["candidate_id"].as_str() == Some("lc02-3500-55"))
            .unwrap();
        candidate["mass"]["rear_axle_limit_g"] = serde_json::json!(2_000_000);
        let report = evaluate_design_space_json(&serde_json::to_string(&value).unwrap()).unwrap();
        let candidate = report
            .candidate_reports
            .iter()
            .find(|candidate| candidate.candidate_id == "lc02-3500-55")
            .unwrap();
        assert_eq!(
            candidate.route_payload_mass_states[0].evaluated_payload_mass_g,
            1_100_000
        );
        assert!(
            candidate.route_payload_mass_states[0]
                .mass
                .rear_axle
                .rounded_up_g
                > 2_000_000
        );
        assert_eq!(
            candidate.route_payload_states_status,
            Feasibility::Infeasible
        );
    }

    #[test]
    fn fixed_mission_result_is_independent_of_payload_search_grid() {
        let mut value: Value = serde_json::from_str(FIXED_MISSION_FIXTURE).unwrap();
        let candidate = value["candidates"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|candidate| candidate["candidate_id"].as_str() == Some("lc02-3150-55"))
            .unwrap();
        candidate["payload_search"] = serde_json::json!({
            "minimum_payload_g": 1_300_000,
            "maximum_payload_g": 1_500_000,
            "step_payload_g": 100_000
        });
        for (segment, mass_g) in value["route_profile"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .zip([100_000_u64, 50_000_u64, 0_u64])
        {
            segment["payload_mass_g"] = serde_json::json!(mass_g);
        }

        let report = evaluate_design_space_json(&serde_json::to_string(&value).unwrap()).unwrap();
        let candidate = report
            .candidate_reports
            .iter()
            .find(|candidate| candidate.candidate_id == "lc02-3150-55")
            .unwrap();
        assert_eq!(candidate.maximum_feasible_payload_g, None);
        assert_eq!(candidate.route_payload_states_status, Feasibility::Feasible);
        assert_eq!(
            candidate.combined_static_mass_and_energy_status,
            Feasibility::Feasible
        );
    }

    #[test]
    fn payload_basis_mismatch_and_empty_fixed_mission_fail_closed() {
        let mut value = fixture_value();
        value["payload_basis"] = serde_json::json!("fixed_mission");
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("only payload_mass_g in fixed_mission mode")
        );

        let mut value = fixture_value();
        value["route_profile"][0]["payload_mass_g"] = serde_json::json!(10);
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("only payload_fraction_bps in candidate_relative mode")
        );

        let mut value = fixture_value();
        value["payload_basis"] = serde_json::json!("fixed_mission");
        for segment in value["route_profile"].as_array_mut().unwrap() {
            segment
                .as_object_mut()
                .unwrap()
                .remove("payload_fraction_bps");
            segment["payload_mass_g"] = serde_json::json!(0);
        }
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("positive payload work")
        );
    }

    #[test]
    fn candidate_and_load_order_permutations_are_deterministic() {
        let first = evaluate_design_space_json(FIXTURE).unwrap();
        for shift in 0..100 {
            let mut value = fixture_value();
            value["candidates"]
                .as_array_mut()
                .unwrap()
                .rotate_left(shift % 4);
            for candidate in value["candidates"].as_array_mut().unwrap() {
                candidate["mass"]["fixed_loads"]
                    .as_array_mut()
                    .unwrap()
                    .reverse();
                candidate["energy_channels"]
                    .as_array_mut()
                    .unwrap()
                    .reverse();
            }
            value["route_profile"].as_array_mut().unwrap().reverse();
            let second =
                evaluate_design_space_json(&serde_json::to_string(&value).unwrap()).unwrap();
            assert_eq!(
                first.input_sha256, second.input_sha256,
                "permutation {shift}"
            );
            assert_eq!(
                first.report_sha256, second.report_sha256,
                "permutation {shift}"
            );
        }

        let fixed_first = evaluate_design_space_json(FIXED_MISSION_FIXTURE).unwrap();
        for shift in 0..100 {
            let mut value: Value = serde_json::from_str(FIXED_MISSION_FIXTURE).unwrap();
            value["candidates"]
                .as_array_mut()
                .unwrap()
                .rotate_left(shift % 4);
            for candidate in value["candidates"].as_array_mut().unwrap() {
                candidate["mass"]["fixed_loads"]
                    .as_array_mut()
                    .unwrap()
                    .reverse();
                candidate["energy_channels"]
                    .as_array_mut()
                    .unwrap()
                    .reverse();
            }
            value["route_profile"].as_array_mut().unwrap().reverse();
            let second =
                evaluate_design_space_json(&serde_json::to_string(&value).unwrap()).unwrap();
            assert_eq!(
                fixed_first.input_sha256, second.input_sha256,
                "fixed-mission permutation {shift}"
            );
            assert_eq!(
                fixed_first.report_sha256, second.report_sha256,
                "fixed-mission permutation {shift}"
            );
        }
    }

    #[test]
    fn axle_overhang_search_preserves_bounded_feasibility_interval() {
        let mut value = fixture_value();
        let candidate = &mut value["candidates"][0];
        candidate["candidate_id"] = serde_json::json!("overhang-control");
        candidate["payload_search"] = serde_json::json!({
            "minimum_payload_g": 100_000,
            "maximum_payload_g": 3_000_000,
            "step_payload_g": 100_000
        });
        candidate["mass"]["gvm_limit_g"] = serde_json::json!(5_000_000);
        candidate["mass"]["front_axle_limit_g"] = serde_json::json!(1_800_000);
        candidate["mass"]["rear_axle_limit_g"] = serde_json::json!(2_000_000);
        candidate["mass"]["base_mass_g"] = serde_json::json!(2_000_000);
        candidate["mass"]["base_front_axle_load_g"] = serde_json::json!(1_900_000);
        candidate["mass"]["base_rear_axle_load_g"] = serde_json::json!(100_000);
        candidate["mass"]["fixed_loads"] = serde_json::json!([]);
        candidate["mass"]["cargo_position_from_front_axle_mm"] = serde_json::json!(3_300);
        let report = evaluate_design_space_json(&serde_json::to_string(&value).unwrap()).unwrap();
        let found = &report.candidate_reports[0];
        assert_eq!(found.feasible_payload_intervals.len(), 1);
        assert_eq!(found.maximum_feasible_payload_g, Some(1_700_000));
        assert_eq!(
            found.feasible_payload_intervals[0].first_feasible_payload_g,
            1_000_000
        );
        assert_eq!(
            found.feasible_payload_intervals[0].last_feasible_payload_g,
            1_700_000
        );
        assert_eq!(found.route_payload_states_status, Feasibility::Infeasible);
        assert_eq!(
            found.combined_static_mass_and_energy_status,
            Feasibility::Infeasible
        );
        assert_eq!(
            found
                .route_payload_mass_states
                .iter()
                .filter(|segment| segment.mass.status == Feasibility::Infeasible)
                .count(),
            2
        );
    }

    #[test]
    fn missing_energy_channel_and_unknown_fields_fail_closed() {
        let mut value = fixture_value();
        value["candidates"][0]["energy_channels"]
            .as_array_mut()
            .unwrap()
            .pop();
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("exactly six")
        );
        let mut value = fixture_value();
        value["candidates"][0]["mass"]["unreviewed_payload_credit_g"] = serde_json::json!(1);
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("unknown field")
        );
    }

    #[test]
    fn payload_grid_limits_and_non_divisible_ranges_are_rejected() {
        let mut value = fixture_value();
        value["candidates"][0]["payload_search"]["maximum_payload_g"] =
            serde_json::json!(1_300_001);
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("divide evenly")
        );
        let mut value = fixture_value();
        value["candidates"][0]["payload_search"]["step_payload_g"] = serde_json::json!(1);
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("exceeds")
        );
    }

    #[test]
    fn input_and_text_resource_bounds_fail_closed() {
        let oversized = " ".repeat(MAX_DESIGN_SPACE_INPUT_BYTES + 1);
        assert!(
            evaluate_design_space_json(&oversized)
                .unwrap_err()
                .contains("input exceeds")
        );

        let mut value = fixture_value();
        value["candidates"][0]["candidate_id"] = serde_json::json!("x".repeat(MAX_TEXT_BYTES + 1));
        assert!(
            evaluate_design_space_json(&serde_json::to_string(&value).unwrap())
                .unwrap_err()
                .contains("exceeds 512 UTF-8 bytes")
        );
    }

    #[test]
    fn exact_fraction_comparison_handles_large_values_without_cross_products() {
        assert_eq!(
            compare_positive_fractions(u128::MAX, 1, u128::MAX, 2).unwrap(),
            Ordering::Greater
        );
        assert_eq!(
            compare_positive_fractions(1, 3, 2, 6).unwrap(),
            Ordering::Equal
        );
        assert_eq!(
            compare_positive_fractions(1, 2, 2, 3).unwrap(),
            Ordering::Less
        );
    }
}
