use super::{
    EnergyChannel as CandidateEnergyChannel, EnergyChannelKind as CandidateEnergyChannelKind,
    EvidenceTier, sha256_hex,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const ENERGY_EVIDENCE_SCHEMA_VERSION: &str = "ev-mission-energy-evidence-v0.1";
const REQUIRED_CHANNELS: [EnergyChannelKind; 6] = [
    EnergyChannelKind::Traction,
    EnergyChannelKind::CabinHvac,
    EnergyChannelKind::CargoThermal,
    EnergyChannelKind::LiftgatePto,
    EnergyChannelKind::BodyAuxiliary,
    EnergyChannelKind::Standby,
];

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvaluationMode {
    ContinuousMission,
    ValidatedStateHandoffSegments,
    IndependentSegmentSensitivity,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EnergyBoundary {
    ModelBatteryTerminal,
    InstrumentedBatteryTerminal,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProducerFamily {
    T3coWithoutFastSim,
    T3coWithFastSim2,
    FastSim2Standalone,
    FastSim3Standalone,
    OtherModel,
    InstrumentedPhysicalMeasurement,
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

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    Delivery,
    Collection,
    Charge,
    ThermalConditioning,
    Other,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceDisposition {
    ValidContinuousMissionEnergy,
    ValidSegmentSensitivityOnly,
    NotComparable,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyEvidenceBundle {
    pub schema_version: String,
    pub evaluation_mode: EvaluationMode,
    pub energy_boundary: EnergyBoundary,
    pub identity: EnergyIdentity,
    pub mission: MissionBinding,
    pub producer: EnergyProducer,
    pub segments: Vec<EnergySegment>,
    pub transitions: Vec<StateTransition>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyIdentity {
    pub mission_id: String,
    pub vehicle_id: String,
    pub variant_id: String,
    pub vehicle_configuration_sha256: String,
    pub body_configuration_sha256: String,
    pub pack_configuration_sha256: String,
    pub bms_firmware_sha256: String,
    pub software_build_sha256: String,
    pub tyre_configuration_sha256: String,
    pub route_manifest_sha256: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeAlignmentMethod {
    SyntheticSharedClock,
    SharedHardwareClock,
    PtpNtpVerified,
    ReferenceEventAlignment,
    OperatorAdjudicatedAlignment,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionBinding {
    pub time_basis_id: String,
    pub time_alignment_id: String,
    pub time_alignment_artifact_sha256: String,
    pub time_alignment_method: TimeAlignmentMethod,
    pub max_relative_clock_error_ms: u64,
    pub maximum_allowed_clock_error_ms: u64,
    pub alignment_uncertainty_preapplied: bool,
    pub mission_contract_sha256: String,
    pub fixed_payload_chronology_sha256: String,
    pub route_profile_sha256: String,
    pub route_segment_sha256s: Vec<String>,
    pub payload_manifest_sha256s: Vec<String>,
    pub payload_segment_mass_gs: Vec<u64>,
    pub environment_profile_sha256: String,
    pub auxiliary_configuration_sha256: String,
    pub initial_state_sha256: Option<String>,
    pub required_reserve_soc_bps: u16,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyProducer {
    pub producer_family: ProducerFamily,
    pub producer_version: String,
    pub run_id: String,
    pub source_revision: String,
    pub dependency_lock_sha256: String,
    pub runtime_environment_sha256: String,
    pub vehicle_configuration_sha256: String,
    pub vehicle_model_sha256: String,
    pub drive_cycle_sha256: String,
    pub producer_configuration_sha256: String,
    pub raw_output_sha256: String,
    pub normalized_output_sha256: String,
    pub completed: bool,
    pub evidence_tier: EvidenceTier,
    pub unsupported_features: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentKind {
    Driving,
    StationaryDwell,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergySegment {
    pub sequence_index: u32,
    pub segment_id: String,
    pub segment_kind: SegmentKind,
    pub route_segment_sha256: String,
    pub payload_manifest_sha256: String,
    pub candidate_loading_map_sha256: String,
    pub payload_mass_g: u64,
    pub distance_m: u64,
    pub start_time_ms: u64,
    pub end_time_ms: u64,
    pub state_before_sha256: Option<String>,
    pub state_after_sha256: Option<String>,
    pub soc_before_bps: Option<u16>,
    pub soc_after_bps: Option<u16>,
    pub pack_temp_before_millic: Option<i32>,
    pub pack_temp_after_millic: Option<i32>,
    pub state_evidence_tier: EvidenceTier,
    pub state_evidence_ref: String,
    pub energy_channels: Vec<EnergyChannel>,
    /// Only a substantiated lower bound on recovered energy is credited.
    /// An optimistic or uncalibrated regeneration estimate must not reduce
    /// the conservative upper bound on mission energy demand.
    pub regeneration_credit_lower_bound_wh: u64,
    pub regeneration_evidence_tier: EvidenceTier,
    pub regeneration_evidence_ref: String,
    pub regeneration_source_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyChannel {
    pub channel: EnergyChannelKind,
    pub draw_upper_bound_wh: u64,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
    pub source_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StateTransition {
    pub after_segment_index: u32,
    pub transition_sequence: u32,
    pub kind: TransitionKind,
    pub event_time_ms: u64,
    pub before_state_sha256: String,
    pub after_state_sha256: String,
    pub payload_manifest_sha256_after: String,
    pub payload_mass_g_after: u64,
    pub soc_bps_after: u16,
    pub pack_temp_millic_after: i32,
    pub event_digest_sha256: String,
    pub charge_session_sha256: Option<String>,
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentEnergyReport {
    pub sequence_index: u32,
    pub segment_id: String,
    pub gross_draw_upper_bound_wh: u64,
    pub regeneration_credit_lower_bound_wh: u64,
    pub net_draw_upper_bound_wh: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionEnergyChannelReport {
    pub channel: EnergyChannelKind,
    /// Gross battery-terminal energy draw; regeneration is deliberately excluded.
    pub gross_draw_upper_bound_wh: u64,
    /// Least-trusted tier across producer and contributing segment-channel evidence.
    pub evidence_tier: EvidenceTier,
    pub evidence_ref: String,
    pub source_manifest_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyEvidenceReport {
    pub schema_version: String,
    pub required_reserve_soc_bps: u16,
    pub reserve_satisfied: Option<bool>,
    pub disposition: EvidenceDisposition,
    pub evaluation_mode: EvaluationMode,
    pub energy_boundary: EnergyBoundary,
    pub input_sha256: String,
    pub producer_family: ProducerFamily,
    pub producer_version: String,
    pub evidence_tier: EvidenceTier,
    pub segment_count: usize,
    pub segment_reports: Vec<SegmentEnergyReport>,
    /// Present only for a comparable, state-continuous mission. These are gross
    /// per-channel bounds; regeneration remains separate and is not subtracted.
    pub gross_mission_energy_channels: Option<Vec<MissionEnergyChannelReport>>,
    pub continuous_gross_mission_energy_upper_bound_wh: Option<u64>,
    pub continuous_regeneration_credit_lower_bound_wh: Option<u64>,
    /// Present only when continuity is explicitly validated.
    pub continuous_mission_energy_upper_bound_wh: Option<i64>,
    pub claim_ceiling: String,
    pub report_sha256: String,
}

impl EnergyEvidenceReport {
    /// Convert validated gross mission channels into the existing #7950
    /// DesignCandidate energy-channel contract. Regeneration is intentionally
    /// not netted here; the parent evaluator receives a conservative gross
    /// energy bound until it has an explicit regeneration-credit field.
    pub fn gross_candidate_energy_channels(
        &self,
    ) -> Result<Vec<CandidateEnergyChannel>, String> {
        if self.disposition != EvidenceDisposition::ValidContinuousMissionEnergy {
            return Err("candidate energy channels require a valid continuous mission disposition".to_string());
        }
        let mut canonical_report = self.clone();
        canonical_report.report_sha256.clear();
        let report_bytes = serde_json::to_vec(&canonical_report)
            .map_err(|error| format!("cannot canonicalize mission energy report: {error}"))?;
        if sha256_hex(&report_bytes) != self.report_sha256 {
            return Err("mission energy report digest does not match report content".to_string());
        }
        validate_digest("report input_sha256", &self.input_sha256)?;
        let channels = self
            .gross_mission_energy_channels
            .as_ref()
            .ok_or_else(|| "continuous mission report is missing gross channel aggregates".to_string())?;
        if channels.len() != REQUIRED_CHANNELS.len() {
            return Err("continuous mission report does not contain exactly six gross energy channels".to_string());
        }
        for (index, report) in channels.iter().enumerate() {
            if report.channel != REQUIRED_CHANNELS[index] {
                return Err("continuous mission report energy channels are missing, duplicated or out of canonical order".to_string());
            }
            validate_digest("channel source_manifest_sha256", &report.source_manifest_sha256)?;
            let expected_ref = format!("mission-energy-evidence-input:{}", self.input_sha256);
            if report.evidence_ref != expected_ref {
                return Err("mission energy channel evidence_ref does not match the verified input digest".to_string());
            }
        }
        let channel_gross_total = channels
            .iter()
            .try_fold(0_u64, |sum, channel| sum.checked_add(channel.gross_draw_upper_bound_wh))
            .ok_or_else(|| "mission gross channel export sum overflow".to_string())?;
        if Some(channel_gross_total) != self.continuous_gross_mission_energy_upper_bound_wh {
            return Err("gross channel export does not reconcile with mission gross total".to_string());
        }
        let gross = self.continuous_gross_mission_energy_upper_bound_wh.unwrap_or(0) as i128;
        let regeneration = self
            .continuous_regeneration_credit_lower_bound_wh
            .ok_or_else(|| "continuous mission report is missing regeneration total".to_string())?
            as i128;
        let net = i64::try_from(gross - regeneration)
            .map_err(|_| "gross-minus-regeneration total exceeds signed range".to_string())?;
        if Some(net) != self.continuous_mission_energy_upper_bound_wh {
            return Err("gross and regeneration totals do not reconcile with net mission energy".to_string());
        }
        channels
            .iter()
            .map(|report| {
                let channel = match report.channel {
                    EnergyChannelKind::Traction => CandidateEnergyChannelKind::Traction,
                    EnergyChannelKind::CabinHvac => CandidateEnergyChannelKind::CabinHvac,
                    EnergyChannelKind::CargoThermal => CandidateEnergyChannelKind::CargoThermal,
                    EnergyChannelKind::LiftgatePto => CandidateEnergyChannelKind::LiftgatePto,
                    EnergyChannelKind::BodyAuxiliary => CandidateEnergyChannelKind::BodyAuxiliary,
                    EnergyChannelKind::Standby => CandidateEnergyChannelKind::Standby,
                };
                Ok(CandidateEnergyChannel {
                    channel,
                    upper_bound_wh: report.gross_draw_upper_bound_wh,
                    evidence_tier: report.evidence_tier,
                    evidence_ref: format!(
                        "mission-energy-evidence:{}:channel-source:{}",
                        self.input_sha256, report.source_manifest_sha256
                    ),
                })
            })
            .collect()
    }
}

/// Validate the evidence joins and state chronology for one energy bundle.
/// This verifies declared evidence bindings and arithmetic; it does not
/// independently reproduce the producer model or establish physical truth.
pub fn evaluate_energy_evidence_json(raw: &str) -> Result<EnergyEvidenceReport, String> {
    if raw.len() > 16 * 1024 * 1024 {
        return Err("energy evidence input exceeds 16 MiB".to_string());
    }
    let mut bundle: EnergyEvidenceBundle =
        serde_json::from_str(raw).map_err(|error| format!("invalid evidence JSON: {error}"))?;
    normalize_bundle(&mut bundle);
    validate_bundle(&bundle)?;

    let normalized = serde_json::to_vec(&bundle)
        .map_err(|error| format!("cannot canonicalize energy evidence: {error}"))?;
    let input_sha256 = sha256_hex(&normalized);

    let mut segment_reports = Vec::with_capacity(bundle.segments.len());
    let mut continuous_total = 0_i128;
    for segment in &bundle.segments {
        let gross = segment
            .energy_channels
            .iter()
            .try_fold(0_u64, |sum, channel| sum.checked_add(channel.draw_upper_bound_wh))
            .ok_or_else(|| "segment gross energy upper-bound overflow".to_string())?;
        let net = (gross as i128) - (segment.regeneration_credit_lower_bound_wh as i128);
        let net_i64 = i64::try_from(net)
            .map_err(|_| "segment net energy upper bound exceeds signed range".to_string())?;
        continuous_total = continuous_total
            .checked_add(net)
            .ok_or_else(|| "continuous mission energy sum overflow".to_string())?;
        segment_reports.push(SegmentEnergyReport {
            sequence_index: segment.sequence_index,
            segment_id: segment.segment_id.clone(),
            gross_draw_upper_bound_wh: gross,
            regeneration_credit_lower_bound_wh: segment.regeneration_credit_lower_bound_wh,
            net_draw_upper_bound_wh: net_i64,
        });
    }

    let disposition = if !bundle.producer.unsupported_features.is_empty() {
        EvidenceDisposition::NotComparable
    } else if bundle.evaluation_mode == EvaluationMode::IndependentSegmentSensitivity {
        EvidenceDisposition::ValidSegmentSensitivityOnly
    } else {
        EvidenceDisposition::ValidContinuousMissionEnergy
    };
    let gross_mission_energy_channels = if disposition
        == EvidenceDisposition::ValidContinuousMissionEnergy
    {
        Some(aggregate_gross_mission_energy_channels(&bundle, &input_sha256)?)
    } else {
        None
    };

    let continuous_gross_mission_energy_upper_bound_wh =
        if disposition == EvidenceDisposition::ValidContinuousMissionEnergy {
            Some(
                segment_reports
                    .iter()
                    .try_fold(0_u64, |sum, report| sum.checked_add(report.gross_draw_upper_bound_wh))
                    .ok_or_else(|| "continuous mission gross energy sum overflow".to_string())?,
            )
        } else {
            None
        };
    let continuous_regeneration_credit_lower_bound_wh =
        if disposition == EvidenceDisposition::ValidContinuousMissionEnergy {
            Some(
                segment_reports
                    .iter()
                    .try_fold(0_u64, |sum, report| {
                        sum.checked_add(report.regeneration_credit_lower_bound_wh)
                    })
                    .ok_or_else(|| "continuous mission regeneration credit sum overflow".to_string())?,
            )
        } else {
            None
        };
    let continuous_mission_energy_upper_bound_wh =
        if disposition == EvidenceDisposition::ValidContinuousMissionEnergy {
            Some(
                i64::try_from(continuous_total)
                    .map_err(|_| "continuous mission net energy exceeds signed range".to_string())?,
            )
        } else {
            None
        };

    let mut report = EnergyEvidenceReport {
        schema_version: ENERGY_EVIDENCE_SCHEMA_VERSION.to_string(),
        required_reserve_soc_bps: bundle.mission.required_reserve_soc_bps,
        reserve_satisfied: if bundle.evaluation_mode == EvaluationMode::IndependentSegmentSensitivity {
            None
        } else {
            Some(bundle.segments.iter().all(|segment| {
                segment.soc_before_bps.unwrap_or(0) >= bundle.mission.required_reserve_soc_bps
                    && segment.soc_after_bps.unwrap_or(0) >= bundle.mission.required_reserve_soc_bps
            }))
        },
        disposition,
        evaluation_mode: bundle.evaluation_mode,
        energy_boundary: bundle.energy_boundary,
        input_sha256,
        producer_family: bundle.producer.producer_family,
        producer_version: bundle.producer.producer_version,
        evidence_tier: minimum_bundle_evidence_tier(&bundle),
        segment_count: bundle.segments.len(),
        segment_reports,
        gross_mission_energy_channels,
        continuous_gross_mission_energy_upper_bound_wh,
        continuous_regeneration_credit_lower_bound_wh,
        continuous_mission_energy_upper_bound_wh,
        claim_ceiling: match disposition {
            EvidenceDisposition::ValidContinuousMissionEnergy => {
                "validated_evidence_binding_and_declared_state_continuity_only".to_string()
            }
            EvidenceDisposition::ValidSegmentSensitivityOnly => {
                "independent_segment_sensitivities_not_summable_as_a_continuous_mission".to_string()
            }
            EvidenceDisposition::NotComparable => {
                "producer_declares_unsupported_features; no comparable mission claim".to_string()
            }
        },
        report_sha256: String::new(),
    };
    let report_bytes = serde_json::to_vec(&report)
        .map_err(|error| format!("cannot serialize energy evidence report: {error}"))?;
    report.report_sha256 = sha256_hex(&report_bytes);
    Ok(report)
}

fn minimum_bundle_evidence_tier(bundle: &EnergyEvidenceBundle) -> EvidenceTier {
    let mut minimum = bundle.producer.evidence_tier;
    for segment in &bundle.segments {
        for tier in [
            segment.state_evidence_tier,
            segment.regeneration_evidence_tier,
        ]
        .into_iter()
        .chain(segment.energy_channels.iter().map(|channel| channel.evidence_tier))
        {
            if tier < minimum {
                minimum = tier;
            }
        }
    }
    for transition in &bundle.transitions {
        if transition.evidence_tier < minimum {
            minimum = transition.evidence_tier;
        }
    }
    minimum
}

fn aggregate_gross_mission_energy_channels(
    bundle: &EnergyEvidenceBundle,
    input_sha256: &str,
) -> Result<Vec<MissionEnergyChannelReport>, String> {
    #[derive(Serialize)]
    struct ChannelSourceEntry<'a> {
        sequence_index: u32,
        segment_id: &'a str,
        draw_upper_bound_wh: u64,
        evidence_ref: &'a str,
        source_sha256: &'a str,
    }

    let mut reports = Vec::with_capacity(REQUIRED_CHANNELS.len());
    for required in REQUIRED_CHANNELS {
        let mut total = 0_u64;
        let mut evidence_tier = bundle.producer.evidence_tier;
        let mut source_entries = Vec::with_capacity(bundle.segments.len());

        for segment in &bundle.segments {
            let channel = segment
                .energy_channels
                .iter()
                .find(|item| item.channel == required)
                .ok_or_else(|| format!("segment {} is missing channel {:?}", segment.segment_id, required))?;
            total = total
                .checked_add(channel.draw_upper_bound_wh)
                .ok_or_else(|| format!("mission gross {:?} energy upper-bound overflow", required))?;
            if channel.evidence_tier < evidence_tier {
                evidence_tier = channel.evidence_tier;
            }
            source_entries.push(ChannelSourceEntry {
                sequence_index: segment.sequence_index,
                segment_id: &segment.segment_id,
                draw_upper_bound_wh: channel.draw_upper_bound_wh,
                evidence_ref: &channel.evidence_ref,
                source_sha256: &channel.source_sha256,
            });
        }

        let source_bytes = serde_json::to_vec(&source_entries)
            .map_err(|error| format!("cannot serialize {:?} source manifest: {error}", required))?;
        reports.push(MissionEnergyChannelReport {
            channel: required,
            gross_draw_upper_bound_wh: total,
            evidence_tier,
            evidence_ref: format!("mission-energy-evidence-input:{input_sha256}"),
            source_manifest_sha256: sha256_hex(&source_bytes),
        });
    }
    Ok(reports)
}

fn normalize_bundle(bundle: &mut EnergyEvidenceBundle) {
    bundle.segments.sort_by_key(|segment| segment.sequence_index);
    for segment in &mut bundle.segments {
        segment.energy_channels.sort_by_key(|channel| channel.channel);
    }
    bundle.transitions.sort_by_key(|transition| {
        (transition.after_segment_index, transition.transition_sequence)
    });
    bundle.producer.unsupported_features.sort();
}

fn validate_bundle(bundle: &EnergyEvidenceBundle) -> Result<(), String> {
    if bundle.schema_version != ENERGY_EVIDENCE_SCHEMA_VERSION {
        return Err("unsupported mission energy evidence schema_version".to_string());
    }
    validate_text("mission_id", &bundle.identity.mission_id)?;
    validate_text("vehicle_id", &bundle.identity.vehicle_id)?;
    validate_text("variant_id", &bundle.identity.variant_id)?;
    validate_text("time_basis_id", &bundle.mission.time_basis_id)?;
    validate_text("time_alignment_id", &bundle.mission.time_alignment_id)?;
    validate_digest("time_alignment_artifact_sha256", &bundle.mission.time_alignment_artifact_sha256)?;
    if bundle.mission.max_relative_clock_error_ms > bundle.mission.maximum_allowed_clock_error_ms {
        return Err("measured clock alignment error exceeds the declared maximum allowed error".to_string());
    }
    if !bundle.mission.alignment_uncertainty_preapplied {
        return Err("clock alignment uncertainty must be pre-applied to segment time bounds".to_string());
    }
    for (name, digest) in [
        ("vehicle_configuration_sha256", &bundle.identity.vehicle_configuration_sha256),
        ("body_configuration_sha256", &bundle.identity.body_configuration_sha256),
        ("pack_configuration_sha256", &bundle.identity.pack_configuration_sha256),
        ("bms_firmware_sha256", &bundle.identity.bms_firmware_sha256),
        ("software_build_sha256", &bundle.identity.software_build_sha256),
        ("tyre_configuration_sha256", &bundle.identity.tyre_configuration_sha256),
        ("route_manifest_sha256", &bundle.identity.route_manifest_sha256),
        ("mission_contract_sha256", &bundle.mission.mission_contract_sha256),
        ("fixed_payload_chronology_sha256", &bundle.mission.fixed_payload_chronology_sha256),
        ("route_profile_sha256", &bundle.mission.route_profile_sha256),
        ("environment_profile_sha256", &bundle.mission.environment_profile_sha256),
        ("auxiliary_configuration_sha256", &bundle.mission.auxiliary_configuration_sha256),
    ] {
        validate_digest(name, digest)?;
    }
    if bundle.identity.route_manifest_sha256 != bundle.mission.route_profile_sha256 {
        return Err("identity route manifest must equal mission route profile digest".to_string());
    }
    if bundle.mission.required_reserve_soc_bps > 10_000 {
        return Err("required_reserve_soc_bps must be within 0..=10000".to_string());
    }
    if !bundle.producer.completed {
        return Err("producer run is not completed".to_string());
    }
    validate_text("producer_version", &bundle.producer.producer_version)?;
    validate_text("producer run_id", &bundle.producer.run_id)?;
    validate_text("producer source_revision", &bundle.producer.source_revision)?;
    for (name, digest) in [
        ("dependency_lock_sha256", &bundle.producer.dependency_lock_sha256),
        ("runtime_environment_sha256", &bundle.producer.runtime_environment_sha256),
        ("vehicle_configuration_sha256", &bundle.producer.vehicle_configuration_sha256),
        ("vehicle_model_sha256", &bundle.producer.vehicle_model_sha256),
        ("drive_cycle_sha256", &bundle.producer.drive_cycle_sha256),
        ("producer_configuration_sha256", &bundle.producer.producer_configuration_sha256),
        ("raw_output_sha256", &bundle.producer.raw_output_sha256),
        ("normalized_output_sha256", &bundle.producer.normalized_output_sha256),
    ] {
        validate_digest(name, digest)?;
    }
    if bundle.producer.vehicle_configuration_sha256 != bundle.identity.vehicle_configuration_sha256 {
        return Err("producer vehicle configuration digest does not match exact vehicle configuration".to_string());
    }
    if bundle.producer.drive_cycle_sha256 != bundle.mission.route_profile_sha256 {
        return Err("producer drive cycle digest does not match mission route profile".to_string());
    }
    match (
        bundle.producer.producer_family == ProducerFamily::InstrumentedPhysicalMeasurement,
        bundle.energy_boundary,
    ) {
        (true, EnergyBoundary::InstrumentedBatteryTerminal)
        | (false, EnergyBoundary::ModelBatteryTerminal) => {}
        _ => return Err("producer family and battery-terminal evidence boundary are inconsistent".to_string()),
    }
    if bundle.producer.producer_family == ProducerFamily::InstrumentedPhysicalMeasurement
        && !matches!(
            bundle.producer.evidence_tier,
            EvidenceTier::Laboratory
                | EvidenceTier::InstrumentedPrototype
                | EvidenceTier::FleetOperational
                | EvidenceTier::CertifiedTest
        )
    {
        return Err("physical measurement producer requires laboratory, prototype, fleet or certified evidence tier".to_string());
    }
    for feature in &bundle.producer.unsupported_features {
        validate_text("unsupported feature", feature)?;
    }
    if bundle.segments.is_empty() {
        return Err("at least one energy segment is required".to_string());
    }
    if bundle.segments.len() > 10_000 {
        return Err("energy segment count exceeds 10000".to_string());
    }
    if bundle.mission.route_segment_sha256s.len() != bundle.segments.len()
        || bundle.mission.payload_manifest_sha256s.len() != bundle.segments.len()
        || bundle.mission.payload_segment_mass_gs.len() != bundle.segments.len()
    {
        return Err("mission route/payload chronology arrays must match segment count".to_string());
    }
    for index in 0..bundle.mission.route_segment_sha256s.len() {
        validate_digest("mission route segment digest", &bundle.mission.route_segment_sha256s[index])?;
        validate_digest("mission payload segment digest", &bundle.mission.payload_manifest_sha256s[index])?;
    }
    #[derive(Serialize)]
    struct PayloadChronologyEntry<'a> {
        sequence_index: u32,
        payload_manifest_sha256: &'a str,
        payload_mass_g: u64,
    }
    let chronology: Vec<PayloadChronologyEntry<'_>> = bundle
        .mission
        .payload_manifest_sha256s
        .iter()
        .zip(&bundle.mission.payload_segment_mass_gs)
        .enumerate()
        .map(|(index, (manifest, mass))| PayloadChronologyEntry {
            sequence_index: index as u32,
            payload_manifest_sha256: manifest,
            payload_mass_g: *mass,
        })
        .collect();
    let chronology_bytes = serde_json::to_vec(&chronology)
        .map_err(|error| format!("cannot serialize payload chronology: {error}"))?;
    if sha256_hex(&chronology_bytes) != bundle.mission.fixed_payload_chronology_sha256 {
        return Err("fixed payload chronology digest does not match ordered segment manifest/mass sequence".to_string());
    }

    let mut segment_ids = BTreeSet::new();
    for (expected, segment) in bundle.segments.iter().enumerate() {
        if segment.sequence_index as usize != expected {
            return Err("energy segment sequence_index must be contiguous from zero".to_string());
        }
        validate_text("segment_id", &segment.segment_id)?;
        if !segment_ids.insert(segment.segment_id.as_str()) {
            return Err(format!("duplicate energy segment id: {}", segment.segment_id));
        }
        for (name, digest) in [
            ("route_segment_sha256", &segment.route_segment_sha256),
            ("payload_manifest_sha256", &segment.payload_manifest_sha256),
            ("candidate_loading_map_sha256", &segment.candidate_loading_map_sha256),
            ("regeneration_source_sha256", &segment.regeneration_source_sha256),
        ] {
            validate_digest(name, digest)?;
        }
        validate_text("regeneration_evidence_ref", &segment.regeneration_evidence_ref)?;
        validate_text("state_evidence_ref", &segment.state_evidence_ref)?;
        if segment.start_time_ms >= segment.end_time_ms {
            return Err(format!("segment {} has invalid time interval", segment.segment_id));
        }
        if (segment.segment_kind == SegmentKind::Driving && segment.distance_m == 0)
            || (segment.segment_kind == SegmentKind::StationaryDwell && segment.distance_m != 0)
        {
            return Err(format!("segment {} distance does not match segment_kind", segment.segment_id));
        }
        if segment.route_segment_sha256 != bundle.mission.route_segment_sha256s[expected]
            || segment.payload_manifest_sha256 != bundle.mission.payload_manifest_sha256s[expected]
            || segment.payload_mass_g != bundle.mission.payload_segment_mass_gs[expected]
        {
            return Err(format!("segment {} does not match the frozen mission route/payload chronology", segment.segment_id));
        }
        if segment.energy_channels.len() != REQUIRED_CHANNELS.len() {
            return Err(format!("segment {} must declare exactly six energy channels", segment.segment_id));
        }
        let mut seen = BTreeSet::new();
        for channel in &segment.energy_channels {
            if !seen.insert(channel.channel) {
                return Err(format!("segment {} has duplicate energy channel", segment.segment_id));
            }
            validate_text("energy channel evidence_ref", &channel.evidence_ref)?;
            validate_digest("energy channel source_sha256", &channel.source_sha256)?;
        }
        if REQUIRED_CHANNELS.iter().any(|kind| !seen.contains(kind)) {
            return Err(format!("segment {} omits a required energy channel", segment.segment_id));
        }
        validate_state_fields(segment, bundle.evaluation_mode)?;
    }

    if bundle.evaluation_mode == EvaluationMode::IndependentSegmentSensitivity {
        if !bundle.transitions.is_empty() {
            return Err("independent segment sensitivity cannot declare state transitions".to_string());
        }
        if bundle.mission.initial_state_sha256.is_some() {
            return Err("independent segment sensitivity cannot claim a continuous initial state".to_string());
        }
        return Ok(());
    }

    validate_digest(
        "initial_state_sha256",
        bundle.mission.initial_state_sha256.as_deref().unwrap_or_default(),
    )?;
    if bundle.segments[0].state_before_sha256.as_deref()
        != bundle.mission.initial_state_sha256.as_deref()
    {
        return Err("first segment state must equal mission initial state".to_string());
    }

    let mut transition_cursor = 0_usize;
    for boundary_index in 0..(bundle.segments.len() - 1) {
        let current = &bundle.segments[boundary_index];
        let next = &bundle.segments[boundary_index + 1];
        if current.end_time_ms != next.start_time_ms {
            return Err("continuous segment time intervals must be contiguous".to_string());
        }
        let mut state = current.state_after_sha256.clone().unwrap_or_default();
        let mut payload_manifest = current.payload_manifest_sha256.clone();
        let mut payload_mass = current.payload_mass_g;
        let mut soc = current.soc_after_bps.unwrap_or_default();
        let mut pack_temp = current.pack_temp_after_millic.unwrap_or_default();
        let mut sequence = 0_u32;

        while transition_cursor < bundle.transitions.len()
            && bundle.transitions[transition_cursor].after_segment_index == boundary_index as u32
        {
            let transition = &bundle.transitions[transition_cursor];
            if transition.transition_sequence != sequence {
                return Err("transition sequence must be contiguous from zero at each boundary".to_string());
            }
            if transition.before_state_sha256 != state {
                return Err("transition before_state does not match previous state digest".to_string());
            }
            if transition.event_time_ms != current.end_time_ms {
                return Err("state transition event time must equal the segment boundary".to_string());
            }
            validate_transition(transition)?;
            state = transition.after_state_sha256.clone();
            payload_manifest = transition.payload_manifest_sha256_after.clone();
            payload_mass = transition.payload_mass_g_after;
            soc = transition.soc_bps_after;
            pack_temp = transition.pack_temp_millic_after;
            sequence = sequence
                .checked_add(1)
                .ok_or_else(|| "transition sequence overflow".to_string())?;
            transition_cursor += 1;
        }
        if state != next.state_before_sha256.clone().unwrap_or_default() {
            return Err("next segment state does not continue previous segment/transition".to_string());
        }
        if payload_manifest != next.payload_manifest_sha256 || payload_mass != next.payload_mass_g {
            return Err("payload chronology does not reconcile across segment boundary".to_string());
        }
        if Some(soc) != next.soc_before_bps || Some(pack_temp) != next.pack_temp_before_millic {
            return Err("SOC/pack-temperature state does not reconcile across segment boundary".to_string());
        }
    }
    if transition_cursor != bundle.transitions.len() {
        return Err("state transition references an invalid or final segment boundary".to_string());
    }
    Ok(())
}

fn validate_state_fields(
    segment: &EnergySegment,
    mode: EvaluationMode,
) -> Result<(), String> {
    let state_values = [
        segment.state_before_sha256.is_some(),
        segment.state_after_sha256.is_some(),
        segment.soc_before_bps.is_some(),
        segment.soc_after_bps.is_some(),
        segment.pack_temp_before_millic.is_some(),
        segment.pack_temp_after_millic.is_some(),
    ];
    if mode == EvaluationMode::IndependentSegmentSensitivity {
        if state_values.iter().any(|present| *present) {
            return Err("independent segment sensitivity must not assert continuous state fields".to_string());
        }
        return Ok(());
    }
    if state_values.iter().any(|present| !present) {
        return Err("continuous/handoff segments require complete state digests, SOC and pack temperature".to_string());
    }
    validate_digest("state_before_sha256", segment.state_before_sha256.as_deref().unwrap_or_default())?;
    validate_digest("state_after_sha256", segment.state_after_sha256.as_deref().unwrap_or_default())?;
    if segment.soc_before_bps.unwrap_or(10_001) > 10_000
        || segment.soc_after_bps.unwrap_or(10_001) > 10_000
    {
        return Err("segment SOC must be within 0..=10000 basis points".to_string());
    }
    Ok(())
}

fn validate_transition(transition: &StateTransition) -> Result<(), String> {
    validate_text("transition evidence_ref", &transition.evidence_ref)?;
    for (name, digest) in [
        ("transition before_state_sha256", &transition.before_state_sha256),
        ("transition after_state_sha256", &transition.after_state_sha256),
        ("transition payload_manifest_sha256_after", &transition.payload_manifest_sha256_after),
        ("transition event_digest_sha256", &transition.event_digest_sha256),
    ] {
        validate_digest(name, digest)?;
    }
    if transition.soc_bps_after > 10_000 {
        return Err("transition SOC must be within 0..=10000 basis points".to_string());
    }
    if transition.kind == TransitionKind::Charge {
        validate_digest(
            "charge_session_sha256",
            transition.charge_session_sha256.as_deref().unwrap_or_default(),
        )?;
    } else if transition.charge_session_sha256.is_some() {
        return Err("non-charge transition cannot claim a charge session".to_string());
    }
    if transition.before_state_sha256 == transition.after_state_sha256 {
        return Err("state transition must change the state digest".to_string());
    }
    Ok(())
}

fn validate_text(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{name} must be non-empty"));
    }
    if value.len() > 512 {
        return Err(format!("{name} exceeds 512 UTF-8 bytes"));
    }
    Ok(())
}

fn validate_digest(name: &str, value: &str) -> Result<(), String> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(format!("{name} must be a lowercase SHA-256 digest"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const FIXTURE: &str =
        include_str!("../fixtures/ev_mission_energy_evidence_synthetic_v0_1.json");

    fn fixture_value() -> Value {
        serde_json::from_str(FIXTURE).expect("fixture JSON must parse")
    }

    #[test]
    fn report_evidence_tier_is_the_least_trusted_contributing_source() {
        let mut value = fixture_value();
        value["segments"][1]["energy_channels"][0]["evidence_tier"] =
            serde_json::json!("synthetic");
        let report = evaluate_energy_evidence_json(&value.to_string()).unwrap();
        assert_eq!(report.evidence_tier, EvidenceTier::Synthetic);
        let traction = report
            .gross_candidate_energy_channels()
            .unwrap()
            .into_iter()
            .find(|channel| channel.channel == CandidateEnergyChannelKind::Traction)
            .unwrap();
        assert_eq!(traction.evidence_tier, EvidenceTier::Synthetic);
    }

    #[test]
    fn known_answer_continuous_mission_with_payload_handoff_passes() {
        let report = evaluate_energy_evidence_json(FIXTURE).unwrap();
        assert_eq!(
            report.disposition,
            EvidenceDisposition::ValidContinuousMissionEnergy
        );
        assert_eq!(report.segment_count, 2);
        assert_eq!(report.segment_reports[0].gross_draw_upper_bound_wh, 1_000);
        assert_eq!(report.segment_reports[0].regeneration_credit_lower_bound_wh, 100);
        assert_eq!(report.segment_reports[0].net_draw_upper_bound_wh, 900);
        assert_eq!(report.continuous_gross_mission_energy_upper_bound_wh, Some(1_900));
        assert_eq!(report.continuous_regeneration_credit_lower_bound_wh, Some(200));
        assert_eq!(report.continuous_mission_energy_upper_bound_wh, Some(1_700));
        assert!(!report.report_sha256.is_empty());
    }

    #[test]
    fn parent_candidate_adapter_exports_gross_channels_without_regeneration_netting() {
        let report = evaluate_energy_evidence_json(FIXTURE).unwrap();
        let channels = report.gross_candidate_energy_channels().unwrap();
        assert_eq!(channels.len(), 6);
        let gross_total: u64 = channels.iter().map(|channel| channel.upper_bound_wh).sum();
        assert_eq!(gross_total, 1_900);
        let traction = channels
            .iter()
            .find(|channel| channel.channel == CandidateEnergyChannelKind::Traction)
            .unwrap();
        assert_eq!(traction.upper_bound_wh, 1_100);
        assert_eq!(traction.evidence_tier, EvidenceTier::Modelled);
        assert!(traction.evidence_ref.contains(&report.input_sha256));
        assert_eq!(report.continuous_mission_energy_upper_bound_wh, Some(1_700));
    }

    #[test]
    fn parent_candidate_adapter_rejects_gross_regeneration_net_mismatch() {
        let mut report = evaluate_energy_evidence_json(FIXTURE).unwrap();
        report.continuous_regeneration_credit_lower_bound_wh = Some(201);
        report.report_sha256.clear();
        let bytes = serde_json::to_vec(&report).unwrap();
        report.report_sha256 = sha256_hex(&bytes);
        assert!(report
            .gross_candidate_energy_channels()
            .unwrap_err()
            .contains("gross and regeneration totals do not reconcile"));
    }

    #[test]
    fn parent_candidate_adapter_rejects_tampered_report_content() {
        let mut report = evaluate_energy_evidence_json(FIXTURE).unwrap();
        report.gross_mission_energy_channels.as_mut().unwrap()[0].gross_draw_upper_bound_wh += 1;
        assert!(report
            .gross_candidate_energy_channels()
            .unwrap_err()
            .contains("report digest does not match"));
    }

    #[test]
    fn parent_candidate_adapter_rejects_independent_segments() {
        let mut value = fixture_value();
        value["evaluation_mode"] = serde_json::json!("independent_segment_sensitivity");
        value["mission"]["initial_state_sha256"] = Value::Null;
        value["transitions"] = serde_json::json!([]);
        for segment in value["segments"].as_array_mut().unwrap() {
            for field in [
                "state_before_sha256",
                "state_after_sha256",
                "soc_before_bps",
                "soc_after_bps",
                "pack_temp_before_millic",
                "pack_temp_after_millic",
            ] {
                segment[field] = Value::Null;
            }
        }
        let report = evaluate_energy_evidence_json(&value.to_string()).unwrap();
        assert!(report.gross_candidate_energy_channels().is_err());
        assert!(report.gross_mission_energy_channels.is_none());
    }

    #[test]
    fn broken_state_chain_is_rejected() {
        let mut value = fixture_value();
        value["segments"][1]["state_before_sha256"] = serde_json::json!("f".repeat(64));
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("next segment state"));
    }

    #[test]
    fn payload_change_without_matching_chronology_is_rejected() {
        let mut value = fixture_value();
        value["segments"][1]["payload_mass_g"] = serde_json::json!(650_000);
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("payload chronology"));
    }

    #[test]
    fn identity_and_producer_route_or_vehicle_mismatch_are_rejected() {
        let mut value = fixture_value();
        value["producer"]["vehicle_model_sha256"] = serde_json::json!("f".repeat(64));
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("vehicle model digest"));
        let mut value = fixture_value();
        value["producer"]["drive_cycle_sha256"] = serde_json::json!("f".repeat(64));
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("drive cycle digest"));
    }

    #[test]
    fn independent_segments_are_not_summed_into_a_continuous_mission() {
        let mut value = fixture_value();
        value["evaluation_mode"] = serde_json::json!("independent_segment_sensitivity");
        value["mission"]["initial_state_sha256"] = Value::Null;
        value["transitions"] = serde_json::json!([]);
        for segment in value["segments"].as_array_mut().unwrap() {
            for field in [
                "state_before_sha256",
                "state_after_sha256",
                "soc_before_bps",
                "soc_after_bps",
                "pack_temp_before_millic",
                "pack_temp_after_millic",
            ] {
                segment[field] = Value::Null;
            }
        }
        let report = evaluate_energy_evidence_json(&value.to_string()).unwrap();
        assert_eq!(
            report.disposition,
            EvidenceDisposition::ValidSegmentSensitivityOnly
        );
        assert_eq!(report.continuous_mission_energy_upper_bound_wh, None);
    }

    #[test]
    fn unsupported_model_features_make_the_run_not_comparable() {
        let mut value = fixture_value();
        value["producer"]["unsupported_features"] =
            serde_json::json!(["payload-changing auxiliary load unsupported"]);
        let report = evaluate_energy_evidence_json(&value.to_string()).unwrap();
        assert_eq!(report.disposition, EvidenceDisposition::NotComparable);
        assert_eq!(report.continuous_mission_energy_upper_bound_wh, None);
    }

    #[test]
    fn input_order_permutations_produce_identical_digests() {
        let first = evaluate_energy_evidence_json(FIXTURE).unwrap();
        for shift in 0..50 {
            let mut value = fixture_value();
            value["segments"]
                .as_array_mut()
                .unwrap()
                .rotate_left(shift % 2);
            for segment in value["segments"].as_array_mut().unwrap() {
                segment["energy_channels"]
                    .as_array_mut()
                    .unwrap()
                    .rotate_left(shift % 6);
            }
            let second = evaluate_energy_evidence_json(&value.to_string()).unwrap();
            assert_eq!(first.input_sha256, second.input_sha256, "permutation {shift}");
            assert_eq!(first.report_sha256, second.report_sha256, "permutation {shift}");
        }
    }

    #[test]
    fn excessive_clock_error_and_unapplied_uncertainty_are_rejected() {
        let mut value = fixture_value();
        value["mission"]["max_relative_clock_error_ms"] = serde_json::json!(20);
        value["mission"]["maximum_allowed_clock_error_ms"] = serde_json::json!(10);
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("exceeds the declared maximum"));
        let mut value = fixture_value();
        value["mission"]["alignment_uncertainty_preapplied"] = serde_json::json!(false);
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("must be pre-applied"));
    }

    #[test]
    fn physical_measurement_cannot_use_synthetic_or_modelled_tier() {
        let mut value = fixture_value();
        value["producer"]["producer_family"] = serde_json::json!("instrumented_physical_measurement");
        value["producer"]["evidence_tier"] = serde_json::json!("modelled");
        value["energy_boundary"] = serde_json::json!("instrumented_battery_terminal");
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("physical measurement producer requires"));
    }

    #[test]
    fn payload_chronology_digest_binds_manifest_and_mass_order() {
        let mut value = fixture_value();
        value["mission"]["fixed_payload_chronology_sha256"] = serde_json::json!("0".repeat(64));
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("fixed payload chronology digest"));
    }

    #[test]
    fn reserve_status_is_reported_without_invalidating_the_evidence_chain() {
        let mut value = fixture_value();
        value["segments"][1]["soc_after_bps"] = serde_json::json!(1_000);
        value["transitions"][0]["soc_bps_after"] = serde_json::json!(8_500);
        let report = evaluate_energy_evidence_json(&value.to_string()).unwrap();
        assert_eq!(report.disposition, EvidenceDisposition::ValidContinuousMissionEnergy);
        assert_eq!(report.reserve_satisfied, Some(false));
    }

    #[test]
    fn unknown_fields_and_invalid_soc_are_rejected() {
        let mut value = fixture_value();
        value["mission"]["confidence_credit"] = serde_json::json!(true);
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("unknown field"));
        let mut value = fixture_value();
        value["segments"][0]["soc_after_bps"] = serde_json::json!(10_001);
        assert!(evaluate_energy_evidence_json(&value.to_string())
            .unwrap_err()
            .contains("SOC"));
    }
}
