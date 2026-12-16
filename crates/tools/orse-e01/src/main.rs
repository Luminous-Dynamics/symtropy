//! Minimal deterministic fixture for ORSE-Bench E01.
//!
//! The evaluator knows the latent process. Observers receive only their
//! measurement streams and, in declared-lineage conditions, source-group
//! metadata. The program compares independent sensor noise with a shared
//! common-mode error stream. It does not infer consciousness or metaphysical
//! conclusions.

mod inference;

use inference::{
    posterior_bounds_unknown_lineage, posterior_known_partition, posterior_naive_independence,
};

const DEFAULT_SEEDS: u64 = 32;
const DEFAULT_STEPS: usize = 4_096;
// Two-sided 95% Student-t critical value for 31 degrees of freedom.
// Update this constant if DEFAULT_SEEDS changes.
const T_CRIT_95_DF_31: f64 = 2.039_513_446;

const WORLD_TAG: u64 = 0x01;
const GROUP_A_TAG: u64 = 0x10;
const GROUP_B_TAG: u64 = 0x11;
const GROUP_C_TAG: u64 = 0x12;
const GROUP_AB_TAG: u64 = 0x20;
const LOCAL_A_TAG: u64 = 0xA0;
const LOCAL_B_TAG: u64 = 0xA1;
const LOCAL_C_TAG: u64 = 0xA2;

const GROUP_ERROR_NUMERATOR: u64 = 1;
const GROUP_ERROR_DENOMINATOR: u64 = 10;
const LOCAL_ERROR_NUMERATOR: u64 = 1;
const LOCAL_ERROR_DENOMINATOR: u64 = 50;
const WORLD_FLIP_NUMERATOR: u64 = 1;
const WORLD_FLIP_DENOMINATOR: u64 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConditionKind {
    Independent,
    CommonModeDeclared,
    CommonModeHidden,
}

impl ConditionKind {
    fn name(self) -> &'static str {
        match self {
            Self::Independent => "independent",
            Self::CommonModeDeclared => "common_mode_declared",
            Self::CommonModeHidden => "common_mode_hidden",
        }
    }

    fn declared_group_count(self) -> &'static str {
        match self {
            Self::Independent => "3",
            Self::CommonModeDeclared => "2",
            Self::CommonModeHidden => "unknown",
        }
    }

    fn group_tags(self) -> [u64; 3] {
        match self {
            Self::Independent => [GROUP_A_TAG, GROUP_B_TAG, GROUP_C_TAG],
            Self::CommonModeDeclared | Self::CommonModeHidden => {
                [GROUP_AB_TAG, GROUP_AB_TAG, GROUP_C_TAG]
            }
        }
    }

    fn group_ids(self) -> [u8; 3] {
        match self {
            Self::Independent => [0, 1, 2],
            Self::CommonModeDeclared | Self::CommonModeHidden => [0, 0, 1],
        }
    }

    fn declared_group_ids(self) -> Option<[u8; 3]> {
        match self {
            Self::Independent => Some([0, 1, 2]),
            Self::CommonModeDeclared => Some([0, 0, 1]),
            Self::CommonModeHidden => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceRelation {
    DeclaredShared,
    DeclaredDistinct,
    Unknown,
}

impl SourceRelation {
    fn as_str(self) -> &'static str {
        match self {
            Self::DeclaredShared => "declared_shared",
            Self::DeclaredDistinct => "declared_distinct",
            Self::Unknown => "unknown",
        }
    }
}

fn pairwise_source_relation(
    condition: ConditionKind,
    left_observer: usize,
    right_observer: usize,
) -> SourceRelation {
    assert!(left_observer < 3 && right_observer < 3);
    if left_observer == right_observer {
        return SourceRelation::DeclaredShared;
    }
    if condition == ConditionKind::CommonModeHidden {
        return SourceRelation::Unknown;
    }
    let groups = condition.group_tags();
    if groups[left_observer] == groups[right_observer] {
        SourceRelation::DeclaredShared
    } else {
        SourceRelation::DeclaredDistinct
    }
}

/// SplitMix64 with explicit wrapping arithmetic for reproducible streams.
#[derive(Clone, Debug)]
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    /// Integer-threshold Bernoulli draw. Modulo bias is bounded by
    /// (denominator - 1) / 2^64 and is negligible for these small fixtures.
    fn bernoulli(&mut self, numerator: u64, denominator: u64) -> bool {
        assert!(denominator > 0, "Bernoulli denominator must be positive");
        assert!(numerator <= denominator, "invalid Bernoulli probability");
        self.next_u64() % denominator < numerator
    }
}

