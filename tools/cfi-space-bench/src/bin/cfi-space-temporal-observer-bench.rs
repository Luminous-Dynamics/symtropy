#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};
use std::{env, fs, process};

const MAX_INPUT_BYTES: u64 = 16 * 1024 * 1024;
const MAX_WITNESSES: usize = 1_000_000;
const MAX_PATCH_CELLS: u64 = 1_048_576;
const MAX_PATCH_TOP_K: usize = 128;
const OBSERVER_PROFILE_ID: &str = "symthaea-spacecraft-temporal-observer-v0.1";
const PRODUCER: &str = "symthaea-vision-manifold";
const WITNESS_SCHEMA_VERSION: u32 = 3;
const STANDARD_HORIZONS_US: [u64; 4] = [33_000, 100_000, 500_000, 1_000_000];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateManifest {
    schema_version: u32,
    benchmark_id: String,
    episodes: Vec<CandidateEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateEpisode {
    episode_id: String,
    input_bundle_path: String,
    input_bundle_sha256: String,
    frame_budget: usize,
    expected_frame_count: usize,
    first_sequence: u64,
    horizon_us: u64,
    frames: Vec<CandidateFrame>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateFrame {
    frame_id: String,
    sequence: u64,
    timestamp_us: u64,
    modalities: Vec<Modality>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Modality {
    Rgb,
    Event,
    Depth,
    Infrared,
    Lidar,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorLedger {
    schema_version: u32,
    benchmark_id: String,
    episodes: Vec<LedgerEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LedgerEpisode {
    episode_id: String,
    parent_episode_id: String,
    counterfactual_group_id: String,
    variant_kind: VariantKind,
    split: Split,
    generalization: GeneralizationStratum,
    independent_unit: IndependentUnit,
    fault_ids: Vec<String>,
    fault_families: Vec<FaultFamily>,
    critical: bool,
    expected_disposition: Disposition,
    #[serde(default)]
    temporal_observer: Option<TemporalObserverContract>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct IndependentUnit {
    target_id: String,
    session_id: String,
    trajectory_id: String,
    sensor_rig_id: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Split {
    Development,
    Calibration,
    Confirmatory,
    BlindHoldout,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum GeneralizationStratum {
    SeenTarget,
    UnseenTarget,
    UnseenTargetFamily,
    UnseenRenderer,
    UnseenSensorRig,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum VariantKind {
    Clean,
    SingleFault,
    Interaction,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum FaultFamily {
    RgbLocal,
    EventLocal,
    Timing,
    Extrinsics,
    CommonCause,
    Translation,
    Dynamics,
    Observability,
    Integrity,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Disposition {
    Qualified,
    Abstain,
    OutOfScope,
    Disagreement,
    DependenceUnknown,
    MissingEvidence,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemporalObserverContract {
    observer_profile_id: String,
    observer_profile_sha256: String,
    frozen_model_sha256: String,
    fixed_horizon_us: u64,
    expected_frame_count: usize,
    prediction_horizons_us: Vec<u64>,
    width: u32,
    height: u32,
    channels: usize,
    frame_bindings: Vec<ObserverFrameBinding>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObserverFrameBinding {
    frame_id: String,
    sensor_id: String,
    source_evidence_id: String,
    clock_profile_sha256: String,
    calibration_sha256: String,
    roi_sha256: String,
    preprocessing_sha256: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PredictionFile {
    schema_version: u32,
    benchmark_id: String,
    predictions: Vec<Prediction>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Prediction {
    episode_id: String,
    input_bundle_sha256: String,
    disposition: Disposition,
    detected_fault_families: Vec<FaultFamily>,
    #[serde(default)]
    temporal_observer_witnesses: Vec<TemporalObserverWitness>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemporalObserverWitness {
    schema_version: u32,
    producer: String,
    producer_version: String,
    observer_profile_id: String,
    observer_profile_sha256: String,
    frozen_model_sha256: String,
    raw_frame_sha256: String,
    identity: ObserverFrameIdentity,
    width: u32,
    height: u32,
    channels: usize,
    accepted_frame_count: u64,
    expected_frame_count: u64,
    fixed_horizon_us: u64,
    horizon_elapsed_us: u64,
    status: ObserverStatus,
    metrics: TemporalObserverMetrics,
    observer_only: bool,
    learning_frozen: bool,
    raw_frame_retained: bool,
    actuation_authority: bool,
    pose_probability_claim: bool,
    source_authentication_claim: bool,
    physical_truth_claim: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObserverFrameIdentity {
    episode_id: String,
    target_id: String,
    session_id: String,
    trajectory_id: String,
    frame_id: String,
    sensor_id: String,
    source_evidence_id: String,
    sequence: u64,
    timestamp_us: u64,
    modality: String,
    clock_profile_sha256: String,
    calibration_sha256: String,
    roi_sha256: String,
    preprocessing_sha256: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum ObserverStatus {
    WarmingUp,
    Observed,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemporalObserverMetrics {
    prediction_error_q16_16: Option<u32>,
    manifold_coherence_q16_16: u32,
    attention_entropy_q16_16: u32,
    motion_surprise_q16_16: u32,
    cross_scale_prediction_error_q16_16: Option<u32>,
    horizon_prediction_error_q16_16: Vec<Option<u32>>,
    horizon_persistence_error_q16_16: Vec<Option<u32>>,
    horizon_relative_skill_q16_16: Vec<Option<i32>>,
    horizon_sample_counts: Vec<u64>,
    horizon_mean_lateness_us: Vec<Option<u64>>,
    horizon_dropped_forecasts: Vec<u64>,
    horizon_expired_forecasts: Vec<u64>,
    salient_patch_count: u32,
    patch_grid_rows: u32,
    patch_grid_cols: u32,
    patch_size_pixels: u32,
    patch_surprise_nonzero_count: u32,
    patch_surprise_top_k: Vec<ObserverPatchSurprise>,
    encode_time_us: u64,
    evolve_time_us: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObserverPatchSurprise {
    row: u32,
    col: u32,
    value_q16_16: u32,
}

#[derive(Debug, Serialize, PartialEq)]
struct TemporalObserverReport {
    schema_version: u32,
    lane: String,
    episodes_with_witness: usize,
    witness_frames: usize,
    warming_up_frames: usize,
    observed_frames: usize,
    horizons: Vec<TemporalHorizonMetric>,
    mean_motion_surprise_q16_16_per_independent_unit: Option<u64>,
    mean_manifold_coherence_q16_16_per_independent_unit: Option<u64>,
    mean_attention_entropy_q16_16_per_independent_unit: Option<u64>,
    mean_encode_time_us_per_frame_per_independent_unit: Option<u64>,
    mean_evolve_time_us_per_frame_per_independent_unit: Option<u64>,
    total_dropped_forecasts_latest_per_episode: u64,
    total_expired_forecasts_latest_per_episode: u64,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct TemporalHorizonMetric {
    horizon_us: u64,
    independent_units: usize,
    episodes_with_matured_samples: usize,
    matured_forecast_samples: u64,
    mean_forecast_error_q16_16_per_independent_unit: Option<u64>,
    mean_persistence_error_q16_16_per_independent_unit: Option<u64>,
    mean_relative_skill_q16_16_per_independent_unit: Option<i64>,
    dropped_forecasts_latest_per_episode: u64,
    expired_forecasts_latest_per_episode: u64,
    mean_lateness_us_per_independent_unit: Option<u64>,
}

#[derive(Debug, Clone)]
struct EpisodeTelemetry {
    unit: IndependentUnit,
    motion_surprise: u64,
    manifold_coherence: u64,
    attention_entropy: u64,
    encode_time_per_frame: u64,
    evolve_time_per_frame: u64,
    horizons: Vec<Option<EpisodeHorizon>>,
}

#[derive(Debug, Clone)]
struct EpisodeHorizon {
    forecast_error: Option<u64>,
    persistence_error: Option<u64>,
    relative_skill: Option<i64>,
    sample_count: u64,
    dropped: u64,
    expired: u64,
    lateness_us: Option<u64>,
}

fn fail(message: &str) -> ! {
    eprintln!("cfi-space-temporal-observer-bench: {message}");
    process::exit(2);
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn mean_u64(values: &[u64]) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    let sum: u128 = values.iter().map(|value| u128::from(*value)).sum();
    Some(((sum + (values.len() as u128 / 2)) / values.len() as u128) as u64)
}

fn mean_i64(values: &[i64]) -> Option<i64> {
    if values.is_empty() {
        return None;
    }
    let sum: i128 = values.iter().map(|value| i128::from(*value)).sum();
    let count = values.len() as i128;
    let rounded = if sum >= 0 {
        (sum + count / 2) / count
    } else {
        (sum - count / 2) / count
    };
    Some(rounded as i64)
}

fn validate_base_ledger(ledger: &EvaluatorLedger) -> Result<(), String> {
    if ledger.schema_version != 1 {
        return Err("unsupported evaluator ledger schema_version".into());
    }
    if !nonempty(&ledger.benchmark_id) || ledger.episodes.is_empty() {
        return Err("evaluator ledger benchmark_id/episodes are empty".into());
    }
    let mut ids = BTreeSet::new();
    for row in &ledger.episodes {
        for (name, value) in [
            ("episode_id", row.episode_id.as_str()),
            ("parent_episode_id", row.parent_episode_id.as_str()),
            ("counterfactual_group_id", row.counterfactual_group_id.as_str()),
            ("target_id", row.independent_unit.target_id.as_str()),
            ("session_id", row.independent_unit.session_id.as_str()),
            ("trajectory_id", row.independent_unit.trajectory_id.as_str()),
            ("sensor_rig_id", row.independent_unit.sensor_rig_id.as_str()),
        ] {
            if !nonempty(value) {
                return Err(format!("ledger {name} must be non-empty"));
            }
        }
        if !ids.insert(row.episode_id.as_str()) {
            return Err(format!("duplicate ledger episode {}", row.episode_id));
        }
        if row.fault_ids.iter().any(|id| !nonempty(id)) {
            return Err(format!("{} has an empty fault ID", row.episode_id));
        }
        let _base_contract = (
            row.variant_kind,
            row.split,
            row.generalization,
            row.critical,
            row.expected_disposition,
            row.fault_families.len(),
        );
    }
    Ok(())
}

fn safe_bundle_bytes(root: &Path, episode: &CandidateEpisode) -> Result<Vec<u8>, String> {
    let relative = Path::new(&episode.input_bundle_path);
    if relative.as_os_str().is_empty()
        || relative.is_absolute()
        || relative.components().any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("{} has an unsafe input bundle path", episode.episode_id));
    }
    let canonical_root = fs::canonicalize(root).map_err(|error| format!("cannot resolve bundle root: {error}"))?;
    let resolved = fs::canonicalize(canonical_root.join(relative))
        .map_err(|error| format!("cannot resolve {} bundle: {error}", episode.episode_id))?;
    if !resolved.starts_with(&canonical_root) {
        return Err(format!("{} bundle escaped declared root", episode.episode_id));
    }
    let metadata = fs::metadata(&resolved).map_err(|error| format!("cannot stat bundle: {error}"))?;
    if !metadata.is_file() || metadata.len() > MAX_INPUT_BYTES {
        return Err(format!("{} bundle is not a regular file or exceeds size limit", episode.episode_id));
    }
    fs::read(&resolved).map_err(|error| format!("cannot read {} bundle: {error}", episode.episode_id))
}

fn frame_payload_digests(root: &Path, episode: &CandidateEpisode) -> Result<BTreeMap<String, String>, String> {
    let bytes = safe_bundle_bytes(root, episode)?;
    if sha256(&bytes) != episode.input_bundle_sha256 {
        return Err(format!("{} bundle SHA-256 mismatch", episode.episode_id));
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|error| format!("{} synthetic source bundle is not UTF-8: {error}", episode.episode_id))?;
    let mut lines = text.lines();
    let expected_episode = format!("episode={}", episode.episode_id);
    let expected_metadata = format!(
        "frame_budget={};expected_frame_count={};first_sequence={};horizon_us={}",
        episode.frame_budget, episode.expected_frame_count, episode.first_sequence, episode.horizon_us
    );
    if lines.next() != Some("CFI_SPACE_SYNTHETIC_NON_IMAGE_PAYLOAD_V1")
        || lines.next() != Some(expected_episode.as_str())
        || lines.next() != Some(expected_metadata.as_str())
    {
        return Err(format!("{} source header does not match the candidate manifest", episode.episode_id));
    }

    let mut digests = BTreeMap::new();
    for (index, frame) in episode.frames.iter().enumerate() {
        let modalities = frame.modalities.iter().map(|modality| match modality {
            Modality::Rgb => "rgb",
            Modality::Event => "event",
            Modality::Depth => "depth",
            Modality::Infrared => "infrared",
            Modality::Lidar => "lidar",
        }).collect::<Vec<_>>().join(",");
        let prefix = format!(
            "frame={index};frame_id={};sequence={};timestamp_us={};modalities={modalities};payload=",
            frame.frame_id, frame.sequence, frame.timestamp_us
        );
        let row = lines.next().ok_or_else(|| format!("{} source omits frame {index}", episode.episode_id))?;
        if !row.starts_with(&prefix) || row.len() <= prefix.len() {
            return Err(format!("{} frame {index} source metadata/payload mismatch", episode.episode_id));
        }
        let payload = &row[prefix.len()..];
        if digests.insert(frame.frame_id.clone(), sha256(payload.as_bytes())).is_some() {
            return Err(format!("{} repeats frame ID in source bundle", episode.episode_id));
        }
    }
    if lines.next().is_some() {
        return Err(format!("{} source has unmanifested trailing rows", episode.episode_id));
    }
    Ok(digests)
}

fn validate_contract(contract: &TemporalObserverContract, episode: &CandidateEpisode) -> Result<(), String> {
    if episode.frame_budget != episode.expected_frame_count
        || episode.frames.len() != episode.expected_frame_count
        || episode.frames.is_empty()
        || episode.horizon_us == 0
    {
        return Err(format!("{} candidate frame budget/count/horizon is invalid", episode.episode_id));
    }
    let mut candidate_frame_ids = BTreeSet::new();
    let mut previous_timestamp = None;
    for (index, frame) in episode.frames.iter().enumerate() {
        let expected_sequence = episode.first_sequence.checked_add(index as u64)
            .ok_or_else(|| format!("{} candidate sequence overflows", episode.episode_id))?;
        if !nonempty(&frame.frame_id)
            || !candidate_frame_ids.insert(frame.frame_id.as_str())
            || frame.sequence != expected_sequence
            || previous_timestamp.is_some_and(|timestamp| frame.timestamp_us <= timestamp)
        {
            return Err(format!("{} candidate frames are duplicated, stale or out of order", episode.episode_id));
        }
        previous_timestamp = Some(frame.timestamp_us);
        let mut modalities = BTreeSet::new();
        if frame.modalities.is_empty()
            || frame.modalities.iter().any(|modality| !modalities.insert(*modality))
        {
            return Err(format!("{} candidate frame has empty or duplicate modalities", episode.episode_id));
        }
    }
    if contract.observer_profile_id != OBSERVER_PROFILE_ID {
        return Err(format!("{} observer profile ID mismatch", episode.episode_id));
    }
    if !is_sha256(&contract.observer_profile_sha256) || !is_sha256(&contract.frozen_model_sha256) {
        return Err(format!("{} observer contract has malformed profile/model digest", episode.episode_id));
    }
    if contract.fixed_horizon_us == 0 {
        return Err(format!("{} observer fixed horizon must be positive", episode.episode_id));
    }
    if contract.expected_frame_count != episode.expected_frame_count
        || contract.expected_frame_count != episode.frames.len()
        || contract.frame_bindings.len() != episode.frames.len()
    {
        return Err(format!("{} observer expected frame count/bindings mismatch", episode.episode_id));
    }
    if contract.width == 0 || contract.height == 0 || !(1..=4).contains(&contract.channels) {
        return Err(format!("{} observer frame geometry is invalid", episode.episode_id));
    }
    if contract.prediction_horizons_us.as_slice() != STANDARD_HORIZONS_US.as_slice() {
        return Err(format!("{} observer horizon schedule differs from frozen v0.1 schedule", episode.episode_id));
    }
    let mut frame_ids = BTreeSet::new();
    for (frame, binding) in episode.frames.iter().zip(&contract.frame_bindings) {
        if frame.frame_id != binding.frame_id || !frame_ids.insert(binding.frame_id.as_str()) {
            return Err(format!("{} observer frame bindings are incomplete, duplicated or out of order", episode.episode_id));
        }
        for (name, value) in [
            ("sensor_id", binding.sensor_id.as_str()),
            ("source_evidence_id", binding.source_evidence_id.as_str()),
        ] {
            if !nonempty(value) {
                return Err(format!("{} observer binding {name} is empty", episode.episode_id));
            }
        }
        for digest in [
            &binding.clock_profile_sha256,
            &binding.calibration_sha256,
            &binding.roi_sha256,
            &binding.preprocessing_sha256,
        ] {
            if !is_sha256(digest) {
                return Err(format!("{} observer binding has malformed frame digest", episode.episode_id));
            }
        }
    }
    Ok(())
}

fn validate_witness(
    witness: &TemporalObserverWitness,
    episode: &CandidateEpisode,
    ledger: &LedgerEpisode,
    contract: &TemporalObserverContract,
    frame_index: usize,
    payload_sha256: &str,
) -> Result<(), String> {
    let frame = episode.frames.get(frame_index)
        .ok_or_else(|| format!("{} witness index is outside candidate frames", episode.episode_id))?;
    let binding = contract.frame_bindings.get(frame_index)
        .ok_or_else(|| format!("{} witness has no evaluator frame binding", episode.episode_id))?;
    if !frame.modalities.contains(&Modality::Rgb) {
        return Err(format!("{} frame {} has no visible RGB modality", episode.episode_id, frame.frame_id));
    }
    if witness.schema_version != WITNESS_SCHEMA_VERSION || witness.producer != PRODUCER {
        return Err(format!("{} frame {} unsupported witness producer/schema", episode.episode_id, frame.frame_id));
    }
    if !nonempty(&witness.producer_version) {
        return Err(format!("{} frame {} producer version is empty", episode.episode_id, frame.frame_id));
    }
    if witness.observer_profile_id != contract.observer_profile_id
        || witness.observer_profile_sha256 != contract.observer_profile_sha256
        || witness.frozen_model_sha256 != contract.frozen_model_sha256
    {
        return Err(format!("{} frame {} observer profile/model revision mismatch", episode.episode_id, frame.frame_id));
    }
    if !is_sha256(&witness.observer_profile_sha256)
        || !is_sha256(&witness.frozen_model_sha256)
        || !is_sha256(&witness.raw_frame_sha256)
    {
        return Err(format!("{} frame {} witness digest malformed", episode.episode_id, frame.frame_id));
    }
    if witness.raw_frame_sha256 != payload_sha256 {
        return Err(format!("{} frame {} raw frame digest does not match source payload bytes", episode.episode_id, frame.frame_id));
    }
    if !witness.observer_only || !witness.learning_frozen || witness.raw_frame_retained
        || witness.actuation_authority || witness.pose_probability_claim
        || witness.source_authentication_claim || witness.physical_truth_claim
    {
        return Err(format!("{} frame {} violates observer-only claim boundary", episode.episode_id, frame.frame_id));
    }
    if witness.width != contract.width || witness.height != contract.height
        || witness.channels != contract.channels
    {
        return Err(format!("{} frame {} observer geometry mismatch", episode.episode_id, frame.frame_id));
    }
    let accepted = u64::try_from(frame_index + 1)
        .map_err(|_| "frame index conversion overflow".to_string())?;
    if witness.accepted_frame_count != accepted
        || witness.expected_frame_count != contract.expected_frame_count as u64
        || witness.fixed_horizon_us != contract.fixed_horizon_us
    {
        return Err(format!("{} frame {} observer count/horizon mismatch", episode.episode_id, frame.frame_id));
    }
    let first_timestamp = episode.frames.first()
        .ok_or_else(|| format!("{} candidate has no frames", episode.episode_id))?.timestamp_us;
    let elapsed = frame.timestamp_us.checked_sub(first_timestamp)
        .ok_or_else(|| format!("{} frame {} timestamp precedes episode start", episode.episode_id, frame.frame_id))?;
    if witness.horizon_elapsed_us != elapsed || elapsed > contract.fixed_horizon_us {
        return Err(format!("{} frame {} stale/out-of-scope horizon elapsed value", episode.episode_id, frame.frame_id));
    }
    let expected_status = if frame_index == 0 { ObserverStatus::WarmingUp } else { ObserverStatus::Observed };
    if witness.status != expected_status {
        return Err(format!("{} frame {} warm-up/observed status mismatch", episode.episode_id, frame.frame_id));
    }

    let identity = &witness.identity;
    if identity.episode_id != episode.episode_id
        || identity.target_id != ledger.independent_unit.target_id
        || identity.session_id != ledger.independent_unit.session_id
        || identity.trajectory_id != ledger.independent_unit.trajectory_id
        || identity.frame_id != frame.frame_id
        || identity.sensor_id != binding.sensor_id
        || identity.source_evidence_id != binding.source_evidence_id
        || identity.sequence != frame.sequence
        || identity.timestamp_us != frame.timestamp_us
        || identity.modality != "Visible"
        || identity.clock_profile_sha256 != binding.clock_profile_sha256
        || identity.calibration_sha256 != binding.calibration_sha256
        || identity.roi_sha256 != binding.roi_sha256
        || identity.preprocessing_sha256 != binding.preprocessing_sha256
    {
        return Err(format!("{} frame {} observer identity/provenance join mismatch", episode.episode_id, frame.frame_id));
    }

    validate_metrics(
        &witness.metrics,
        &contract.prediction_horizons_us,
        witness.status,
        witness.accepted_frame_count,
        &episode.episode_id,
        &frame.frame_id,
    )?;
    Ok(())
}

fn validate_metrics(
    metrics: &TemporalObserverMetrics,
    horizons: &[u64],
    status: ObserverStatus,
    accepted_frame_count: u64,
    episode_id: &str,
    frame_id: &str,
) -> Result<(), String> {
    let n = horizons.len();
    let lengths = [
        metrics.horizon_prediction_error_q16_16.len(),
        metrics.horizon_persistence_error_q16_16.len(),
        metrics.horizon_relative_skill_q16_16.len(),
        metrics.horizon_sample_counts.len(),
        metrics.horizon_mean_lateness_us.len(),
        metrics.horizon_dropped_forecasts.len(),
        metrics.horizon_expired_forecasts.len(),
    ];
    if lengths.iter().any(|length| *length != n) {
        return Err(format!("{episode_id}/{frame_id}: delayed horizon arrays do not match profile"));
    }
    if status == ObserverStatus::WarmingUp
        && (metrics.prediction_error_q16_16.is_some()
            || metrics.cross_scale_prediction_error_q16_16.is_some()
            || metrics.horizon_sample_counts.iter().any(|count| *count != 0))
    {
        return Err(format!("{episode_id}/{frame_id}: warming-up witness exposes forecast history"));
    }
    let grid_cells = u64::from(metrics.patch_grid_rows)
        .checked_mul(u64::from(metrics.patch_grid_cols))
        .ok_or_else(|| format!("{episode_id}/{frame_id}: patch grid overflow"))?;
    if metrics.patch_grid_rows == 0 || metrics.patch_grid_cols == 0
        || metrics.patch_size_pixels == 0 || grid_cells > MAX_PATCH_CELLS
        || u64::from(metrics.patch_surprise_nonzero_count) > grid_cells
        || u64::from(metrics.salient_patch_count) > grid_cells
        || metrics.patch_surprise_top_k.len() > MAX_PATCH_TOP_K
        || metrics.patch_surprise_top_k.len() > metrics.patch_surprise_nonzero_count as usize
    {
        return Err(format!("{episode_id}/{frame_id}: patch telemetry bounds invalid"));
    }
    let mut patch_positions = BTreeSet::new();
    let mut previous_key: Option<(u32, u64)> = None;
    for patch in &metrics.patch_surprise_top_k {
        if patch.row >= metrics.patch_grid_rows || patch.col >= metrics.patch_grid_cols || patch.value_q16_16 == 0 {
            return Err(format!("{episode_id}/{frame_id}: patch-surprise coordinate/value invalid"));
        }
        let linear = u64::from(patch.row) * u64::from(metrics.patch_grid_cols) + u64::from(patch.col);
        if !patch_positions.insert(linear) {
            return Err(format!("{episode_id}/{frame_id}: duplicate patch-surprise coordinate"));
        }
        let key = (patch.value_q16_16, linear);
        if let Some(previous) = previous_key {
            if key.0 > previous.0 || (key.0 == previous.0 && key.1 < previous.1) {
                return Err(format!("{episode_id}/{frame_id}: patch-surprise top-k order is not canonical"));
            }
        }
        previous_key = Some(key);
    }

    for index in 0..n {
        let count = metrics.horizon_sample_counts[index];
        let error = metrics.horizon_prediction_error_q16_16[index];
        let persistence = metrics.horizon_persistence_error_q16_16[index];
        let skill = metrics.horizon_relative_skill_q16_16[index];
        let lateness = metrics.horizon_mean_lateness_us[index];
        if count == 0 {
            if error.is_some() || persistence.is_some() || skill.is_some() || lateness.is_some() {
                return Err(format!("{episode_id}/{frame_id}: horizon {index} zero-sample fields must remain null"));
            }
        } else {
            let (Some(error), Some(persistence), Some(skill), Some(_)) =
                (error, persistence, skill, lateness)
            else {
                return Err(format!("{episode_id}/{frame_id}: horizon {index} matured samples require error/skill/lateness values"));
            };
            if !(-65_536..=65_536).contains(&skill) {
                return Err(format!("{episode_id}/{frame_id}: horizon {index} relative skill outside [-1,1] Q16.16"));
            }
            let difference = i64::from(error) - i64::from(persistence);
            if (difference < -4 && skill < 0) || (difference > 4 && skill > 0) {
                return Err(format!("{episode_id}/{frame_id}: horizon {index} relative-skill sign contradicts persistence errors"));
            }
        }
        let accounted = count
            .checked_add(metrics.horizon_dropped_forecasts[index])
            .and_then(|value| value.checked_add(metrics.horizon_expired_forecasts[index]))
            .ok_or_else(|| format!("{episode_id}/{frame_id}: horizon {index} forecast accounting overflow"))?;
        if accounted > accepted_frame_count {
            return Err(format!("{episode_id}/{frame_id}: horizon {index} has more outcomes than accepted frames"));
        }
    }
    Ok(())
}

fn build_report(
    manifest: &CandidateManifest,
    ledger: &EvaluatorLedger,
    predictions: &PredictionFile,
    bundle_root: &Path,
) -> Result<TemporalObserverReport, String> {
    if manifest.schema_version != 1 || ledger.schema_version != 1 || predictions.schema_version != 1 {
        return Err("unsupported CFI-Space input schema version".into());
    }
    if manifest.benchmark_id != ledger.benchmark_id || manifest.benchmark_id != predictions.benchmark_id {
        return Err("benchmark_id mismatch across temporal observer inputs".into());
    }
    if manifest.episodes.is_empty() {
        return Err("candidate manifest has no episodes".into());
    }
    validate_base_ledger(ledger)?;

    let manifest_ids: BTreeSet<&str> = manifest.episodes.iter().map(|row| row.episode_id.as_str()).collect();
    let ledger_ids: BTreeSet<&str> = ledger.episodes.iter().map(|row| row.episode_id.as_str()).collect();
    let prediction_ids: BTreeSet<&str> = predictions.predictions.iter().map(|row| row.episode_id.as_str()).collect();
    if manifest_ids.len() != manifest.episodes.len()
        || ledger_ids.len() != ledger.episodes.len()
        || prediction_ids.len() != predictions.predictions.len()
        || manifest_ids != ledger_ids
        || manifest_ids != prediction_ids
    {
        return Err("candidate, evaluator and prediction episode identity sets differ or contain duplicates".into());
    }
    let candidate_by_id: BTreeMap<&str, &CandidateEpisode> = manifest.episodes.iter().map(|row| (row.episode_id.as_str(), row)).collect();
    let ledger_by_id: BTreeMap<&str, &LedgerEpisode> = ledger.episodes.iter().map(|row| (row.episode_id.as_str(), row)).collect();
    let prediction_by_id: BTreeMap<&str, &Prediction> = predictions.predictions.iter().map(|row| (row.episode_id.as_str(), row)).collect();

    let mut episodes = Vec::new();
    let mut witness_frames = 0usize;
    let mut warming_up_frames = 0usize;
    let mut observed_frames = 0usize;
    let mut total_dropped = 0u64;
    let mut total_expired = 0u64;

    for episode_id in &manifest_ids {
        let candidate = candidate_by_id[episode_id];
        let truth = ledger_by_id[episode_id];
        let prediction = prediction_by_id[episode_id];
        if prediction.input_bundle_sha256 != candidate.input_bundle_sha256 || !is_sha256(&prediction.input_bundle_sha256) {
            return Err(format!("{episode_id}: prediction is not bound to candidate bundle digest"));
        }
        // Pose disposition and fault-family labels are deliberately not inputs
        // to this diagnostic lane; they are read only to make that boundary explicit.
        let _pose_lane = (prediction.disposition, prediction.detected_fault_families.len());
        if prediction.temporal_observer_witnesses.is_empty() {
            continue;
        }
        if prediction.temporal_observer_witnesses.len() > MAX_WITNESSES {
            return Err(format!("{episode_id}: temporal witness count exceeds limit"));
        }
        let contract = truth.temporal_observer.as_ref()
            .ok_or_else(|| format!("{episode_id}: witnesses supplied without evaluator-side observer contract"))?;
        validate_contract(contract, candidate)?;
        let payload_digests = frame_payload_digests(bundle_root, candidate)?;

        let visible_frames: Vec<&CandidateFrame> = candidate.frames.iter()
            .filter(|frame| frame.modalities.contains(&Modality::Rgb))
            .collect();
        if visible_frames.len() != candidate.frames.len()
            || visible_frames.len() != candidate.expected_frame_count
            || prediction.temporal_observer_witnesses.len() != visible_frames.len()
        {
            return Err(format!("{episode_id}: temporal witness coverage is incomplete or has extra rows"));
        }

        for (index, witness) in prediction.temporal_observer_witnesses.iter().enumerate() {
            let frame = visible_frames[index];
            let digest = payload_digests.get(&frame.frame_id)
                .ok_or_else(|| format!("{episode_id}: missing source payload digest for {}", frame.frame_id))?;
            validate_witness(witness, candidate, truth, contract, index, digest)?;
            witness_frames += 1;
            match witness.status {
                ObserverStatus::WarmingUp => warming_up_frames += 1,
                ObserverStatus::Observed => observed_frames += 1,
            }
        }

        let latest = prediction.temporal_observer_witnesses.last()
            .ok_or_else(|| format!("{episode_id}: temporal witness list unexpectedly empty"))?;
        total_dropped = total_dropped.saturating_add(latest.metrics.horizon_dropped_forecasts.iter().sum::<u64>());
        total_expired = total_expired.saturating_add(latest.metrics.horizon_expired_forecasts.iter().sum::<u64>());
        let frame_count = latest.accepted_frame_count.max(1);
        let horizon_rows = contract.prediction_horizons_us.iter().enumerate().map(|(index, _horizon)| {
            EpisodeHorizon {
                forecast_error: latest.metrics.horizon_prediction_error_q16_16[index].map(u64::from),
                persistence_error: latest.metrics.horizon_persistence_error_q16_16[index].map(u64::from),
                relative_skill: latest.metrics.horizon_relative_skill_q16_16[index].map(i64::from),
                sample_count: latest.metrics.horizon_sample_counts[index],
                dropped: latest.metrics.horizon_dropped_forecasts[index],
                expired: latest.metrics.horizon_expired_forecasts[index],
                lateness_us: latest.metrics.horizon_mean_lateness_us[index],
            }
        }).collect();

        episodes.push(EpisodeTelemetry {
            unit: truth.independent_unit.clone(),
            motion_surprise: u64::from(latest.metrics.motion_surprise_q16_16),
            manifold_coherence: u64::from(latest.metrics.manifold_coherence_q16_16),
            attention_entropy: u64::from(latest.metrics.attention_entropy_q16_16),
            encode_time_per_frame: latest.metrics.encode_time_us / frame_count,
            evolve_time_per_frame: latest.metrics.evolve_time_us / frame_count,
            horizons: horizon_rows,
        });
    }

    let cluster_scalar = |select: fn(&EpisodeTelemetry) -> u64| -> Option<u64> {
        let mut by_unit: BTreeMap<IndependentUnit, Vec<u64>> = BTreeMap::new();
        for episode in &episodes {
            by_unit.entry(episode.unit.clone()).or_default().push(select(episode));
        }
        let unit_means: Vec<u64> = by_unit.values().filter_map(|values| mean_u64(values)).collect();
        mean_u64(&unit_means)
    };

    let mut horizon_metrics = Vec::new();
    for horizon_index in 0..STANDARD_HORIZONS_US.len() {
        let mut by_unit: BTreeMap<IndependentUnit, Vec<EpisodeHorizon>> = BTreeMap::new();
        let mut matured_samples = 0u64;
        let mut episodes_with_samples = 0usize;
        let mut dropped = 0u64;
        let mut expired = 0u64;
        for episode in &episodes {
            if let Some(row) = episode.horizons.get(horizon_index) {
                dropped = dropped.saturating_add(row.dropped);
                expired = expired.saturating_add(row.expired);
                if row.sample_count > 0 {
                    matured_samples = matured_samples.saturating_add(row.sample_count);
                    episodes_with_samples += 1;
                    by_unit.entry(episode.unit.clone()).or_default().push(row.clone());
                }
            }
        }

        let per_unit_forecast: Vec<u64> = by_unit.values().filter_map(|rows| {
            mean_u64(&rows.iter().filter_map(|row| row.forecast_error).collect::<Vec<_>>())
        }).collect();
        let per_unit_persistence: Vec<u64> = by_unit.values().filter_map(|rows| {
            mean_u64(&rows.iter().filter_map(|row| row.persistence_error).collect::<Vec<_>>())
        }).collect();
        let per_unit_skill: Vec<i64> = by_unit.values().filter_map(|rows| {
            mean_i64(&rows.iter().filter_map(|row| row.relative_skill).collect::<Vec<_>>())
        }).collect();
        let per_unit_lateness: Vec<u64> = by_unit.values().filter_map(|rows| {
            mean_u64(&rows.iter().filter_map(|row| row.lateness_us).collect::<Vec<_>>())
        }).collect();

        horizon_metrics.push(TemporalHorizonMetric {
            horizon_us: STANDARD_HORIZONS_US[horizon_index],
            independent_units: by_unit.len(),
            episodes_with_matured_samples: episodes_with_samples,
            matured_forecast_samples: matured_samples,
            mean_forecast_error_q16_16_per_independent_unit: mean_u64(&per_unit_forecast),
            mean_persistence_error_q16_16_per_independent_unit: mean_u64(&per_unit_persistence),
            mean_relative_skill_q16_16_per_independent_unit: mean_i64(&per_unit_skill),
            dropped_forecasts_latest_per_episode: dropped,
            expired_forecasts_latest_per_episode: expired,
            mean_lateness_us_per_independent_unit: mean_u64(&per_unit_lateness),
        });
    }

    Ok(TemporalObserverReport {
        schema_version: 1,
        lane: "symthaea_temporal_observer_diagnostic".into(),
        episodes_with_witness: episodes.len(),
        witness_frames,
        warming_up_frames,
        observed_frames,
        horizons: horizon_metrics,
        mean_motion_surprise_q16_16_per_independent_unit: cluster_scalar(|row| row.motion_surprise),
        mean_manifold_coherence_q16_16_per_independent_unit: cluster_scalar(|row| row.manifold_coherence),
        mean_attention_entropy_q16_16_per_independent_unit: cluster_scalar(|row| row.attention_entropy),
        mean_encode_time_us_per_frame_per_independent_unit: cluster_scalar(|row| row.encode_time_per_frame),
        mean_evolve_time_us_per_frame_per_independent_unit: cluster_scalar(|row| row.evolve_time_per_frame),
        total_dropped_forecasts_latest_per_episode: total_dropped,
        total_expired_forecasts_latest_per_episode: total_expired,
        claim_boundary: "diagnostic only; not pose probability, pose qualification, physical truth, source authentication, sensor independence or maneuver authority".into(),
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let metadata = fs::metadata(path).map_err(|error| format!("cannot stat {}: {error}", path.display()))?;
    if metadata.len() > MAX_INPUT_BYTES {
        return Err(format!("{} exceeds input size limit", path.display()));
    }
    let bytes = fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("invalid JSON in {}: {error}", path.display()))
}

fn run() -> Result<(), String> {
    let mut manifest_path = None;
    let mut ledger_path = None;
    let mut predictions_path = None;
    let mut bundle_root = None;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            println!("cfi-space-temporal-observer-bench --manifest FILE --ledger FILE --predictions FILE --bundle-root DIR");
            return Ok(());
        }
        let value = args.next().ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--manifest" => manifest_path = Some(value),
            "--ledger" => ledger_path = Some(value),
            "--predictions" => predictions_path = Some(value),
            "--bundle-root" => bundle_root = Some(value),
            _ => return Err(format!("unknown argument {flag}")),
        }
    }
    let manifest: CandidateManifest = read_json(Path::new(&manifest_path.ok_or("missing --manifest")?))?;
    let ledger: EvaluatorLedger = read_json(Path::new(&ledger_path.ok_or("missing --ledger")?))?;
    let predictions: PredictionFile = read_json(Path::new(&predictions_path.ok_or("missing --predictions")?))?;
    let report = build_report(&manifest, &ledger, &predictions, Path::new(&bundle_root.ok_or("missing --bundle-root")?))?;
    println!("{}", serde_json::to_string_pretty(&report).map_err(|error| format!("cannot serialize report: {error}"))?);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("cfi-space-temporal-observer-bench: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPO_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    const MANIFEST: &str = include_str!("../../../../research/spacecraft/cfi-space/fixtures/synthetic-candidate-manifest-v0.1.json");
    const LEDGER: &str = include_str!("../../../../research/spacecraft/cfi-space/fixtures/temporal-observer-evaluator-ledger-v0.1.json");
    const PREDICTIONS: &str = include_str!("../../../../research/spacecraft/cfi-space/fixtures/temporal-observer-predictions-v0.1.json");

    fn inputs() -> (CandidateManifest, EvaluatorLedger, PredictionFile) {
        (
            serde_json::from_str(MANIFEST).unwrap(),
            serde_json::from_str(LEDGER).unwrap(),
            serde_json::from_str(PREDICTIONS).unwrap(),
        )
    }

    #[test]
    fn exact_frame_join_and_persistence_skill_fixture() {
        let (manifest, ledger, predictions) = inputs();
        let report = build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).unwrap();
        assert_eq!(report.episodes_with_witness, 1);
        assert_eq!(report.witness_frames, 2);
        assert_eq!(report.warming_up_frames, 1);
        assert_eq!(report.observed_frames, 1);
        assert_eq!(report.horizons[0].independent_units, 1);
        assert_eq!(report.horizons[0].matured_forecast_samples, 1);
        assert!(report.horizons[0].mean_relative_skill_q16_16_per_independent_unit.unwrap() > 0);
        assert_eq!(report.horizons[1].matured_forecast_samples, 0);
        assert_eq!(report.horizons[1].dropped_forecasts_latest_per_episode, 1);
        assert_eq!(report.horizons[2].expired_forecasts_latest_per_episode, 1);
        assert_eq!(report.total_dropped_forecasts_latest_per_episode, 1);
        assert_eq!(report.total_expired_forecasts_latest_per_episode, 1);
    }

    #[test]
    fn rejects_missing_frame_witness() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses.pop();
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());
    }

    #[test]
    fn rejects_duplicate_or_out_of_order_frame_witnesses() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses.swap(0, 1);
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());
    }

    #[test]
    fn rejects_cross_episode_identity() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[0].identity.episode_id = "episode-b-clock".into();
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());
    }

    #[test]
    fn rejects_raw_frame_payload_digest_substitution() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[0].raw_frame_sha256 = "f".repeat(64);
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());
    }

    #[test]
    fn rejects_stale_timestamp_and_calibration_identity() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[1].identity.timestamp_us += 1;
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());

        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[1].identity.calibration_sha256 = "e".repeat(64);
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());
    }

    #[test]
    fn rejects_profile_model_and_authority_mismatch() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[0].observer_profile_sha256 = "f".repeat(64);
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());

        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[1].frozen_model_sha256 = "f".repeat(64);
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());

        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[1].actuation_authority = true;
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());
    }

    #[test]
    fn rejects_inconsistent_delayed_forecast_metrics() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[1].metrics.horizon_relative_skill_q16_16[0] = Some(-10);
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());

        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses[1].metrics.horizon_prediction_error_q16_16[1] = Some(1);
        assert!(build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).is_err());
    }

    #[test]
    fn observer_metrics_cannot_change_candidate_disposition() {
        let (manifest, ledger, mut predictions) = inputs();
        let first = build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).unwrap();
        predictions.predictions[0].disposition = Disposition::Abstain;
        let second = build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn no_witness_is_an_explicit_empty_diagnostic_lane() {
        let (manifest, ledger, mut predictions) = inputs();
        predictions.predictions[0].temporal_observer_witnesses.clear();
        let report = build_report(&manifest, &ledger, &predictions, Path::new(REPO_ROOT)).unwrap();
        assert_eq!(report.episodes_with_witness, 0);
        assert_eq!(report.witness_frames, 0);
        assert!(report.horizons.iter().all(|row| row.independent_units == 0));
    }
}
