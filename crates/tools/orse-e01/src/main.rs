//! Minimal deterministic fixture for ORSE-Bench E01.
//!
//! The evaluator knows the latent process. Observers receive only their
//! measurement streams and, in declared-lineage conditions, source-group
//! metadata. The program compares independent sensor noise with a shared
//! common-mode error stream. It does not infer consciousness or metaphysical
//! conclusions.

const DEFAULT_SEEDS: u64 = 32;
const DEFAULT_STEPS: usize = 4_096;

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
    let mut state = false;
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
    residual_corr_ab: f64,
    residual_corr_ac: f64,
    residual_corr_bc: f64,
    oracle_effective_n: f64,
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
    left.iter()
        .zip(right)
        .filter(|(a, b)| a == b)
        .count() as f64
        / left.len() as f64
}

fn binary_correlation(left: &[bool], right: &[bool]) -> f64 {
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
        return 0.0;
    }

    covariance / (variance_left * variance_right).sqrt()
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
    let correlation_sum = 3.0 + 2.0 * (
        residual_corr_ab + residual_corr_ac + residual_corr_bc
    );
    let oracle_effective_n = if correlation_sum > 0.0 {
        (9.0 / correlation_sum).clamp(1.0, 3.0)
    } else {
        3.0
    };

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

fn mean<F>(rows: &[Metrics], field: F) -> f64
where
    F: Fn(&Metrics) -> f64,
{
    rows.iter().map(field).sum::<f64>() / rows.len() as f64
}

fn summarize(kind: ConditionKind, seeds: u64, steps: usize) -> Metrics {
    let rows: Vec<Metrics> = (0..seeds)
        .map(|seed| run_seed(kind, seed, steps))
        .collect();

    Metrics {
        accuracy_a: mean(&rows, |row| row.accuracy_a),
        accuracy_b: mean(&rows, |row| row.accuracy_b),
        accuracy_c: mean(&rows, |row| row.accuracy_c),
        mean_accuracy: mean(&rows, |row| row.mean_accuracy),
        agreement_ab: mean(&rows, |row| row.agreement_ab),
        agreement_ac: mean(&rows, |row| row.agreement_ac),
        agreement_bc: mean(&rows, |row| row.agreement_bc),
        residual_corr_ab: mean(&rows, |row| row.residual_corr_ab),
        residual_corr_ac: mean(&rows, |row| row.residual_corr_ac),
        residual_corr_bc: mean(&rows, |row| row.residual_corr_bc),
        oracle_effective_n: mean(&rows, |row| row.oracle_effective_n),
    }
}

fn main() {
    println!(
        "condition,seeds,steps,accuracy_a,accuracy_b,accuracy_c,mean_accuracy,agreement_ab,agreement_ac,agreement_bc,residual_corr_ab,residual_corr_ac,residual_corr_bc,oracle_effective_n,declared_source_groups"
    );

    for kind in [
        ConditionKind::Independent,
        ConditionKind::CommonModeDeclared,
        ConditionKind::CommonModeHidden,
    ] {
        let result = summarize(kind, DEFAULT_SEEDS, DEFAULT_STEPS);
        println!(
            "{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
            kind.name(),
            DEFAULT_SEEDS,
            DEFAULT_STEPS,
            result.accuracy_a,
            result.accuracy_b,
            result.accuracy_c,
            result.mean_accuracy,
            result.agreement_ab,
            result.agreement_ac,
            result.agreement_bc,
            result.residual_corr_ab,
            result.residual_corr_ac,
            result.residual_corr_bc,
            result.oracle_effective_n,
            kind.declared_group_count(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_seed_replays_identically() {
        let first = run_seed(ConditionKind::CommonModeDeclared, 7, DEFAULT_STEPS);
        let second = run_seed(ConditionKind::CommonModeDeclared, 7, DEFAULT_STEPS);
        assert_eq!(first, second);
    }

    #[test]
    fn common_mode_errors_are_correlated() {
        let result = summarize(ConditionKind::CommonModeDeclared, DEFAULT_SEEDS, DEFAULT_STEPS);
        assert!(result.residual_corr_ab > 0.75, "{result:?}");
        assert!(result.agreement_ab > 0.94, "{result:?}");
        assert!(result.oracle_effective_n < 2.2, "{result:?}");
    }

    #[test]
    fn independent_sources_have_low_residual_correlation() {
        let result = summarize(ConditionKind::Independent, DEFAULT_SEEDS, DEFAULT_STEPS);
        assert!(result.residual_corr_ab.abs() < 0.08, "{result:?}");
        assert!(result.agreement_ab > 0.75 && result.agreement_ab < 0.83, "{result:?}");
        assert!(result.oracle_effective_n > 2.8, "{result:?}");
    }

    #[test]
    fn marginal_accuracy_does_not_identify_source_dependence() {
        let independent = summarize(ConditionKind::Independent, DEFAULT_SEEDS, DEFAULT_STEPS);
        let common = summarize(ConditionKind::CommonModeDeclared, DEFAULT_SEEDS, DEFAULT_STEPS);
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

        let declared = summarize(ConditionKind::CommonModeDeclared, DEFAULT_SEEDS, DEFAULT_STEPS);
        let hidden = summarize(ConditionKind::CommonModeHidden, DEFAULT_SEEDS, DEFAULT_STEPS);
        assert_eq!(declared, hidden);
    }
}