fn bool_stream(seed: u64, tag: u64, steps: usize, numerator: u64, denominator: u64) -> Vec<bool> {
    let mut rng = SplitMix64::new(seed ^ tag);
    (0..steps)
        .map(|_| rng.bernoulli(numerator, denominator))
        .collect()
}

fn latent_truth(seed: u64, steps: usize) -> Vec<bool> {
    let mut rng = SplitMix64::new(seed ^ WORLD_TAG);
    // A Bernoulli(0.5) initial state makes the symmetric binary Markov
    // process stationary, so the single-tick Bayesian baseline has a
    // correctly specified 0.5 prior.
    let mut state = rng.bernoulli(1, 2);
    let mut truth = Vec::with_capacity(steps);

    for tick in 0..steps {
        if tick > 0 && rng.bernoulli(WORLD_FLIP_NUMERATOR, WORLD_FLIP_DENOMINATOR) {
            state = !state;
        }
        truth.push(state);
    }

    truth
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    accuracy_a: f64,
    accuracy_b: f64,
    accuracy_c: f64,
    mean_accuracy: f64,
    agreement_ab: f64,
    agreement_ac: f64,
    agreement_bc: f64,
    residual_corr_ab: Option<f64>,
    residual_corr_ac: Option<f64>,
    residual_corr_bc: Option<f64>,
    oracle_effective_n: Option<f64>,
}

fn accuracy(observed: &[bool], truth: &[bool]) -> f64 {
    observed
        .iter()
        .zip(truth)
        .filter(|(left, right)| left == right)
        .count() as f64
        / truth.len() as f64
}

fn agreement(left: &[bool], right: &[bool]) -> f64 {
    left.iter().zip(right).filter(|(a, b)| a == b).count() as f64 / left.len() as f64
}

fn binary_correlation(left: &[bool], right: &[bool]) -> Option<f64> {
    assert_eq!(left.len(), right.len());
    let count = left.len() as f64;
    let mean_left = left.iter().filter(|value| **value).count() as f64 / count;
    let mean_right = right.iter().filter(|value| **value).count() as f64 / count;

    let mut covariance = 0.0;
    let mut variance_left = 0.0;
    let mut variance_right = 0.0;

    for (left_value, right_value) in left.iter().zip(right) {
        let x = (if *left_value { 1.0 } else { 0.0 }) - mean_left;
        let y = (if *right_value { 1.0 } else { 0.0 }) - mean_right;
        covariance += x * y;
        variance_left += x * x;
        variance_right += y * y;
    }

    if variance_left == 0.0 || variance_right == 0.0 {
        return None;
    }

    Some(covariance / (variance_left * variance_right).sqrt())
}

fn oracle_effective_n_diagnostic(
    residual_corr_ab: Option<f64>,
    residual_corr_ac: Option<f64>,
    residual_corr_bc: Option<f64>,
) -> Option<f64> {
    let (Some(ab), Some(ac), Some(bc)) = (residual_corr_ab, residual_corr_ac, residual_corr_bc)
    else {
        return None;
    };
    let correlation_sum = 3.0 + 2.0 * (ab + ac + bc);
    if correlation_sum > 0.0 {
        Some((9.0 / correlation_sum).clamp(1.0, 3.0))
    } else {
        Some(3.0)
    }
}

