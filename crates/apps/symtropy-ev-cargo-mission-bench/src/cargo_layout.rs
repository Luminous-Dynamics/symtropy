use super::{
    EvidenceTier, Feasibility, LoadKind, MassModel, MassReport, PointLoad, evaluate_mass,
    sha256_hex,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const CARGO_LAYOUT_SCHEMA_VERSION: &str = "ev-cargo-spatial-loadstate-v0.1";
pub const CARGO_LAYOUT_TOURNAMENT_SCHEMA_VERSION: &str = "ev-cargo-spatial-tournament-v0.1";
pub const MAX_CARGO_LAYOUT_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_CARGO_LAYOUT_TOURNAMENT_INPUT_BYTES: usize = 64 * 1024 * 1024;
pub const CARGO_LAYOUT_AXLE_PROJECTION_SCHEMA_VERSION: &str = "ev-cargo-spatial-axle-projection-v0.1";
pub const MAX_CARGO_LAYOUT_AXLE_PROJECTION_INPUT_BYTES: usize = 32 * 1024 * 1024;
const MAX_CARGO_ITEMS: usize = 4096;
const MAX_ROUTE_SEGMENTS: usize = 10_000;
const MAX_PLACEMENTS_PER_SEGMENT: usize = 256;
const MAX_EVENTS_PER_SEGMENT: usize = 512;
const MAX_APERTURES: usize = 32;
const MAX_OBSTRUCTIONS: usize = 256;
const MAX_ANCHORS: usize = 1024;
const MAX_RESTRAINTS_PER_SEGMENT: usize = 1024;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadingFace {
    Rear,
    LeftSide,
    RightSide,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CargoEventKind {
    Load,
    Unload,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutIdentity {
    pub candidate_id: String,
    pub configuration_sha256: String,
    pub cargo_geometry_sha256: String,
    pub route_manifest_sha256: String,
    pub datum_id: String,
    pub datum_evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoBayGeometry {
    /// Clear internal cargo-bay length, longitudinally from the front bulkhead.
    pub length_mm: u64,
    /// Clear lateral bounds measured from the vehicle centreline; normally negative to positive.
    pub lateral_min_from_centerline_mm: i64,
    pub lateral_max_from_centerline_mm: i64,
    /// Cargo-floor elevation in the declared vehicle datum frame.
    pub floor_z_mm: i64,
    pub clear_height_mm: u64,
    /// Longitudinal location of the cargo-bay front datum from the front axle.
    pub x0_from_front_axle_mm: i64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LoadingAperture {
    pub aperture_id: String,
    pub face: LoadingFace,
    pub clear_width_mm: u64,
    pub clear_height_mm: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoBox {
    pub box_id: String,
    pub x_min_mm: u64,
    pub y_min_from_centerline_mm: i64,
    pub z_min_from_floor_mm: u64,
    pub length_mm: u64,
    pub width_mm: u64,
    pub height_mm: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoAnchorPoint {
    pub anchor_id: String,
    pub x_mm: u64,
    pub y_from_centerline_mm: i64,
    pub z_from_floor_mm: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoItem {
    pub item_id: String,
    pub mass_g: u64,
    /// Oriented dimensions in the vehicle frame; rotation is not inferred.
    pub length_mm: u64,
    pub width_mm: u64,
    pub height_mm: u64,
    /// CoM offsets from the geometric box centre, in the declared vehicle axes.
    pub com_offset_x_mm: i64,
    pub com_offset_y_mm: i64,
    pub com_offset_z_mm: i64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLoadEvent {
    pub event_index: u32,
    pub kind: CargoEventKind,
    pub item_id: String,
    pub aperture_id: String,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoPlacement {
    pub item_id: String,
    pub x_min_mm: u64,
    pub y_min_from_centerline_mm: i64,
    pub z_min_from_floor_mm: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RestraintDeclaration {
    pub restraint_id: String,
    pub item_id: String,
    pub method: String,
    /// Optional physical anchor reference. A missing anchor is recorded, not inferred.
    pub anchor_id: Option<String>,
    /// Optional source-declared capacity. It is not assessed against vehicle load cases.
    pub rated_capacity_n: Option<u64>,
    pub rated_capacity_evidence_ref: Option<String>,
    pub installation_evidence_ref: String,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoRouteSegment {
    pub sequence_index: u32,
    pub segment_id: String,
    pub distance_m: u64,
    /// Applied in listed event_index order before this route segment begins.
    /// Segment zero contains depot loading events.
    pub events_before: Vec<CargoLoadEvent>,
    pub placements: Vec<CargoPlacement>,
    pub restraint_declarations: Vec<RestraintDeclaration>,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutInput {
    pub schema_version: String,
    pub identity: CargoLayoutIdentity,
    pub cargo_bay: CargoBayGeometry,
    pub apertures: Vec<LoadingAperture>,
    /// Fixed cuboidal intrusions (wheelhouses, evaporators, cabinets, etc.).
    pub obstructions: Vec<CargoBox>,
    pub anchor_points: Vec<CargoAnchorPoint>,
    pub cargo_items: Vec<CargoItem>,
    pub route_segments: Vec<CargoRouteSegment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExactCoordinate {
    /// Exact centre-of-mass coordinate = numerator_g_twice_mm / denominator_2g.
    pub numerator_g_twice_mm: String,
    pub denominator_2g: String,
    pub unit: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoMassPoint {
    pub item_id: String,
    pub mass_g: u64,
    pub x_min_mm: u64,
    pub y_min_from_centerline_mm: i64,
    pub z_min_from_floor_mm: u64,
    pub length_mm: u64,
    pub width_mm: u64,
    pub height_mm: u64,
    /// Exact centre coordinate in half-millimetre units.
    pub x_center_twice_mm_from_front_axle: String,
    pub y_center_twice_mm_from_vehicle_centerline: String,
    pub z_center_twice_mm_from_vehicle_datum: String,
    /// Integer-mm enclosure for downstream tools that do not accept rational coordinates.
    pub x_center_floor_mm_from_front_axle: i64,
    pub x_center_ceil_mm_from_front_axle: i64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
    pub placement_evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutSegmentReport {
    pub sequence_index: u32,
    pub segment_id: String,
    pub distance_m: u64,
    pub loaded_item_ids: Vec<String>,
    pub events_before: Vec<CargoLoadEvent>,
    pub cargo_mass_g: u64,
    pub cargo_volume_mm3: String,
    pub usable_volume_mm3: String,
    pub volume_utilization_bps: u32,
    pub payload_work_numerator_g_m: String,
    pub cargo_centroid_x_from_front_axle_mm: Option<ExactCoordinate>,
    pub cargo_centroid_y_from_vehicle_centerline_mm: Option<ExactCoordinate>,
    pub cargo_centroid_z_from_vehicle_datum_mm: Option<ExactCoordinate>,
    pub mass_points: Vec<CargoMassPoint>,
    pub restraint_declaration_count: u64,
    pub restraint_declarations: Vec<RestraintDeclaration>,
    pub restraint_records_without_capacity_reference: u64,
    /// Presence of declarations is not restraint adequacy or regulatory compliance.
    pub restraint_declarations_present: bool,
    pub geometry_status: Feasibility,
    pub claim_ceiling: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutTournamentInput {
    pub schema_version: String,
    /// Each candidate has its own vehicle/body datum and loading/restraint map.
    /// The customer cargo item manifest and route/load-unload event identity must match.
    pub candidates: Vec<CargoLayoutInput>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutTournamentReport {
    pub schema_version: String,
    pub input_sha256: String,
    pub shared_route_manifest_sha256: String,
    pub shared_cargo_item_manifest_sha256: String,
    pub shared_route_state_sha256: String,
    pub total_route_distance_m: u64,
    pub payload_tonne_km_numerator_g_m: String,
    pub payload_tonne_km_denominator_g_m: String,
    pub geometry_valid_candidate_count: u64,
    pub rejected_candidate_count: u64,
    pub candidate_reports: Vec<CargoLayoutCandidateTournamentReport>,
    pub report_sha256: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CargoLayoutCandidateDisposition {
    GeometryValid,
    Rejected,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutCandidateTournamentReport {
    pub candidate_id: String,
    pub configuration_sha256: String,
    pub candidate_input_sha256: String,
    pub disposition: CargoLayoutCandidateDisposition,
    pub rejection_reason: Option<String>,
    pub report: Option<CargoLayoutReport>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutAxleProjectionInput {
    pub schema_version: String,
    pub cargo_layout_input: CargoLayoutInput,
    /// Digest of the base (no cargo) vehicle mass configuration; must equal the layout identity.
    pub base_vehicle_mass_configuration_sha256: String,
    /// Includes cab/chassis, battery, body conversion, occupants, options and equipment, but no cargo.
    pub base_vehicle_mass_model: MassModel,
    pub route_sequence_index: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutAxleProjectionReport {
    pub schema_version: String,
    pub input_sha256: String,
    pub source_cargo_layout_input_sha256: String,
    pub source_cargo_layout_report_sha256: String,
    pub candidate_id: String,
    pub configuration_sha256: String,
    pub segment_id: String,
    pub sequence_index: u32,
    pub cargo_mass_g: u64,
    pub base_vehicle_mass_model_sha256: String,
    /// Every cargo item CoM uses its integer floor x coordinate; this maximizes the static front reaction.
    pub front_axle_worst_case: super::RationalMass,
    /// Every cargo item CoM uses its integer ceiling x coordinate; this maximizes the static rear reaction.
    pub rear_axle_worst_case: super::RationalMass,
    pub total_mass_g: u64,
    pub gvm_limit_g: u64,
    pub within_gvm: bool,
    pub projection_status: Feasibility,
    /// Full endpoint scenarios retained for audit; only the corresponding worst axle is used above.
    pub all_items_at_x_floor: MassReport,
    pub all_items_at_x_ceil: MassReport,
    pub authority: CargoAxleProjectionAuthority,
    pub report_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoAxleProjectionAuthority {
    pub static_longitudinal_two_axle_projection_claim: bool,
    pub individual_wheel_load_claim: bool,
    pub suspension_or_tyre_qualification_claim: bool,
    pub dynamic_load_transfer_claim: bool,
    pub restraint_adequacy_claim: bool,
    pub structural_qualification_claim: bool,
    pub braking_or_handling_claim: bool,
    pub road_use_approval_claim: bool,
    pub homologation_claim: bool,
    pub field_validation_claim: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutAuthority {
    pub restraint_adequacy_claim: bool,
    pub wheel_load_qualification_claim: bool,
    pub dynamic_load_qualification_claim: bool,
    pub structural_qualification_claim: bool,
    pub road_use_approval_claim: bool,
    pub homologation_claim: bool,
    pub field_validation_claim: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CargoLayoutReport {
    pub schema_version: String,
    pub input_sha256: String,
    pub identity: CargoLayoutIdentity,
    pub route_segment_reports: Vec<CargoLayoutSegmentReport>,
    pub total_route_distance_m: u64,
    pub payload_tonne_km_numerator_g_m: String,
    pub payload_tonne_km_denominator_g_m: String,
    pub authority: CargoLayoutAuthority,
    pub report_sha256: String,
}

/// Evaluates multiple exact vehicle/body layouts against one invariant customer manifest
/// and route/event sequence. Candidate-specific apertures and placements may differ.
pub fn evaluate_cargo_layout_tournament_json(
    raw: &str,
) -> Result<CargoLayoutTournamentReport, String> {
    const MAX_TOURNAMENT_CANDIDATES: usize = 32;
    if raw.len() > MAX_CARGO_LAYOUT_TOURNAMENT_INPUT_BYTES {
        return Err(format!("cargo-layout tournament input exceeds {MAX_CARGO_LAYOUT_TOURNAMENT_INPUT_BYTES} bytes"));
    }

    let mut input: CargoLayoutTournamentInput =
        serde_json::from_str(raw)
            .map_err(|error| format!("invalid cargo-layout tournament JSON: {error}"))?;
    if input.schema_version != CARGO_LAYOUT_TOURNAMENT_SCHEMA_VERSION {
        return Err(format!(
            "unsupported tournament schema_version: expected {CARGO_LAYOUT_TOURNAMENT_SCHEMA_VERSION}"
        ));
    }
    if input.candidates.len() < 2 || input.candidates.len() > MAX_TOURNAMENT_CANDIDATES {
        return Err(format!(
            "tournament candidate count must be in 2..={MAX_TOURNAMENT_CANDIDATES}"
        ));
    }

    for candidate in &mut input.candidates {
        normalize(candidate);
        validate_text("tournament candidate_id", &candidate.identity.candidate_id)?;
        let candidate_bytes = serde_json::to_vec(candidate)
            .map_err(|error| format!("cannot size candidate input: {error}"))?;
        if candidate_bytes.len() > MAX_CARGO_LAYOUT_INPUT_BYTES {
            return Err(format!(
                "candidate {} exceeds the {MAX_CARGO_LAYOUT_INPUT_BYTES}-byte candidate input limit",
                candidate.identity.candidate_id
            ));
        }
    }
    input.candidates.sort_by(|left, right| {
        left.identity.candidate_id.cmp(&right.identity.candidate_id)
    });

    let mut candidate_ids = BTreeSet::new();
    for candidate in &input.candidates {
        if !candidate_ids.insert(candidate.identity.candidate_id.as_str()) {
            return Err(format!(
                "duplicate tournament candidate_id: {}",
                candidate.identity.candidate_id
            ));
        }
    }

    let first = input.candidates.first()
        .ok_or_else(|| "tournament has no candidates".to_string())?;
    let shared_route_manifest_sha256 = first.identity.route_manifest_sha256.clone();
    validate_sha256("shared route_manifest_sha256", &shared_route_manifest_sha256)?;
    let cargo_item_manifest_bytes = serde_json::to_vec(&first.cargo_items)
        .map_err(|error| format!("cannot canonicalize shared cargo item manifest: {error}"))?;
    let shared_cargo_item_manifest_sha256 = sha256_hex(&cargo_item_manifest_bytes);
    let route_state_bytes = canonical_route_state_bytes(first)?;
    let shared_route_state_sha256 = sha256_hex(&route_state_bytes);

    for candidate in &input.candidates {
        if candidate.identity.route_manifest_sha256 != shared_route_manifest_sha256 {
            return Err(format!(
                "candidate {} has a different route_manifest_sha256",
                candidate.identity.candidate_id
            ));
        }
        let item_bytes = serde_json::to_vec(&candidate.cargo_items)
            .map_err(|error| format!("cannot canonicalize cargo item manifest: {error}"))?;
        if sha256_hex(&item_bytes) != shared_cargo_item_manifest_sha256 {
            return Err(format!(
                "candidate {} changes the shared customer cargo item manifest",
                candidate.identity.candidate_id
            ));
        }
        let route_bytes = canonical_route_state_bytes(candidate)?;
        if sha256_hex(&route_bytes) != shared_route_state_sha256 {
            return Err(format!(
                "candidate {} changes the shared route/load-unload event sequence",
                candidate.identity.candidate_id
            ));
        }
    }

    let normalized_input = serde_json::to_vec(&input)
        .map_err(|error| format!("cannot canonicalize cargo-layout tournament: {error}"))?;
    let input_sha256 = sha256_hex(&normalized_input);
    let (common_total_distance, common_payload_work) = calculate_manifest_payload_work(first)?;

    let mut candidate_reports = Vec::with_capacity(input.candidates.len());
    let mut feasible_candidate_count = 0_u64;
    let mut rejected_candidate_count = 0_u64;
    for candidate in input.candidates {
        let candidate_id = candidate.identity.candidate_id.clone();
        let configuration_sha256 = candidate.identity.configuration_sha256.clone();
        let candidate_bytes = serde_json::to_vec(&candidate)
            .map_err(|error| format!("cannot canonicalize candidate input: {error}"))?;
        let candidate_input_sha256 = sha256_hex(&candidate_bytes);
        match evaluate_cargo_layout_input(candidate) {
            Ok(report) => {
                if report.payload_tonne_km_numerator_g_m != common_payload_work
                    || report.total_route_distance_m != common_total_distance
                {
                    return Err(format!(
                        "candidate {candidate_id} did not preserve common payload work and route distance"
                    ));
                }
                feasible_candidate_count += 1;
                candidate_reports.push(CargoLayoutCandidateTournamentReport {
                    candidate_id,
                    configuration_sha256,
                    candidate_input_sha256,
                    disposition: CargoLayoutCandidateDisposition::GeometryValid,
                    rejection_reason: None,
                    report: Some(report),
                });
            }
            Err(error) => {
                rejected_candidate_count += 1;
                candidate_reports.push(CargoLayoutCandidateTournamentReport {
                    candidate_id,
                    configuration_sha256,
                    candidate_input_sha256,
                    disposition: CargoLayoutCandidateDisposition::Rejected,
                    rejection_reason: Some(error),
                    report: None,
                });
            }
        }
    }

    let mut tournament = CargoLayoutTournamentReport {
        schema_version: CARGO_LAYOUT_TOURNAMENT_SCHEMA_VERSION.to_string(),
        input_sha256,
        shared_route_manifest_sha256,
        shared_cargo_item_manifest_sha256,
        shared_route_state_sha256,
        total_route_distance_m: common_total_distance,
        payload_tonne_km_numerator_g_m: common_payload_work,
        payload_tonne_km_denominator_g_m: "1000000000".to_string(),
        geometry_valid_candidate_count: feasible_candidate_count,
        rejected_candidate_count,
        candidate_reports,
        report_sha256: String::new(),
    };
    let report_bytes = serde_json::to_vec(&tournament)
        .map_err(|error| format!("cannot serialize cargo-layout tournament report: {error}"))?;
    tournament.report_sha256 = sha256_hex(&report_bytes);
    Ok(tournament)
}

fn calculate_manifest_payload_work(input: &CargoLayoutInput) -> Result<(u64, String), String> {
    let items: BTreeMap<&str, &CargoItem> = input.cargo_items.iter()
        .map(|item| (item.item_id.as_str(), item))
        .collect();
    let mut onboard = BTreeSet::<String>::new();
    let mut total_distance_m = 0_u64;
    let mut payload_work = 0_u128;
    for segment in &input.route_segments {
        for event in &segment.events_before {
            let item = items.get(event.item_id.as_str()).copied()
                .ok_or_else(|| format!("shared route event references unknown item {}", event.item_id))?;
            match event.kind {
                CargoEventKind::Load => {
                    if !onboard.insert(item.item_id.clone()) {
                        return Err(format!("shared route event loads item twice: {}", item.item_id));
                    }
                }
                CargoEventKind::Unload => {
                    if !onboard.remove(&item.item_id) {
                        return Err(format!("shared route event unloads item not onboard: {}", item.item_id));
                    }
                }
            }
        }
        let segment_mass = onboard.iter().try_fold(0_u64, |sum, item_id| {
            let item = items.get(item_id.as_str()).copied()
                .ok_or_else(|| format!("shared route state references unknown item {item_id}"))?;
            sum.checked_add(item.mass_g)
                .ok_or_else(|| "shared route segment cargo mass overflow".to_string())
        })?;
        total_distance_m = total_distance_m.checked_add(segment.distance_m)
            .ok_or_else(|| "shared route total distance overflow".to_string())?;
        let segment_work = (segment_mass as u128).checked_mul(segment.distance_m as u128)
            .ok_or_else(|| "shared route payload work multiplication overflow".to_string())?;
        payload_work = payload_work.checked_add(segment_work)
            .ok_or_else(|| "shared route payload work sum overflow".to_string())?;
    }
    Ok((total_distance_m, payload_work.to_string()))
}

#[derive(Serialize)]
struct ManifestEvent<'a> {
    event_index: u32,
    kind: CargoEventKind,
    item_id: &'a str,
    evidence_tier: EvidenceTier,
    evidence_ref: &'a str,
}

#[derive(Serialize)]
struct ManifestSegment<'a> {
    sequence_index: u32,
    segment_id: &'a str,
    distance_m: u64,
    events: Vec<ManifestEvent<'a>>,
    evidence_tier: EvidenceTier,
    evidence_ref: &'a str,
}

fn canonical_route_state_bytes(input: &CargoLayoutInput) -> Result<Vec<u8>, String> {
    let segments: Vec<ManifestSegment<'_>> = input.route_segments.iter().map(|segment| {
        let events = segment.events_before.iter().map(|event| ManifestEvent {
            event_index: event.event_index,
            kind: event.kind,
            item_id: event.item_id.as_str(),
            evidence_tier: event.evidence_tier,
            evidence_ref: event.evidence_ref.as_str(),
        }).collect();
        ManifestSegment {
            sequence_index: segment.sequence_index,
            segment_id: segment.segment_id.as_str(),
            distance_m: segment.distance_m,
            events,
            evidence_tier: segment.evidence_tier,
            evidence_ref: segment.evidence_ref.as_str(),
        }
    }).collect();
    serde_json::to_vec(&segments)
        .map_err(|error| format!("cannot canonicalize route event manifest: {error}"))
}

/// Projects one validated 3D cargo segment into the existing static longitudinal two-axle mass model.
///
/// The base mass model must contain the exact non-cargo vehicle state and no cargo loads.
/// Cargo item x-centres are bounded by integer floor/ceiling coordinates emitted by the 3D
/// geometry evaluator. All-floor placement gives the maximum front axle reaction; all-ceil
/// placement gives the maximum rear axle reaction. This is conservative with respect to the
/// half-millimetre rounding envelope, not with respect to measured placement uncertainty.
pub fn evaluate_cargo_layout_axle_projection_json(
    raw: &str,
) -> Result<CargoLayoutAxleProjectionReport, String> {
    if raw.len() > MAX_CARGO_LAYOUT_AXLE_PROJECTION_INPUT_BYTES {
        return Err(format!("cargo axle projection input exceeds {MAX_CARGO_LAYOUT_AXLE_PROJECTION_INPUT_BYTES} bytes"));
    }
    let input: CargoLayoutAxleProjectionInput = serde_json::from_str(raw)
        .map_err(|error| format!("invalid cargo axle projection JSON: {error}"))?;
    if input.schema_version != CARGO_LAYOUT_AXLE_PROJECTION_SCHEMA_VERSION {
        return Err(format!("unsupported schema_version: expected {CARGO_LAYOUT_AXLE_PROJECTION_SCHEMA_VERSION}"));
    }
    if input.base_vehicle_mass_configuration_sha256
        != input.cargo_layout_input.identity.configuration_sha256
    {
        return Err("base vehicle mass configuration digest does not match the cargo layout configuration".to_string());
    }

    let layout_report = evaluate_cargo_layout_input(input.cargo_layout_input)?;
    let segment = layout_report.route_segment_reports.iter()
        .find(|report| report.sequence_index == input.route_sequence_index)
        .ok_or_else(|| format!("cargo layout report has no route sequence {}", input.route_sequence_index))?;

    let base = &input.base_vehicle_mass_model;
    validate_base_mass_model(base)?;
    if base.loads.iter().any(|load| load.kind == LoadKind::CargoPayload) {
        return Err("base vehicle mass model must not already contain cargo loads".to_string());
    }

    let mut ids = BTreeSet::new();
    let mut observed_cargo_mass = 0_u64;
    let mut floor_model = base.clone();
    let mut ceil_model = base.clone();
    for point in &segment.mass_points {
        validate_text_local("cargo item id", &point.item_id)?;
        validate_text_local("cargo item evidence reference", &point.evidence_ref)?;
        validate_text_local("cargo placement evidence reference", &point.placement_evidence_ref)?;
        if point.mass_g == 0 || !ids.insert(point.item_id.as_str()) {
            return Err(format!("cargo segment contains a zero-mass or duplicate item {}", point.item_id));
        }
        if point.x_center_ceil_mm_from_front_axle < point.x_center_floor_mm_from_front_axle
            || i128::from(point.x_center_ceil_mm_from_front_axle)
                - i128::from(point.x_center_floor_mm_from_front_axle) > 1
        {
            return Err(format!("cargo item {} has an invalid CoM integer enclosure", point.item_id));
        }
        let wheelbase = i128::from(base.wheelbase_mm);
        let minimum_x = -i128::from(base.front_overhang_limit_mm);
        let maximum_x = wheelbase + i128::from(base.rear_overhang_limit_mm);
        if i128::from(point.x_center_floor_mm_from_front_axle) < minimum_x
            || i128::from(point.x_center_ceil_mm_from_front_axle) > maximum_x
        {
            return Err(format!("cargo item {} CoM enclosure lies outside the declared vehicle overhang limits", point.item_id));
        }
        observed_cargo_mass = observed_cargo_mass.checked_add(point.mass_g)
            .ok_or_else(|| "cargo mass point sum overflow".to_string())?;

        let evidence_ref = format!(
            "item={};placement={}",
            point.evidence_ref, point.placement_evidence_ref
        );
        let id = format!("spatial-cargo:{}", point.item_id);
        if floor_model.loads.iter().any(|load| load.id == id) {
            return Err(format!("base vehicle load ID collides with cargo item {id}"));
        }
        floor_model.loads.push(PointLoad {
            id: id.clone(),
            kind: LoadKind::CargoPayload,
            mass_g: point.mass_g,
            x_from_front_axle_mm: point.x_center_floor_mm_from_front_axle,
            evidence_tier: point.evidence_tier,
            evidence_ref: evidence_ref.clone(),
        });
        ceil_model.loads.push(PointLoad {
            id,
            kind: LoadKind::CargoPayload,
            mass_g: point.mass_g,
            x_from_front_axle_mm: point.x_center_ceil_mm_from_front_axle,
            evidence_tier: point.evidence_tier,
            evidence_ref,
        });
    }

    let loaded_ids: BTreeSet<&str> = segment.loaded_item_ids.iter().map(String::as_str).collect();
    if ids != loaded_ids {
        return Err("cargo mass point IDs do not match the segment's loaded manifest".to_string());
    }
    if observed_cargo_mass != segment.cargo_mass_g {
        return Err("cargo mass points do not reconcile with the segment cargo mass".to_string());
    }

    let base_vehicle_mass_model_sha256 = sha256_hex(
        &serde_json::to_vec(base)
            .map_err(|error| format!("cannot hash base vehicle mass model: {error}"))?,
    );
    let floor_report = evaluate_mass(&floor_model)?;
    let ceil_report = evaluate_mass(&ceil_model)?;
    if floor_report.total_mass_g != ceil_report.total_mass_g
        || floor_report.actual_cargo_payload_g != ceil_report.actual_cargo_payload_g
    {
        return Err("floor/ceiling axle scenarios changed total mass or cargo payload".to_string());
    }

    let within_gvm = floor_report.within_gvm && ceil_report.within_gvm;
    // Both endpoints are checked: floor maximizes front / minimizes rear; ceiling
    // minimizes front / maximizes rear. This catches static wheel-lift reactions as well
    // as upper axle overloads across the whole half-millimetre coordinate enclosure.
    let front_ok = floor_report.front_axle.within_limit
        && ceil_report.front_axle.within_limit;
    let rear_ok = floor_report.rear_axle.within_limit
        && ceil_report.rear_axle.within_limit;
    let projection_status = if within_gvm && front_ok && rear_ok {
        Feasibility::Feasible
    } else {
        Feasibility::Infeasible
    };

    let mut report = CargoLayoutAxleProjectionReport {
        schema_version: CARGO_LAYOUT_AXLE_PROJECTION_SCHEMA_VERSION.to_string(),
        input_sha256: sha256_hex(raw.as_bytes()),
        source_cargo_layout_input_sha256: layout_report.input_sha256.clone(),
        source_cargo_layout_report_sha256: layout_report.report_sha256.clone(),
        candidate_id: layout_report.identity.candidate_id.clone(),
        configuration_sha256: layout_report.identity.configuration_sha256.clone(),
        segment_id: segment.segment_id.clone(),
        sequence_index: segment.sequence_index,
        cargo_mass_g: segment.cargo_mass_g,
        base_vehicle_mass_model_sha256,
        front_axle_worst_case: floor_report.front_axle.clone(),
        rear_axle_worst_case: ceil_report.rear_axle.clone(),
        total_mass_g: floor_report.total_mass_g,
        gvm_limit_g: floor_report.gvm_limit_g,
        within_gvm,
        projection_status,
        all_items_at_x_floor: floor_report,
        all_items_at_x_ceil: ceil_report,
        authority: CargoAxleProjectionAuthority {
            static_longitudinal_two_axle_projection_claim: true,
            individual_wheel_load_claim: false,
            suspension_or_tyre_qualification_claim: false,
            dynamic_load_transfer_claim: false,
            restraint_adequacy_claim: false,
            structural_qualification_claim: false,
            braking_or_handling_claim: false,
            road_use_approval_claim: false,
            homologation_claim: false,
            field_validation_claim: false,
        },
        report_sha256: String::new(),
    };
    let report_bytes = serde_json::to_vec(&report)
        .map_err(|error| format!("cannot serialize cargo axle projection report: {error}"))?;
    report.report_sha256 = sha256_hex(&report_bytes);
    Ok(report)
}

fn validate_text_local(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(format!("{name} must be non-empty and at most 512 bytes"));
    }
    Ok(())
}

fn validate_base_mass_model(model: &MassModel) -> Result<(), String> {
    if model.gvm_limit_g == 0 || model.front_axle_limit_g == 0
        || model.rear_axle_limit_g == 0 || model.wheelbase_mm == 0
    {
        return Err("base vehicle mass model limits and wheelbase must be positive".to_string());
    }
    let axle_sum = model.base_front_axle_load_g.checked_add(model.base_rear_axle_load_g)
        .ok_or_else(|| "base vehicle axle mass sum overflow".to_string())?;
    if axle_sum != model.base_mass_g {
        return Err("base vehicle front/rear axle loads must sum to base_mass_g".to_string());
    }
    validate_text_local("base vehicle mass evidence reference", &model.base_evidence_ref)?;
    let wheelbase = i128::from(model.wheelbase_mm);
    let minimum = -i128::from(model.front_overhang_limit_mm);
    let maximum = wheelbase + i128::from(model.rear_overhang_limit_mm);
    let mut load_ids = BTreeSet::new();
    for load in &model.loads {
        validate_text_local("base vehicle load id", &load.id)?;
        validate_text_local("base vehicle load evidence reference", &load.evidence_ref)?;
        if load.mass_g == 0 || !load_ids.insert(load.id.as_str()) {
            return Err("base vehicle loads must have positive mass and unique IDs".to_string());
        }
        if load.kind == LoadKind::CargoPayload {
            return Err("base vehicle mass model must not contain cargo loads".to_string());
        }
        let x = i128::from(load.x_from_front_axle_mm);
        if x < minimum || x > maximum {
            return Err(format!("base vehicle load {} lies outside the declared overhang envelope", load.id));
        }
    }
    Ok(())
}

/// Evaluates a declared, event-indexed 3D cargo state.
///
/// This validates axis-aligned box fit, collision-free placement, manifest transitions,
/// door-aperture cross-section fit, exact mass/volume accounting and CoM moments.
/// It does not infer cargo restraint capacity, swept loading paths, wheel loads,
/// structural adequacy, dynamic vehicle response or road safety.
pub fn evaluate_cargo_layout_json(raw: &str) -> Result<CargoLayoutReport, String> {
    if raw.len() > MAX_CARGO_LAYOUT_INPUT_BYTES {
        return Err(format!(
            "cargo-layout input exceeds {MAX_CARGO_LAYOUT_INPUT_BYTES} bytes"
        ));
    }
    let input: CargoLayoutInput =
        serde_json::from_str(raw).map_err(|error| format!("invalid cargo-layout JSON: {error}"))?;
    evaluate_cargo_layout_input(input)
}

fn evaluate_cargo_layout_input(mut input: CargoLayoutInput) -> Result<CargoLayoutReport, String> {
    normalize(&mut input);
    validate_static_geometry(&input)?;

    let normalized = serde_json::to_vec(&input)
        .map_err(|error| format!("cannot canonicalize cargo-layout input: {error}"))?;
    let input_sha256 = sha256_hex(&normalized);

    let items: BTreeMap<&str, &CargoItem> = input
        .cargo_items
        .iter()
        .map(|item| (item.item_id.as_str(), item))
        .collect();
    let apertures: BTreeMap<&str, &LoadingAperture> = input
        .apertures
        .iter()
        .map(|aperture| (aperture.aperture_id.as_str(), aperture))
        .collect();
    let anchors: BTreeMap<&str, &CargoAnchorPoint> = input
        .anchor_points
        .iter()
        .map(|anchor| (anchor.anchor_id.as_str(), anchor))
        .collect();

    let mut onboard = BTreeSet::<String>::new();
    let mut reports = Vec::with_capacity(input.route_segments.len());
    let mut total_route_distance_m = 0_u64;
    let mut payload_work_numerator = 0_u128;

    for segment in &input.route_segments {
        apply_events(&segment.events_before, &mut onboard, &items, &apertures)?;
        let placements: BTreeMap<&str, &CargoPlacement> = segment
            .placements
            .iter()
            .map(|placement| (placement.item_id.as_str(), placement))
            .collect();
        let placed_ids: BTreeSet<String> =
            placements.keys().map(|item_id| (*item_id).to_string()).collect();
        if placed_ids != onboard {
            return Err(format!(
                "segment {} placements do not exactly match the event-derived onboard manifest",
                segment.segment_id
            ));
        }

        let mut boxes = Vec::with_capacity(segment.placements.len());
        let mut mass_points = Vec::with_capacity(segment.placements.len());
        let mut cargo_mass_g = 0_u64;
        let mut cargo_volume_mm3 = 0_u128;
        let mut x_moment = 0_i128;
        let mut y_moment = 0_i128;
        let mut z_moment = 0_i128;

        for placement in &segment.placements {
            let item = items
                .get(placement.item_id.as_str())
                .copied()
                .ok_or_else(|| format!("unknown cargo item {}", placement.item_id))?;
            let bounds = item_bounds(item, placement)?;
            validate_item_in_bay(item, placement, &bounds, &input.cargo_bay, &segment.segment_id)?;
            for obstruction in &input.obstructions {
                let obstruction_bounds = box_bounds(obstruction)?;
                if overlaps(&bounds, &obstruction_bounds) {
                    return Err(format!(
                        "segment {} item {} overlaps obstruction {}",
                        segment.segment_id, item.item_id, obstruction.box_id
                    ));
                }
            }
            for other in &boxes {
                if overlaps(&bounds, other) {
                    return Err(format!(
                        "segment {} item {} overlaps another cargo item",
                        segment.segment_id, item.item_id
                    ));
                }
            }
            boxes.push(bounds);

            cargo_mass_g = cargo_mass_g
                .checked_add(item.mass_g)
                .ok_or_else(|| "segment cargo mass overflow".to_string())?;
            let volume = box_volume(item.length_mm, item.width_mm, item.height_mm)?;
            cargo_volume_mm3 = cargo_volume_mm3
                .checked_add(volume)
                .ok_or_else(|| "segment cargo volume overflow".to_string())?;

            let x_twice = centre_twice_x(&input.cargo_bay, item, placement)?;
            let y_twice = centre_twice_y(item, placement)?;
            let z_twice = centre_twice_z(&input.cargo_bay, item, placement)?;
            x_moment = add_moment(x_moment, item.mass_g, x_twice)?;
            y_moment = add_moment(y_moment, item.mass_g, y_twice)?;
            z_moment = add_moment(z_moment, item.mass_g, z_twice)?;

            mass_points.push(CargoMassPoint {
                item_id: item.item_id.clone(),
                mass_g: item.mass_g,
                x_min_mm: placement.x_min_mm,
                y_min_from_centerline_mm: placement.y_min_from_centerline_mm,
                z_min_from_floor_mm: placement.z_min_from_floor_mm,
                length_mm: item.length_mm,
                width_mm: item.width_mm,
                height_mm: item.height_mm,
                x_center_twice_mm_from_front_axle: x_twice.to_string(),
                y_center_twice_mm_from_vehicle_centerline: y_twice.to_string(),
                z_center_twice_mm_from_vehicle_datum: z_twice.to_string(),
                x_center_floor_mm_from_front_axle: div_floor_two(x_twice)?,
                x_center_ceil_mm_from_front_axle: div_ceil_two(x_twice)?,
                evidence_tier: item.evidence_tier,
                evidence_ref: item.evidence_ref.clone(),
                placement_evidence_ref: placement.evidence_ref.clone(),
            });
        }

        mass_points.sort_by(|left, right| left.item_id.cmp(&right.item_id));
        let restraint_report = validate_restraint_declarations(
            &segment.restraint_declarations,
            &onboard,
            &items,
            &anchors,
        )?;
        let bay_volume = box_volume(
            input.cargo_bay.length_mm,
            u64::try_from(input.cargo_bay.lateral_max_from_centerline_mm as i128
                - input.cargo_bay.lateral_min_from_centerline_mm as i128)
                .map_err(|_| "cargo bay lateral width is invalid".to_string())?,
            input.cargo_bay.clear_height_mm,
        )?;
        let obstruction_volume = input.obstructions.iter().try_fold(0_u128, |sum, obstruction| {
            sum.checked_add(box_volume(
                obstruction.length_mm,
                obstruction.width_mm,
                obstruction.height_mm,
            )?)
            .ok_or_else(|| "obstruction volume sum overflow".to_string())
        })?;
        let usable_volume = bay_volume
            .checked_sub(obstruction_volume)
            .ok_or_else(|| "obstruction volume exceeds cargo-bay volume".to_string())?;
        if cargo_volume_mm3 > usable_volume {
            return Err(format!("segment {} cargo volume exceeds usable bay volume", segment.segment_id));
        }

        let volume_utilization_bps = if usable_volume == 0 {
            return Err("usable cargo-bay volume must be positive".to_string());
        } else {
            u32::try_from(
                cargo_volume_mm3
                    .checked_mul(10_000)
                    .ok_or_else(|| "cargo volume utilization overflow".to_string())?
                    / usable_volume,
            )
            .map_err(|_| "cargo volume utilization does not fit u32".to_string())?
        };

        total_route_distance_m = total_route_distance_m
            .checked_add(segment.distance_m)
            .ok_or_else(|| "total route distance overflow".to_string())?;
        let segment_work = (cargo_mass_g as u128)
            .checked_mul(segment.distance_m as u128)
            .ok_or_else(|| "segment payload work overflow".to_string())?;
        payload_work_numerator = payload_work_numerator
            .checked_add(segment_work)
            .ok_or_else(|| "payload work sum overflow".to_string())?;

        let denominator = if cargo_mass_g == 0 {
            None
        } else {
            Some(cargo_mass_g.checked_mul(2)
                .ok_or_else(|| "cargo centroid denominator overflow".to_string())?)
        };
        let coordinate = |numerator: i128, unit: &str| -> Option<ExactCoordinate> {
            denominator.map(|denominator| ExactCoordinate {
                numerator_g_twice_mm: numerator.to_string(),
                denominator_2g: denominator.to_string(),
                unit: unit.to_string(),
            })
        };
        reports.push(CargoLayoutSegmentReport {
            sequence_index: segment.sequence_index,
            segment_id: segment.segment_id.clone(),
            distance_m: segment.distance_m,
            loaded_item_ids: onboard.iter().cloned().collect(),
            events_before: segment.events_before.clone(),
            cargo_mass_g,
            cargo_volume_mm3: cargo_volume_mm3.to_string(),
            usable_volume_mm3: usable_volume.to_string(),
            volume_utilization_bps,
            payload_work_numerator_g_m: segment_work.to_string(),
            cargo_centroid_x_from_front_axle_mm: coordinate(x_moment, "mm_from_front_axle"),
            cargo_centroid_y_from_vehicle_centerline_mm: coordinate(y_moment, "mm_from_vehicle_centerline"),
            cargo_centroid_z_from_vehicle_datum_mm: coordinate(z_moment, "mm_from_vehicle_datum"),
            mass_points,
            restraint_declaration_count: restraint_report.declaration_count,
            restraint_declarations: segment.restraint_declarations.clone(),
            restraint_records_without_capacity_reference: restraint_report.without_capacity_reference,
            restraint_declarations_present: restraint_report.all_items_have_declarations,
            geometry_status: Feasibility::Feasible,
            claim_ceiling: "Axis-aligned 3D cargo-bay placement, manifest-state, aperture cross-section, mass, volume and CoM-moment bookkeeping only. No swept loading path, securement adequacy, wheel load, dynamic, structural, braking, handling, crash, homologation or field claim.".to_string(),
        });
    }

    let mut report = CargoLayoutReport {
        schema_version: CARGO_LAYOUT_SCHEMA_VERSION.to_string(),
        input_sha256,
        identity: input.identity,
        route_segment_reports: reports,
        total_route_distance_m,
        payload_tonne_km_numerator_g_m: payload_work_numerator.to_string(),
        payload_tonne_km_denominator_g_m: "1000000000".to_string(),
        authority: CargoLayoutAuthority {
            restraint_adequacy_claim: false,
            wheel_load_qualification_claim: false,
            dynamic_load_qualification_claim: false,
            structural_qualification_claim: false,
            road_use_approval_claim: false,
            homologation_claim: false,
            field_validation_claim: false,
        },
        report_sha256: String::new(),
    };
    let report_bytes = serde_json::to_vec(&report)
        .map_err(|error| format!("cannot serialize cargo-layout report: {error}"))?;
    report.report_sha256 = sha256_hex(&report_bytes);
    Ok(report)
}

struct RestraintSummary {
    declaration_count: u64,
    without_capacity_reference: u64,
    all_items_have_declarations: bool,
}

#[derive(Clone, Copy)]
struct BoxBounds {
    x_min: u64,
    x_max: u64,
    y_min: i64,
    y_max: i64,
    z_min: u64,
    z_max: u64,
}

fn normalize(input: &mut CargoLayoutInput) {
    input.apertures.sort_by(|a, b| a.aperture_id.cmp(&b.aperture_id));
    input.obstructions.sort_by(|a, b| a.box_id.cmp(&b.box_id));
    input.anchor_points.sort_by(|a, b| a.anchor_id.cmp(&b.anchor_id));
    input.cargo_items.sort_by(|a, b| a.item_id.cmp(&b.item_id));
    input.route_segments.sort_by_key(|segment| segment.sequence_index);
    for segment in &mut input.route_segments {
        segment.placements.sort_by(|a, b| a.item_id.cmp(&b.item_id));
        segment.restraint_declarations.sort_by(|a, b| a.restraint_id.cmp(&b.restraint_id));
        segment.events_before.sort_by_key(|event| event.event_index);
    }
}

fn validate_static_geometry(input: &CargoLayoutInput) -> Result<(), String> {
    if input.schema_version != CARGO_LAYOUT_SCHEMA_VERSION {
        return Err(format!("unsupported schema_version: expected {CARGO_LAYOUT_SCHEMA_VERSION}"));
    }
    validate_text("candidate_id", &input.identity.candidate_id)?;
    validate_text("datum_id", &input.identity.datum_id)?;
    validate_text("datum_evidence_ref", &input.identity.datum_evidence_ref)?;
    validate_sha256("configuration_sha256", &input.identity.configuration_sha256)?;
    validate_sha256("cargo_geometry_sha256", &input.identity.cargo_geometry_sha256)?;
    validate_sha256("route_manifest_sha256", &input.identity.route_manifest_sha256)?;

    let bay = &input.cargo_bay;
    if bay.length_mm == 0 || bay.clear_height_mm == 0
        || bay.lateral_max_from_centerline_mm <= bay.lateral_min_from_centerline_mm
    {
        return Err("cargo-bay dimensions and lateral interval must be positive".to_string());
    }
    validate_text("cargo bay evidence_ref", &bay.evidence_ref)?;
    let bay_width = u64::try_from(
        bay.lateral_max_from_centerline_mm as i128 - bay.lateral_min_from_centerline_mm as i128,
    )
    .map_err(|_| "cargo-bay lateral width does not fit u64".to_string())?;
    box_volume(bay.length_mm, bay_width, bay.clear_height_mm)?;

    if input.apertures.is_empty() || input.apertures.len() > MAX_APERTURES {
        return Err(format!("aperture count must be in 1..={MAX_APERTURES}"));
    }
    if input.obstructions.len() > MAX_OBSTRUCTIONS {
        return Err(format!("obstruction count exceeds {MAX_OBSTRUCTIONS}"));
    }
    if input.anchor_points.len() > MAX_ANCHORS {
        return Err(format!("anchor point count exceeds {MAX_ANCHORS}"));
    }
    if input.cargo_items.is_empty() || input.cargo_items.len() > MAX_CARGO_ITEMS {
        return Err(format!("cargo item count must be in 1..={MAX_CARGO_ITEMS}"));
    }
    if input.route_segments.is_empty() || input.route_segments.len() > MAX_ROUTE_SEGMENTS {
        return Err(format!("route segment count must be in 1..={MAX_ROUTE_SEGMENTS}"));
    }

    let mut aperture_ids = BTreeSet::new();
    for aperture in &input.apertures {
        validate_text("aperture_id", &aperture.aperture_id)?;
        validate_text("aperture evidence_ref", &aperture.evidence_ref)?;
        if !aperture_ids.insert(aperture.aperture_id.as_str()) {
            return Err(format!("duplicate aperture_id: {}", aperture.aperture_id));
        }
        if aperture.clear_width_mm == 0 || aperture.clear_height_mm == 0 {
            return Err(format!("aperture {} has zero clear dimension", aperture.aperture_id));
        }
    }

    let mut obstruction_ids = BTreeSet::new();
    let mut obstruction_boxes = Vec::with_capacity(input.obstructions.len());
    for obstruction in &input.obstructions {
        validate_text("obstruction box_id", &obstruction.box_id)?;
        validate_text("obstruction evidence_ref", &obstruction.evidence_ref)?;
        if !obstruction_ids.insert(obstruction.box_id.as_str()) {
            return Err(format!("duplicate obstruction box_id: {}", obstruction.box_id));
        }
        let bounds = box_bounds(obstruction)?;
        validate_bounds_in_bay(&bounds, bay, &obstruction.box_id)?;
        for other in &obstruction_boxes {
            if overlaps(&bounds, other) {
                return Err(format!("obstructions overlap at {}", obstruction.box_id));
            }
        }
        obstruction_boxes.push(bounds);
    }

    let mut anchor_ids = BTreeSet::new();
    for anchor in &input.anchor_points {
        validate_text("anchor_id", &anchor.anchor_id)?;
        validate_text("anchor evidence_ref", &anchor.evidence_ref)?;
        if !anchor_ids.insert(anchor.anchor_id.as_str()) {
            return Err(format!("duplicate anchor_id: {}", anchor.anchor_id));
        }
        if anchor.x_mm > bay.length_mm
            || anchor.y_from_centerline_mm < bay.lateral_min_from_centerline_mm
            || anchor.y_from_centerline_mm > bay.lateral_max_from_centerline_mm
            || anchor.z_from_floor_mm > bay.clear_height_mm
        {
            return Err(format!("anchor {} lies outside cargo-bay datum envelope", anchor.anchor_id));
        }
    }

    let mut item_ids = BTreeSet::new();
    for item in &input.cargo_items {
        validate_text("cargo item_id", &item.item_id)?;
        validate_text("cargo item evidence_ref", &item.evidence_ref)?;
        if !item_ids.insert(item.item_id.as_str()) {
            return Err(format!("duplicate cargo item_id: {}", item.item_id));
        }
        if item.mass_g == 0 || item.length_mm == 0 || item.width_mm == 0 || item.height_mm == 0 {
            return Err(format!("cargo item {} has zero mass or dimension", item.item_id));
        }
        box_volume(item.length_mm, item.width_mm, item.height_mm)?;
        check_com_offset("x", item.com_offset_x_mm, item.length_mm, &item.item_id)?;
        check_com_offset("y", item.com_offset_y_mm, item.width_mm, &item.item_id)?;
        check_com_offset("z", item.com_offset_z_mm, item.height_mm, &item.item_id)?;
    }

    let mut segment_ids = BTreeSet::new();
    let mut sequence_ids = BTreeSet::new();
    for segment in &input.route_segments {
        validate_text("segment_id", &segment.segment_id)?;
        validate_text("segment evidence_ref", &segment.evidence_ref)?;
        if segment.distance_m == 0 {
            return Err(format!("segment {} distance_m must be positive", segment.segment_id));
        }
        if segment.placements.len() > MAX_PLACEMENTS_PER_SEGMENT {
            return Err(format!("segment {} placement count exceeds {MAX_PLACEMENTS_PER_SEGMENT}", segment.segment_id));
        }
        if segment.events_before.len() > MAX_EVENTS_PER_SEGMENT {
            return Err(format!("segment {} event count exceeds {MAX_EVENTS_PER_SEGMENT}", segment.segment_id));
        }
        if segment.restraint_declarations.len() > MAX_RESTRAINTS_PER_SEGMENT {
            return Err(format!("segment {} restraint count exceeds {MAX_RESTRAINTS_PER_SEGMENT}", segment.segment_id));
        }
        if !segment_ids.insert(segment.segment_id.as_str()) {
            return Err(format!("duplicate segment_id: {}", segment.segment_id));
        }
        if !sequence_ids.insert(segment.sequence_index) {
            return Err(format!("duplicate sequence_index: {}", segment.sequence_index));
        }
        let event_indices: BTreeSet<u32> =
            segment.events_before.iter().map(|event| event.event_index).collect();
        if event_indices.len() != segment.events_before.len() {
            return Err(format!("segment {} has duplicate event_index", segment.segment_id));
        }
        for (expected, actual) in event_indices.iter().enumerate() {
            if *actual as usize != expected {
                return Err(format!("segment {} event indices must be contiguous from zero", segment.segment_id));
            }
        }
        for event in &segment.events_before {
            validate_text("event evidence_ref", &event.evidence_ref)?;
            validate_text("event item_id", &event.item_id)?;
            validate_text("event aperture_id", &event.aperture_id)?;
        }
    }
    for (expected, actual) in sequence_ids.iter().enumerate() {
        if *actual as usize != expected {
            return Err("route segment sequence indices must be contiguous from zero".to_string());
        }
    }
    Ok(())
}

fn validate_text(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(format!("{name} must be non-empty and at most 512 bytes"));
    }
    Ok(())
}

fn validate_sha256(name: &str, value: &str) -> Result<(), String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("{name} must be 64 hexadecimal characters"));
    }
    Ok(())
}

fn check_com_offset(axis: &str, offset: i64, dimension: u64, item_id: &str) -> Result<(), String> {
    let twice_offset = (offset as i128).abs().checked_mul(2)
        .ok_or_else(|| format!("cargo item {item_id} CoM offset overflow"))?;
    if twice_offset > dimension as i128 {
        return Err(format!("cargo item {item_id} CoM {axis} offset lies outside its box"));
    }
    Ok(())
}

fn box_volume(length: u64, width: u64, height: u64) -> Result<u128, String> {
    (length as u128)
        .checked_mul(width as u128)
        .and_then(|value| value.checked_mul(height as u128))
        .ok_or_else(|| "cuboid volume overflow".to_string())
}

fn box_bounds(obstruction: &CargoBox) -> Result<BoxBounds, String> {
    if obstruction.length_mm == 0 || obstruction.width_mm == 0 || obstruction.height_mm == 0 {
        return Err(format!("obstruction {} has zero dimension", obstruction.box_id));
    }
    Ok(BoxBounds {
        x_min: obstruction.x_min_mm,
        x_max: obstruction.x_min_mm.checked_add(obstruction.length_mm)
            .ok_or_else(|| "obstruction longitudinal bound overflow".to_string())?,
        y_min: obstruction.y_min_from_centerline_mm,
        y_max: obstruction.y_min_from_centerline_mm.checked_add(
            i64::try_from(obstruction.width_mm).map_err(|_| "obstruction width exceeds signed range".to_string())?
        ).ok_or_else(|| "obstruction lateral bound overflow".to_string())?,
        z_min: obstruction.z_min_from_floor_mm,
        z_max: obstruction.z_min_from_floor_mm.checked_add(obstruction.height_mm)
            .ok_or_else(|| "obstruction vertical bound overflow".to_string())?,
    })
}

fn item_bounds(item: &CargoItem, placement: &CargoPlacement) -> Result<BoxBounds, String> {
    Ok(BoxBounds {
        x_min: placement.x_min_mm,
        x_max: placement.x_min_mm.checked_add(item.length_mm)
            .ok_or_else(|| "cargo item longitudinal bound overflow".to_string())?,
        y_min: placement.y_min_from_centerline_mm,
        y_max: placement.y_min_from_centerline_mm.checked_add(
            i64::try_from(item.width_mm).map_err(|_| "cargo width exceeds signed range".to_string())?
        ).ok_or_else(|| "cargo item lateral bound overflow".to_string())?,
        z_min: placement.z_min_from_floor_mm,
        z_max: placement.z_min_from_floor_mm.checked_add(item.height_mm)
            .ok_or_else(|| "cargo item vertical bound overflow".to_string())?,
    })
}

fn validate_bounds_in_bay(
    bounds: &BoxBounds,
    bay: &CargoBayGeometry,
    item_id: &str,
) -> Result<(), String> {
    let bay_width_valid = bounds.y_min >= bay.lateral_min_from_centerline_mm
        && bounds.y_max <= bay.lateral_max_from_centerline_mm;
    let height_valid = bounds.z_max <= bay.clear_height_mm;
    if bounds.x_max > bay.length_mm || !bay_width_valid || !height_valid {
        return Err(format!("box {item_id} lies outside cargo-bay geometry"));
    }
    Ok(())
}

fn validate_item_in_bay(
    item: &CargoItem,
    placement: &CargoPlacement,
    bounds: &BoxBounds,
    bay: &CargoBayGeometry,
    segment_id: &str,
) -> Result<(), String> {
    validate_text("placement evidence_ref", &placement.evidence_ref)?;
    validate_bounds_in_bay(bounds, bay, &item.item_id)
        .map_err(|error| format!("segment {segment_id}: {error}"))?;
    Ok(())
}

fn overlaps(left: &BoxBounds, right: &BoxBounds) -> bool {
    left.x_min < right.x_max
        && right.x_min < left.x_max
        && left.y_min < right.y_max
        && right.y_min < left.y_max
        && left.z_min < right.z_max
        && right.z_min < left.z_max
}

fn apply_events(
    events: &[CargoLoadEvent],
    onboard: &mut BTreeSet<String>,
    items: &BTreeMap<&str, &CargoItem>,
    apertures: &BTreeMap<&str, &LoadingAperture>,
) -> Result<(), String> {
    for event in events {
        let item = items.get(event.item_id.as_str())
            .copied()
            .ok_or_else(|| format!("event references unknown cargo item {}", event.item_id))?;
        let aperture = apertures.get(event.aperture_id.as_str())
            .copied()
            .ok_or_else(|| format!("event references unknown aperture {}", event.aperture_id))?;
        validate_aperture_fit(item, aperture)?;
        match event.kind {
            CargoEventKind::Load => {
                if !onboard.insert(item.item_id.clone()) {
                    return Err(format!("load event duplicates already-onboard item {}", item.item_id));
                }
            }
            CargoEventKind::Unload => {
                if !onboard.remove(&item.item_id) {
                    return Err(format!("unload event references item not onboard: {}", item.item_id));
                }
            }
        }
    }
    Ok(())
}

fn validate_aperture_fit(item: &CargoItem, aperture: &LoadingAperture) -> Result<(), String> {
    let required_width = match aperture.face {
        LoadingFace::Rear => item.width_mm,
        LoadingFace::LeftSide | LoadingFace::RightSide => item.length_mm,
    };
    if required_width > aperture.clear_width_mm || item.height_mm > aperture.clear_height_mm {
        return Err(format!(
            "cargo item {} does not fit loading aperture {} cross-section",
            item.item_id, aperture.aperture_id
        ));
    }
    Ok(())
}

fn validate_restraint_declarations(
    declarations: &[RestraintDeclaration],
    onboard: &BTreeSet<String>,
    items: &BTreeMap<&str, &CargoItem>,
    anchors: &BTreeMap<&str, &CargoAnchorPoint>,
) -> Result<RestraintSummary, String> {
    let mut restraint_ids = BTreeSet::new();
    let mut declared_items = BTreeSet::new();
    let mut without_capacity_reference = 0_u64;
    for declaration in declarations {
        validate_text("restraint_id", &declaration.restraint_id)?;
        validate_text("restraint method", &declaration.method)?;
        validate_text("restraint evidence_ref", &declaration.evidence_ref)?;
        validate_text("restraint installation_evidence_ref", &declaration.installation_evidence_ref)?;
        if !restraint_ids.insert(declaration.restraint_id.as_str()) {
            return Err(format!("duplicate restraint_id: {}", declaration.restraint_id));
        }
        if !onboard.contains(&declaration.item_id) || !items.contains_key(declaration.item_id.as_str()) {
            return Err(format!("restraint {} references item not onboard", declaration.restraint_id));
        }
        declared_items.insert(declaration.item_id.as_str());
        if let Some(anchor_id) = declaration.anchor_id.as_deref() {
            if !anchors.contains_key(anchor_id) {
                return Err(format!("restraint {} references unknown anchor {}", declaration.restraint_id, anchor_id));
            }
        }
        match (declaration.rated_capacity_n, declaration.rated_capacity_evidence_ref.as_deref()) {
            (Some(capacity), Some(reference)) if capacity > 0 => validate_text("restraint capacity evidence_ref", reference)?,
            (None, None) => without_capacity_reference += 1,
            _ => return Err(format!("restraint {} capacity and capacity evidence must be supplied together and positive", declaration.restraint_id)),
        }
    }
    let all_items_have_declarations = onboard.iter().all(|item_id| declared_items.contains(item_id.as_str()));
    if !all_items_have_declarations {
        return Err("every loaded cargo item requires at least one restraint declaration record".to_string());
    }
    Ok(RestraintSummary {
        declaration_count: u64::try_from(declarations.len())
            .map_err(|_| "restraint declaration count does not fit u64".to_string())?,
        without_capacity_reference,
        all_items_have_declarations,
    })
}

fn centre_twice_x(
    bay: &CargoBayGeometry,
    item: &CargoItem,
    placement: &CargoPlacement,
) -> Result<i128, String> {
    (bay.x0_from_front_axle_mm as i128)
        .checked_mul(2)
        .and_then(|value| value.checked_add((placement.x_min_mm as i128) * 2))
        .and_then(|value| value.checked_add(item.length_mm as i128))
        .and_then(|value| value.checked_add((item.com_offset_x_mm as i128) * 2))
        .ok_or_else(|| "cargo item x CoM coordinate overflow".to_string())
}

fn centre_twice_y(item: &CargoItem, placement: &CargoPlacement) -> Result<i128, String> {
    (placement.y_min_from_centerline_mm as i128)
        .checked_mul(2)
        .and_then(|value| value.checked_add(item.width_mm as i128))
        .and_then(|value| value.checked_add((item.com_offset_y_mm as i128) * 2))
        .ok_or_else(|| "cargo item y CoM coordinate overflow".to_string())
}

fn centre_twice_z(
    bay: &CargoBayGeometry,
    item: &CargoItem,
    placement: &CargoPlacement,
) -> Result<i128, String> {
    (bay.floor_z_mm as i128)
        .checked_mul(2)
        .and_then(|value| value.checked_add((placement.z_min_from_floor_mm as i128) * 2))
        .and_then(|value| value.checked_add(item.height_mm as i128))
        .and_then(|value| value.checked_add((item.com_offset_z_mm as i128) * 2))
        .ok_or_else(|| "cargo item z CoM coordinate overflow".to_string())
}

fn add_moment(current: i128, mass_g: u64, centre_twice_mm: i128) -> Result<i128, String> {
    let moment = (mass_g as i128)
        .checked_mul(centre_twice_mm)
        .ok_or_else(|| "cargo CoM moment multiplication overflow".to_string())?;
    current.checked_add(moment).ok_or_else(|| "cargo CoM moment sum overflow".to_string())
}

fn div_floor_two(value: i128) -> Result<i64, String> {
    i64::try_from(value.div_euclid(2))
        .map_err(|_| "integer CoM coordinate does not fit i64".to_string())
}

fn div_ceil_two(value: i128) -> Result<i64, String> {
    let floor = value.div_euclid(2);
    let rounded = if value.rem_euclid(2) == 0 { floor } else { floor + 1 };
    i64::try_from(rounded).map_err(|_| "integer CoM coordinate does not fit i64".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const FIXTURE: &str = include_str!("../fixtures/cargo_layout_3d_synthetic_v0_1.json");
    const TOURNAMENT_FIXTURE: &str = include_str!("../fixtures/cargo_layout_tournament_3d_synthetic_v0_1.json");
    const AXLE_PROJECTION_FIXTURE: &str = include_str!("../fixtures/cargo_layout_axle_projection_synthetic_v0_1.json");

    fn fixture_value() -> Value {
        serde_json::from_str(FIXTURE).expect("cargo layout fixture must parse")
    }

    #[test]
    fn synthetic_route_has_exact_manifest_mass_volume_moments_and_payload_work() {
        let report = evaluate_cargo_layout_json(FIXTURE).unwrap();
        assert_eq!(report.route_segment_reports.len(), 2);
        let first = &report.route_segment_reports[0];
        assert_eq!(first.cargo_mass_g, 500_000);
        assert_eq!(first.events_before.len(), 2);
        assert_eq!(first.restraint_declarations.len(), 2);
        assert_eq!(first.mass_points[0].length_mm, 600);
        assert_eq!(first.mass_points[0].x_min_mm, 100);
        assert_eq!(first.cargo_volume_mm3, "192000000");
        assert_eq!(first.usable_volume_mm3, "4952500000");
        assert_eq!(first.volume_utilization_bps, 387);
        assert_eq!(first.cargo_centroid_x_from_front_axle_mm.as_ref().unwrap().numerator_g_twice_mm, "1420000000");
        assert_eq!(first.cargo_centroid_y_from_vehicle_centerline_mm.as_ref().unwrap().numerator_g_twice_mm, "60000000");
        assert_eq!(first.cargo_centroid_z_from_vehicle_datum_mm.as_ref().unwrap().numerator_g_twice_mm, "300000000");
        assert_eq!(first.cargo_centroid_x_from_front_axle_mm.as_ref().unwrap().denominator_2g, "1000000");
        assert_eq!(report.route_segment_reports[1].cargo_mass_g, 300_000);
        assert_eq!(report.payload_tonne_km_numerator_g_m, "6500000000");
        assert!(!report.authority.restraint_adequacy_claim);
    }

    #[test]
    fn item_overlap_is_rejected() {
        let mut value = fixture_value();
        value["route_segments"][0]["placements"][1]["x_min_mm"] = serde_json::json!(500);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("overlaps another cargo item"));
    }

    #[test]
    fn cargo_outside_bay_and_obstruction_overlap_are_rejected() {
        let mut value = fixture_value();
        value["route_segments"][0]["placements"][0]["z_min_from_floor_mm"] = serde_json::json!(1200);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("outside cargo-bay geometry"));

        let mut value = fixture_value();
        value["obstructions"][0]["x_min_mm"] = serde_json::json!(100);
        value["obstructions"][0]["y_min_from_centerline_mm"] = serde_json::json!(-200);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("overlaps another cargo item"));
    }

    #[test]
    fn door_aperture_cross_section_is_checked_for_load_and_unload_events() {
        let mut value = fixture_value();
        value["route_segments"][0]["events_before"][0]["aperture_id"] = serde_json::json!("too-narrow");
        value["apertures"].as_array_mut().unwrap().push(serde_json::json!({
            "aperture_id":"too-narrow","face":"rear","clear_width_mm":300,
            "clear_height_mm":500,"evidence_tier":"synthetic","evidence_ref":"synthetic:door"
        }));
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("does not fit loading aperture"));
    }

    #[test]
    fn event_state_must_match_each_segment_manifest() {
        let mut value = fixture_value();
        value["route_segments"][1]["events_before"] = serde_json::json!([]);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("do not exactly match"));
    }

    #[test]
    fn duplicate_load_or_unload_events_fail_closed() {
        let mut value = fixture_value();
        let duplicate_event = value["route_segments"][0]["events_before"][0].clone();
        value["route_segments"][0]["events_before"].as_array_mut().unwrap().push(duplicate_event);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("duplicate event_index"));

        let mut value = fixture_value();
        value["route_segments"][1]["events_before"][0]["kind"] = serde_json::json!("unload");
        value["route_segments"][1]["events_before"][0]["item_id"] = serde_json::json!("case-a");
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("unload event references item not onboard"));
    }

    #[test]
    fn every_loaded_item_requires_a_restraint_declaration_but_adequacy_is_not_claimed() {
        let mut value = fixture_value();
        value["route_segments"][0]["restraint_declarations"].as_array_mut().unwrap().pop();
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("requires at least one restraint declaration"));

        let report = evaluate_cargo_layout_json(FIXTURE).unwrap();
        assert!(report.route_segment_reports[0].restraint_declarations_present);
        assert_eq!(report.route_segment_reports[0].restraint_records_without_capacity_reference, 0);
        assert!(!report.authority.restraint_adequacy_claim);
    }

    #[test]
    fn unknown_anchor_and_capacity_without_evidence_are_rejected() {
        let mut value = fixture_value();
        value["route_segments"][0]["restraint_declarations"][0]["anchor_id"] = serde_json::json!("unknown");
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("unknown anchor"));

        let mut value = fixture_value();
        value["route_segments"][0]["restraint_declarations"][0]["rated_capacity_n"] = serde_json::json!(5000);
        value["route_segments"][0]["restraint_declarations"][0]["rated_capacity_evidence_ref"] = serde_json::Value::Null;
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("capacity and capacity evidence"));
    }

    #[test]
    fn bay_datum_changes_replayable_com_centroids_and_hashes() {
        let first = evaluate_cargo_layout_json(FIXTURE).unwrap();
        let mut value = fixture_value();
        value["cargo_bay"]["x0_from_front_axle_mm"] = serde_json::json!(650);
        let second = evaluate_cargo_layout_json(&serde_json::to_string(&value).unwrap()).unwrap();
        assert_ne!(first.report_sha256, second.report_sha256);
        assert_ne!(
            first.route_segment_reports[0].cargo_centroid_x_from_front_axle_mm.as_ref().unwrap().numerator_g_twice_mm,
            second.route_segment_reports[0].cargo_centroid_x_from_front_axle_mm.as_ref().unwrap().numerator_g_twice_mm
        );
    }

    #[test]
    fn lateral_and_vertical_placements_change_spatial_com_moments() {
        let base = evaluate_cargo_layout_json(FIXTURE).unwrap();
        let mut value = fixture_value();
        value["route_segments"][0]["placements"][1]["y_min_from_centerline_mm"] =
            serde_json::json!(-250);
        value["route_segments"][0]["placements"][1]["z_min_from_floor_mm"] =
            serde_json::json!(800);
        let shifted = evaluate_cargo_layout_json(&serde_json::to_string(&value).unwrap()).unwrap();
        let base_segment = &base.route_segment_reports[0];
        let shifted_segment = &shifted.route_segment_reports[0];
        assert_eq!(base_segment.cargo_mass_g, shifted_segment.cargo_mass_g);
        assert_ne!(
            base_segment.cargo_centroid_y_from_vehicle_centerline_mm
                .as_ref().unwrap().numerator_g_twice_mm,
            shifted_segment.cargo_centroid_y_from_vehicle_centerline_mm
                .as_ref().unwrap().numerator_g_twice_mm
        );
        assert_ne!(
            base_segment.cargo_centroid_z_from_vehicle_datum_mm
                .as_ref().unwrap().numerator_g_twice_mm,
            shifted_segment.cargo_centroid_z_from_vehicle_datum_mm
                .as_ref().unwrap().numerator_g_twice_mm
        );
    }

    #[test]
    fn item_com_offsets_are_bounded_by_declared_box_dimensions() {
        let mut value = fixture_value();
        value["cargo_items"][0]["com_offset_x_mm"] = serde_json::json!(301);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("CoM x offset lies outside its box"));
    }

    #[test]
    fn input_array_permutations_have_identical_canonical_digests() {
        let first = evaluate_cargo_layout_json(FIXTURE).unwrap();
        for iteration in 0..100 {
            let mut value = fixture_value();
            value["cargo_items"].as_array_mut().unwrap().rotate_left(iteration % 2);
            value["apertures"].as_array_mut().unwrap().reverse();
            value["obstructions"].as_array_mut().unwrap().reverse();
            value["anchor_points"].as_array_mut().unwrap().reverse();
            value["route_segments"][0]["placements"].as_array_mut().unwrap().reverse();
            value["route_segments"][0]["restraint_declarations"].as_array_mut().unwrap().reverse();
            value["route_segments"][0]["events_before"].as_array_mut().unwrap().reverse();
            let raw = serde_json::to_string(&value).unwrap();
            let next = evaluate_cargo_layout_json(&raw).unwrap();
            assert_eq!(first.input_sha256, next.input_sha256);
            assert_eq!(first.report_sha256, next.report_sha256);
        }
    }

    #[test]
    fn zero_dimensions_missing_items_and_unknown_fields_fail_closed() {
        let mut value = fixture_value();
        value["cargo_items"][0]["length_mm"] = serde_json::json!(0);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("zero mass or dimension"));

        let mut value = fixture_value();
        value["route_segments"][0]["events_before"][0]["item_id"] = serde_json::json!("not-in-manifest");
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("unknown cargo item"));

        let mut value = fixture_value();
        value["surprise"] = serde_json::json!(true);
        let raw = serde_json::to_string(&value).unwrap();
        assert!(evaluate_cargo_layout_json(&raw).unwrap_err().contains("unknown field"));
    }

    #[test]
    fn tournament_uses_one_customer_manifest_with_candidate_specific_loading_maps() {
        let report = evaluate_cargo_layout_tournament_json(TOURNAMENT_FIXTURE).unwrap();
        assert_eq!(report.candidate_reports.len(), 2);
        assert_eq!(report.geometry_valid_candidate_count, 2);
        assert_eq!(report.rejected_candidate_count, 0);
        assert_eq!(report.payload_tonne_km_numerator_g_m, "6500000000");
        let left = &report.candidate_reports[0];
        let right = &report.candidate_reports[1];
        assert_ne!(left.candidate_id, right.candidate_id);
        assert_eq!(left.disposition, CargoLayoutCandidateDisposition::GeometryValid);
        assert_eq!(right.disposition, CargoLayoutCandidateDisposition::GeometryValid);
        assert_ne!(
            left.report.as_ref().unwrap().route_segment_reports[0].events_before[0].aperture_id,
            right.report.as_ref().unwrap().route_segment_reports[0].events_before[0].aperture_id
        );
        let left_x = left.report.as_ref().unwrap().route_segment_reports[0]
            .cargo_centroid_x_from_front_axle_mm.as_ref().unwrap()
            .numerator_g_twice_mm.clone();
        let right_x = right.report.as_ref().unwrap().route_segment_reports[0]
            .cargo_centroid_x_from_front_axle_mm.as_ref().unwrap()
            .numerator_g_twice_mm.clone();
        assert_ne!(left_x, right_x);
        // Aperture choices may differ by vehicle; the shared customer load/unload contract may not.
        assert_eq!(
            left.report.as_ref().unwrap().route_segment_reports[0].cargo_mass_g,
            right.report.as_ref().unwrap().route_segment_reports[0].cargo_mass_g
        );
    }

    #[test]
    fn tournament_rejects_changed_shared_manifest_or_route_state() {
        let mut value: Value = serde_json::from_str(TOURNAMENT_FIXTURE).unwrap();
        value["candidates"][1]["cargo_items"][0]["mass_g"] = serde_json::json!(201_000);
        assert!(evaluate_cargo_layout_tournament_json(&serde_json::to_string(&value).unwrap())
            .unwrap_err().contains("changes the shared customer cargo item manifest"));

        let mut value: Value = serde_json::from_str(TOURNAMENT_FIXTURE).unwrap();
        value["candidates"][1]["route_segments"][0]["distance_m"] = serde_json::json!(10_001);
        assert!(evaluate_cargo_layout_tournament_json(&serde_json::to_string(&value).unwrap())
            .unwrap_err().contains("changes the shared route/load-unload event sequence"));
    }

    #[test]
    fn tournament_retains_rejected_candidate_instead_of_silently_dropping_it() {
        let mut value: Value = serde_json::from_str(TOURNAMENT_FIXTURE).unwrap();
        value["candidates"][1]["route_segments"][0]["placements"][0]["x_min_mm"] =
            serde_json::json!(2_800);
        let report = evaluate_cargo_layout_tournament_json(&serde_json::to_string(&value).unwrap()).unwrap();
        assert_eq!(report.candidate_reports.len(), 2);
        assert_eq!(report.geometry_valid_candidate_count, 1);
        assert_eq!(report.rejected_candidate_count, 1);
        assert_eq!(report.candidate_reports[1].disposition, CargoLayoutCandidateDisposition::Rejected);
        assert!(report.candidate_reports[1].report.is_none());
        assert!(report.candidate_reports[1].rejection_reason.as_ref().unwrap().contains("outside cargo-bay geometry"));
        assert_eq!(report.payload_tonne_km_numerator_g_m, "6500000000");
    }

    #[test]
    fn tournament_candidate_order_and_nested_set_order_are_canonical() {
        let first = evaluate_cargo_layout_tournament_json(TOURNAMENT_FIXTURE).unwrap();
        for iteration in 0..100 {
            let mut value: Value = serde_json::from_str(TOURNAMENT_FIXTURE).unwrap();
            value["candidates"].as_array_mut().unwrap().reverse();
            for candidate in value["candidates"].as_array_mut().unwrap() {
                candidate["cargo_items"].as_array_mut().unwrap().reverse();
                candidate["apertures"].as_array_mut().unwrap().reverse();
                candidate["obstructions"].as_array_mut().unwrap().reverse();
                candidate["anchor_points"].as_array_mut().unwrap().reverse();
                candidate["route_segments"].as_array_mut().unwrap().reverse();
                for segment in candidate["route_segments"].as_array_mut().unwrap() {
                    segment["placements"].as_array_mut().unwrap().reverse();
                    segment["restraint_declarations"].as_array_mut().unwrap().reverse();
                    segment["events_before"].as_array_mut().unwrap().reverse();
                }
            }
            if iteration % 2 == 1 {
                value["candidates"].as_array_mut().unwrap().reverse();
            }
            let report = evaluate_cargo_layout_tournament_json(&serde_json::to_string(&value).unwrap()).unwrap();
            assert_eq!(first.input_sha256, report.input_sha256);
            assert_eq!(first.report_sha256, report.report_sha256);
        }
    }

    #[test]
    fn tournament_rejects_duplicate_candidate_ids_and_single_candidate_inputs() {
        let mut value: Value = serde_json::from_str(TOURNAMENT_FIXTURE).unwrap();
        let duplicate_id = value["candidates"][0]["identity"]["candidate_id"].clone();
        value["candidates"][1]["identity"]["candidate_id"] = duplicate_id;
        assert!(evaluate_cargo_layout_tournament_json(&serde_json::to_string(&value).unwrap())
            .unwrap_err().contains("duplicate tournament candidate_id"));

        let mut value: Value = serde_json::from_str(TOURNAMENT_FIXTURE).unwrap();
        value["candidates"].as_array_mut().unwrap().pop();
        assert!(evaluate_cargo_layout_tournament_json(&serde_json::to_string(&value).unwrap())
            .unwrap_err().contains("candidate count must be in 2..="));
    }

    #[test]
    fn spatial_cargo_projects_half_mm_centres_to_conservative_axle_envelopes() {
        let report = evaluate_cargo_layout_axle_projection_json(AXLE_PROJECTION_FIXTURE).unwrap();
        assert_eq!(report.segment_id, "segment-001");
        assert_eq!(report.cargo_mass_g, 500_000);
        assert_eq!(report.total_mass_g, 3_100_000);
        assert!(report.within_gvm);
        assert_eq!(report.front_axle_worst_case.rounded_up_g, 1_563_334);
        assert_eq!(report.rear_axle_worst_case.rounded_up_g, 1_536_734);
        assert_eq!(report.all_items_at_x_floor.front_axle.rounded_up_g, 1_563_334);
        assert_eq!(report.all_items_at_x_ceil.rear_axle.rounded_up_g, 1_536_734);
        assert_eq!(report.projection_status, Feasibility::Feasible);
        assert!(report.authority.static_longitudinal_two_axle_projection_claim);
        assert!(!report.authority.individual_wheel_load_claim);
        assert!(!report.authority.dynamic_load_transfer_claim);
        assert!(!report.authority.restraint_adequacy_claim);
        assert!(!report.authority.structural_qualification_claim);
        assert!(!report.authority.field_validation_claim);
    }

    #[test]
    fn spatial_projection_uses_the_selected_post_delivery_manifest_state() {
        let mut value: Value = serde_json::from_str(AXLE_PROJECTION_FIXTURE).unwrap();
        value["route_sequence_index"] = serde_json::json!(1);
        let report = evaluate_cargo_layout_axle_projection_json(
            &serde_json::to_string(&value).unwrap()
        ).unwrap();
        assert_eq!(report.segment_id, "segment-002");
        assert_eq!(report.sequence_index, 1);
        assert_eq!(report.cargo_mass_g, 300_000);
        assert_eq!(report.total_mass_g, 2_900_000);
        assert_eq!(report.front_axle_worst_case.rounded_up_g, 1_430_000);
        assert_eq!(report.rear_axle_worst_case.rounded_up_g, 1_470_000);
        assert_eq!(report.all_items_at_x_floor.actual_cargo_payload_g, 300_000);
        assert_eq!(report.projection_status, Feasibility::Feasible);
    }

    #[test]
    fn spatial_projection_fails_when_worst_case_axle_exceeds_limit() {
        let mut value: Value = serde_json::from_str(AXLE_PROJECTION_FIXTURE).unwrap();
        value["base_vehicle_mass_model"]["front_axle_limit_g"] = serde_json::json!(1_560_000);
        let report = evaluate_cargo_layout_axle_projection_json(&serde_json::to_string(&value).unwrap()).unwrap();
        assert_eq!(report.projection_status, Feasibility::Infeasible);
        assert!(!report.front_axle_worst_case.within_limit);
        assert!(report.within_gvm);
    }

    #[test]
    fn spatial_projection_checks_both_endpoints_for_static_wheel_lift() {
        let mut value: Value = serde_json::from_str(AXLE_PROJECTION_FIXTURE).unwrap();
        value["base_vehicle_mass_model"]["base_front_axle_load_g"] = serde_json::json!(49_934);
        value["base_vehicle_mass_model"]["base_rear_axle_load_g"] = serde_json::json!(2_550_066);
        value["base_vehicle_mass_model"]["front_axle_limit_g"] = serde_json::json!(100_000);
        value["base_vehicle_mass_model"]["rear_axle_limit_g"] = serde_json::json!(3_200_000);
        value["cargo_layout_input"]["route_segments"][0]["placements"][0]["x_min_mm"] =
            serde_json::json!(2_399);
        value["cargo_layout_input"]["route_segments"][0]["placements"][1]["x_min_mm"] =
            serde_json::json!(2_400);
        value["cargo_layout_input"]["route_segments"][0]["placements"][0]["z_min_from_floor_mm"] =
            serde_json::json!(500);
        let report = evaluate_cargo_layout_axle_projection_json(
            &serde_json::to_string(&value).unwrap()
        ).unwrap();
        assert!(report.all_items_at_x_floor.front_axle.within_limit);
        assert!(!report.all_items_at_x_ceil.front_axle.within_limit);
        assert_eq!(report.projection_status, Feasibility::Infeasible);
        assert!(report.within_gvm);
    }

    #[test]
    fn spatial_projection_rejects_negative_rear_reaction_at_front_overhang() {
        let mut value: Value = serde_json::from_str(AXLE_PROJECTION_FIXTURE).unwrap();
        value["base_vehicle_mass_model"]["base_front_axle_load_g"] = serde_json::json!(2_599_999);
        value["base_vehicle_mass_model"]["base_rear_axle_load_g"] = serde_json::json!(1);
        value["base_vehicle_mass_model"]["front_axle_limit_g"] = serde_json::json!(3_200_000);
        value["base_vehicle_mass_model"]["rear_axle_limit_g"] = serde_json::json!(100_000);
        value["cargo_layout_input"]["cargo_bay"]["x0_from_front_axle_mm"] =
            serde_json::json!(-500);
        value["cargo_layout_input"]["route_segments"][0]["placements"][0]["x_min_mm"] =
            serde_json::json!(0);
        value["cargo_layout_input"]["route_segments"][0]["placements"][1]["x_min_mm"] =
            serde_json::json!(0);
        let report = evaluate_cargo_layout_axle_projection_json(
            &serde_json::to_string(&value).unwrap()
        ).unwrap();
        assert!(report.all_items_at_x_floor.front_axle.within_limit);
        assert!(!report.all_items_at_x_floor.rear_axle.within_limit);
        assert_eq!(report.projection_status, Feasibility::Infeasible);
        assert!(report.within_gvm);
    }

    #[test]
    fn spatial_projection_rejects_configuration_and_duplicate_cargo_mass() {
        let mut value: Value = serde_json::from_str(AXLE_PROJECTION_FIXTURE).unwrap();
        value["base_vehicle_mass_configuration_sha256"] =
            serde_json::json!("dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd");
        assert!(evaluate_cargo_layout_axle_projection_json(&serde_json::to_string(&value).unwrap())
            .unwrap_err().contains("configuration digest does not match"));

        let mut value: Value = serde_json::from_str(AXLE_PROJECTION_FIXTURE).unwrap();
        value["base_vehicle_mass_model"]["loads"] = serde_json::json!([{
            "id":"preexisting-cargo","kind":"cargo_payload","mass_g":1,
            "x_from_front_axle_mm":1000,"evidence_tier":"synthetic","evidence_ref":"synthetic:wrong"
        }]);
        assert!(evaluate_cargo_layout_axle_projection_json(&serde_json::to_string(&value).unwrap())
            .unwrap_err().contains("must not already contain cargo loads"));
    }

    #[test]
    fn empty_segment_has_no_centroid_and_preserves_route_distance() {
        let mut value = fixture_value();
        value["route_segments"][1]["events_before"] = serde_json::json!([
            {"event_index":0,"kind":"unload","item_id":"case-a","aperture_id":"rear-door","evidence_tier":"synthetic","evidence_ref":"synthetic:unload-a"},
            {"event_index":1,"kind":"unload","item_id":"case-b","aperture_id":"left-door","evidence_tier":"synthetic","evidence_ref":"synthetic:unload-b"}
        ]);
        value["route_segments"][1]["placements"] = serde_json::json!([]);
        value["route_segments"][1]["restraint_declarations"] = serde_json::json!([]);
        let raw = serde_json::to_string(&value).unwrap();
        let report = evaluate_cargo_layout_json(&raw).unwrap();
        assert_eq!(report.route_segment_reports[1].cargo_mass_g, 0);
        assert!(report.route_segment_reports[1].cargo_centroid_x_from_front_axle_mm.is_none());
        assert_eq!(report.payload_tonne_km_numerator_g_m, "5000000000");
    }
}
