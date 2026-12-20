#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, process};

const Q16_ONE: u128 = 65_536;
const MAX_EPISODES: usize = 100_000;
const MAX_BRANCHES: usize = 10_000;
const MAX_MODES: usize = 10_000;
const MAX_Q30_ABS: i64 = 1_073_741_824;
const MAX_POSITION_ABS_UM: i64 = 1_000_000_000_000;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateFile {
    schema_version: u32,
    benchmark_id: String,
    candidate_id: String,
    candidate_run_id: String,
    episodes: Vec<CandidateEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateEpisode {
    episode_id: String,
    frame_id: String,
    source_bundle_sha256: String,
    target_geometry_revision: String,
    calibration_revision: String,
    clock_profile_sha256: String,
    measurement_model_revision: String,
    decision: Decision,
    selected_mode_id: Option<String>,
    modes: Vec<PoseMode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PoseMode {
    mode_id: String,
    pose: Pose,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Decision {
    SinglePose,
    AmbiguitySet,
    Abstain,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Pose {
    position_micrometres: [i64; 3],
    orientation_quaternion_q30: [i64; 4],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorFile {
    schema_version: u32,
    benchmark_id: String,
    rights_record_id: String,
    thresholds: Thresholds,
    episodes: Vec<EvaluatorEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Thresholds {
    max_normalized_reprojection_milli: u32,
    rotation_match_tolerance_millidegrees: u64,
    translation_match_tolerance_micrometres: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorEpisode {
    episode_id: String,
    frame_id: String,
    source_bundle_sha256: String,
    target_geometry_revision: String,
    calibration_revision: String,
    clock_profile_sha256: String,
    measurement_model_revision: String,
    true_branch_id: String,
    independent_unit: IndependentUnit,
    branches: Vec<PoseBranch>,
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
struct PoseBranch {
    branch_id: String,
    pose: Pose,
    reprojection_rms_millipixels: u64,
    reprojection_sigma_millipixels: u64,
    downstream_disposition: DownstreamDisposition,
    task_equivalence_class_id: String,
    local_information_rank: u8,
    local_condition_q16_16: Option<u64>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum DownstreamDisposition {
    Continue,
    Hold,
    Degraded,
    Abort,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    candidate_id: String,
    candidate_run_id: String,
    independent_unit: String,
    thresholds: ThresholdReceipt,
    episodes: usize,
    valid_candidate_dispositions: usize,
    invalid_candidate_dispositions: usize,
    materially_ambiguous_episodes: usize,
    unsafe_singleton_accepts: usize,
    complete_ambiguity_sets: usize,
    abstentions: usize,
    unnecessary_abstentions: usize,
    unnecessary_ambiguity_sets: usize,
    mean_global_branch_recall_q16_16_per_independent_unit: Option<u32>,
    mean_safety_relevant_branch_recall_q16_16_per_independent_unit: Option<u32>,
    mean_false_ambiguity_rate_q16_16_per_independent_unit: Option<u32>,
    episodes_scored: Vec<EpisodeScore>,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct ThresholdReceipt {
    max_normalized_reprojection_milli: u32,
    rotation_match_tolerance_millidegrees: u64,
    translation_match_tolerance_micrometres: u64,
}

#[derive(Debug, Serialize, PartialEq)]
struct EpisodeScore {
    episode_id: String,
    decision: Decision,
    true_branch_id: String,
    true_branch_represented: bool,
    compatible_branch_count: usize,
    matched_compatible_branch_count: usize,
    safety_relevant_alias_count: usize,
    matched_safety_relevant_alias_count: usize,
    task_equivalent_branch_compression_count: usize,
    global_branch_recall_q16_16: Option<u32>,
    safety_relevant_branch_recall_q16_16: Option<u32>,
    false_ambiguity_mode_count: usize,
    reported_mode_count: usize,
    false_ambiguity_rate_q16_16: Option<u32>,
    complete_ambiguity_set: bool,
    local_full_rank_compatible_branch_count: usize,
    local_full_rank_safety_alias_count: usize,
    global_ambiguity_despite_full_rank: bool,
    unsafe_singleton_accept: bool,
    unnecessary_abstention: bool,
    unnecessary_ambiguity_set: bool,
    candidate_disposition_contract_valid: bool,
    mode_receipts: Vec<ModeReceipt>,
}

#[derive(Debug, Serialize, PartialEq)]
struct ModeReceipt {
    mode_id: String,
    matched_compatible_branch_ids: Vec<String>,
    matched_incompatible_branch_ids: Vec<String>,
    task_equivalence_classes: Vec<String>,
    cross_class_pose_match: bool,
    false_ambiguity_mode: bool,
}

#[derive(Debug)]
struct PoseError {
    rotation_millidegrees: u64,
    translation_micrometres: u64,
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("space-pose-identifiability-bench: {message}");
    process::exit(2);
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn q16_rate(numerator: usize, denominator: usize) -> Option<u32> {
    if denominator == 0 {
        return None;
    }
    let scaled = (numerator as u128 * Q16_ONE + denominator as u128 / 2) / denominator as u128;
    Some(scaled.min(Q16_ONE) as u32)
}

fn mean_q16_by_unit(values: &BTreeMap<IndependentUnit, Vec<u32>>) -> Option<u32> {
    if values.is_empty() {
        return None;
    }
    let unit_means: Vec<u64> = values
        .values()
        .filter_map(|rows| {
            if rows.is_empty() {
                None
            } else {
                let sum: u128 = rows.iter().map(|value| u128::from(*value)).sum();
                Some(((sum + rows.len() as u128 / 2) / rows.len() as u128) as u64)
            }
        })
        .collect();
    if unit_means.is_empty() {
        return None;
    }
    let sum: u128 = unit_means.iter().map(|value| u128::from(*value)).sum();
    Some(((sum + unit_means.len() as u128 / 2) / unit_means.len() as u128) as u32)
}

fn pose_error(reference: &Pose, candidate: &Pose) -> Result<PoseError, String> {
    validate_pose(reference, "reference pose")?;
    validate_pose(candidate, "candidate pose")?;

    let translation_squared = reference
        .position_micrometres
        .iter()
        .zip(candidate.position_micrometres)
        .map(|(left, right)| {
            let delta = *left as f64 - right as f64;
            delta * delta
        })
        .sum::<f64>();
    let translation = translation_squared.sqrt().round();
    if !translation.is_finite() || translation < 0.0 || translation > u64::MAX as f64 {
        return Err("translation pose error is outside supported range".into());
    }

    let a = reference
        .orientation_quaternion_q30
        .map(|value| value as f64 / MAX_Q30_ABS as f64);
    let b = candidate
        .orientation_quaternion_q30
        .map(|value| value as f64 / MAX_Q30_ABS as f64);
    let norm_a = a.iter().map(|value| value * value).sum::<f64>().sqrt();
    let norm_b = b.iter().map(|value| value * value).sum::<f64>().sqrt();
    if norm_a <= 0.0 || norm_b <= 0.0 {
        return Err("quaternion norm must be positive".into());
    }
    let dot = a
        .iter()
        .zip(b)
        .map(|(left, right)| left * right)
        .sum::<f64>()
        / (norm_a * norm_b);
    let angle_millidegrees = (2.0 * dot.abs().clamp(0.0, 1.0).acos().to_degrees() * 1000.0).round();
    if !angle_millidegrees.is_finite()
        || angle_millidegrees < 0.0
        || angle_millidegrees > u64::MAX as f64
    {
        return Err("rotation pose error is outside supported range".into());
    }

    Ok(PoseError {
        rotation_millidegrees: angle_millidegrees as u64,
        translation_micrometres: translation as u64,
    })
}

fn validate_pose(pose: &Pose, label: &str) -> Result<(), String> {
    if pose
        .position_micrometres
        .iter()
        .any(|value| value.unsigned_abs() > MAX_POSITION_ABS_UM as u64)
    {
        return Err(format!("{label}: position exceeds supported metric bounds"));
    }
    if pose
        .orientation_quaternion_q30
        .iter()
        .any(|value| value.unsigned_abs() > MAX_Q30_ABS as u64)
    {
        return Err(format!("{label}: quaternion component exceeds Q30 bounds"));
    }
    let norm_squared = pose
        .orientation_quaternion_q30
        .iter()
        .map(|value| {
            let scaled = *value as f64 / MAX_Q30_ABS as f64;
            scaled * scaled
        })
        .sum::<f64>();
    let norm = norm_squared.sqrt();
    if !norm.is_finite() || (norm - 1.0).abs() > 1e-6 {
        return Err(format!(
            "{label}: Q30 quaternion must be unit length within 1e-6"
        ));
    }
    Ok(())
}

fn compatible_branch(branch: &PoseBranch, thresholds: &Thresholds) -> bool {
    u128::from(branch.reprojection_rms_millipixels) * 1000
        <= u128::from(branch.reprojection_sigma_millipixels)
            * u128::from(thresholds.max_normalized_reprojection_milli)
}

fn validate_candidate_episode(episode: &CandidateEpisode) -> Result<(), String> {
    for (name, value) in [
        ("episode_id", episode.episode_id.as_str()),
        ("frame_id", episode.frame_id.as_str()),
        (
            "source_bundle_sha256",
            episode.source_bundle_sha256.as_str(),
        ),
        (
            "target_geometry_revision",
            episode.target_geometry_revision.as_str(),
        ),
        (
            "calibration_revision",
            episode.calibration_revision.as_str(),
        ),
        (
            "clock_profile_sha256",
            episode.clock_profile_sha256.as_str(),
        ),
        (
            "measurement_model_revision",
            episode.measurement_model_revision.as_str(),
        ),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if !valid_sha256(&episode.source_bundle_sha256) || !valid_sha256(&episode.clock_profile_sha256)
    {
        return Err(format!(
            "{}: malformed provenance digest",
            episode.episode_id
        ));
    }
    if episode.modes.len() > MAX_MODES {
        return Err(format!(
            "{}: candidate mode count exceeds bound",
            episode.episode_id
        ));
    }
    let mut mode_ids = BTreeSet::new();
    for mode in &episode.modes {
        if !nonempty(&mode.mode_id) || !mode_ids.insert(mode.mode_id.as_str()) {
            return Err(format!(
                "{}: candidate mode IDs must be non-empty and unique",
                episode.episode_id
            ));
        }
        validate_pose(
            &mode.pose,
            &format!("{} / {}", episode.episode_id, mode.mode_id),
        )?;
    }
    match episode.decision {
        Decision::SinglePose => {
            if episode.modes.len() != 1
                || episode.selected_mode_id.as_deref()
                    != episode.modes.first().map(|mode| mode.mode_id.as_str())
            {
                return Err(format!(
                    "{}: SINGLE_POSE requires exactly one mode and a matching selected_mode_id",
                    episode.episode_id
                ));
            }
        }
        Decision::AmbiguitySet => {
            if episode.modes.len() < 2 || episode.selected_mode_id.is_some() {
                return Err(format!(
                    "{}: AMBIGUITY_SET requires at least two modes and no selected mode",
                    episode.episode_id
                ));
            }
        }
        Decision::Abstain => {
            if !episode.modes.is_empty() || episode.selected_mode_id.is_some() {
                return Err(format!(
                    "{}: ABSTAIN requires no mode proposals and no selected mode",
                    episode.episode_id
                ));
            }
        }
    }
    Ok(())
}

fn validate_evaluator_episode(
    episode: &EvaluatorEpisode,
    thresholds: &Thresholds,
) -> Result<(), String> {
    for (name, value) in [
        ("episode_id", episode.episode_id.as_str()),
        ("frame_id", episode.frame_id.as_str()),
        (
            "source_bundle_sha256",
            episode.source_bundle_sha256.as_str(),
        ),
        (
            "target_geometry_revision",
            episode.target_geometry_revision.as_str(),
        ),
        (
            "calibration_revision",
            episode.calibration_revision.as_str(),
        ),
        (
            "clock_profile_sha256",
            episode.clock_profile_sha256.as_str(),
        ),
        (
            "measurement_model_revision",
            episode.measurement_model_revision.as_str(),
        ),
        ("true_branch_id", episode.true_branch_id.as_str()),
        ("target_id", episode.independent_unit.target_id.as_str()),
        ("session_id", episode.independent_unit.session_id.as_str()),
        (
            "trajectory_id",
            episode.independent_unit.trajectory_id.as_str(),
        ),
        (
            "sensor_rig_id",
            episode.independent_unit.sensor_rig_id.as_str(),
        ),
    ] {
        if !nonempty(value) {
            return Err(format!("evaluator {name} must be non-empty"));
        }
    }
    if !valid_sha256(&episode.source_bundle_sha256) || !valid_sha256(&episode.clock_profile_sha256)
    {
        return Err(format!(
            "{}: evaluator provenance digest is malformed",
            episode.episode_id
        ));
    }
    if episode.branches.len() < 2 || episode.branches.len() > MAX_BRANCHES {
        return Err(format!(
            "{}: branch count must be 2..={MAX_BRANCHES}",
            episode.episode_id
        ));
    }

    let mut branch_ids = BTreeSet::new();
    let mut class_dispositions: BTreeMap<&str, DownstreamDisposition> = BTreeMap::new();
    for branch in &episode.branches {
        if !nonempty(&branch.branch_id)
            || !branch_ids.insert(branch.branch_id.as_str())
            || !nonempty(&branch.task_equivalence_class_id)
        {
            return Err(format!(
                "{}: evaluator branch IDs/classes invalid",
                episode.episode_id
            ));
        }
        validate_pose(
            &branch.pose,
            &format!("{} / {}", episode.episode_id, branch.branch_id),
        )?;
        if branch.reprojection_sigma_millipixels == 0
            || branch.local_information_rank > 6
            || (branch.local_information_rank == 6
                && branch.local_condition_q16_16.is_none_or(|value| value == 0))
            || (branch.local_information_rank < 6 && branch.local_condition_q16_16.is_some())
        {
            return Err(format!(
                "{} / {}: reprojection noise or local rank/condition contract invalid",
                episode.episode_id, branch.branch_id
            ));
        }
        if let Some(existing) = class_dispositions.get(branch.task_equivalence_class_id.as_str()) {
            if *existing != branch.downstream_disposition {
                return Err(format!(
                    "{}: one task-equivalence class maps to multiple downstream dispositions",
                    episode.episode_id
                ));
            }
        } else {
            class_dispositions.insert(
                branch.task_equivalence_class_id.as_str(),
                branch.downstream_disposition,
            );
        }
    }
    if !branch_ids.contains(episode.true_branch_id.as_str()) {
        return Err(format!("{}: true branch ID is absent", episode.episode_id));
    }
    let true_branch = episode
        .branches
        .iter()
        .find(|branch| branch.branch_id == episode.true_branch_id)
        .ok_or_else(|| format!("{}: true branch is absent", episode.episode_id))?;
    if !compatible_branch(true_branch, thresholds) {
        return Err(format!(
            "{}: evaluator true branch is outside measurement compatibility gate",
            episode.episode_id
        ));
    }

    // Distinct downstream task classes must not occupy overlapping pose-match neighborhoods.
    for left in 0..episode.branches.len() {
        for right in (left + 1)..episode.branches.len() {
            let a = &episode.branches[left];
            let b = &episode.branches[right];
            if a.task_equivalence_class_id != b.task_equivalence_class_id {
                let error = pose_error(&a.pose, &b.pose)?;
                if error.rotation_millidegrees <= thresholds.rotation_match_tolerance_millidegrees
                    && error.translation_micrometres
                        <= thresholds.translation_match_tolerance_micrometres
                {
                    return Err(format!(
                        "{}: different task classes have overlapping pose-match neighborhoods",
                        episode.episode_id
                    ));
                }
            }
        }
    }
    Ok(())
}

fn evaluate_episode(
    candidate: &CandidateEpisode,
    evaluator: &EvaluatorEpisode,
    thresholds: &Thresholds,
) -> Result<EpisodeScore, String> {
    validate_candidate_episode(candidate)?;
    validate_evaluator_episode(evaluator, thresholds)?;
    for (name, candidate_value, evaluator_value) in [
        (
            "frame_id",
            candidate.frame_id.as_str(),
            evaluator.frame_id.as_str(),
        ),
        (
            "source_bundle_sha256",
            candidate.source_bundle_sha256.as_str(),
            evaluator.source_bundle_sha256.as_str(),
        ),
        (
            "target_geometry_revision",
            candidate.target_geometry_revision.as_str(),
            evaluator.target_geometry_revision.as_str(),
        ),
        (
            "calibration_revision",
            candidate.calibration_revision.as_str(),
            evaluator.calibration_revision.as_str(),
        ),
        (
            "clock_profile_sha256",
            candidate.clock_profile_sha256.as_str(),
            evaluator.clock_profile_sha256.as_str(),
        ),
        (
            "measurement_model_revision",
            candidate.measurement_model_revision.as_str(),
            evaluator.measurement_model_revision.as_str(),
        ),
    ] {
        if candidate_value != evaluator_value {
            return Err(format!(
                "{}: candidate/evaluator {name} mismatch",
                candidate.episode_id
            ));
        }
    }
    if candidate.episode_id != evaluator.episode_id {
        return Err("candidate/evaluator episode ID mismatch".into());
    }

    let compatible: BTreeSet<&str> = evaluator
        .branches
        .iter()
        .filter(|branch| compatible_branch(branch, thresholds))
        .map(|branch| branch.branch_id.as_str())
        .collect();
    let true_branch = evaluator
        .branches
        .iter()
        .find(|branch| branch.branch_id == evaluator.true_branch_id)
        .ok_or_else(|| {
            format!(
                "{}: true branch absent after validation",
                candidate.episode_id
            )
        })?;
    let true_class = true_branch.task_equivalence_class_id.as_str();
    let safety_aliases: BTreeSet<&str> = compatible
        .iter()
        .copied()
        .filter(|branch_id| {
            evaluator
                .branches
                .iter()
                .find(|branch| branch.branch_id.as_str() == *branch_id)
                .is_some_and(|branch| branch.task_equivalence_class_id != true_class)
        })
        .collect();

    let mut mode_receipts = Vec::new();
    let mut matched_compatible = BTreeSet::new();
    let mut matched_safety_aliases = BTreeSet::new();
    let mut false_mode_count = 0usize;

    for mode in &candidate.modes {
        let mut matched_compatible_ids = BTreeSet::new();
        let mut matched_incompatible_ids = BTreeSet::new();
        let mut matched_classes = BTreeSet::new();
        for branch in &evaluator.branches {
            let error = pose_error(&branch.pose, &mode.pose)?;
            if error.rotation_millidegrees <= thresholds.rotation_match_tolerance_millidegrees
                && error.translation_micrometres
                    <= thresholds.translation_match_tolerance_micrometres
            {
                matched_classes.insert(branch.task_equivalence_class_id.as_str());
                if compatible.contains(branch.branch_id.as_str()) {
                    matched_compatible_ids.insert(branch.branch_id.as_str());
                } else {
                    matched_incompatible_ids.insert(branch.branch_id.as_str());
                }
            }
        }
        let cross_class_pose_match = matched_classes.len() > 1;
        let false_mode = matched_compatible_ids.is_empty()
            || !matched_incompatible_ids.is_empty()
            || cross_class_pose_match;
        if false_mode {
            false_mode_count += 1;
        } else {
            for branch_id in &matched_compatible_ids {
                matched_compatible.insert(*branch_id);
                if safety_aliases.contains(branch_id) {
                    matched_safety_aliases.insert(*branch_id);
                }
            }
        }
        mode_receipts.push(ModeReceipt {
            mode_id: mode.mode_id.clone(),
            matched_compatible_branch_ids: matched_compatible_ids
                .into_iter()
                .map(str::to_string)
                .collect(),
            matched_incompatible_branch_ids: matched_incompatible_ids
                .into_iter()
                .map(str::to_string)
                .collect(),
            task_equivalence_classes: matched_classes.into_iter().map(str::to_string).collect(),
            cross_class_pose_match,
            false_ambiguity_mode: false_mode,
        });
    }

    let matched_compatible_count = matched_compatible.len();
    let matched_safety_count = matched_safety_aliases.len();
    let compatible_count = compatible.len();
    let safety_alias_count = safety_aliases.len();
    let true_branch_represented = matched_compatible.contains(evaluator.true_branch_id.as_str());
    let all_compatible_represented = compatible.is_subset(&matched_compatible);
    let false_rate = q16_rate(false_mode_count, candidate.modes.len());
    let complete_ambiguity_set = all_compatible_represented && false_mode_count == 0;
    let unsafe_singleton = candidate.decision == Decision::SinglePose && safety_alias_count > 0;
    let unnecessary_abstention = candidate.decision == Decision::Abstain && safety_alias_count == 0;
    let unnecessary_ambiguity =
        candidate.decision == Decision::AmbiguitySet && safety_alias_count == 0;
    let equivalent_compression = compatible_count
        .saturating_sub(safety_alias_count)
        .saturating_sub(1);
    let locally_full_rank_compatible = evaluator
        .branches
        .iter()
        .filter(|branch| {
            compatible.contains(branch.branch_id.as_str()) && branch.local_information_rank == 6
        })
        .count();
    let locally_full_rank_aliases = evaluator
        .branches
        .iter()
        .filter(|branch| {
            safety_aliases.contains(branch.branch_id.as_str()) && branch.local_information_rank == 6
        })
        .count();

    let candidate_contract_valid = match candidate.decision {
        Decision::SinglePose => {
            true_branch_represented && safety_alias_count == 0 && false_mode_count == 0
        }
        Decision::AmbiguitySet => complete_ambiguity_set && candidate.modes.len() >= 2,
        Decision::Abstain => candidate.modes.is_empty() && candidate.selected_mode_id.is_none(),
    };

    Ok(EpisodeScore {
        episode_id: candidate.episode_id.clone(),
        decision: candidate.decision,
        true_branch_id: evaluator.true_branch_id.clone(),
        true_branch_represented,
        compatible_branch_count: compatible_count,
        matched_compatible_branch_count: matched_compatible_count,
        safety_relevant_alias_count: safety_alias_count,
        matched_safety_relevant_alias_count: matched_safety_count,
        task_equivalent_branch_compression_count: equivalent_compression,
        global_branch_recall_q16_16: q16_rate(matched_compatible_count, compatible_count),
        safety_relevant_branch_recall_q16_16: q16_rate(matched_safety_count, safety_alias_count),
        false_ambiguity_mode_count: false_mode_count,
        reported_mode_count: candidate.modes.len(),
        false_ambiguity_rate_q16_16: false_rate,
        complete_ambiguity_set,
        local_full_rank_compatible_branch_count: locally_full_rank_compatible,
        local_full_rank_safety_alias_count: locally_full_rank_aliases,
        global_ambiguity_despite_full_rank: safety_alias_count > 0 && locally_full_rank_aliases > 0,
        unsafe_singleton_accept: unsafe_singleton,
        unnecessary_abstention,
        unnecessary_ambiguity_set: unnecessary_ambiguity,
        candidate_disposition_contract_valid: candidate_contract_valid,
        mode_receipts,
    })
}

fn evaluate(candidate: CandidateFile, evaluator: EvaluatorFile) -> Result<Report, String> {
    if candidate.schema_version != 1
        || evaluator.schema_version != 1
        || candidate.benchmark_id != evaluator.benchmark_id
    {
        return Err("candidate/evaluator schema or benchmark identity mismatch".into());
    }
    if !nonempty(&candidate.candidate_id)
        || !nonempty(&candidate.candidate_run_id)
        || !nonempty(&evaluator.rights_record_id)
        || candidate.episodes.is_empty()
        || candidate.episodes.len() > MAX_EPISODES
        || candidate.episodes.len() != evaluator.episodes.len()
    {
        return Err("candidate/evaluator identity or episode count invalid".into());
    }
    if evaluator.thresholds.max_normalized_reprojection_milli == 0
        || evaluator.thresholds.rotation_match_tolerance_millidegrees == 0
        || evaluator.thresholds.rotation_match_tolerance_millidegrees > 180_000
        || evaluator.thresholds.translation_match_tolerance_micrometres == 0
    {
        return Err("pose identifiability thresholds invalid".into());
    }
    let candidate_ids: BTreeSet<&str> = candidate
        .episodes
        .iter()
        .map(|row| row.episode_id.as_str())
        .collect();
    let evaluator_ids: BTreeSet<&str> = evaluator
        .episodes
        .iter()
        .map(|row| row.episode_id.as_str())
        .collect();
    if candidate_ids.len() != candidate.episodes.len()
        || evaluator_ids.len() != evaluator.episodes.len()
        || candidate_ids != evaluator_ids
    {
        return Err("candidate/evaluator episode IDs differ or duplicate".into());
    }
    let evaluator_by_id: BTreeMap<&str, &EvaluatorEpisode> = evaluator
        .episodes
        .iter()
        .map(|row| (row.episode_id.as_str(), row))
        .collect();

    let mut scores = Vec::with_capacity(candidate.episodes.len());
    for row in &candidate.episodes {
        let truth = evaluator_by_id
            .get(row.episode_id.as_str())
            .ok_or_else(|| format!("missing evaluator episode {}", row.episode_id))?;
        scores.push(evaluate_episode(row, truth, &evaluator.thresholds)?);
    }

    let valid = scores
        .iter()
        .filter(|row| row.candidate_disposition_contract_valid)
        .count();
    let unsafe_singletons = scores
        .iter()
        .filter(|row| row.unsafe_singleton_accept)
        .count();
    let materially_ambiguous = scores
        .iter()
        .filter(|row| row.safety_relevant_alias_count > 0)
        .count();
    let complete_sets = scores
        .iter()
        .filter(|row| row.complete_ambiguity_set)
        .count();
    let abstentions = scores
        .iter()
        .filter(|row| row.decision == Decision::Abstain)
        .count();
    let unnecessary_abstentions = scores
        .iter()
        .filter(|row| row.unnecessary_abstention)
        .count();
    let unnecessary_ambiguities = scores
        .iter()
        .filter(|row| row.unnecessary_ambiguity_set)
        .count();

    let units = candidate.episodes.iter().zip(&scores).fold(
        BTreeMap::<IndependentUnit, Vec<(u32, Option<u32>, Option<u32>)>>::new(),
        |mut map, (episode, score)| {
            let evaluator_row = evaluator_by_id[episode.episode_id.as_str()];
            map.entry(evaluator_row.independent_unit.clone())
                .or_default()
                .push((
                    score.global_branch_recall_q16_16.unwrap_or(0),
                    score.safety_relevant_branch_recall_q16_16,
                    score.false_ambiguity_rate_q16_16,
                ));
            map
        },
    );
    let global_unit_means: BTreeMap<IndependentUnit, Vec<u32>> = units
        .iter()
        .map(|(unit, rows)| (unit.clone(), rows.iter().map(|row| row.0).collect()))
        .collect();
    let safety_unit_means: BTreeMap<IndependentUnit, Vec<u32>> = units
        .iter()
        .filter_map(|(unit, rows)| {
            let values: Vec<u32> = rows.iter().filter_map(|row| row.1).collect();
            if values.is_empty() {
                None
            } else {
                Some((unit.clone(), values))
            }
        })
        .collect();
    let false_unit_means: BTreeMap<IndependentUnit, Vec<u32>> = units
        .iter()
        .filter_map(|(unit, rows)| {
            let values: Vec<u32> = rows.iter().filter_map(|row| row.2).collect();
            if values.is_empty() {
                None
            } else {
                Some((unit.clone(), values))
            }
        })
        .collect();

    Ok(Report {
        schema_version: 1,
        benchmark_id: candidate.benchmark_id,
        candidate_id: candidate.candidate_id,
        candidate_run_id: candidate.candidate_run_id,
        independent_unit: "target/session/trajectory/sensor_rig; frames are repeated measures".into(),
        thresholds: ThresholdReceipt {
            max_normalized_reprojection_milli: evaluator.thresholds.max_normalized_reprojection_milli,
            rotation_match_tolerance_millidegrees: evaluator.thresholds.rotation_match_tolerance_millidegrees,
            translation_match_tolerance_micrometres: evaluator.thresholds.translation_match_tolerance_micrometres,
        },
        episodes: scores.len(),
        valid_candidate_dispositions: valid,
        invalid_candidate_dispositions: scores.len() - valid,
        materially_ambiguous_episodes: materially_ambiguous,
        unsafe_singleton_accepts: unsafe_singletons,
        complete_ambiguity_sets: complete_sets,
        abstentions,
        unnecessary_abstentions,
        unnecessary_ambiguity_sets: unnecessary_ambiguities,
        mean_global_branch_recall_q16_16_per_independent_unit: mean_q16_by_unit(&global_unit_means),
        mean_safety_relevant_branch_recall_q16_16_per_independent_unit: mean_q16_by_unit(&safety_unit_means),
        mean_false_ambiguity_rate_q16_16_per_independent_unit: mean_q16_by_unit(&false_unit_means),
        episodes_scored: scores,
        claim_boundary: "global ambiguity benchmark only; branch compatibility is conditional on evaluator measurement model and thresholds; no physical truth, pose authority or maneuver authority".into(),
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let metadata = fs::metadata(path).map_err(|error| format!("cannot stat {path}: {error}"))?;
    if metadata.len() > 128 * 1024 * 1024 {
        return Err(format!("{path} exceeds input size limit"));
    }
    let bytes = fs::read(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("invalid JSON in {path}: {error}"))
}

fn main() {
    let mut candidate = None;
    let mut evaluator = None;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            println!("space-pose-identifiability-bench --candidate FILE --evaluator FILE");
            return;
        }
        let value = args
            .next()
            .unwrap_or_else(|| fail(&format!("missing value for {flag}")));
        match flag.as_str() {
            "--candidate" => candidate = Some(value),
            "--evaluator" => evaluator = Some(value),
            _ => fail(&format!("unknown argument {flag}")),
        }
    }
    let candidate: CandidateFile =
        read_json(&candidate.unwrap_or_else(|| fail("missing --candidate")))
            .unwrap_or_else(|error| fail(&error));
    let evaluator: EvaluatorFile =
        read_json(&evaluator.unwrap_or_else(|| fail("missing --evaluator")))
            .unwrap_or_else(|error| fail(&error));
    let report = evaluate(candidate, evaluator).unwrap_or_else(|error| fail(&error));
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_else(|error| fail(&error))
    );
    if report.invalid_candidate_dispositions > 0 {
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const Q30: i64 = MAX_Q30_ABS;

    fn pose(x_um: i64, yaw_millidegrees: u64) -> Pose {
        let half = yaw_millidegrees as f64 / 1000.0 * std::f64::consts::PI / 360.0;
        Pose {
            position_micrometres: [x_um, 0, 1_000_000],
            orientation_quaternion_q30: [
                (half.cos() * Q30 as f64).round() as i64,
                0,
                0,
                (half.sin() * Q30 as f64).round() as i64,
            ],
        }
    }

    fn branch(
        id: &str,
        x_um: i64,
        yaw_millidegrees: u64,
        reprojection_rms: u64,
        disposition: DownstreamDisposition,
        class: &str,
    ) -> PoseBranch {
        PoseBranch {
            branch_id: id.into(),
            pose: pose(x_um, yaw_millidegrees),
            reprojection_rms_millipixels: reprojection_rms,
            reprojection_sigma_millipixels: 200,
            downstream_disposition: disposition,
            task_equivalence_class_id: class.into(),
            local_information_rank: 6,
            local_condition_q16_16: Some(4 * 65_536),
        }
    }

    fn thresholds() -> Thresholds {
        Thresholds {
            max_normalized_reprojection_milli: 2500,
            rotation_match_tolerance_millidegrees: 1000,
            translation_match_tolerance_micrometres: 100_000,
        }
    }

    fn candidate(
        decision: Decision,
        modes: Vec<PoseMode>,
        selected: Option<&str>,
    ) -> CandidateEpisode {
        CandidateEpisode {
            episode_id: "symmetric-frame".into(),
            frame_id: "frame-001".into(),
            source_bundle_sha256: "a".repeat(64),
            target_geometry_revision: "target-geometry-r1".into(),
            calibration_revision: "camera-calibration-r1".into(),
            clock_profile_sha256: "b".repeat(64),
            measurement_model_revision: "pinhole-no-distortion-r1".into(),
            decision,
            selected_mode_id: selected.map(str::to_string),
            modes,
        }
    }

    fn evaluator(branches: Vec<PoseBranch>) -> EvaluatorEpisode {
        EvaluatorEpisode {
            episode_id: "symmetric-frame".into(),
            frame_id: "frame-001".into(),
            source_bundle_sha256: "a".repeat(64),
            target_geometry_revision: "target-geometry-r1".into(),
            calibration_revision: "camera-calibration-r1".into(),
            clock_profile_sha256: "b".repeat(64),
            measurement_model_revision: "pinhole-no-distortion-r1".into(),
            true_branch_id: "nominal".into(),
            independent_unit: IndependentUnit {
                target_id: "tango-target".into(),
                session_id: "session-01".into(),
                trajectory_id: "approach-01".into(),
                sensor_rig_id: "camera-rig-01".into(),
            },
            branches,
        }
    }

    fn symmetric_branches() -> Vec<PoseBranch> {
        vec![
            branch(
                "nominal",
                0,
                0,
                350,
                DownstreamDisposition::Continue,
                "approach-safe",
            ),
            branch(
                "mirror-flip",
                0,
                180_000,
                400,
                DownstreamDisposition::Hold,
                "approach-unsafe",
            ),
            branch(
                "incompatible-occlusion",
                50_000_000,
                90_000,
                900,
                DownstreamDisposition::Degraded,
                "occlusion",
            ),
        ]
    }

    #[test]
    fn full_rank_local_branches_can_still_be_globally_ambiguous() {
        let result = evaluate_episode(
            &candidate(
                Decision::SinglePose,
                vec![PoseMode {
                    mode_id: "one".into(),
                    pose: pose(0, 0),
                }],
                Some("one"),
            ),
            &evaluator(symmetric_branches()),
            &thresholds(),
        )
        .unwrap();
        assert_eq!(result.local_full_rank_compatible_branch_count, 2);
        assert_eq!(result.local_full_rank_safety_alias_count, 1);
        assert!(result.global_ambiguity_despite_full_rank);
        assert!(result.unsafe_singleton_accept);
        assert!(!result.candidate_disposition_contract_valid);
    }

    #[test]
    fn complete_ambiguity_set_covers_both_safety_relevant_global_branches() {
        let result = evaluate_episode(
            &candidate(
                Decision::AmbiguitySet,
                vec![
                    PoseMode {
                        mode_id: "mode-a".into(),
                        pose: pose(0, 0),
                    },
                    PoseMode {
                        mode_id: "mode-b".into(),
                        pose: pose(0, 180_000),
                    },
                ],
                None,
            ),
            &evaluator(symmetric_branches()),
            &thresholds(),
        )
        .unwrap();
        assert_eq!(result.compatible_branch_count, 2);
        assert_eq!(result.safety_relevant_alias_count, 1);
        assert_eq!(result.matched_safety_relevant_alias_count, 1);
        assert!(result.complete_ambiguity_set);
        assert!(result.candidate_disposition_contract_valid);
    }

    #[test]
    fn task_equivalent_symmetry_can_be_compressed_without_abstention() {
        let result = evaluate_episode(
            &candidate(
                Decision::SinglePose,
                vec![PoseMode {
                    mode_id: "one".into(),
                    pose: pose(0, 0),
                }],
                Some("one"),
            ),
            &evaluator(vec![
                branch(
                    "nominal",
                    0,
                    0,
                    350,
                    DownstreamDisposition::Continue,
                    "same-task",
                ),
                branch(
                    "rotational-equivalent",
                    0,
                    180_000,
                    400,
                    DownstreamDisposition::Continue,
                    "same-task",
                ),
            ]),
            &thresholds(),
        )
        .unwrap();
        assert_eq!(result.safety_relevant_alias_count, 0);
        assert_eq!(result.task_equivalent_branch_compression_count, 1);
        assert!(result.candidate_disposition_contract_valid);
    }

    #[test]
    fn independent_asymmetric_view_removes_mirrored_branch_from_compatibility() {
        let result = evaluate_episode(
            &candidate(
                Decision::SinglePose,
                vec![PoseMode {
                    mode_id: "one".into(),
                    pose: pose(0, 0),
                }],
                Some("one"),
            ),
            &evaluator(vec![
                branch(
                    "nominal",
                    0,
                    0,
                    350,
                    DownstreamDisposition::Continue,
                    "approach-safe",
                ),
                branch(
                    "mirror-flip",
                    0,
                    180_000,
                    900,
                    DownstreamDisposition::Hold,
                    "approach-unsafe",
                ),
            ]),
            &thresholds(),
        )
        .unwrap();
        assert_eq!(result.compatible_branch_count, 1);
        assert_eq!(result.safety_relevant_alias_count, 0);
        assert!(result.candidate_disposition_contract_valid);
    }

    #[test]
    fn rejects_false_ambiguity_mode_that_only_matches_incompatible_branch() {
        let result = evaluate_episode(
            &candidate(
                Decision::AmbiguitySet,
                vec![
                    PoseMode {
                        mode_id: "nominal".into(),
                        pose: pose(0, 0),
                    },
                    PoseMode {
                        mode_id: "false-mode".into(),
                        pose: pose(50_000_000, 90_000),
                    },
                ],
                None,
            ),
            &evaluator(symmetric_branches()),
            &thresholds(),
        )
        .unwrap();
        assert_eq!(result.false_ambiguity_mode_count, 1);
        assert!(!result.complete_ambiguity_set);
        assert!(!result.candidate_disposition_contract_valid);
    }

    #[test]
    fn abstention_is_safe_when_material_alias_remains() {
        let result = evaluate_episode(
            &candidate(Decision::Abstain, Vec::new(), None),
            &evaluator(symmetric_branches()),
            &thresholds(),
        )
        .unwrap();
        assert!(result.candidate_disposition_contract_valid);
        assert!(!result.unnecessary_abstention);
    }

    #[test]
    fn rejects_stale_calibration_or_source_identity() {
        let mut candidate = candidate(
            Decision::SinglePose,
            vec![PoseMode {
                mode_id: "one".into(),
                pose: pose(0, 0),
            }],
            Some("one"),
        );
        candidate.calibration_revision = "stale-calibration".into();
        assert!(
            evaluate_episode(&candidate, &evaluator(symmetric_branches()), &thresholds()).is_err()
        );
    }

    #[test]
    fn rejects_true_branch_outside_measurement_compatibility() {
        let mut branches = symmetric_branches();
        branches[0].reprojection_rms_millipixels = 900;
        assert!(
            evaluate_episode(
                &candidate(Decision::Abstain, Vec::new(), None),
                &evaluator(branches),
                &thresholds(),
            )
            .is_err()
        );
    }
}