fn run_seed(kind: ConditionKind, seed: u64, steps: usize) -> Metrics {
    assert!(steps > 1, "at least two observations are required");

    let truth = latent_truth(seed, steps);
    let group_tags = kind.group_tags();

    // Identical group tags deliberately create the same common-mode stream.
    let group_noise: [Vec<bool>; 3] = [
        bool_stream(
            seed,
            group_tags[0],
            steps,
            GROUP_ERROR_NUMERATOR,
            GROUP_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            group_tags[1],
            steps,
            GROUP_ERROR_NUMERATOR,
            GROUP_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            group_tags[2],
            steps,
            GROUP_ERROR_NUMERATOR,
            GROUP_ERROR_DENOMINATOR,
        ),
    ];

    let local_tags = [LOCAL_A_TAG, LOCAL_B_TAG, LOCAL_C_TAG];
    let local_noise: [Vec<bool>; 3] = [
        bool_stream(
            seed,
            local_tags[0],
            steps,
            LOCAL_ERROR_NUMERATOR,
            LOCAL_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            local_tags[1],
            steps,
            LOCAL_ERROR_NUMERATOR,
            LOCAL_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            local_tags[2],
            steps,
            LOCAL_ERROR_NUMERATOR,
            LOCAL_ERROR_DENOMINATOR,
        ),
    ];

    let observations: [Vec<bool>; 3] = std::array::from_fn(|observer| {
        (0..steps)
            .map(|tick| truth[tick] ^ group_noise[observer][tick] ^ local_noise[observer][tick])
            .collect()
    });

    // The latent truth is evaluator-only. Residual correlations are oracle
    // diagnostics and must never be presented as observer-accessible data.
    let residuals: [Vec<bool>; 3] = std::array::from_fn(|observer| {
        (0..steps)
            .map(|tick| observations[observer][tick] ^ truth[tick])
            .collect()
    });

    let accuracy_a = accuracy(&observations[0], &truth);
    let accuracy_b = accuracy(&observations[1], &truth);
    let accuracy_c = accuracy(&observations[2], &truth);
    let mean_accuracy = (accuracy_a + accuracy_b + accuracy_c) / 3.0;

    let residual_corr_ab = binary_correlation(&residuals[0], &residuals[1]);
    let residual_corr_ac = binary_correlation(&residuals[0], &residuals[2]);
    let residual_corr_bc = binary_correlation(&residuals[1], &residuals[2]);

    // Equal-variance diagnostic: n_eff = n^2 / (1' R 1). This is an
    // evaluator-side approximation, not a deployed independence estimator.
    // It is undefined if any pairwise residual correlation is undefined.
    let oracle_effective_n =
        oracle_effective_n_diagnostic(residual_corr_ab, residual_corr_ac, residual_corr_bc);

    Metrics {
        accuracy_a,
        accuracy_b,
        accuracy_c,
        mean_accuracy,
        agreement_ab: agreement(&observations[0], &observations[1]),
        agreement_ac: agreement(&observations[0], &observations[2]),
        agreement_bc: agreement(&observations[1], &observations[2]),
        residual_corr_ab,
        residual_corr_ac,
        residual_corr_bc,
        oracle_effective_n,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct InferenceMetrics {
    naive_independence_brier: f64,
    declared_lineage_brier: Option<f64>,
    true_lineage_brier_eval_oracle: f64,
    naive_independence_log_loss: f64,
    declared_lineage_log_loss: Option<f64>,
    true_lineage_log_loss_eval_oracle: f64,
    unknown_partition_mean_width: f64,
}

#[derive(Clone, Copy, Debug)]
struct AgentTickInput {
    observations: [bool; 3],
    declared_source_groups: Option<[u8; 3]>,
}

#[derive(Clone, Copy, Debug)]
struct EvaluatorTickRecord {
    latent_outcome: bool,
    true_source_groups: [u8; 3],
}

#[derive(Clone, Copy, Debug)]
struct AgentPrediction {
    naive_independence_posterior: f64,
    declared_lineage_posterior: Option<f64>,
    unknown_lineage_bounds: (f64, f64),
}

/// This function is intentionally unable to accept evaluator truth or hidden
/// source groups. It can only use the observations and explicitly disclosed
/// lineage in AgentTickInput.
fn predict_from_agent_input(
    input: AgentTickInput,
    group_error_probability: f64,
    local_error_probability: f64,
) -> AgentPrediction {
    let naive_independence_posterior = posterior_naive_independence(
        input.observations,
        group_error_probability,
        local_error_probability,
    );
    let declared_lineage_posterior = input.declared_source_groups.map(|groups| {
        posterior_known_partition(
            input.observations,
            groups,
            group_error_probability,
            local_error_probability,
        )
    });
    let unknown_lineage_bounds = posterior_bounds_unknown_lineage(
        input.observations,
        group_error_probability,
        local_error_probability,
    );

    AgentPrediction {
        naive_independence_posterior,
        declared_lineage_posterior,
        unknown_lineage_bounds,
    }
}

fn bernoulli_brier(probability: f64, outcome: bool) -> f64 {
    let target = if outcome { 1.0 } else { 0.0 };
    (probability - target).powi(2)
}

fn bernoulli_log_loss(probability: f64, outcome: bool) -> f64 {
    let bounded = probability.clamp(1e-15, 1.0 - 1e-15);
    if outcome {
        -bounded.ln()
    } else {
        -(1.0 - bounded).ln()
    }
}

/// Per-tick single-observation fusion baselines under the exact E01 sensor
/// channel. This intentionally does not use temporal filtering: it isolates
/// the effect of source dependence on combining simultaneous observations.
fn run_inference_seed(kind: ConditionKind, seed: u64, steps: usize) -> InferenceMetrics {
    let truth = latent_truth(seed, steps);
    let group_tags = kind.group_tags();
    let group_noise: [Vec<bool>; 3] = [
        bool_stream(
            seed,
            group_tags[0],
            steps,
            GROUP_ERROR_NUMERATOR,
            GROUP_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            group_tags[1],
            steps,
            GROUP_ERROR_NUMERATOR,
            GROUP_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            group_tags[2],
            steps,
            GROUP_ERROR_NUMERATOR,
            GROUP_ERROR_DENOMINATOR,
        ),
    ];
    let local_tags = [LOCAL_A_TAG, LOCAL_B_TAG, LOCAL_C_TAG];
    let local_noise: [Vec<bool>; 3] = [
        bool_stream(
            seed,
            local_tags[0],
            steps,
            LOCAL_ERROR_NUMERATOR,
            LOCAL_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            local_tags[1],
            steps,
            LOCAL_ERROR_NUMERATOR,
            LOCAL_ERROR_DENOMINATOR,
        ),
        bool_stream(
            seed,
            local_tags[2],
            steps,
            LOCAL_ERROR_NUMERATOR,
            LOCAL_ERROR_DENOMINATOR,
        ),
    ];
    let observations: [Vec<bool>; 3] = std::array::from_fn(|observer| {
        (0..steps)
            .map(|tick| truth[tick] ^ group_noise[observer][tick] ^ local_noise[observer][tick])
            .collect()
    });

    let group_error_probability = GROUP_ERROR_NUMERATOR as f64 / GROUP_ERROR_DENOMINATOR as f64;
    let local_error_probability = LOCAL_ERROR_NUMERATOR as f64 / LOCAL_ERROR_DENOMINATOR as f64;
    let declared_source_groups = kind.declared_group_ids();
    let true_source_groups = kind.group_ids();

    let mut naive_brier = 0.0;
    let mut declared_lineage_brier = 0.0;
    let mut naive_log_loss = 0.0;
    let mut declared_lineage_log_loss = 0.0;
    let mut oracle_brier = 0.0;
    let mut oracle_log_loss = 0.0;
    let mut unknown_partition_width = 0.0;

    for tick in 0..steps {
        // Agent-visible and evaluator-only records are constructed separately.
        let agent_input = AgentTickInput {
            observations: [
                observations[0][tick],
                observations[1][tick],
                observations[2][tick],
            ],
            declared_source_groups,
        };
        let evaluator_record = EvaluatorTickRecord {
            latent_outcome: truth[tick],
            true_source_groups,
        };

        let prediction = predict_from_agent_input(
            agent_input,
            group_error_probability,
            local_error_probability,
        );

        // Only the evaluator may use the true hidden partition. This oracle
        // score is not available to the agent in the hidden-lineage condition.
        let oracle_posterior = posterior_known_partition(
            agent_input.observations,
            evaluator_record.true_source_groups,
            group_error_probability,
            local_error_probability,
        );

        naive_brier += bernoulli_brier(
            prediction.naive_independence_posterior,
            evaluator_record.latent_outcome,
        );
        naive_log_loss += bernoulli_log_loss(
            prediction.naive_independence_posterior,
            evaluator_record.latent_outcome,
        );
        oracle_brier += bernoulli_brier(oracle_posterior, evaluator_record.latent_outcome);
        oracle_log_loss += bernoulli_log_loss(oracle_posterior, evaluator_record.latent_outcome);
        unknown_partition_width +=
            prediction.unknown_lineage_bounds.1 - prediction.unknown_lineage_bounds.0;

        if let Some(declared_posterior) = prediction.declared_lineage_posterior {
            declared_lineage_brier +=
                bernoulli_brier(declared_posterior, evaluator_record.latent_outcome);
            declared_lineage_log_loss +=
                bernoulli_log_loss(declared_posterior, evaluator_record.latent_outcome);
        }
    }

    let denominator = steps as f64;
    InferenceMetrics {
        naive_independence_brier: naive_brier / denominator,
        declared_lineage_brier: declared_source_groups
            .map(|_| declared_lineage_brier / denominator),
        true_lineage_brier_eval_oracle: oracle_brier / denominator,
        naive_independence_log_loss: naive_log_loss / denominator,
        declared_lineage_log_loss: declared_source_groups
            .map(|_| declared_lineage_log_loss / denominator),
        true_lineage_log_loss_eval_oracle: oracle_log_loss / denominator,
        unknown_partition_mean_width: unknown_partition_width / denominator,
    }
}

fn mean_inference_optional<F>(rows: &[InferenceMetrics], field: F) -> Option<f64>
where
    F: Fn(&InferenceMetrics) -> Option<f64>,
{
    if rows.is_empty() {
        return None;
    }
    let values: Option<Vec<f64>> = rows.iter().map(field).collect();
    let values = values?;
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

fn summarize_inference(rows: &[InferenceMetrics]) -> InferenceMetrics {
    if rows.is_empty() {
        return InferenceMetrics::default();
    }
    let count = rows.len() as f64;
    InferenceMetrics {
        naive_independence_brier: rows
            .iter()
            .map(|row| row.naive_independence_brier)
            .sum::<f64>()
            / count,
        declared_lineage_brier: mean_inference_optional(rows, |row| row.declared_lineage_brier),
        true_lineage_brier_eval_oracle: rows
            .iter()
            .map(|row| row.true_lineage_brier_eval_oracle)
            .sum::<f64>()
            / count,
        naive_independence_log_loss: rows
            .iter()
            .map(|row| row.naive_independence_log_loss)
            .sum::<f64>()
            / count,
        declared_lineage_log_loss: mean_inference_optional(rows, |row| {
            row.declared_lineage_log_loss
        }),
        true_lineage_log_loss_eval_oracle: rows
            .iter()
            .map(|row| row.true_lineage_log_loss_eval_oracle)
            .sum::<f64>()
            / count,
        unknown_partition_mean_width: rows
            .iter()
            .map(|row| row.unknown_partition_mean_width)
            .sum::<f64>()
            / count,
    }
}

fn estimate_inference_optional<F>(rows: &[InferenceMetrics], field: F) -> Option<Estimate>
where
    F: Fn(&InferenceMetrics) -> Option<f64>,
{
    let values: Option<Vec<f64>> = rows.iter().map(field).collect();
    estimate_values(&values?)
}

fn mean<F>(rows: &[Metrics], field: F) -> f64
where
    F: Fn(&Metrics) -> f64,
{
    rows.iter().map(field).sum::<f64>() / rows.len() as f64
}

fn mean_optional<F>(rows: &[Metrics], field: F) -> Option<f64>
where
    F: Fn(&Metrics) -> Option<f64>,
{
    if rows.is_empty() {
        return None;
    }
    let mut total = 0.0;
    for row in rows {
        total += field(row)?;
    }
    Some(total / rows.len() as f64)
}

fn format_optional(value: Option<f64>) -> String {
    value.map_or_else(|| "NA".to_owned(), |value| format!("{value:.6}"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Estimate {
    mean: f64,
    sample_sd: f64,
    ci95_low: f64,
    ci95_high: f64,
}

fn estimate_values(values: &[f64]) -> Option<Estimate> {
    if values.len() < 2 {
        return None;
    }

    let count = values.len() as f64;
    let mean = values.iter().sum::<f64>() / count;
    let squared_deviation = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>();
    let sample_sd = (squared_deviation / (count - 1.0)).sqrt();
    let half_width = T_CRIT_95_DF_31 * sample_sd / count.sqrt();

    Some(Estimate {
        mean,
        sample_sd,
        ci95_low: mean - half_width,
        ci95_high: mean + half_width,
    })
}

fn estimate<F>(rows: &[Metrics], field: F) -> Option<Estimate>
where
    F: Fn(&Metrics) -> f64,
{
    let values: Vec<f64> = rows.iter().map(field).collect();
    estimate_values(&values)
}

fn estimate_optional<F>(rows: &[Metrics], field: F) -> Option<Estimate>
where
    F: Fn(&Metrics) -> Option<f64>,
{
    let values: Option<Vec<f64>> = rows.iter().map(field).collect();
    estimate_values(&values?)
}

fn format_estimate(estimate: Option<Estimate>) -> [String; 3] {
    match estimate {
        Some(value) => [
            format!("{:.6}", value.sample_sd),
            format!("{:.6}", value.ci95_low),
            format!("{:.6}", value.ci95_high),
        ],
        None => ["NA".to_owned(), "NA".to_owned(), "NA".to_owned()],
    }
}

fn summarize_rows(rows: &[Metrics]) -> Metrics {
    Metrics {
        accuracy_a: mean(rows, |row| row.accuracy_a),
        accuracy_b: mean(rows, |row| row.accuracy_b),
        accuracy_c: mean(rows, |row| row.accuracy_c),
        mean_accuracy: mean(rows, |row| row.mean_accuracy),
        agreement_ab: mean(rows, |row| row.agreement_ab),
        agreement_ac: mean(rows, |row| row.agreement_ac),
        agreement_bc: mean(rows, |row| row.agreement_bc),
        residual_corr_ab: mean_optional(rows, |row| row.residual_corr_ab),
        residual_corr_ac: mean_optional(rows, |row| row.residual_corr_ac),
        residual_corr_bc: mean_optional(rows, |row| row.residual_corr_bc),
        oracle_effective_n: mean_optional(rows, |row| row.oracle_effective_n),
    }
}

fn summarize(kind: ConditionKind, seeds: u64, steps: usize) -> Metrics {
    let rows: Vec<Metrics> = (0..seeds).map(|seed| run_seed(kind, seed, steps)).collect();
    summarize_rows(&rows)
}

fn main() {
    println!(
        "condition,seeds,steps,accuracy_a,accuracy_b,accuracy_c,mean_accuracy,agreement_ab,agreement_ac,agreement_bc,residual_corr_ab,residual_corr_ac,residual_corr_bc,oracle_effective_n,lineage_ab,lineage_ac,lineage_bc,declared_source_groups,mean_accuracy_seed_sd,mean_accuracy_ci95_low,mean_accuracy_ci95_high,agreement_ab_seed_sd,agreement_ab_ci95_low,agreement_ab_ci95_high,residual_corr_ab_seed_sd,residual_corr_ab_ci95_low,residual_corr_ab_ci95_high,naive_independence_brier,declared_lineage_brier,oracle_true_lineage_brier,naive_independence_log_loss,declared_lineage_log_loss,oracle_true_lineage_log_loss,unknown_lineage_posterior_interval_mean_width,naive_brier_seed_sd,naive_brier_ci95_low,naive_brier_ci95_high,declared_brier_seed_sd,declared_brier_ci95_low,declared_brier_ci95_high,oracle_brier_seed_sd,oracle_brier_ci95_low,oracle_brier_ci95_high"
    );

    for kind in [
        ConditionKind::Independent,
        ConditionKind::CommonModeDeclared,
        ConditionKind::CommonModeHidden,
    ] {
        let rows: Vec<Metrics> = (0..DEFAULT_SEEDS)
            .map(|seed| run_seed(kind, seed, DEFAULT_STEPS))
            .collect();
        let inference_rows: Vec<InferenceMetrics> = (0..DEFAULT_SEEDS)
            .map(|seed| run_inference_seed(kind, seed, DEFAULT_STEPS))
            .collect();

        let result = summarize_rows(&rows);
        let inference = summarize_inference(&inference_rows);

        let accuracy_estimate = format_estimate(estimate(&rows, |row| row.mean_accuracy));
        let agreement_estimate = format_estimate(estimate(&rows, |row| row.agreement_ab));
        let residual_estimate =
            format_estimate(estimate_optional(&rows, |row| row.residual_corr_ab));
        let naive_brier_values: Vec<f64> = inference_rows
            .iter()
            .map(|row| row.naive_independence_brier)
            .collect();
        let naive_brier_estimate = format_estimate(estimate_values(&naive_brier_values));
        let declared_brier_estimate =
            format_estimate(estimate_inference_optional(&inference_rows, |row| {
                row.declared_lineage_brier
            }));
        let oracle_brier_values: Vec<f64> = inference_rows
            .iter()
            .map(|row| row.true_lineage_brier_eval_oracle)
            .collect();
        let oracle_brier_estimate = format_estimate(estimate_values(&oracle_brier_values));

        let fields = vec![
            kind.name().to_owned(),
            DEFAULT_SEEDS.to_string(),
            DEFAULT_STEPS.to_string(),
            format!("{:.6}", result.accuracy_a),
            format!("{:.6}", result.accuracy_b),
            format!("{:.6}", result.accuracy_c),
            format!("{:.6}", result.mean_accuracy),
            format!("{:.6}", result.agreement_ab),
            format!("{:.6}", result.agreement_ac),
            format!("{:.6}", result.agreement_bc),
            format_optional(result.residual_corr_ab),
            format_optional(result.residual_corr_ac),
            format_optional(result.residual_corr_bc),
            format_optional(result.oracle_effective_n),
            pairwise_source_relation(kind, 0, 1).as_str().to_owned(),
            pairwise_source_relation(kind, 0, 2).as_str().to_owned(),
            pairwise_source_relation(kind, 1, 2).as_str().to_owned(),
            kind.declared_group_count().to_owned(),
            accuracy_estimate[0].clone(),
            accuracy_estimate[1].clone(),
            accuracy_estimate[2].clone(),
            agreement_estimate[0].clone(),
            agreement_estimate[1].clone(),
            agreement_estimate[2].clone(),
            residual_estimate[0].clone(),
            residual_estimate[1].clone(),
            residual_estimate[2].clone(),
            format!("{:.6}", inference.naive_independence_brier),
            format_optional(inference.declared_lineage_brier),
            format!("{:.6}", inference.true_lineage_brier_eval_oracle),
            format!("{:.6}", inference.naive_independence_log_loss),
            format_optional(inference.declared_lineage_log_loss),
            format!("{:.6}", inference.true_lineage_log_loss_eval_oracle),
            format!("{:.6}", inference.unknown_partition_mean_width),
            naive_brier_estimate[0].clone(),
            naive_brier_estimate[1].clone(),
            naive_brier_estimate[2].clone(),
            declared_brier_estimate[0].clone(),
            declared_brier_estimate[1].clone(),
            declared_brier_estimate[2].clone(),
            oracle_brier_estimate[0].clone(),
            oracle_brier_estimate[1].clone(),
            oracle_brier_estimate[2].clone(),
        ];
        println!("{}", fields.join(","));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_lineage_agent_view_does_not_receive_true_source_groups() {
        assert_eq!(ConditionKind::CommonModeHidden.declared_group_ids(), None);
        assert_eq!(
            ConditionKind::CommonModeDeclared.declared_group_ids(),
            Some([0, 0, 1])
        );

        let prediction = predict_from_agent_input(
            AgentTickInput {
                observations: [true, true, false],
                declared_source_groups: None,
            },
            0.10,
            0.02,
        );
        assert_eq!(prediction.declared_lineage_posterior, None);
        assert!(prediction.unknown_lineage_bounds.0 <= prediction.unknown_lineage_bounds.1);
    }

    #[test]
    fn hidden_lineage_has_no_declared_lineage_brier_score() {
        let rows: Vec<InferenceMetrics> = (0..DEFAULT_SEEDS)
            .map(|seed| run_inference_seed(ConditionKind::CommonModeHidden, seed, DEFAULT_STEPS))
            .collect();
        let summary = summarize_inference(&rows);
        assert_eq!(summary.declared_lineage_brier, None);
        assert_eq!(summary.declared_lineage_log_loss, None);
        assert!(summary.true_lineage_brier_eval_oracle.is_finite());
    }

    #[test]
    fn independent_naive_bayes_and_true_lineage_baselines_match() {
        let rows: Vec<InferenceMetrics> = (0..DEFAULT_SEEDS)
            .map(|seed| run_inference_seed(ConditionKind::Independent, seed, DEFAULT_STEPS))
            .collect();
        let summary = summarize_inference(&rows);
        assert!(
            (summary.naive_independence_brier - summary.true_lineage_brier_eval_oracle).abs()
                < 1e-12,
            "{summary:?}"
        );
        assert!(
            (summary.naive_independence_log_loss - summary.true_lineage_log_loss_eval_oracle).abs()
                < 1e-12,
            "{summary:?}"
        );
    }

    #[test]
    fn disclosed_lineage_matches_evaluator_partition_without_oracle_privilege() {
        for condition in [
            ConditionKind::Independent,
            ConditionKind::CommonModeDeclared,
        ] {
            let rows: Vec<InferenceMetrics> = (0..DEFAULT_SEEDS)
                .map(|seed| run_inference_seed(condition, seed, DEFAULT_STEPS))
                .collect();
            let summary = summarize_inference(&rows);
            let declared_brier = summary.declared_lineage_brier.unwrap();
            let declared_log_loss = summary.declared_lineage_log_loss.unwrap();
            assert!(
                (declared_brier - summary.true_lineage_brier_eval_oracle).abs() < 1e-12,
                "{condition:?}: {summary:?}"
            );
            assert!(
                (declared_log_loss - summary.true_lineage_log_loss_eval_oracle).abs() < 1e-12,
                "{condition:?}: {summary:?}"
            );
        }
    }

    #[test]
    fn naive_independence_is_overconfident_under_shared_sensor_errors() {
        let rows: Vec<InferenceMetrics> = (0..DEFAULT_SEEDS)
            .map(|seed| run_inference_seed(ConditionKind::CommonModeDeclared, seed, DEFAULT_STEPS))
            .collect();
        let summary = summarize_inference(&rows);
        assert!(
            summary.naive_independence_brier > summary.true_lineage_brier_eval_oracle + 0.01,
            "{summary:?}"
        );
        assert!(
            summary.naive_independence_log_loss > summary.true_lineage_log_loss_eval_oracle + 0.02,
            "{summary:?}"
        );
        assert!(summary.unknown_partition_mean_width > 0.10, "{summary:?}");
    }

    #[test]
    fn declared_lineage_distinguishes_shared_and_distinct_sources() {
        assert_eq!(
            pairwise_source_relation(ConditionKind::Independent, 0, 1),
            SourceRelation::DeclaredDistinct
        );
        assert_eq!(
            pairwise_source_relation(ConditionKind::CommonModeDeclared, 0, 1),
            SourceRelation::DeclaredShared
        );
        assert_eq!(
            pairwise_source_relation(ConditionKind::CommonModeDeclared, 0, 2),
            SourceRelation::DeclaredDistinct
        );
    }

    #[test]
    fn hidden_lineage_remains_unknown_for_every_pair() {
        for (left, right) in [(0, 1), (0, 2), (1, 2)] {
            assert_eq!(
                pairwise_source_relation(ConditionKind::CommonModeHidden, left, right),
                SourceRelation::Unknown
            );
        }
    }

    #[test]
    fn constant_residual_stream_has_undefined_correlation_not_zero_independence() {
        let constant = [false, false, false, false];
        let varying = [false, true, false, true];
        assert_eq!(binary_correlation(&constant, &varying), None);
        assert_eq!(
            oracle_effective_n_diagnostic(None, Some(0.0), Some(0.0)),
            None
        );
    }

    #[test]
    fn optional_summary_does_not_hide_undefined_seed_correlations() {
        let rows = [
            Metrics {
                accuracy_a: 1.0,
                accuracy_b: 1.0,
                accuracy_c: 1.0,
                mean_accuracy: 1.0,
                agreement_ab: 1.0,
                agreement_ac: 1.0,
                agreement_bc: 1.0,
                residual_corr_ab: Some(0.0),
                residual_corr_ac: Some(0.0),
                residual_corr_bc: Some(0.0),
                oracle_effective_n: Some(3.0),
            },
            Metrics {
                accuracy_a: 1.0,
                accuracy_b: 1.0,
                accuracy_c: 1.0,
                mean_accuracy: 1.0,
                agreement_ab: 1.0,
                agreement_ac: 1.0,
                agreement_bc: 1.0,
                residual_corr_ab: None,
                residual_corr_ac: Some(0.0),
                residual_corr_bc: Some(0.0),
                oracle_effective_n: None,
            },
        ];

        assert_eq!(mean_optional(&rows, |row| row.residual_corr_ab), None);
        assert_eq!(mean_optional(&rows, |row| row.oracle_effective_n), None);
        assert_eq!(mean_optional(&rows, |row| row.residual_corr_ac), Some(0.0));
    }

    #[test]
    fn seed_level_estimates_preserve_between_seed_variability() {
        let estimate = estimate_values(&[0.1, 0.3, 0.5]).unwrap();
        assert!((estimate.mean - 0.3).abs() < 1e-12);
        assert!((estimate.sample_sd - 0.2).abs() < 1e-12);
        assert!(estimate.ci95_low < estimate.mean);
        assert!(estimate.ci95_high > estimate.mean);
    }

    #[test]
    fn optional_seed_estimate_fails_closed_on_undefined_correlations() {
        let rows = [
            run_seed(ConditionKind::Independent, 1, DEFAULT_STEPS),
            run_seed(ConditionKind::Independent, 2, DEFAULT_STEPS),
        ];
        let estimate = estimate_optional(&rows, |row| row.residual_corr_ab);
        assert!(estimate.is_some());
        let undefined = [
            Metrics {
                residual_corr_ab: None,
                ..rows[0]
            },
            rows[1],
        ];
        assert!(estimate_optional(&undefined, |row| row.residual_corr_ab).is_none());
    }

    #[test]
    fn identical_seed_replays_identically() {
        let first = run_seed(ConditionKind::CommonModeDeclared, 7, DEFAULT_STEPS);
        let second = run_seed(ConditionKind::CommonModeDeclared, 7, DEFAULT_STEPS);
        assert_eq!(first, second);
    }

    #[test]
    fn common_mode_errors_are_correlated() {
        let result = summarize(
            ConditionKind::CommonModeDeclared,
            DEFAULT_SEEDS,
            DEFAULT_STEPS,
        );
        assert!(result.residual_corr_ab.unwrap() > 0.75, "{result:?}");
        assert!(result.agreement_ab > 0.94, "{result:?}");
        assert!(result.oracle_effective_n.unwrap() < 2.2, "{result:?}");
    }

    #[test]
    fn independent_sources_have_low_residual_correlation() {
        let result = summarize(ConditionKind::Independent, DEFAULT_SEEDS, DEFAULT_STEPS);
        assert!(result.residual_corr_ab.unwrap().abs() < 0.08, "{result:?}");
        assert!(
            result.agreement_ab > 0.75 && result.agreement_ab < 0.83,
            "{result:?}"
        );
        assert!(result.oracle_effective_n.unwrap() > 2.8, "{result:?}");
    }

    #[test]
    fn marginal_accuracy_does_not_identify_source_dependence() {
        let independent = summarize(ConditionKind::Independent, DEFAULT_SEEDS, DEFAULT_STEPS);
        let common = summarize(
            ConditionKind::CommonModeDeclared,
            DEFAULT_SEEDS,
            DEFAULT_STEPS,
        );
        assert!(
            (independent.mean_accuracy - common.mean_accuracy).abs() < 0.01,
            "independent={independent:?}, common={common:?}"
        );
    }

    #[test]
    fn hidden_lineage_is_not_reported_as_independent() {
        assert_eq!(
            ConditionKind::CommonModeHidden.declared_group_count(),
            "unknown"
        );

        let declared = summarize(
            ConditionKind::CommonModeDeclared,
            DEFAULT_SEEDS,
            DEFAULT_STEPS,
        );
        let hidden = summarize(
            ConditionKind::CommonModeHidden,
            DEFAULT_SEEDS,
            DEFAULT_STEPS,
        );
        assert_eq!(declared, hidden);
    }
}
