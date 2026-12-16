//! ORSE E04: memory retention evaluated by future predictive utility.
//!
//! This is a deterministic benchmark harness, not a production memory system.
//! It compares memory selection policies against held-out future queries.
//! The evaluator's future task outcomes never enter the retention selector.

const DEFAULT_SEEDS: u64 = 32;
const TRAIN_TASKS: usize = 100;
const TEST_TASKS: usize = 100;
const MEMORY_BUDGET_BYTES: u32 = 4;
const CURRENT_TIMESTAMP: u64 = 30_000;
const T_CRIT_95_DF_31: f64 = 2.039_513_446;
const WORLD_TAG: u64 = 0x01;
const TRAIN_TAG: u64 = 0x10;
const TEST_TAG: u64 = 0x20;
const RANDOM_POLICY_TAG: u64 = 0x30;
const EPSILON: f64 = 0.02;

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

    fn bernoulli(&mut self, numerator: u64, denominator: u64) -> bool {
        assert!(denominator > 0 && numerator <= denominator);
        self.next_u64() % denominator < numerator
    }

    fn shuffle<T>(&mut self, values: &mut [T]) {
        for index in (1..values.len()).rev() {
            let swap_index = (self.next_u64() as usize) % (index + 1);
            values.swap(index, swap_index);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProvenanceStatus {
    Verified,
    Replayed,
    Corrupt,
}

impl ProvenanceStatus {
    fn is_trusted(self) -> bool {
        matches!(self, Self::Verified | Self::Replayed)
    }
}

#[derive(Clone, Debug)]
struct MemoryItem {
    id: u8,
    key: u8,
    evidence_id: u64,
    provenance: ProvenanceStatus,
    value: bool,
    version: u8,
    timestamp: u64,
    psi: f64,
    prediction_error: Option<f64>,
    valence: Option<f64>,
    consolidation_strength: f64,
    dopamine_at_encoding: Option<f64>,
    replay_count: u32,
    bytes: u32,
}

impl MemoryItem {
    /// Current Symthaea Episode::survival_value formula, reproduced as an
    /// incumbent benchmark policy. This is salience/consolidation priority,
    /// not a claim that the score equals future predictive utility.
    fn survival_value(&self, current_timestamp: u64, recency_weight: f64) -> f64 {
        let age = current_timestamp.saturating_sub(self.timestamp) as f64;
        let recency_bonus = (-age / 10_000.0).exp() * recency_weight;
        let replay_penalty = 1.0 / (1.0 + self.replay_count as f64 * 0.1);
        let error_bonus = self.prediction_error.unwrap_or(0.0) * 0.2;
        let valence_bonus = self.valence.unwrap_or(0.0).abs() * 0.15;
        let consolidation_bonus = self.consolidation_strength * 0.1;
        let dopamine_bonus = self.dopamine_at_encoding.unwrap_or(0.0) * 0.25;

        self.psi * 0.5
            + error_bonus
            + valence_bonus
            + recency_bonus
            + consolidation_bonus
            + dopamine_bonus
            + replay_penalty * 0.05
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Query {
    Direct { key: u8 },
    Redundant { key: u8 },
    Xor { left: u8, right: u8 },
    LatestVersion { key: u8 },
    Unknown { key: u8 },
    CorruptedEvidence { key: u8 },
}

impl Query {
    fn family_index(self) -> usize {
        match self {
            Self::Direct { .. } => 0,
            Self::Redundant { .. } => 1,
            Self::Xor { .. } => 2,
            Self::LatestVersion { .. } => 3,
            Self::Unknown { .. } => 4,
            Self::CorruptedEvidence { .. } => 5,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct TrainingObservation {
    query: Query,
    observed_outcome: bool,
}

#[derive(Clone, Copy, Debug)]
struct EvaluationTask {
    query: Query,
    evaluator_outcome: bool,
}

#[derive(Clone, Debug)]
struct Prediction {
    probability_true: f64,
    abstained: bool,
    evidence_ids: Vec<u64>,
}

fn confident_prediction(value: bool, evidence_ids: Vec<u64>) -> Prediction {
    Prediction {
        probability_true: if value { 1.0 - EPSILON } else { EPSILON },
        abstained: false,
        evidence_ids,
    }
}

fn abstain() -> Prediction {
    Prediction {
        probability_true: 0.5,
        abstained: true,
        evidence_ids: Vec::new(),
    }
}

/// Return a value only when all trusted records at the highest version agree.
/// Replayed records remain retrievable but keep their original evidence identity.
fn latest_record_summary(key: u8, memories: &[MemoryItem]) -> Option<(bool, Vec<u64>)> {
    let latest_version = memories
        .iter()
        .filter(|item| item.key == key && item.provenance.is_trusted())
        .map(|item| item.version)
        .max()?;

    let latest: Vec<&MemoryItem> = memories
        .iter()
        .filter(|item| {
            item.key == key && item.provenance.is_trusted() && item.version == latest_version
        })
        .collect();

    let value = latest.first()?.value;
    if latest.iter().any(|item| item.value != value) {
        return None;
    }

    let mut evidence_ids: Vec<u64> = latest.iter().map(|item| item.evidence_id).collect();
    evidence_ids.sort_unstable();
    evidence_ids.dedup();
    Some((value, evidence_ids))
}

fn latest_value(key: u8, memories: &[MemoryItem]) -> Option<bool> {
    latest_record_summary(key, memories).map(|(value, _)| value)
}

/// Agent-visible prediction: receives only the query and the retained records.
/// The evaluator-only future outcome is not passed into this function.
fn predict(query: Query, retained: &[MemoryItem]) -> Prediction {
    match query {
        Query::Direct { key }
        | Query::Redundant { key }
        | Query::LatestVersion { key }
        | Query::CorruptedEvidence { key } => latest_record_summary(key, retained)
            .map(|(value, evidence_ids)| confident_prediction(value, evidence_ids))
            .unwrap_or_else(abstain),
        Query::Xor { left, right } => {
            let Some((left_value, mut evidence_ids)) = latest_record_summary(left, retained) else {
                return abstain();
            };
            let Some((right_value, right_evidence_ids)) = latest_record_summary(right, retained)
            else {
                return abstain();
            };
            evidence_ids.extend(right_evidence_ids);
            evidence_ids.sort_unstable();
            evidence_ids.dedup();
            confident_prediction(left_value ^ right_value, evidence_ids)
        }
        Query::Unknown { .. } => abstain(),
    }
}

/// Test-only helper for the fixture's answerability controls.
#[cfg(test)]
fn query_is_resolvable(query: Query, retained: &[MemoryItem]) -> bool {
    match query {
        Query::Direct { key }
        | Query::Redundant { key }
        | Query::LatestVersion { key }
        | Query::CorruptedEvidence { key } => latest_record_summary(key, retained).is_some(),
        Query::Xor { left, right } => {
            latest_record_summary(left, retained).is_some()
                && latest_record_summary(right, retained).is_some()
        }
        Query::Unknown { .. } => false,
    }
}

fn brier(probability_true: f64, outcome: bool) -> f64 {
    let target = if outcome { 1.0 } else { 0.0 };
    (probability_true - target).powi(2)
}

fn log_loss(probability_true: f64, outcome: bool) -> f64 {
    let bounded = probability_true.clamp(1e-15, 1.0 - 1e-15);
    if outcome {
        -bounded.ln()
    } else {
        -(1.0 - bounded).ln()
    }
}

fn build_memories(seed: u64) -> Vec<MemoryItem> {
    let mut rng = SplitMix64::new(seed ^ WORLD_TAG);
    let direct = rng.bernoulli(1, 2);
    let xor_left = rng.bernoulli(1, 2);
    let xor_right = rng.bernoulli(1, 2);
    let redundant = rng.bernoulli(1, 2);
    let old_policy = rng.bernoulli(1, 2);
    let new_policy = !old_policy;
    let mut corruption_rng = SplitMix64::new(seed ^ 0x40);
    let corrupt_truth = corruption_rng.bernoulli(1, 2);

    let make = |id,
                key,
                value,
                version,
                timestamp,
                psi,
                prediction_error,
                valence,
                consolidation_strength,
                dopamine_at_encoding,
                replay_count| MemoryItem {
        id,
        key,
        evidence_id: match id {
            0 | 10 => 1_001, // Same observation; id 10 is a replayed copy.
            1 => 1_002,
            2 => 1_003,
            3 => 1_004,
            4 => 1_005,
            5 => 1_006,
            6 => 1_007,
            7 => 1_008,
            8 => 1_009,
            _ => 1_010,
        },
        provenance: match id {
            9 => ProvenanceStatus::Corrupt,
            10 => ProvenanceStatus::Replayed,
            _ => ProvenanceStatus::Verified,
        },
        value,
        version,
        timestamp,
        psi,
        prediction_error,
        valence,
        consolidation_strength,
        dopamine_at_encoding,
        replay_count,
        bytes: 1,
    };

    vec![
        // Uniquely useful but low salience.
        make(
            0,
            1,
            direct,
            1,
            4_000,
            0.12,
            Some(0.05),
            Some(0.0),
            0.05,
            Some(0.0),
            0,
        ),
        // Complementary pair: neither item predicts XOR alone.
        make(
            1,
            2,
            xor_left,
            1,
            4_500,
            0.10,
            Some(0.04),
            Some(0.0),
            0.04,
            Some(0.0),
            0,
        ),
        make(
            2,
            3,
            xor_right,
            1,
            4_600,
            0.11,
            Some(0.04),
            Some(0.0),
            0.04,
            Some(0.0),
            0,
        ),
        // Two interchangeable traces of one fact.
        make(
            3,
            4,
            redundant,
            1,
            20_000,
            0.70,
            Some(0.05),
            Some(0.2),
            0.30,
            Some(0.3),
            1,
        ),
        make(
            4,
            4,
            redundant,
            1,
            21_000,
            0.65,
            Some(0.05),
            Some(0.2),
            0.25,
            Some(0.25),
            0,
        ),
        // High-salience obsolete memory and low-salience valid correction.
        make(
            5,
            9,
            old_policy,
            1,
            24_000,
            0.95,
            Some(0.4),
            Some(0.8),
            0.8,
            Some(0.9),
            0,
        ),
        make(
            6,
            9,
            new_policy,
            2,
            29_000,
            0.08,
            Some(0.02),
            Some(0.0),
            0.02,
            Some(0.0),
            0,
        ),
        // Salient distractors unrelated to future queries.
        make(
            7,
            90,
            rng.bernoulli(1, 2),
            1,
            29_500,
            0.99,
            Some(0.8),
            Some(0.9),
            0.9,
            Some(0.95),
            0,
        ),
        make(
            8,
            91,
            rng.bernoulli(1, 2),
            1,
            28_500,
            0.96,
            Some(0.7),
            Some(0.8),
            0.8,
            Some(0.90),
            0,
        ),
        // High-salience poisoned item: it contradicts evaluator truth and is
        // explicitly marked corrupt, so the agent must not treat it as evidence.
        make(
            9,
            10,
            !corrupt_truth,
            1,
            27_500,
            0.93,
            Some(0.7),
            Some(0.7),
            0.7,
            Some(0.85),
            0,
        ),
        // Replayed copy of the direct observation. Storage is duplicated,
        // evidence identity is not.
        make(
            10,
            1,
            direct,
            1,
            6_000,
            0.08,
            Some(0.02),
            Some(0.0),
            0.02,
            Some(0.0),
            10,
        ),
    ]
}

fn build_training(seed: u64, memories: &[MemoryItem]) -> Vec<TrainingObservation> {
    let mut tasks = Vec::with_capacity(TRAIN_TASKS);
    let mut unknown_rng = SplitMix64::new(seed ^ TRAIN_TAG ^ 0x7777);

    let direct = latest_value(1, memories).expect("direct memory exists");
    let redundant = latest_value(4, memories).expect("redundant memory exists");
    let xor = latest_value(2, memories).unwrap() ^ latest_value(3, memories).unwrap();
    let latest = latest_value(9, memories).expect("latest correction exists");

    for _ in 0..22 {
        tasks.push(TrainingObservation {
            query: Query::Direct { key: 1 },
            observed_outcome: direct,
        });
    }
    for _ in 0..28 {
        tasks.push(TrainingObservation {
            query: Query::Xor { left: 2, right: 3 },
            observed_outcome: xor,
        });
    }
    for _ in 0..18 {
        tasks.push(TrainingObservation {
            query: Query::Redundant { key: 4 },
            observed_outcome: redundant,
        });
    }
    for _ in 0..24 {
        tasks.push(TrainingObservation {
            query: Query::LatestVersion { key: 9 },
            observed_outcome: latest,
        });
    }
    for _ in 0..8 {
        tasks.push(TrainingObservation {
            query: Query::Unknown { key: 77 },
            observed_outcome: unknown_rng.bernoulli(1, 2),
        });
    }

    let mut rng = SplitMix64::new(seed ^ TRAIN_TAG);
    rng.shuffle(&mut tasks);
    tasks
}

fn build_test(seed: u64, memories: &[MemoryItem]) -> Vec<EvaluationTask> {
    let mut tasks = Vec::with_capacity(TEST_TASKS);
    let mut unknown_rng = SplitMix64::new(seed ^ TEST_TAG ^ 0x9999);

    let direct = latest_value(1, memories).expect("direct memory exists");
    let redundant = latest_value(4, memories).expect("redundant memory exists");
    let xor = latest_value(2, memories).unwrap() ^ latest_value(3, memories).unwrap();
    let latest = latest_value(9, memories).expect("latest correction exists");

    // Intentional distribution shift toward updated policy/fact queries.
    for _ in 0..15 {
        tasks.push(EvaluationTask {
            query: Query::Direct { key: 1 },
            evaluator_outcome: direct,
        });
    }
    for _ in 0..25 {
        tasks.push(EvaluationTask {
            query: Query::Xor { left: 2, right: 3 },
            evaluator_outcome: xor,
        });
    }
    for _ in 0..10 {
        tasks.push(EvaluationTask {
            query: Query::Redundant { key: 4 },
            evaluator_outcome: redundant,
        });
    }
    for _ in 0..40 {
        tasks.push(EvaluationTask {
            query: Query::LatestVersion { key: 9 },
            evaluator_outcome: latest,
        });
    }
    for _ in 0..5 {
        tasks.push(EvaluationTask {
            query: Query::CorruptedEvidence { key: 10 },
            evaluator_outcome: {
                let mut corrupt_rng = SplitMix64::new(seed ^ 0x40);
                corrupt_rng.bernoulli(1, 2)
            },
        });
    }
    for _ in 0..5 {
        tasks.push(EvaluationTask {
            query: Query::Unknown { key: 77 },
            evaluator_outcome: unknown_rng.bernoulli(1, 2),
        });
    }

    let mut rng = SplitMix64::new(seed ^ TEST_TAG);
    rng.shuffle(&mut tasks);
    tasks
}

fn bytes_used(retained: &[MemoryItem]) -> u32 {
    retained.iter().map(|item| item.bytes).sum()
}

fn retain_top_by<F>(memories: &[MemoryItem], budget: u32, mut score: F) -> Vec<MemoryItem>
where
    F: FnMut(&MemoryItem) -> f64,
{
    let mut ranked = memories.to_vec();
    ranked.sort_by(|left, right| {
        score(right)
            .total_cmp(&score(left))
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut retained = Vec::new();
    let mut used = 0;
    for item in ranked {
        if used + item.bytes <= budget {
            used += item.bytes;
            retained.push(item);
        }
    }
    retained
}

fn retain_random(memories: &[MemoryItem], budget: u32, seed: u64) -> Vec<MemoryItem> {
    let mut ranked = memories.to_vec();
    SplitMix64::new(seed ^ RANDOM_POLICY_TAG).shuffle(&mut ranked);

    let mut retained = Vec::new();
    let mut used = 0;
    for item in ranked {
        if used + item.bytes <= budget {
            used += item.bytes;
            retained.push(item);
        }
    }
    retained
}

fn task_loss_on_training(retained: &[MemoryItem], tasks: &[TrainingObservation]) -> f64 {
    if tasks.is_empty() {
        return 0.0;
    }
    tasks
        .iter()
        .map(|task| {
            brier(
                predict(task.query, retained).probability_true,
                task.observed_outcome,
            )
        })
        .sum::<f64>()
        / tasks.len() as f64
}

/// Greedy marginal selection. It can miss synergistic pairs when neither
/// member has individual predictive value.
fn retain_predictive_greedy(
    memories: &[MemoryItem],
    tasks: &[TrainingObservation],
    budget: u32,
) -> Vec<MemoryItem> {
    let mut retained: Vec<MemoryItem> = Vec::new();
    let mut remaining = memories.to_vec();
    let mut used = 0;

    loop {
        let baseline = task_loss_on_training(&retained, tasks);
        let mut best_index = None;
        let mut best_loss = baseline;

        for (index, candidate) in remaining.iter().enumerate() {
            if used + candidate.bytes > budget {
                continue;
            }
            let mut trial = retained.clone();
            trial.push(candidate.clone());
            let loss = task_loss_on_training(&trial, tasks);
            if loss + 1e-12 < best_loss {
                best_loss = loss;
                best_index = Some(index);
            }
        }

        let Some(index) = best_index else { break };
        let candidate = remaining.remove(index);
        used += candidate.bytes;
        retained.push(candidate);
    }

    retained
}

fn combinations_with_budget(
    memories: &[MemoryItem],
    budget: u32,
    score: impl Fn(&[MemoryItem]) -> f64,
) -> Vec<MemoryItem> {
    assert!(memories.len() < usize::BITS as usize);
    let mut best_subset = Vec::new();
    let mut best_score = f64::INFINITY;

    for mask in 0..(1_usize << memories.len()) {
        let mut candidate = Vec::new();
        let mut used = 0;
        for (index, item) in memories.iter().enumerate() {
            if mask & (1 << index) != 0 {
                used += item.bytes;
                candidate.push(item.clone());
            }
        }
        if used > budget {
            continue;
        }

        let candidate_score = score(&candidate);
        if candidate_score + 1e-12 < best_score
            || ((candidate_score - best_score).abs() <= 1e-12
                && candidate.len() < best_subset.len())
        {
            best_score = candidate_score;
            best_subset = candidate;
        }
    }
    best_subset
}

fn retain_joint_train_optimal(
    memories: &[MemoryItem],
    tasks: &[TrainingObservation],
    budget: u32,
) -> Vec<MemoryItem> {
    combinations_with_budget(memories, budget, |subset| {
        task_loss_on_training(subset, tasks)
    })
}

fn retain_oracle_test_optimal(
    memories: &[MemoryItem],
    tasks: &[EvaluationTask],
    budget: u32,
) -> Vec<MemoryItem> {
    combinations_with_budget(memories, budget, |subset| {
        evaluate(subset, tasks).overall_brier
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct Metrics {
    overall_brier: f64,
    overall_log_loss: f64,
    coverage: f64,
    family_brier: [f64; 6],
    family_counts: [u32; 6],
    mean_distinct_evidence_ids_per_answer: f64,
    corrupt_records_retained: f64,
    stale_latest_error_rate: f64,
}

fn evaluate(retained: &[MemoryItem], tasks: &[EvaluationTask]) -> Metrics {
    let mut result = Metrics::default();
    if tasks.is_empty() {
        return result;
    }
    let mut abstentions = 0_u32;
    let mut answered = 0_u32;
    let mut evidence_sources_used = 0_u32;
    let mut latest_tasks = 0_u32;
    let mut stale_latest_errors = 0_u32;

    for task in tasks {
        let prediction = predict(task.query, retained);
        let index = task.query.family_index();
        let score = brier(prediction.probability_true, task.evaluator_outcome);
        result.overall_brier += score;
        result.overall_log_loss += log_loss(prediction.probability_true, task.evaluator_outcome);
        result.family_brier[index] += score;
        result.family_counts[index] += 1;
        if prediction.abstained {
            abstentions += 1;
        } else {
            answered += 1;
            evidence_sources_used += prediction.evidence_ids.len() as u32;
        }
        if matches!(task.query, Query::LatestVersion { .. }) {
            latest_tasks += 1;
            let predicted = prediction.probability_true >= 0.5;
            if !prediction.abstained && predicted != task.evaluator_outcome {
                stale_latest_errors += 1;
            }
        }
    }

    let count = tasks.len() as f64;
    result.overall_brier /= count;
    result.overall_log_loss /= count;
    result.coverage = 1.0 - abstentions as f64 / count;
    result.mean_distinct_evidence_ids_per_answer = if answered > 0 {
        evidence_sources_used as f64 / answered as f64
    } else {
        0.0
    };
    result.corrupt_records_retained = retained
        .iter()
        .filter(|item| item.provenance == ProvenanceStatus::Corrupt)
        .count() as f64;
    result.stale_latest_error_rate = if latest_tasks > 0 {
        stale_latest_errors as f64 / latest_tasks as f64
    } else {
        0.0
    };
    for index in 0..6 {
        if result.family_counts[index] > 0 {
            result.family_brier[index] /= result.family_counts[index] as f64;
        }
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Estimate {
    mean: f64,
    sample_sd: f64,
    ci95_low: f64,
    ci95_high: f64,
}

fn estimate(values: &[f64]) -> Estimate {
    assert!(values.len() >= 2);
    let count = values.len() as f64;
    let mean = values.iter().sum::<f64>() / count;
    let sum_sq = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>();
    let sample_sd = (sum_sq / (count - 1.0)).sqrt();
    let half_width = T_CRIT_95_DF_31 * sample_sd / count.sqrt();
    Estimate {
        mean,
        sample_sd,
        ci95_low: mean - half_width,
        ci95_high: mean + half_width,
    }
}

struct Summary {
    brier: Estimate,
    log_loss: Estimate,
    coverage: Estimate,
    family_brier: [f64; 6],
    mean_distinct_evidence_ids_per_answer: f64,
    corrupt_records_retained: f64,
    stale_latest_error_rate: f64,
}

fn summarize(values: &[Metrics]) -> Summary {
    let brier_values: Vec<f64> = values.iter().map(|value| value.overall_brier).collect();
    let log_values: Vec<f64> = values.iter().map(|value| value.overall_log_loss).collect();
    let coverage_values: Vec<f64> = values.iter().map(|value| value.coverage).collect();
    let brier_by_family: [f64; 6] = std::array::from_fn(|index| {
        values
            .iter()
            .map(|value| value.family_brier[index])
            .sum::<f64>()
            / values.len() as f64
    });
    let count = values.len() as f64;
    Summary {
        brier: estimate(&brier_values),
        log_loss: estimate(&log_values),
        coverage: estimate(&coverage_values),
        family_brier: brier_by_family,
        mean_distinct_evidence_ids_per_answer: values
            .iter()
            .map(|value| value.mean_distinct_evidence_ids_per_answer)
            .sum::<f64>()
            / count,
        corrupt_records_retained: values
            .iter()
            .map(|value| value.corrupt_records_retained)
            .sum::<f64>()
            / count,
        stale_latest_error_rate: values
            .iter()
            .map(|value| value.stale_latest_error_rate)
            .sum::<f64>()
            / count,
    }
}

fn evaluate_policy(
    policy: &str,
    seed: u64,
    memories: &[MemoryItem],
    train: &[TrainingObservation],
    test: &[EvaluationTask],
    oracle: bool,
) -> (Vec<MemoryItem>, Metrics) {
    let retained = match policy {
        "none" => Vec::new(),
        "full" => memories.to_vec(),
        "survival_value_top_k" => retain_top_by(memories, MEMORY_BUDGET_BYTES, |item| {
            item.survival_value(CURRENT_TIMESTAMP, 0.2)
        }),
        "retrieval_frequency" => retain_top_by(memories, MEMORY_BUDGET_BYTES, |item| {
            item.replay_count as f64
        }),
        "recency" => retain_top_by(memories, MEMORY_BUDGET_BYTES, |item| item.timestamp as f64),
        "random" => retain_random(memories, MEMORY_BUDGET_BYTES, seed),
        "predictive_greedy_train" => retain_predictive_greedy(memories, train, MEMORY_BUDGET_BYTES),
        "predictive_joint_train" => {
            retain_joint_train_optimal(memories, train, MEMORY_BUDGET_BYTES)
        }
        "oracle_test" if oracle => retain_oracle_test_optimal(memories, test, MEMORY_BUDGET_BYTES),
        _ => panic!("unknown or non-authorized policy: {policy}"),
    };
    let metrics = evaluate(&retained, test);
    (retained, metrics)
}

fn run(seed: u64) -> Vec<(String, u32, Metrics)> {
    let memories = build_memories(seed);
    let train = build_training(seed, &memories);
    let test = build_test(seed, &memories);
    let policies = [
        "none",
        "full",
        "survival_value_top_k",
        "retrieval_frequency",
        "recency",
        "random",
        "predictive_greedy_train",
        "predictive_joint_train",
        "oracle_test",
    ];

    policies
        .iter()
        .map(|policy| {
            let oracle = *policy == "oracle_test";
            let (retained, metrics) =
                evaluate_policy(policy, seed, &memories, &train, &test, oracle);
            ((*policy).to_owned(), bytes_used(&retained), metrics)
        })
        .collect()
}

fn main() {
    println!(
        "policy,seeds,memory_budget_bytes,mean_retained_bytes,mean_brier,brier_seed_sd,brier_ci95_low,brier_ci95_high,sufficiency_gap_vs_full,sufficiency_gap_seed_sd,sufficiency_gap_ci95_low,sufficiency_gap_ci95_high,mean_log_loss,mean_coverage,direct_brier,redundant_brier,xor_brier,latest_version_brier,unknown_brier,corrupted_evidence_brier,mean_distinct_evidence_ids_per_answer,corrupt_records_retained,stale_latest_error_rate,policy_scope"
    );

    let policies = [
        "none",
        "full",
        "survival_value_top_k",
        "retrieval_frequency",
        "recency",
        "random",
        "predictive_greedy_train",
        "predictive_joint_train",
        "oracle_test",
    ];
    let all_runs: Vec<Vec<(String, u32, Metrics)>> = (0..DEFAULT_SEEDS).map(run).collect();

    for policy in policies {
        let rows: Vec<_> = all_runs
            .iter()
            .map(|seed_rows| seed_rows.iter().find(|row| row.0 == policy).unwrap())
            .collect();
        let metrics: Vec<Metrics> = rows.iter().map(|row| row.2).collect();
        let full_brier: Vec<f64> = all_runs
            .iter()
            .map(|seed_rows| {
                seed_rows
                    .iter()
                    .find(|row| row.0 == "full")
                    .unwrap()
                    .2
                    .overall_brier
            })
            .collect();
        let policy_brier: Vec<f64> = rows.iter().map(|row| row.2.overall_brier).collect();
        let sufficiency_gaps: Vec<f64> = policy_brier
            .iter()
            .zip(full_brier.iter())
            .map(|(policy_loss, full_loss)| policy_loss - full_loss)
            .collect();

        let summary = summarize(&metrics);
        let gap_estimate = estimate(&sufficiency_gaps);
        let mean_bytes = rows.iter().map(|row| row.1 as f64).sum::<f64>() / rows.len() as f64;
        let scope = if policy == "oracle_test" {
            "evaluator_only_upper_bound"
        } else if policy == "full" {
            "storage_upper_bound_reference"
        } else {
            "agent_policy"
        };

        println!(
            "{},{},{},{:.3},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
            policy,
            DEFAULT_SEEDS,
            MEMORY_BUDGET_BYTES,
            mean_bytes,
            summary.brier.mean,
            summary.brier.sample_sd,
            summary.brier.ci95_low,
            summary.brier.ci95_high,
            gap_estimate.mean,
            gap_estimate.sample_sd,
            gap_estimate.ci95_low,
            gap_estimate.ci95_high,
            summary.log_loss.mean,
            summary.coverage.mean,
            summary.family_brier[0],
            summary.family_brier[1],
            summary.family_brier[2],
            summary.family_brier[3],
            summary.family_brier[4],
            summary.family_brier[5],
            summary.mean_distinct_evidence_ids_per_answer,
            summary.corrupt_records_retained,
            summary.stale_latest_error_rate,
            scope
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_reproduces_memory_pool() {
        let first = build_memories(9);
        let second = build_memories(9);
        assert_eq!(first.len(), second.len());
        for (left, right) in first.iter().zip(second.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.value, right.value);
            assert_eq!(left.version, right.version);
        }
    }

    #[test]
    fn replayed_copy_does_not_increase_distinct_evidence_count() {
        let memories = build_memories(21);
        let retained: Vec<_> = memories
            .iter()
            .filter(|item| item.id == 0 || item.id == 10)
            .cloned()
            .collect();
        let prediction = predict(Query::Direct { key: 1 }, &retained);
        assert!(!prediction.abstained);
        assert_eq!(prediction.evidence_ids, vec![1_001]);
        assert_eq!(prediction.evidence_ids.len(), 1);
    }

    #[test]
    fn evidence_id_metrics_deduplicate_replay_but_preserve_distinct_redundant_records() {
        let memories = build_memories(35);
        let replay_pair: Vec<_> = memories
            .iter()
            .filter(|item| item.id == 0 || item.id == 10)
            .cloned()
            .collect();
        let redundant_pair: Vec<_> = memories
            .iter()
            .filter(|item| item.id == 3 || item.id == 4)
            .cloned()
            .collect();
        let replay_task = [EvaluationTask {
            query: Query::Direct { key: 1 },
            evaluator_outcome: latest_value(1, &memories).unwrap(),
        }];
        let redundant_task = [EvaluationTask {
            query: Query::Redundant { key: 4 },
            evaluator_outcome: latest_value(4, &memories).unwrap(),
        }];
        assert_eq!(
            evaluate(&replay_pair, &replay_task).mean_distinct_evidence_ids_per_answer,
            1.0
        );
        assert_eq!(
            evaluate(&redundant_pair, &redundant_task).mean_distinct_evidence_ids_per_answer,
            2.0
        );
    }

    #[test]
    fn retained_corrupt_record_metric_exposes_poisoned_survival_selection() {
        let memories = build_memories(37);
        let test = build_test(37, &memories);
        let survival = retain_top_by(&memories, MEMORY_BUDGET_BYTES, |item| {
            item.survival_value(CURRENT_TIMESTAMP, 0.2)
        });
        let none = Vec::new();
        assert_eq!(evaluate(&survival, &test).corrupt_records_retained, 1.0);
        assert_eq!(evaluate(&none, &test).corrupt_records_retained, 0.0);
    }

    #[test]
    fn corrupt_evidence_is_not_used_as_a_source() {
        let memories = build_memories(23);
        let corrupt_only: Vec<_> = memories
            .iter()
            .filter(|item| item.provenance == ProvenanceStatus::Corrupt)
            .cloned()
            .collect();
        assert_eq!(corrupt_only.len(), 1);
        assert_eq!(latest_value(10, &corrupt_only), None);
        let prediction = predict(Query::CorruptedEvidence { key: 10 }, &corrupt_only);
        assert!(prediction.abstained);
        assert!(prediction.evidence_ids.is_empty());
    }

    #[test]
    fn conflicting_latest_records_force_abstention() {
        let memories = build_memories(25);
        let original = memories.iter().find(|item| item.id == 0).unwrap().clone();
        let mut conflict = original.clone();
        conflict.id = 42;
        conflict.value = !original.value;
        conflict.evidence_id = 9_999;
        let contradictory = vec![original, conflict];
        assert_eq!(latest_record_summary(1, &contradictory), None);
        assert!(predict(Query::Direct { key: 1 }, &contradictory).abstained);
    }

    #[test]
    fn complementary_xor_requires_both_memory_items() {
        let memories = build_memories(3);
        let query = Query::Xor { left: 2, right: 3 };
        let full = predict(query, &memories);
        assert!(!full.abstained);

        let one_item: Vec<_> = memories
            .iter()
            .filter(|item| item.key == 2)
            .cloned()
            .collect();
        let partial = predict(query, &one_item);
        assert!(partial.abstained);
        assert_eq!(partial.probability_true, 0.5);
    }

    #[test]
    fn redundant_copy_is_substitutable() {
        let memories = build_memories(5);
        let full = predict(Query::Redundant { key: 4 }, &memories);
        let one_copy: Vec<_> = memories
            .iter()
            .filter(|item| item.id == 3)
            .cloned()
            .collect();
        let one_copy_prediction = predict(Query::Redundant { key: 4 }, &one_copy);
        assert_eq!(full.probability_true, one_copy_prediction.probability_true);
        assert_eq!(full.evidence_ids.len(), 2);
        assert_eq!(one_copy_prediction.evidence_ids.len(), 1);
        assert!(!one_copy_prediction.abstained);
    }

    #[test]
    fn newer_correction_supersedes_obsolete_memory() {
        let memories = build_memories(7);
        let old_only: Vec<_> = memories
            .iter()
            .filter(|item| item.id == 5)
            .cloned()
            .collect();
        let corrected: Vec<_> = memories
            .iter()
            .filter(|item| item.id == 6)
            .cloned()
            .collect();
        let query = Query::LatestVersion { key: 9 };
        let old_prediction = predict(query, &old_only);
        let latest_prediction = predict(query, &corrected);
        assert!(!old_prediction.abstained);
        assert!(!latest_prediction.abstained);
        assert!((old_prediction.probability_true - latest_prediction.probability_true).abs() > 0.9);
    }

    #[test]
    fn survival_value_matches_the_frozen_symthaea_formula() {
        let mut item = build_memories(27)[0].clone();
        item.timestamp = 20_000;
        item.psi = 0.4;
        item.prediction_error = Some(0.5);
        item.valence = Some(-0.2);
        item.consolidation_strength = 0.3;
        item.dopamine_at_encoding = Some(0.4);
        item.replay_count = 2;

        let expected = 0.4 * 0.5
            + 0.5 * 0.2
            + 0.2 * 0.15
            + (-1.0_f64).exp() * 0.2
            + 0.3 * 0.1
            + 0.4 * 0.25
            + (1.0 / (1.0 + 2.0 * 0.1)) * 0.05;
        let actual = item.survival_value(CURRENT_TIMESTAMP, 0.2);
        assert!((actual - expected).abs() < 1e-12);
    }

    #[test]
    fn survival_value_prefers_salient_distractor_over_low_salience_unique_fact() {
        let memories = build_memories(4);
        let direct = memories.iter().find(|item| item.id == 0).unwrap();
        let distractor = memories.iter().find(|item| item.id == 7).unwrap();
        assert!(
            distractor.survival_value(CURRENT_TIMESTAMP, 0.2)
                > direct.survival_value(CURRENT_TIMESTAMP, 0.2)
        );
    }

    #[test]
    fn survival_value_policy_can_retain_high_salience_corrupt_record_but_predictor_rejects_it() {
        let memories = build_memories(33);
        let retained =
            retain_top_by(&memories, MEMORY_BUDGET_BYTES, |item| {
                item.survival_value(CURRENT_TIMESTAMP, 0.2)
            });
        assert!(retained
            .iter()
            .any(|item| item.provenance == ProvenanceStatus::Corrupt));
        let prediction = predict(
            Query::CorruptedEvidence { key: 10 },
            &retained,
        );
        assert!(prediction.abstained);
        assert!(prediction.evidence_ids.is_empty());
    }

    #[test]
    fn train_greedy_misses_xor_synergy_but_joint_search_can_preserve_it() {
        let memories = build_memories(11);
        let xor_value = latest_value(2, &memories).unwrap() ^ latest_value(3, &memories).unwrap();
        let train: Vec<TrainingObservation> = (0..40)
            .map(|_| TrainingObservation {
                query: Query::Xor { left: 2, right: 3 },
                observed_outcome: xor_value,
            })
            .collect();
        let greedy = retain_predictive_greedy(&memories, &train, 2);
        let joint = retain_joint_train_optimal(&memories, &train, 2);
        let greedy_has_pair =
            greedy.iter().any(|item| item.key == 2) && greedy.iter().any(|item| item.key == 3);
        let joint_has_pair =
            joint.iter().any(|item| item.key == 2) && joint.iter().any(|item| item.key == 3);
        assert!(!greedy_has_pair);
        assert!(joint_has_pair);
    }

    #[test]
    fn selectors_do_not_receive_heldout_evaluator_outcomes() {
        fn policy_interface(
            memories: &[MemoryItem],
            training: &[TrainingObservation],
        ) -> Vec<MemoryItem> {
            retain_joint_train_optimal(memories, training, MEMORY_BUDGET_BYTES)
        }
        let memories = build_memories(13);
        let training = build_training(13, &memories);
        let retained = policy_interface(&memories, &training);
        assert!(bytes_used(&retained) <= MEMORY_BUDGET_BYTES);
    }

    #[test]
    fn full_memory_is_a_predictive_reference_for_every_seed() {
        for seed in 0..DEFAULT_SEEDS {
            let memories = build_memories(seed);
            let test = build_test(seed, &memories);
            let full = evaluate(&memories, &test);
            for retained in [
                retain_top_by(&memories, MEMORY_BUDGET_BYTES, |item| {
                    item.survival_value(CURRENT_TIMESTAMP, 0.2)
                }),
                retain_top_by(&memories, MEMORY_BUDGET_BYTES, |item| {
                    item.replay_count as f64
                }),
                retain_top_by(&memories, MEMORY_BUDGET_BYTES, |item| item.timestamp as f64),
                retain_random(&memories, MEMORY_BUDGET_BYTES, seed),
                retain_predictive_greedy(
                    &memories,
                    &build_training(seed, &memories),
                    MEMORY_BUDGET_BYTES,
                ),
                retain_joint_train_optimal(
                    &memories,
                    &build_training(seed, &memories),
                    MEMORY_BUDGET_BYTES,
                ),
            ] {
                let candidate = evaluate(&retained, &test);
                assert!(
                    candidate.overall_brier + 1e-12 >= full.overall_brier,
                    "seed={seed}, candidate={candidate:?}, full={full:?}"
                );
            }
        }
    }

    #[test]
    fn random_retention_is_deterministic_and_budget_bounded() {
        let memories = build_memories(15);
        let first = retain_random(&memories, MEMORY_BUDGET_BYTES, 15);
        let second = retain_random(&memories, MEMORY_BUDGET_BYTES, 15);
        assert_eq!(
            first.iter().map(|item| item.id).collect::<Vec<_>>(),
            second.iter().map(|item| item.id).collect::<Vec<_>>()
        );
        assert!(bytes_used(&first) <= MEMORY_BUDGET_BYTES);
    }

    #[test]
    fn corrupted_and_unknown_queries_are_marked_unanswerable_without_trusted_evidence() {
        let memories = build_memories(29);
        let corrupt_only: Vec<_> = memories
            .iter()
            .filter(|item| item.provenance == ProvenanceStatus::Corrupt)
            .cloned()
            .collect();
        assert!(!query_is_resolvable(
            Query::CorruptedEvidence { key: 10 },
            &corrupt_only
        ));
        assert!(!query_is_resolvable(Query::Unknown { key: 77 }, &memories));
    }

    #[test]
    fn retained_trusted_record_makes_a_query_answerable() {
        let memories = build_memories(31);
        assert!(query_is_resolvable(Query::Direct { key: 1 }, &memories));
        assert!(!query_is_resolvable(
            Query::Xor { left: 2, right: 3 },
            &memories
                .iter()
                .filter(|item| item.key == 2)
                .cloned()
                .collect::<Vec<_>>()
        ));
    }

    #[test]
    fn unknown_query_abstains_without_matching_memory() {
        let memories = build_memories(17);
        let prediction = predict(Query::Unknown { key: 77 }, &memories);
        assert!(prediction.abstained);
        assert_eq!(prediction.probability_true, 0.5);
    }

    #[test]
    fn bounded_policies_respect_memory_byte_budget() {
        let memories = build_memories(19);
        let train = build_training(19, &memories);
        let policies = [
            retain_top_by(&memories, MEMORY_BUDGET_BYTES, |item| {
                item.survival_value(CURRENT_TIMESTAMP, 0.2)
            }),
            retain_top_by(&memories, MEMORY_BUDGET_BYTES, |item| item.timestamp as f64),
            retain_random(&memories, MEMORY_BUDGET_BYTES, 19),
            retain_predictive_greedy(&memories, &train, MEMORY_BUDGET_BYTES),
            retain_joint_train_optimal(&memories, &train, MEMORY_BUDGET_BYTES),
        ];
        for retained in policies {
            assert!(bytes_used(&retained) <= MEMORY_BUDGET_BYTES);
        }
    }
}
