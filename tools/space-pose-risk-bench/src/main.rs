#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, process};

const MAX_EPISODES: usize = 100_000;
const MAX_FRAMES: usize = 10_000_000;
const BOOTSTRAP_REPLICATES: usize = 10_000;
const Q16_ONE: u64 = 65_536;
const CONFIDENCE_BINS: usize = 10;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateFile {
    schema_version: u32,
    benchmark_id: String,
    dataset_revision: String,
    candidate_id: String,
    candidate_run_id: String,
    confidence_semantics: Option<ConfidenceSemantics>,
    execution_profile: ExecutionProfile,
    episodes: Vec<CandidateEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExecutionProfile {
    hardware_profile_id: String,
    precision_profile: String,
    batch_size: usize,
    latency_measurement_method: String,
    energy_measurement_method: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum ConfidenceSemantics {
    ProbabilityOfJointPoseWithinTolerance,
    UncalibratedRankScore,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateEpisode {
    episode_id: String,
    input_bundle_sha256: String,
    predictions: Vec<FramePrediction>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FramePrediction {
    frame_id: String,
    sequence: u64,
    timestamp_us: u64,
    source_frame_sha256: String,
    proposed_pose: Option<Pose>,
    decision: Decision,
    confidence_q16_16: Option<u32>,
    abstention_reason: Option<String>,
    latency_ms: Option<f64>,
    energy_mj: Option<f64>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Decision {
    Accept,
    Abstain,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pose {
    position_metres: [f64; 3],
    orientation_quaternion_wxyz: [f64; 4],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorFile {
    schema_version: u32,
    benchmark_id: String,
    dataset_revision: String,
    rights_record_id: String,
    thresholds: EvaluatorThresholds,
    episodes: Vec<EvaluatorEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorThresholds {
    in_tolerance_rotation_degrees: f64,
    in_tolerance_translation_metres: f64,
    catastrophic_flip_rotation_degrees: f64,
    confidence_thresholds_q16_16: Vec<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorEpisode {
    episode_id: String,
    input_bundle_sha256: String,
    independent_unit: IndependentUnit,
    frames: Vec<GroundTruthFrame>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct IndependentUnit {
    target_id: String,
    session_id: String,
    trajectory_id: String,
    sensor_rig_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroundTruthFrame {
    frame_id: String,
    sequence: u64,
    timestamp_us: u64,
    source_frame_sha256: String,
    truth_pose: Pose,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    candidate_id: String,
    candidate_run_id: String,
    dataset_revision: String,
    independent_unit: String,
    thresholds: ThresholdReceipt,
    total_frames: usize,
    pose_proposals: usize,
    accepted_frames: usize,
    abstained_frames: usize,
    missing_pose_proposals: usize,
    operational_coverage_q16_16: u32,
    operational_selective_risk_q16_16: Option<u32>,
    operational_catastrophic_flip_count: usize,
    operational_catastrophic_flip_rate_q16_16: Option<u32>,
    operational_mean_rotation_error_millidegrees: Option<u64>,
    operational_p95_rotation_error_millidegrees: Option<u64>,
    operational_mean_translation_error_micrometres: Option<u64>,
    operational_p95_translation_error_micrometres: Option<u64>,
    risk_coverage_curve: Vec<RiskCoveragePoint>,
    confidence_semantics: Option<ConfidenceSemantics>,
    confidence_calibration: Option<CalibrationSummary>,
    trajectory_cluster_bootstrap: ClusterBootstrap,
    mean_latency_microseconds_per_frame: Option<u64>,
    p95_latency_microseconds_per_frame: Option<u64>,
    mean_energy_microjoules_per_frame: Option<u64>,
    p95_energy_microjoules_per_frame: Option<u64>,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct ThresholdReceipt {
    in_tolerance_rotation_millidegrees: u64,
    in_tolerance_translation_micrometres: u64,
    catastrophic_flip_rotation_millidegrees: u64,
    confidence_thresholds_q16_16: Vec<u32>,
}

#[derive(Debug, Serialize, PartialEq)]
struct RiskCoveragePoint {
    confidence_threshold_q16_16: u32,
    accepted_proposals: usize,
    coverage_q16_16: u32,
    selective_risk_q16_16: Option<u32>,
    catastrophic_flip_count: usize,
    catastrophic_flip_rate_q16_16: Option<u32>,
    mean_rotation_error_millidegrees: Option<u64>,
    p95_rotation_error_millidegrees: Option<u64>,
    mean_translation_error_micrometres: Option<u64>,
    independent_units: usize,
    units_with_gated_proposals: usize,
    coverage_95_percentile_ci_q16_16: [u32; 2],
    selective_risk_95_percentile_ci_q16_16: Option<[u32; 2]>,
    catastrophic_flip_rate_95_percentile_ci_q16_16: Option<[u32; 2]>,
}

#[derive(Debug, Serialize, PartialEq)]
struct CalibrationSummary {
    brier_score_q16_16: u32,
    expected_calibration_error_q16_16: u32,
    bins: Vec<CalibrationBin>,
}

#[derive(Debug, Serialize, PartialEq)]
struct CalibrationBin {
    bin_index: usize,
    prediction_count: usize,
    mean_confidence_q16_16: Option<u32>,
    observed_accuracy_q16_16: Option<u32>,
}

#[derive(Debug, Serialize, PartialEq)]
struct ClusterBootstrap {
    independent_trajectories: usize,
    replicates: usize,
    mean_trajectory_coverage_q16_16: u32,
    trajectory_coverage_95_percentile_ci_q16_16: [u32; 2],
    trajectories_with_accepted_poses: usize,
    mean_trajectory_selective_risk_q16_16: Option<u32>,
    trajectory_selective_risk_95_percentile_ci_q16_16: Option<[u32; 2]>,
    mean_trajectory_catastrophic_rate_q16_16: Option<u32>,
    trajectory_catastrophic_rate_95_percentile_ci_q16_16: Option<[u32; 2]>,
}

#[derive(Debug, Clone)]
struct EvaluatedFrame {
    unit: IndependentUnit,
    decision: Decision,
    has_pose: bool,
    confidence: Option<u32>,
    rotation_error_mdeg: Option<u64>,
    translation_error_um: Option<u64>,
    within_tolerance: Option<bool>,
    catastrophic_flip: Option<bool>,
    latency_us: Option<u64>,
    energy_uj: Option<u64>,
}

#[derive(Debug, Clone, Copy)]
struct UnitRates {
    coverage_q16: u32,
    selective_risk_q16: Option<u32>,
    catastrophic_rate_q16: Option<u32>,
}

fn fail(message: &str) -> ! {
    eprintln!("space-pose-risk-bench: {message}");
    process::exit(2);
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn q16_rate(numerator: usize, denominator: usize) -> Option<u32> {
    if denominator == 0 {
        None
    } else {
        let value = (numerator as u128 * u128::from(Q16_ONE) + denominator as u128 / 2)
            / denominator as u128;
        Some(value.min(u128::from(Q16_ONE)) as u32)
    }
}

fn mean_u64(values: &[u64]) -> Option<u64> {
    if values.is_empty() {
        None
    } else {
        let sum: u128 = values.iter().map(|value| u128::from(*value)).sum();
        Some(((sum + values.len() as u128 / 2) / values.len() as u128) as u64)
    }
}

fn p95_nearest_rank(values: &[u64]) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let index = ((95 * sorted.len()).div_ceil(100)).saturating_sub(1);
    sorted.get(index).copied()
}

fn quaternion_norm(q: &[f64; 4]) -> f64 {
    q.iter().map(|value| value * value).sum::<f64>().sqrt()
}

fn validate_pose(pose: &Pose, label: &str) -> Result<(), String> {
    if !pose.position_metres.iter().all(|value| value.is_finite())
        || !pose.orientation_quaternion_wxyz.iter().all(|value| value.is_finite())
    {
        return Err(format!("{label}: pose values must be finite"));
    }
    let norm = quaternion_norm(&pose.orientation_quaternion_wxyz);
    if !norm.is_finite() || (norm - 1.0).abs() > 1e-3 {
        return Err(format!("{label}: quaternion must be unit length within 1e-3"));
    }
    Ok(())
}

fn rotation_error_millidegrees(truth: &Pose, estimate: &Pose) -> u64 {
    let norm_truth = quaternion_norm(&truth.orientation_quaternion_wxyz);
    let norm_estimate = quaternion_norm(&estimate.orientation_quaternion_wxyz);
    let dot = truth.orientation_quaternion_wxyz.iter()
        .zip(estimate.orientation_quaternion_wxyz)
        .map(|(left, right)| left * right)
        .sum::<f64>() / (norm_truth * norm_estimate);
    (2.0 * dot.abs().clamp(0.0, 1.0).acos().to_degrees() * 1000.0).round() as u64
}

fn translation_error_micrometres(truth: &Pose, estimate: &Pose) -> u64 {
    let squared = truth.position_metres.iter()
        .zip(estimate.position_metres)
        .map(|(left, right)| (left - right).powi(2))
        .sum::<f64>();
    (squared.sqrt() * 1_000_000.0).round() as u64
}

fn validate_inputs(candidate: &CandidateFile, evaluator: &EvaluatorFile) -> Result<(), String> {
    if candidate.schema_version != 1 || evaluator.schema_version != 1 {
        return Err("schema_version must equal 1".into());
    }
    if candidate.benchmark_id != evaluator.benchmark_id
        || candidate.dataset_revision != evaluator.dataset_revision
    {
        return Err("candidate/evaluator benchmark or dataset revision mismatch".into());
    }
    for (name, value) in [
        ("benchmark_id", candidate.benchmark_id.as_str()),
        ("dataset_revision", candidate.dataset_revision.as_str()),
        ("candidate_id", candidate.candidate_id.as_str()),
        ("candidate_run_id", candidate.candidate_run_id.as_str()),
        ("rights_record_id", evaluator.rights_record_id.as_str()),
        ("hardware_profile_id", candidate.execution_profile.hardware_profile_id.as_str()),
        ("precision_profile", candidate.execution_profile.precision_profile.as_str()),
        ("latency_measurement_method", candidate.execution_profile.latency_measurement_method.as_str()),
        ("energy_measurement_method", candidate.execution_profile.energy_measurement_method.as_str()),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if candidate.execution_profile.batch_size == 0 {
        return Err("batch size must be positive".into());
    }

    let tolerance_rotation = evaluator.thresholds.in_tolerance_rotation_degrees;
    let tolerance_translation = evaluator.thresholds.in_tolerance_translation_metres;
    let catastrophic = evaluator.thresholds.catastrophic_flip_rotation_degrees;
    if !tolerance_rotation.is_finite() || !(0.0..180.0).contains(&tolerance_rotation)
        || !tolerance_translation.is_finite() || tolerance_translation <= 0.0
        || !catastrophic.is_finite() || catastrophic <= tolerance_rotation || catastrophic > 180.0
    {
        return Err("evaluator pose thresholds are invalid".into());
    }
    let thresholds = &evaluator.thresholds.confidence_thresholds_q16_16;
    if thresholds.len() < 2
        || thresholds.first() != Some(&0)
        || thresholds.last() != Some(&(Q16_ONE as u32))
        || thresholds.windows(2).any(|pair| pair[0] >= pair[1])
        || thresholds.iter().any(|value| u64::from(*value) > Q16_ONE)
    {
        return Err("confidence threshold schedule must be strictly increasing from 0 to 65536".into());
    }
    if candidate.episodes.is_empty() || candidate.episodes.len() > MAX_EPISODES
        || evaluator.episodes.len() != candidate.episodes.len()
    {
        return Err("candidate/evaluator episode counts are invalid or differ".into());
    }

    let mut candidate_ids = BTreeSet::new();
    let mut evaluator_ids = BTreeSet::new();
    let mut frame_count = 0usize;
    for episode in &candidate.episodes {
        if !nonempty(&episode.episode_id) || !candidate_ids.insert(episode.episode_id.as_str()) {
            return Err("candidate episode IDs must be non-empty and unique".into());
        }
        if !sha256_hex(&episode.input_bundle_sha256) || episode.predictions.is_empty() {
            return Err(format!("{} has invalid bundle digest or no frame predictions", episode.episode_id));
        }
        let mut frame_ids = BTreeSet::new();
        let mut previous_sequence = None;
        let mut previous_timestamp = None;
        for row in &episode.predictions {
            frame_count += 1;
            if frame_count > MAX_FRAMES {
                return Err("candidate frame count exceeds limit".into());
            }
            if !nonempty(&row.frame_id) || !frame_ids.insert(row.frame_id.as_str())
                || !sha256_hex(&row.source_frame_sha256)
                || previous_sequence.is_some_and(|value| row.sequence <= value)
                || previous_timestamp.is_some_and(|value| row.timestamp_us <= value)
            {
                return Err(format!("{} candidate frames have duplicate, stale or invalid identity", episode.episode_id));
            }
            previous_sequence = Some(row.sequence);
            previous_timestamp = Some(row.timestamp_us);

            match (row.decision, row.proposed_pose.is_some(), row.abstention_reason.as_deref()) {
                (Decision::Accept, true, None) => {}
                (Decision::Accept, _, _) => return Err(format!("{} frame {} accepted without a pose or with an abstention reason", episode.episode_id, row.frame_id)),
                (Decision::Abstain, _, Some(reason)) if nonempty(reason) => {}
                _ => return Err(format!("{} frame {} abstention requires a non-empty reason", episode.episode_id, row.frame_id)),
            }
            if let Some(pose) = &row.proposed_pose {
                validate_pose(pose, &format!("{} frame {}", episode.episode_id, row.frame_id))?;
                match candidate.confidence_semantics {
                    Some(_) if row.confidence_q16_16.is_none() => return Err(format!("{} frame {} omits declared confidence score", episode.episode_id, row.frame_id)),
                    None if row.confidence_q16_16.is_some() => return Err(format!("{} frame {} has confidence without declared semantics", episode.episode_id, row.frame_id)),
                    _ => {}
                }
            } else if row.confidence_q16_16.is_some() {
                return Err(format!("{} frame {} has confidence but no pose proposal", episode.episode_id, row.frame_id));
            }
            if row.confidence_q16_16.is_some_and(|value| u64::from(value) > Q16_ONE) {
                return Err(format!("{} frame {} confidence outside Q16.16 probability/score range", episode.episode_id, row.frame_id));
            }
            for (name, value) in [("latency_ms", row.latency_ms), ("energy_mj", row.energy_mj)] {
                if value.is_some_and(|number| !number.is_finite() || number <= 0.0) {
                    return Err(format!("{} frame {} {name} must be finite and positive", episode.episode_id, row.frame_id));
                }
            }
        }
    }
    for episode in &evaluator.episodes {
        if !nonempty(&episode.episode_id) || !evaluator_ids.insert(episode.episode_id.as_str()) {
            return Err("evaluator episode IDs must be non-empty and unique".into());
        }
        if !sha256_hex(&episode.input_bundle_sha256)
            || episode.frames.is_empty()
            || [
                episode.independent_unit.target_id.as_str(),
                episode.independent_unit.session_id.as_str(),
                episode.independent_unit.trajectory_id.as_str(),
                episode.independent_unit.sensor_rig_id.as_str(),
            ].iter().any(|value| !nonempty(value))
        {
            return Err(format!("{} evaluator episode identity is invalid", episode.episode_id));
        }
        let mut frame_ids = BTreeSet::new();
        for frame in &episode.frames {
            if !nonempty(&frame.frame_id) || !frame_ids.insert(frame.frame_id.as_str())
                || !sha256_hex(&frame.source_frame_sha256)
            {
                return Err(format!("{} evaluator frame identity is invalid", episode.episode_id));
            }
            validate_pose(&frame.truth_pose, &format!("{} ground truth {}", episode.episode_id, frame.frame_id))?;
        }
    }
    if candidate_ids != evaluator_ids {
        return Err("candidate/evaluator episode identity sets differ".into());
    }
    Ok(())
}

fn evaluate(
    candidate: &CandidateFile,
    evaluator: &EvaluatorFile,
) -> Result<Report, String> {
    validate_inputs(candidate, evaluator)?;
    let candidate_by_id: BTreeMap<&str, &CandidateEpisode> = candidate.episodes.iter()
        .map(|episode| (episode.episode_id.as_str(), episode)).collect();
    let evaluator_by_id: BTreeMap<&str, &EvaluatorEpisode> = evaluator.episodes.iter()
        .map(|episode| (episode.episode_id.as_str(), episode)).collect();

    let tolerance_rotation_mdeg = (evaluator.thresholds.in_tolerance_rotation_degrees * 1000.0).round() as u64;
    let tolerance_translation_um = (evaluator.thresholds.in_tolerance_translation_metres * 1_000_000.0).round() as u64;
    let catastrophic_flip_mdeg = (evaluator.thresholds.catastrophic_flip_rotation_degrees * 1000.0).round() as u64;

    let mut evaluated = Vec::new();
    for (episode_id, candidate_episode) in &candidate_by_id {
        let evaluator_episode = evaluator_by_id[episode_id];
        if candidate_episode.input_bundle_sha256 != evaluator_episode.input_bundle_sha256 {
            return Err(format!("{episode_id}: candidate is not bound to evaluator input bundle"));
        }
        if candidate_episode.predictions.len() != evaluator_episode.frames.len() {
            return Err(format!("{episode_id}: prediction/ground-truth frame count mismatch"));
        }
        for (prediction, truth) in candidate_episode.predictions.iter().zip(&evaluator_episode.frames) {
            if prediction.frame_id != truth.frame_id
                || prediction.sequence != truth.sequence
                || prediction.timestamp_us != truth.timestamp_us
                || prediction.source_frame_sha256 != truth.source_frame_sha256
            {
                return Err(format!("{episode_id}/{}: candidate/evaluator frame identity mismatch", prediction.frame_id));
            }
            let (rotation, translation, within, catastrophic) = if let Some(pose) = &prediction.proposed_pose {
                let rotation = rotation_error_millidegrees(&truth.truth_pose, pose);
                let translation = translation_error_micrometres(&truth.truth_pose, pose);
                (
                    Some(rotation),
                    Some(translation),
                    Some(rotation <= tolerance_rotation_mdeg && translation <= tolerance_translation_um),
                    Some(rotation >= catastrophic_flip_mdeg),
                )
            } else {
                (None, None, None, None)
            };
            evaluated.push(EvaluatedFrame {
                unit: evaluator_episode.independent_unit.clone(),
                decision: prediction.decision,
                has_pose: prediction.proposed_pose.is_some(),
                confidence: prediction.confidence_q16_16,
                rotation_error_mdeg: rotation,
                translation_error_um: translation,
                within_tolerance: within,
                catastrophic_flip: catastrophic,
                latency_us: prediction.latency_ms.map(|value| (value * 1000.0).round() as u64),
                energy_uj: prediction.energy_mj.map(|value| (value * 1000.0).round() as u64),
            });
        }
    }

    let accepted: Vec<&EvaluatedFrame> = evaluated.iter()
        .filter(|row| row.decision == Decision::Accept && row.has_pose).collect();
    let accepted_errors: Vec<u64> = accepted.iter().filter_map(|row| row.rotation_error_mdeg).collect();
    let accepted_translation: Vec<u64> = accepted.iter().filter_map(|row| row.translation_error_um).collect();
    let accepted_failures = accepted.iter().filter(|row| row.within_tolerance == Some(false)).count();
    let catastrophic_count = accepted.iter().filter(|row| row.catastrophic_flip == Some(true)).count();
    let total_frames = evaluated.len();
    let accepted_count = accepted.len();
    let abstained_count = evaluated.iter().filter(|row| row.decision == Decision::Abstain).count();
    let proposal_count = evaluated.iter().filter(|row| row.has_pose).count();
    let missing_count = total_frames - proposal_count;

    let mut risk_coverage_curve = Vec::new();
    for threshold in &evaluator.thresholds.confidence_thresholds_q16_16 {
        let gated: Vec<&EvaluatedFrame> = evaluated.iter()
            .filter(|row| row.has_pose && row.confidence.is_some_and(|score| score >= *threshold))
            .collect();
        let gated_errors: Vec<u64> = gated.iter().filter_map(|row| row.rotation_error_mdeg).collect();
        let gated_translation: Vec<u64> = gated.iter().filter_map(|row| row.translation_error_um).collect();
        let failures = gated.iter().filter(|row| row.within_tolerance == Some(false)).count();
        let flips = gated.iter().filter(|row| row.catastrophic_flip == Some(true)).count();

        let mut gated_by_unit: BTreeMap<IndependentUnit, Vec<&EvaluatedFrame>> = BTreeMap::new();
        let mut frame_counts: BTreeMap<IndependentUnit, usize> = BTreeMap::new();
        for row in &evaluated {
            gated_by_unit.entry(row.unit.clone()).or_default();
            *frame_counts.entry(row.unit.clone()).or_default() += 1;
        }
        for row in &gated {
            gated_by_unit.entry(row.unit.clone()).or_default().push(*row);
        }
        let mut unit_coverage = Vec::with_capacity(gated_by_unit.len());
        let mut unit_risk = Vec::new();
        let mut unit_catastrophic = Vec::new();
        for (unit, rows) in &gated_by_unit {
            let gated_count = rows.len();
            let frame_count = frame_counts[unit];
            let unit_failures = rows.iter().filter(|row| row.within_tolerance == Some(false)).count();
            let unit_flips = rows.iter().filter(|row| row.catastrophic_flip == Some(true)).count();
            unit_coverage.push(q16_rate(gated_count, frame_count).unwrap_or_default());
            if gated_count > 0 {
                unit_risk.push(q16_rate(unit_failures, gated_count).unwrap_or_default());
                unit_catastrophic.push(q16_rate(unit_flips, gated_count).unwrap_or_default());
            }
        }
        let curve_seed = 0x4355_5256_4500_0000u64 ^ u64::from(*threshold);

        risk_coverage_curve.push(RiskCoveragePoint {
            confidence_threshold_q16_16: *threshold,
            accepted_proposals: gated.len(),
            coverage_q16_16: q16_rate(gated.len(), total_frames).unwrap_or_default(),
            selective_risk_q16_16: q16_rate(failures, gated.len()),
            catastrophic_flip_count: flips,
            catastrophic_flip_rate_q16_16: q16_rate(flips, gated.len()),
            mean_rotation_error_millidegrees: mean_u64(&gated_errors),
            p95_rotation_error_millidegrees: p95_nearest_rank(&gated_errors),
            mean_translation_error_micrometres: mean_u64(&gated_translation),
            independent_units: gated_by_unit.len(),
            units_with_gated_proposals: unit_risk.len(),
            coverage_95_percentile_ci_q16_16: bootstrap_ci(&unit_coverage, curve_seed ^ 0x434f_5645_5241_4745),
            selective_risk_95_percentile_ci_q16_16: bootstrap_ci_optional(&unit_risk, curve_seed ^ 0x5345_4c45_4354_4956),
            catastrophic_flip_rate_95_percentile_ci_q16_16: bootstrap_ci_optional(&unit_catastrophic, curve_seed ^ 0x4341_5441_5354_524f),
        });
    }

    let confidence_calibration = if candidate.confidence_semantics == Some(ConfidenceSemantics::ProbabilityOfJointPoseWithinTolerance) {
        Some(calibration_summary(&evaluated))
    } else {
        None
    };

    let mut unit_rows: BTreeMap<IndependentUnit, Vec<&EvaluatedFrame>> = BTreeMap::new();
    for row in &evaluated {
        unit_rows.entry(row.unit.clone()).or_default().push(row);
    }
    let unit_rates: Vec<UnitRates> = unit_rows.values().map(|rows| {
        let accepted_rows: Vec<&&EvaluatedFrame> = rows.iter()
            .filter(|row| row.decision == Decision::Accept && row.has_pose).collect();
        let failures = accepted_rows.iter().filter(|row| row.within_tolerance == Some(false)).count();
        let flips = accepted_rows.iter().filter(|row| row.catastrophic_flip == Some(true)).count();
        UnitRates {
            coverage_q16: q16_rate(accepted_rows.len(), rows.len()).unwrap_or_default(),
            selective_risk_q16: q16_rate(failures, accepted_rows.len()),
            catastrophic_rate_q16: q16_rate(flips, accepted_rows.len()),
        }
    }).collect();

    let coverage_values: Vec<u32> = unit_rates.iter().map(|row| row.coverage_q16).collect();
    let risk_values: Vec<u32> = unit_rates.iter().filter_map(|row| row.selective_risk_q16).collect();
    let cat_values: Vec<u32> = unit_rates.iter().filter_map(|row| row.catastrophic_rate_q16).collect();
    let bootstrap = ClusterBootstrap {
        independent_trajectories: unit_rates.len(),
        replicates: BOOTSTRAP_REPLICATES,
        mean_trajectory_coverage_q16_16: mean_u64(&coverage_values.iter().map(|value| u64::from(*value)).collect::<Vec<_>>()).unwrap_or_default() as u32,
        trajectory_coverage_95_percentile_ci_q16_16: bootstrap_ci(&coverage_values, 0x5345_4c45_4354_0001),
        trajectories_with_accepted_poses: risk_values.len(),
        mean_trajectory_selective_risk_q16_16: mean_u64(&risk_values.iter().map(|value| u64::from(*value)).collect::<Vec<_>>()).map(|v| v as u32),
        trajectory_selective_risk_95_percentile_ci_q16_16: bootstrap_ci_optional(&risk_values, 0x5345_4c45_4354_0002),
        mean_trajectory_catastrophic_rate_q16_16: mean_u64(&cat_values.iter().map(|value| u64::from(*value)).collect::<Vec<_>>()).map(|v| v as u32),
        trajectory_catastrophic_rate_95_percentile_ci_q16_16: bootstrap_ci_optional(&cat_values, 0x5345_4c45_4354_0003),
    };

    let latencies: Vec<u64> = evaluated.iter().filter_map(|row| row.latency_us).collect();
    let energies: Vec<u64> = evaluated.iter().filter_map(|row| row.energy_uj).collect();
    Ok(Report {
        schema_version: 1,
        benchmark_id: candidate.benchmark_id.clone(),
        candidate_id: candidate.candidate_id.clone(),
        candidate_run_id: candidate.candidate_run_id.clone(),
        dataset_revision: candidate.dataset_revision.clone(),
        independent_unit: "target/session/trajectory/sensor_rig; frames are repeated measures".into(),
        thresholds: ThresholdReceipt {
            in_tolerance_rotation_millidegrees: tolerance_rotation_mdeg,
            in_tolerance_translation_micrometres: tolerance_translation_um,
            catastrophic_flip_rotation_millidegrees: catastrophic_flip_mdeg,
            confidence_thresholds_q16_16: evaluator.thresholds.confidence_thresholds_q16_16.clone(),
        },
        total_frames,
        pose_proposals: proposal_count,
        accepted_frames: accepted_count,
        abstained_frames: abstained_count,
        missing_pose_proposals: missing_count,
        operational_coverage_q16_16: q16_rate(accepted_count, total_frames).unwrap_or_default(),
        operational_selective_risk_q16_16: q16_rate(accepted_failures, accepted_count),
        operational_catastrophic_flip_count: catastrophic_count,
        operational_catastrophic_flip_rate_q16_16: q16_rate(catastrophic_count, accepted_count),
        operational_mean_rotation_error_millidegrees: mean_u64(&accepted_errors),
        operational_p95_rotation_error_millidegrees: p95_nearest_rank(&accepted_errors),
        operational_mean_translation_error_micrometres: mean_u64(&accepted_translation),
        operational_p95_translation_error_micrometres: p95_nearest_rank(&accepted_translation),
        risk_coverage_curve,
        confidence_semantics: candidate.confidence_semantics,
        confidence_calibration,
        trajectory_cluster_bootstrap: bootstrap,
        mean_latency_microseconds_per_frame: mean_u64(&latencies),
        p95_latency_microseconds_per_frame: p95_nearest_rank(&latencies),
        mean_energy_microjoules_per_frame: mean_u64(&energies),
        p95_energy_microjoules_per_frame: p95_nearest_rank(&energies),
        claim_boundary: "benchmark diagnostic only; no pose authority, maneuver authority, flight qualification or physical truth claim".into(),
    })
}

fn calibration_summary(rows: &[EvaluatedFrame]) -> CalibrationSummary {
    let proposals: Vec<&EvaluatedFrame> = rows.iter()
        .filter(|row| row.has_pose && row.confidence.is_some())
        .collect();
    let mut counts = [0usize; CONFIDENCE_BINS];
    let mut confidence_sums = [0u128; CONFIDENCE_BINS];
    let mut correct_sums = [0usize; CONFIDENCE_BINS];
    let mut squared_error_sum = 0u128;
    for row in &proposals {
        let confidence = row.confidence.unwrap_or_default();
        let target = if row.within_tolerance == Some(true) {
            Q16_ONE
        } else {
            0
        };
        let error = i64::from(confidence) - target as i64;
        squared_error_sum += (error * error) as u128;
        let bin = ((usize::try_from(confidence).unwrap_or_default() * CONFIDENCE_BINS) / (Q16_ONE as usize + 1))
            .min(CONFIDENCE_BINS - 1);
        counts[bin] += 1;
        confidence_sums[bin] += u128::from(confidence);
        if row.within_tolerance == Some(true) {
            correct_sums[bin] += 1;
        }
    }
    let bins: Vec<CalibrationBin> = (0..CONFIDENCE_BINS).map(|index| {
        CalibrationBin {
            bin_index: index,
            prediction_count: counts[index],
            mean_confidence_q16_16: if counts[index] == 0 { None } else {
                Some(((confidence_sums[index] + counts[index] as u128 / 2) / counts[index] as u128) as u32)
            },
            observed_accuracy_q16_16: q16_rate(correct_sums[index], counts[index]),
        }
    }).collect();

    let total = proposals.len().max(1);
    let brier = (squared_error_sum + (Q16_ONE as u128 * total as u128 / 2))
        / (Q16_ONE as u128 * total as u128);
    let mut ece_sum = 0u128;
    for bin in &bins {
        if let (Some(confidence), Some(accuracy)) = (bin.mean_confidence_q16_16, bin.observed_accuracy_q16_16) {
            ece_sum += u128::from(bin.prediction_count) * u128::from(confidence.abs_diff(accuracy));
        }
    }
    let ece = if proposals.is_empty() {
        0
    } else {
        ((ece_sum + proposals.len() as u128 / 2) / proposals.len() as u128) as u32
    };
    CalibrationSummary {
        brier_score_q16_16: brier.min(u128::from(Q16_ONE)) as u32,
        expected_calibration_error_q16_16: ece.min(Q16_ONE as u128) as u32,
        bins,
    }
}

fn xorshift64(state: &mut u64) -> u64 {
    let mut value = *state;
    value ^= value >> 12;
    value ^= value << 25;
    value ^= value >> 27;
    *state = value;
    value.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

fn bootstrap_ci(values: &[u32], seed: u64) -> [u32; 2] {
    bootstrap_ci_optional(values, seed).unwrap_or([0, 0])
}

fn bootstrap_ci_optional(values: &[u32], seed: u64) -> Option<[u32; 2]> {
    if values.is_empty() {
        return None;
    }
    let mut state = if seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { seed };
    let mut samples = Vec::with_capacity(BOOTSTRAP_REPLICATES);
    for _ in 0..BOOTSTRAP_REPLICATES {
        let mut total = 0u128;
        for _ in 0..values.len() {
            let index = (xorshift64(&mut state) as usize) % values.len();
            total += u128::from(values[index]);
        }
        let mean = (total + values.len() as u128 / 2) / values.len() as u128;
        samples.push(mean as u32);
    }
    samples.sort_unstable();
    let low = ((BOOTSTRAP_REPLICATES - 1) * 25) / 1000;
    let high = ((BOOTSTRAP_REPLICATES - 1) * 975) / 1000;
    Some([samples[low], samples[high]])
}

fn read_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let metadata = fs::metadata(path).map_err(|error| format!("cannot stat {path}: {error}"))?;
    if metadata.len() > 128 * 1024 * 1024 {
        return Err(format!("{path} exceeds input size limit"));
    }
    let bytes = fs::read(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("invalid JSON in {path}: {error}"))
}

fn run() -> Result<(), String> {
    let mut candidate = None;
    let mut evaluator = None;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            println!("space-pose-risk-bench --candidate FILE --evaluator FILE");
            return Ok(());
        }
        let value = args.next().ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--candidate" => candidate = Some(value),
            "--evaluator" => evaluator = Some(value),
            _ => return Err(format!("unknown argument {flag}")),
        }
    }
    let candidate: CandidateFile = read_json(&candidate.ok_or("missing --candidate")?)?;
    let evaluator: EvaluatorFile = read_json(&evaluator.ok_or("missing --evaluator")?)?;
    let report = evaluate(&candidate, &evaluator)?;
    println!("{}", serde_json::to_string_pretty(&report).map_err(|error| format!("cannot serialize report: {error}"))?);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("space-pose-risk-bench: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANDIDATE: &str = include_str!("../../../research/spacecraft/pose-risk-candidate-known-answer-v0.1.json");
    const EVALUATOR: &str = include_str!("../../../research/spacecraft/pose-risk-evaluator-key-known-answer-v0.1.json");

    fn inputs() -> (CandidateFile, EvaluatorFile) {
        (
            serde_json::from_str(CANDIDATE).unwrap(),
            serde_json::from_str(EVALUATOR).unwrap(),
        )
    }

    #[test]
    fn frozen_fixture_exposes_operational_and_counterfactual_risk() {
        let (candidate, evaluator) = inputs();
        let report = evaluate(&candidate, &evaluator).unwrap();
        assert_eq!(report.total_frames, 56);
        assert_eq!(report.accepted_frames, 36);
        assert_eq!(report.operational_catastrophic_flip_count, 2);
        assert_eq!(report.risk_coverage_curve.len(), 11);
        assert_eq!(report.risk_coverage_curve[0].accepted_proposals, 55);
        assert_eq!(report.risk_coverage_curve[10].accepted_proposals, 0);
        assert_eq!(report.trajectory_cluster_bootstrap.independent_trajectories, 14);
        assert!(report.confidence_calibration.is_some());
    }

    #[test]
    fn high_confidence_symmetric_flip_remains_visible_at_strict_gate() {
        let (candidate, evaluator) = inputs();
        let report = evaluate(&candidate, &evaluator).unwrap();
        let strict = report.risk_coverage_curve.iter()
            .find(|point| point.confidence_threshold_q16_16 == 62_259)
            .unwrap();
        assert_eq!(strict.accepted_proposals, 28);
        assert_eq!(strict.catastrophic_flip_count, 14);
    }

    #[test]
    fn risk_coverage_curve_reports_trajectory_clustered_uncertainty() {
        let (candidate, evaluator) = inputs();
        let report = evaluate(&candidate, &evaluator).unwrap();
        let zero = &report.risk_coverage_curve[0];
        assert_eq!(zero.independent_units, 14);
        assert_eq!(zero.units_with_gated_proposals, 14);
        assert_eq!(zero.coverage_95_percentile_ci_q16_16[0], zero.coverage_q16_16);
        assert!(zero.selective_risk_95_percentile_ci_q16_16.is_some());
        let no_accept = report.risk_coverage_curve.last().unwrap();
        assert_eq!(no_accept.independent_units, 14);
        assert_eq!(no_accept.units_with_gated_proposals, 0);
        assert!(no_accept.selective_risk_95_percentile_ci_q16_16.is_none());
        assert_eq!(no_accept.coverage_95_percentile_ci_q16_16, [0, 0]);
    }

    #[test]
    fn candidate_operational_decision_is_distinct_from_confidence_curve() {
        let (mut candidate, evaluator) = inputs();
        let original = evaluate(&candidate, &evaluator).unwrap();
        candidate.episodes[0].predictions[1].decision = Decision::Accept;
        candidate.episodes[0].predictions[1].abstention_reason = None;
        let changed = evaluate(&candidate, &evaluator).unwrap();
        assert_eq!(original.risk_coverage_curve, changed.risk_coverage_curve);
        assert_ne!(original.accepted_frames, changed.accepted_frames);
    }

    #[test]
    fn rejects_cross_episode_frame_identity_and_bundle_substitution() {
        let (mut candidate, evaluator) = inputs();
        candidate.episodes[0].predictions[0].frame_id = "other-frame".into();
        assert!(evaluate(&candidate, &evaluator).is_err());

        let (mut candidate, evaluator) = inputs();
        candidate.episodes[0].input_bundle_sha256 = "f".repeat(64);
        assert!(evaluate(&candidate, &evaluator).is_err());
    }

    #[test]
    fn rejects_non_unit_quaternion_and_confidence_overflow() {
        let (mut candidate, evaluator) = inputs();
        candidate.episodes[0].predictions[0].proposed_pose.as_mut().unwrap()
            .orientation_quaternion_wxyz[0] = 2.0;
        assert!(validate_inputs(&candidate, &evaluator).is_err());

        let (mut candidate, evaluator) = inputs();
        candidate.episodes[0].predictions[0].confidence_q16_16 = Some(65_537);
        assert!(validate_inputs(&candidate, &evaluator).is_err());
    }

    #[test]
    fn rejects_accepted_pose_without_confidence_when_probabilities_declared() {
        let (mut candidate, evaluator) = inputs();
        candidate.episodes[0].predictions[0].confidence_q16_16 = None;
        assert!(validate_inputs(&candidate, &evaluator).is_err());
    }

    #[test]
    fn rank_score_does_not_trigger_probability_calibration() {
        let (mut candidate, evaluator) = inputs();
        candidate.confidence_semantics = Some(ConfidenceSemantics::UncalibratedRankScore);
        let report = evaluate(&candidate, &evaluator).unwrap();
        assert!(report.confidence_calibration.is_none());
    }

    #[test]
    fn no_confidence_semantics_disables_confidence_gates() {
        let (mut candidate, evaluator) = inputs();
        candidate.confidence_semantics = None;
        for episode in &mut candidate.episodes {
            for row in &mut episode.predictions {
                row.confidence_q16_16 = None;
            }
        }
        let report = evaluate(&candidate, &evaluator).unwrap();
        assert!(report.risk_coverage_curve.iter().all(|point| point.accepted_proposals == 0));
        assert!(report.confidence_calibration.is_none());
    }

    #[test]
    fn bootstrap_is_deterministic_and_clustered_by_trajectory() {
        let (candidate, evaluator) = inputs();
        let a = evaluate(&candidate, &evaluator).unwrap();
        let b = evaluate(&candidate, &evaluator).unwrap();
        assert_eq!(a.trajectory_cluster_bootstrap, b.trajectory_cluster_bootstrap);
        assert_eq!(a.trajectory_cluster_bootstrap.independent_trajectories, 14);
    }
}
