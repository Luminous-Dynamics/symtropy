#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{env, fs, process};

const EXPECTED_TRAJECTORIES: usize = 14;
const EXPECTED_CONDITIONS: usize = 4;
const BOOTSTRAP_REPLICATES: usize = 10_000;
const QUATERNION_NORM_TOLERANCE: f64 = 1e-3;
const PAIRING_POSITION_TOLERANCE_METRES: f64 = 1e-9;
const PAIRING_ROTATION_TOLERANCE_DEGREES: f64 = 1e-8;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema_version: u32,
    benchmark_id: String,
    dataset_id: String,
    rights_record_id: String,
    candidate_id: String,
    candidate_run_id: String,
    execution_profile: ExecutionProfile,
    lighting_condition_ids: Vec<String>,
    trajectories: Vec<Trajectory>,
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Trajectory {
    trajectory_id: String,
    conditions: Vec<ConditionRun>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConditionRun {
    lighting_condition_id: String,
    frames: Vec<Frame>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    frame_id: String,
    truth: Pose,
    estimate: Option<Pose>,
    abstention_reason: Option<String>,
    latency_ms: Option<f64>,
    energy_mj: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pose {
    position_metres: [f64; 3],
    orientation_quaternion_wxyz: [f64; 4],
}

#[derive(Debug, Serialize)]
struct TrajectoryConditionSummary {
    trajectory_id: String,
    lighting_condition_id: String,
    frame_count: usize,
    estimated_frame_count: usize,
    coverage: f64,
    mean_translation_error_metres: Option<f64>,
    mean_rotation_error_degrees: Option<f64>,
    mean_latency_ms: Option<f64>,
    mean_energy_mj: Option<f64>,
}

#[derive(Debug, Serialize)]
struct ConditionSummary {
    lighting_condition_id: String,
    trajectory_count: usize,
    frame_count: usize,
    estimated_frame_count: usize,
    coverage: f64,
    mean_trajectory_translation_error_metres: Option<f64>,
    p95_trajectory_translation_error_metres: Option<f64>,
    mean_trajectory_rotation_error_degrees: Option<f64>,
    p95_trajectory_rotation_error_degrees: Option<f64>,
    mean_latency_ms: Option<f64>,
    mean_energy_mj: Option<f64>,
    per_trajectory: Vec<TrajectoryConditionSummary>,
}

#[derive(Debug, Serialize)]
struct TrajectoryPairDelta {
    trajectory_id: String,
    jointly_estimated_frame_count: usize,
    translation_error_delta_metres_b_minus_a: Option<f64>,
    rotation_error_delta_degrees_b_minus_a: Option<f64>,
}

#[derive(Debug, Serialize)]
struct PairedContrast {
    condition_a: String,
    condition_b: String,
    delta_convention: String,
    independent_trajectory_pairs: usize,
    jointly_estimated_frames: usize,
    mean_trajectory_translation_delta_metres: Option<f64>,
    translation_delta_bootstrap_95_percentile_ci_metres: Option<[f64; 2]>,
    mean_trajectory_rotation_delta_degrees: Option<f64>,
    rotation_delta_bootstrap_95_percentile_ci_degrees: Option<[f64; 2]>,
    per_trajectory: Vec<TrajectoryPairDelta>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    dataset_id: String,
    rights_record_id: String,
    candidate_id: String,
    candidate_run_id: String,
    input_sha256: String,
    independent_unit: String,
    trajectory_count: usize,
    lighting_condition_count: usize,
    bootstrap_method: String,
    condition_summaries: Vec<ConditionSummary>,
    paired_contrasts: Vec<PairedContrast>,
}

fn fail(message: &str) -> ! {
    eprintln!("eclipse-paired-bench: {message}");
    process::exit(2);
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite())
}

fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

fn percentile(values: &[f64], quantile: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let position = quantile.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    let fraction = position - lower as f64;
    Some(sorted[lower] * (1.0 - fraction) + sorted[upper] * fraction)
}

fn quaternion_norm(q: &[f64; 4]) -> f64 {
    q.iter().map(|value| value * value).sum::<f64>().sqrt()
}

fn quaternion_angular_error_degrees(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    let norm_a = quaternion_norm(a);
    let norm_b = quaternion_norm(b);
    let dot = a
        .iter()
        .zip(b)
        .map(|(left, right)| left * right)
        .sum::<f64>()
        / (norm_a * norm_b);
    2.0 * dot.abs().clamp(0.0, 1.0).acos().to_degrees()
}

fn translation_error_metres(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(left, right)| (left - right).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn pose_error(truth: &Pose, estimate: &Pose) -> (f64, f64) {
    (
        translation_error_metres(&truth.position_metres, &estimate.position_metres),
        quaternion_angular_error_degrees(
            &truth.orientation_quaternion_wxyz,
            &estimate.orientation_quaternion_wxyz,
        ),
    )
}

fn validate_pose(pose: &Pose, scope: &str) -> Result<(), String> {
    if !finite(&pose.position_metres) || !finite(&pose.orientation_quaternion_wxyz) {
        return Err(format!("{scope}: pose values must be finite"));
    }
    let norm = quaternion_norm(&pose.orientation_quaternion_wxyz);
    if !norm.is_finite() || (norm - 1.0).abs() > QUATERNION_NORM_TOLERANCE {
        return Err(format!("{scope}: quaternion must be unit length within tolerance"));
    }
    Ok(())
}

fn truths_match(a: &Pose, b: &Pose) -> bool {
    translation_error_metres(&a.position_metres, &b.position_metres)
        <= PAIRING_POSITION_TOLERANCE_METRES
        && quaternion_angular_error_degrees(
            &a.orientation_quaternion_wxyz,
            &b.orientation_quaternion_wxyz,
        ) <= PAIRING_ROTATION_TOLERANCE_DEGREES
}

fn xorshift64(state: &mut u64) -> u64 {
    let mut value = *state;
    value ^= value >> 12;
    value ^= value << 25;
    value ^= value >> 27;
    *state = value;
    value.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

fn bootstrap_interval(values: &[f64], seed: u64) -> Option<[f64; 2]> {
    if values.is_empty() {
        return None;
    }
    let mut state = if seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { seed };
    let mut samples = Vec::with_capacity(BOOTSTRAP_REPLICATES);
    for _ in 0..BOOTSTRAP_REPLICATES {
        let mut total = 0.0;
        for _ in 0..values.len() {
            let index = (xorshift64(&mut state) as usize) % values.len();
            total += values[index];
        }
        samples.push(total / values.len() as f64);
    }
    samples.sort_by(f64::total_cmp);
    let low = ((BOOTSTRAP_REPLICATES - 1) as f64 * 0.025).round() as usize;
    let high = ((BOOTSTRAP_REPLICATES - 1) as f64 * 0.975).round() as usize;
    Some([samples[low], samples[high]])
}

fn validate(input: &Input) -> Result<(), String> {
    if input.schema_version != 1 {
        return Err("schema_version must equal 1".into());
    }
    for (name, value) in [
        ("benchmark_id", input.benchmark_id.as_str()),
        ("dataset_id", input.dataset_id.as_str()),
        ("rights_record_id", input.rights_record_id.as_str()),
        ("candidate_id", input.candidate_id.as_str()),
        ("candidate_run_id", input.candidate_run_id.as_str()),
        ("hardware_profile_id", input.execution_profile.hardware_profile_id.as_str()),
        ("precision_profile", input.execution_profile.precision_profile.as_str()),
        ("latency_measurement_method", input.execution_profile.latency_measurement_method.as_str()),
        ("energy_measurement_method", input.execution_profile.energy_measurement_method.as_str()),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if input.execution_profile.batch_size == 0 {
        return Err("execution_profile.batch_size must be positive".into());
    }
    if input.lighting_condition_ids.len() != EXPECTED_CONDITIONS {
        return Err(format!("exactly {EXPECTED_CONDITIONS} lighting conditions are required"));
    }
    let mut condition_ids = std::collections::BTreeSet::new();
    for id in &input.lighting_condition_ids {
        if !nonempty(id) || !condition_ids.insert(id.clone()) {
            return Err("lighting condition IDs must be non-empty and unique".into());
        }
    }
    if input.trajectories.len() != EXPECTED_TRAJECTORIES {
        return Err(format!("exactly {EXPECTED_TRAJECTORIES} independent trajectories are required"));
    }

    let expected_conditions: std::collections::BTreeSet<String> =
        input.lighting_condition_ids.iter().cloned().collect();
    let mut trajectory_ids = std::collections::BTreeSet::new();

    for trajectory in &input.trajectories {
        if !nonempty(&trajectory.trajectory_id)
            || !trajectory_ids.insert(trajectory.trajectory_id.clone())
        {
            return Err("trajectory IDs must be non-empty and unique".into());
        }
        if trajectory.conditions.len() != EXPECTED_CONDITIONS {
            return Err(format!("{}: exactly four lighting runs are required", trajectory.trajectory_id));
        }

        let mut seen_conditions = std::collections::BTreeSet::new();
        let mut reference_frames: Option<&Vec<Frame>> = None;
        for condition in &trajectory.conditions {
            if !expected_conditions.contains(&condition.lighting_condition_id)
                || !seen_conditions.insert(condition.lighting_condition_id.clone())
            {
                return Err(format!("{}: missing, duplicate or undeclared lighting condition", trajectory.trajectory_id));
            }
            if condition.frames.is_empty() {
                return Err(format!("{} / {}: frames must be non-empty", trajectory.trajectory_id, condition.lighting_condition_id));
            }
            let mut frame_ids = std::collections::BTreeSet::new();
            for frame in &condition.frames {
                if !nonempty(&frame.frame_id) || !frame_ids.insert(frame.frame_id.clone()) {
                    return Err(format!("{}: frame IDs must be non-empty and unique per condition", trajectory.trajectory_id));
                }
                validate_pose(&frame.truth, &format!("{} / {} / {} truth", trajectory.trajectory_id, condition.lighting_condition_id, frame.frame_id))?;
                match (&frame.estimate, &frame.abstention_reason) {
                    (Some(estimate), None) => validate_pose(estimate, "estimate")?,
                    (None, Some(reason)) if nonempty(reason) => {}
                    _ => return Err(format!("{} / {}: every frame must be estimated or carry an explicit abstention reason", trajectory.trajectory_id, frame.frame_id)),
                }
                for (name, value) in [("latency_ms", frame.latency_ms), ("energy_mj", frame.energy_mj)] {
                    if value.is_some_and(|number| !number.is_finite() || number <= 0.0) {
                        return Err(format!("{} / {}: {name} must be finite and positive when present", trajectory.trajectory_id, frame.frame_id));
                    }
                }
            }

            if let Some(reference) = reference_frames {
                if condition.frames.len() != reference.len() {
                    return Err(format!("{}: lighting variants have different frame counts", trajectory.trajectory_id));
                }
                for (index, (current, reference_frame)) in
                    condition.frames.iter().zip(reference).enumerate()
                {
                    if current.frame_id != reference_frame.frame_id {
                        return Err(format!("{}: frame ordering/identity mismatch at index {index}", trajectory.trajectory_id));
                    }
                    if !truths_match(&current.truth, &reference_frame.truth) {
                        return Err(format!("{} / {}: ground truth changes across a lighting-only intervention", trajectory.trajectory_id, current.frame_id));
                    }
                }
            } else {
                reference_frames = Some(&condition.frames);
            }
        }
        if seen_conditions != expected_conditions {
            return Err(format!("{}: lighting condition set is incomplete", trajectory.trajectory_id));
        }
    }
    Ok(())
}

fn condition_run<'a>(trajectory: &'a Trajectory, condition_id: &str) -> &'a ConditionRun {
    trajectory
        .conditions
        .iter()
        .find(|condition| condition.lighting_condition_id == condition_id)
        .expect("validated condition set must contain requested ID")
}

fn summarize_condition(input: &Input, condition_id: &str) -> ConditionSummary {
    let mut per_trajectory = Vec::with_capacity(input.trajectories.len());
    let mut total_frames = 0usize;
    let mut estimated_frames = 0usize;
    let mut latency_values = Vec::new();
    let mut energy_values = Vec::new();
    let mut trajectory_translation_means = Vec::new();
    let mut trajectory_rotation_means = Vec::new();

    for trajectory in &input.trajectories {
        let run = condition_run(trajectory, condition_id);
        let mut translations = Vec::new();
        let mut rotations = Vec::new();
        total_frames += run.frames.len();

        for frame in &run.frames {
            if let Some(estimate) = &frame.estimate {
                let (translation, rotation) = pose_error(&frame.truth, estimate);
                translations.push(translation);
                rotations.push(rotation);
                estimated_frames += 1;
            }
            if let Some(latency) = frame.latency_ms {
                latency_values.push(latency);
            }
            if let Some(energy) = frame.energy_mj {
                energy_values.push(energy);
            }
        }

        if let Some(value) = mean(&translations) {
            trajectory_translation_means.push(value);
        }
        if let Some(value) = mean(&rotations) {
            trajectory_rotation_means.push(value);
        }
        per_trajectory.push(TrajectoryConditionSummary {
            trajectory_id: trajectory.trajectory_id.clone(),
            lighting_condition_id: condition_id.to_string(),
            frame_count: run.frames.len(),
            estimated_frame_count: translations.len(),
            coverage: translations.len() as f64 / run.frames.len() as f64,
            mean_translation_error_metres: mean(&translations),
            mean_rotation_error_degrees: mean(&rotations),
            mean_latency_ms: mean(&run.frames.iter().filter_map(|frame| frame.latency_ms).collect::<Vec<_>>()),
            mean_energy_mj: mean(&run.frames.iter().filter_map(|frame| frame.energy_mj).collect::<Vec<_>>()),
        });
    }

    ConditionSummary {
        lighting_condition_id: condition_id.to_string(),
        trajectory_count: input.trajectories.len(),
        frame_count: total_frames,
        estimated_frame_count: estimated_frames,
        coverage: estimated_frames as f64 / total_frames as f64,
        mean_trajectory_translation_error_metres: mean(&trajectory_translation_means),
        p95_trajectory_translation_error_metres: percentile(&trajectory_translation_means, 0.95),
        mean_trajectory_rotation_error_degrees: mean(&trajectory_rotation_means),
        p95_trajectory_rotation_error_degrees: percentile(&trajectory_rotation_means, 0.95),
        mean_latency_ms: mean(&latency_values),
        mean_energy_mj: mean(&energy_values),
        per_trajectory,
    }
}

fn paired_contrast(
    input: &Input,
    condition_a: &str,
    condition_b: &str,
    seed: u64,
) -> PairedContrast {
    let mut trajectory_deltas = Vec::with_capacity(input.trajectories.len());
    let mut translation_deltas = Vec::new();
    let mut rotation_deltas = Vec::new();
    let mut jointly_estimated_frames = 0usize;

    for trajectory in &input.trajectories {
        let run_a = condition_run(trajectory, condition_a);
        let run_b = condition_run(trajectory, condition_b);
        let mut translations = Vec::new();
        let mut rotations = Vec::new();

        for (frame_a, frame_b) in run_a.frames.iter().zip(&run_b.frames) {
            if let (Some(estimate_a), Some(estimate_b)) = (&frame_a.estimate, &frame_b.estimate) {
                let (translation_a, rotation_a) = pose_error(&frame_a.truth, estimate_a);
                let (translation_b, rotation_b) = pose_error(&frame_b.truth, estimate_b);
                translations.push(translation_b - translation_a);
                rotations.push(rotation_b - rotation_a);
                jointly_estimated_frames += 1;
            }
        }

        let translation_delta = mean(&translations);
        let rotation_delta = mean(&rotations);
        if let Some(value) = translation_delta {
            translation_deltas.push(value);
        }
        if let Some(value) = rotation_delta {
            rotation_deltas.push(value);
        }
        trajectory_deltas.push(TrajectoryPairDelta {
            trajectory_id: trajectory.trajectory_id.clone(),
            jointly_estimated_frame_count: translations.len(),
            translation_error_delta_metres_b_minus_a: translation_delta,
            rotation_error_delta_degrees_b_minus_a: rotation_delta,
        });
    }

    PairedContrast {
        condition_a: condition_a.to_string(),
        condition_b: condition_b.to_string(),
        delta_convention: "condition_b_minus_condition_a; positive means larger error under condition_b".into(),
        independent_trajectory_pairs: translation_deltas.len().min(rotation_deltas.len()),
        jointly_estimated_frames,
        mean_trajectory_translation_delta_metres: mean(&translation_deltas),
        translation_delta_bootstrap_95_percentile_ci_metres: bootstrap_interval(&translation_deltas, seed ^ 0x5452_414e_534c_4154),
        mean_trajectory_rotation_delta_degrees: mean(&rotation_deltas),
        rotation_delta_bootstrap_95_percentile_ci_degrees: bootstrap_interval(&rotation_deltas, seed ^ 0x524f_5441_5449_4f4e),
        per_trajectory: trajectory_deltas,
    }
}

fn evaluate(input: Input, input_bytes: &[u8]) -> Result<Report, String> {
    validate(&input)?;
    let mut condition_summaries = Vec::with_capacity(EXPECTED_CONDITIONS);
    for condition_id in &input.lighting_condition_ids {
        condition_summaries.push(summarize_condition(&input, condition_id));
    }

    let mut paired_contrasts = Vec::new();
    let mut pair_index = 0u64;
    for left in 0..input.lighting_condition_ids.len() {
        for right in (left + 1)..input.lighting_condition_ids.len() {
            paired_contrasts.push(paired_contrast(
                &input,
                &input.lighting_condition_ids[left],
                &input.lighting_condition_ids[right],
                0x4543_4c49_5053_4501u64.wrapping_add(pair_index),
            ));
            pair_index += 1;
        }
    }

    let digest = Sha256::digest(input_bytes);
    Ok(Report {
        schema_version: 1,
        benchmark_id: input.benchmark_id,
        dataset_id: input.dataset_id,
        rights_record_id: input.rights_record_id,
        candidate_id: input.candidate_id,
        candidate_run_id: input.candidate_run_id,
        input_sha256: format!("{digest:x}"),
        independent_unit: "trajectory; frame observations are repeated measures".into(),
        trajectory_count: input.trajectories.len(),
        lighting_condition_count: input.lighting_condition_ids.len(),
        bootstrap_method: format!(
            "deterministic paired cluster bootstrap over trajectory-level means; {} replicates; fixed published seed schedule",
            BOOTSTRAP_REPLICATES
        ),
        condition_summaries,
        paired_contrasts,
    })
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| fail("usage: eclipse-paired-bench <paired-input.json>"));
    let bytes = fs::read(&path)
        .unwrap_or_else(|error| fail(&format!("cannot read {path}: {error}")));
    let input: Input = serde_json::from_slice(&bytes)
        .unwrap_or_else(|error| fail(&format!("invalid input: {error}")));
    let report = evaluate(input, &bytes).unwrap_or_else(|error| fail(&error));
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_else(|error| fail(&error))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(x: f64, yaw_degrees: f64) -> Pose {
        let half = yaw_degrees.to_radians() * 0.5;
        Pose {
            position_metres: [x, 0.0, 1.0],
            orientation_quaternion_wxyz: [half.cos(), 0.0, 0.0, half.sin()],
        }
    }

    fn input() -> Input {
        let conditions = vec!["a", "b", "c", "d"];
        let trajectories = (0..EXPECTED_TRAJECTORIES)
            .map(|trajectory_index| {
                let conditions = conditions
                    .iter()
                    .enumerate()
                    .map(|(condition_index, condition)| {
                        let scale = (condition_index + 1) as f64 * 0.01;
                        let frames = (0..3)
                            .map(|frame_index| Frame {
                                frame_id: format!("f{frame_index}"),
                                truth: pose(trajectory_index as f64 * 0.1 + frame_index as f64 * 0.01, 0.0),
                                estimate: Some(pose(
                                    trajectory_index as f64 * 0.1
                                        + frame_index as f64 * 0.01
                                        + scale,
                                    scale * 100.0,
                                )),
                                abstention_reason: None,
                                latency_ms: None,
                                energy_mj: None,
                            })
                            .collect();
                        ConditionRun {
                            lighting_condition_id: (*condition).to_string(),
                            frames,
                        }
                    })
                    .collect();
                Trajectory {
                    trajectory_id: format!("t{trajectory_index:02}"),
                    conditions,
                }
            })
            .collect();

        Input {
            schema_version: 1,
            benchmark_id: "eclipse-paired-v0.1".into(),
            dataset_id: "synthetic-known-answer-only".into(),
            rights_record_id: "synthetic-fixture-no-external-data".into(),
            candidate_id: "test-candidate".into(),
            candidate_run_id: "test-run".into(),
            execution_profile: ExecutionProfile {
                hardware_profile_id: "unit-test".into(),
                precision_profile: "f64".into(),
                batch_size: 1,
                latency_measurement_method: "not-measured".into(),
                energy_measurement_method: "not-measured".into(),
            },
            lighting_condition_ids: conditions.iter().map(|value| (*value).to_string()).collect(),
            trajectories,
        }
    }

    #[test]
    fn paired_fixture_has_four_conditions_and_fourteen_independent_trajectories() {
        let value = input();
        validate(&value).unwrap();
        assert_eq!(value.trajectories.len(), 14);
        assert_eq!(value.lighting_condition_ids.len(), 4);
    }

    #[test]
    fn paired_contrast_uses_trajectory_as_independent_unit() {
        let value = input();
        let result = paired_contrast(&value, "a", "d", 7);
        assert_eq!(result.independent_trajectory_pairs, 14);
        assert_eq!(result.jointly_estimated_frames, 42);
        assert!(result.mean_trajectory_translation_delta_metres.unwrap() > 0.0);
        assert!(result.mean_trajectory_rotation_delta_degrees.unwrap() > 0.0);
        assert!(result.translation_delta_bootstrap_95_percentile_ci_metres.is_some());
    }

    #[test]
    fn rejects_changed_ground_truth_across_lighting_siblings() {
        let mut value = input();
        value.trajectories[0].conditions[1].frames[0].truth.position_metres[0] += 0.01;
        assert!(validate(&value).is_err());
    }

    #[test]
    fn rejects_incomplete_four_condition_pairing() {
        let mut value = input();
        value.trajectories[0].conditions.pop();
        assert!(validate(&value).is_err());
    }

    #[test]
    fn rejects_duplicate_trajectory_ids() {
        let mut value = input();
        value.trajectories[1].trajectory_id = value.trajectories[0].trajectory_id.clone();
        assert!(validate(&value).is_err());
    }

    #[test]
    fn quaternion_sign_flip_is_the_same_physical_orientation() {
        let a = [1.0, 0.0, 0.0, 0.0];
        let b = [-1.0, 0.0, 0.0, 0.0];
        assert_eq!(quaternion_angular_error_degrees(&a, &b), 0.0);
    }
}
