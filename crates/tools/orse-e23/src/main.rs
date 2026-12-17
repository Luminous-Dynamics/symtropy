//! ORSE E23: task-conditioned predictive-state compilation.
//!
//! Standalone deterministic evaluator. The compiler receives only observable
//! event history and a declared query contract. Held-out world outcomes are
//! constructed separately and are passed only to the evaluator.

use std::collections::BTreeMap;

const SEEDS: u64 = 32;
const EVENT_COUNT: usize = 64;
const TEST_COUNT: usize = 128;
const DECISION_COUNT: usize = 64;
const EVENT_BYTES: usize = 12;
const EPSILON: f64 = 0.02;
const BUDGETS: [usize; 5] = [64, 128, 256, 512, 1024];
const TEST_TAG: u64 = 0x20;
const WORLD_TAG: u64 = 0x01;
const TRAIN_TAG: u64 = 0x10;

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

    fn choose(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper
    }

    fn bernoulli(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }

    fn shuffle<T>(&mut self, values: &mut [T]) {
        for index in (1..values.len()).rev() {
            values.swap(index, self.choose(index + 1));
        }
    }
}

#[derive(Clone, Debug)]
struct Event {
    sequence: u16,
    component: u8,
    value: bool,
    version: u8,
    salience: u8,
    trusted: bool,
    evidence_id: u32,
}

impl Event {
    /// Canonical fixed-width v0.1 encoding: sequence, component, value,
    /// version, salience, trust flag, evidence id, reserved byte.
    fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(EVENT_BYTES);
        bytes.extend_from_slice(&self.sequence.to_le_bytes());
        bytes.push(self.component);
        bytes.push(u8::from(self.value));
        bytes.push(self.version);
        bytes.push(self.salience);
        bytes.push(u8::from(self.trusted));
        bytes.extend_from_slice(&self.evidence_id.to_le_bytes());
        bytes.push(0); // reserved for schema-compatible extension
        bytes
    }

    fn encoded_bytes(&self) -> usize {
        self.encode().len()
    }
}

fn build_history(seed: u64) -> (Vec<Event>, GroundTruth) {
    let mut rng = SplitMix64::new(seed ^ WORLD_TAG);
    let mut history = Vec::with_capacity(EVENT_COUNT);
    let mut current = [false; 5];
    let mut versions = [1_u8; 5];

    for component in 0..5 {
        current[component] = rng.bernoulli();
        let evidence_id = 10_000 + seed as u32 * 100 + component as u32;
        history.push(Event {
            sequence: component as u16,
            component: component as u8,
            value: current[component],
            version: 1,
            salience: 1 + rng.choose(10) as u8,
            trusted: true,
            evidence_id,
        });
    }

    for sequence in 5..EVENT_COUNT {
        if sequence % 11 == 0 {
            // A replay has the same evidence identity and does not alter the world.
            let source = history
                .iter()
                .rev()
                .find(|event| event.trusted)
                .expect("initial trusted events exist")
                .clone();
            history.push(Event {
                sequence: sequence as u16,
                salience: 1 + rng.choose(10) as u8,
                ..source
            });
            continue;
        }

        let component = rng.choose(5);
        versions[component] = versions[component].saturating_add(1);
        current[component] ^= rng.bernoulli();

        // The latent environment changes even when its emitted evidence is
        // corrupted. That distinction creates a real hidden-state failure case.
        let trusted = sequence % 13 != 0;
        let evidence_id = 20_000 + seed as u32 * 100 + sequence as u32;
        history.push(Event {
            sequence: sequence as u16,
            component: component as u8,
            value: if trusted {
                current[component]
            } else {
                !current[component]
            },
            version: versions[component],
            salience: if sequence % 7 == 0 {
                240
            } else {
                1 + rng.choose(10) as u8
            },
            trusted,
            evidence_id,
        });
    }

    (history, GroundTruth { values: current })
}

#[derive(Clone, Debug)]
struct GroundTruth {
    values: [bool; 5],
}

impl GroundTruth {
    fn encode(&self) -> Vec<u8> {
        self.values.iter().map(|value| u8::from(*value)).collect()
    }

    fn encoded_bytes(&self) -> usize {
        self.encode().len()
    }
}

#[derive(Clone, Debug, Default)]
struct Cell {
    value: Option<bool>,
    version: u8,
    sequence: u16,
    evidence_ids: Vec<u32>,
    conflict: bool,
}

#[derive(Clone, Debug)]
struct PredictiveState {
    cells: [Cell; 5],
}

impl PredictiveState {
    fn empty() -> Self {
        Self {
            cells: std::array::from_fn(|_| Cell::default()),
        }
    }

    fn apply(&mut self, event: &Event) {
        if !event.trusted {
            return;
        }
        let cell = &mut self.cells[event.component as usize];
        if event.version > cell.version {
            cell.value = Some(event.value);
            cell.version = event.version;
            cell.sequence = event.sequence;
            cell.evidence_ids.clear();
            cell.evidence_ids.push(event.evidence_id);
            cell.conflict = false;
        } else if event.version == cell.version {
            if cell.value != Some(event.value) {
                cell.conflict = true;
            }
            if !cell.evidence_ids.contains(&event.evidence_id) {
                cell.evidence_ids.push(event.evidence_id);
            }
        }
    }

    fn from_history(history: &[Event]) -> Self {
        let mut state = Self::empty();
        for event in history {
            state.apply(event);
        }
        state
    }

    /// Canonical state encoding counts presence/value, version, sequence,
    /// conflict status, pointer count and every evidence pointer.
    fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1_u16.to_le_bytes()); // schema version
        for cell in &self.cells {
            bytes.push(u8::from(cell.value.is_some()));
            bytes.push(u8::from(cell.value.unwrap_or(false)));
            bytes.push(cell.version);
            bytes.extend_from_slice(&cell.sequence.to_le_bytes());
            bytes.push(u8::from(cell.conflict));
            let pointer_count =
                u16::try_from(cell.evidence_ids.len()).expect("E23 cell pointer count fits u16");
            bytes.extend_from_slice(&pointer_count.to_le_bytes());
            for evidence_id in &cell.evidence_ids {
                bytes.extend_from_slice(&evidence_id.to_le_bytes());
            }
        }
        bytes
    }

    fn encoded_bytes(&self) -> usize {
        self.encode().len()
    }

    fn encode_without_evidence(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        for cell in &self.cells {
            bytes.push(u8::from(cell.value.is_some()));
            bytes.push(u8::from(cell.value.unwrap_or(false)));
            bytes.push(cell.version);
            bytes.extend_from_slice(&cell.sequence.to_le_bytes());
            bytes.push(u8::from(cell.conflict));
        }
        bytes
    }

    fn without_evidence(&self) -> Self {
        let mut state = self.clone();
        for cell in &mut state.cells {
            cell.evidence_ids.clear();
        }
        state
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Query {
    mask: u8,
    action: u8,
    horizon: u8,
}

#[derive(Clone, Debug)]
struct Prediction {
    probability_true: f64,
    abstained: bool,
    evidence_ids: Vec<u32>,
}

impl Prediction {
    fn abstain() -> Self {
        Self {
            probability_true: 0.5,
            abstained: true,
            evidence_ids: Vec::new(),
        }
    }

    fn answer(value: bool, evidence_ids: Vec<u32>) -> Self {
        Self {
            probability_true: if value { 1.0 - EPSILON } else { EPSILON },
            abstained: false,
            evidence_ids,
        }
    }
}

fn collect_evidence(state: &PredictiveState, mask: u8, need_regime: bool) -> Option<Vec<u32>> {
    let mut ids = Vec::new();
    for bit in 0..4 {
        if mask & (1 << bit) == 0 {
            continue;
        }
        let cell = &state.cells[bit];
        if cell.value.is_none() || cell.conflict {
            return None;
        }
        ids.extend(cell.evidence_ids.iter().copied());
    }

    if need_regime {
        let regime = &state.cells[4];
        if regime.value.is_none() || regime.conflict {
            return None;
        }
        ids.extend(regime.evidence_ids.iter().copied());
    }

    ids.sort_unstable();
    ids.dedup();
    Some(ids)
}

fn predict_state(state: &PredictiveState, query: Query) -> Prediction {
    let need_regime = matches!(query.action, 2 | 3);
    let regime = if need_regime {
        let cell = &state.cells[4];
        if cell.value.is_none() || cell.conflict {
            return Prediction::abstain();
        }
        cell.value.unwrap_or(false)
    } else {
        false
    };

    // A regime-true action-3 swap makes either x0 or x1 depend on both.
    let mut dependency_mask = query.mask;
    if query.action == 3 && regime && query.mask & 0b0011 != 0 {
        dependency_mask |= 0b0011;
    }
    let Some(evidence_ids) = collect_evidence(state, dependency_mask, need_regime) else {
        return Prediction::abstain();
    };

    let mut bits = [false; 4];
    for bit in 0..4 {
        if dependency_mask & (1 << bit) != 0 {
            let Some(value) = state.cells[bit].value else {
                return Prediction::abstain();
            };
            bits[bit] = value;
        }
    }

    for _ in 0..query.horizon {
        match query.action {
            0 => {}
            1 => bits[0] = !bits[0],
            2 => {
                if regime {
                    bits[1] = !bits[1];
                } else {
                    bits[2] = !bits[2];
                }
            }
            3 => {
                if regime {
                    bits.swap(0, 1);
                } else {
                    bits[3] = !bits[3];
                }
            }
            _ => return Prediction::abstain(),
        }
    }

    let mut parity = false;
    for bit in 0..4 {
        if query.mask & (1 << bit) != 0 {
            parity ^= bits[bit];
        }
    }
    Prediction::answer(parity, evidence_ids)
}

fn predict_static_map(state: &PredictiveState, query: Query) -> Prediction {
    // Latest-value semantic map knows the current atomic values but does not
    // encode action-conditioned transition dynamics or delayed effects.
    predict_state(
        state,
        Query {
            action: 0,
            horizon: 0,
            ..query
        },
    )
}

/// A deliberately narrow, predeclared cache of predictive test answers.
/// It is PSR-inspired only in the broad sense of predicting tests; this is a fixed answer cache, but is not a learned or general predictive-state representation.
fn build_declared_test_basis() -> Vec<Query> {
    let mut queries = Vec::new();
    for mask in [1_u8, 2, 4, 8] {
        for action in [0_u8, 1] {
            for horizon in [1_u8, 2] {
                queries.push(Query {
                    mask,
                    action,
                    horizon,
                });
            }
        }
    }
    queries
}

fn compile_fixed_test_cache(
    state: &PredictiveState,
    basis: &[Query],
) -> BTreeMap<Query, Prediction> {
    basis
        .iter()
        .map(|query| (*query, predict_state(state, *query)))
        .collect()
}

fn encode_fixed_test_cache(cache: &BTreeMap<Query, Prediction>) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    for (query, prediction) in cache {
        bytes.push(query.mask);
        bytes.push(query.action);
        bytes.push(query.horizon);
        bytes.extend_from_slice(&prediction.probability_true.to_le_bytes());
        bytes.push(u8::from(prediction.abstained));
        let pointer_count = u16::try_from(prediction.evidence_ids.len())
            .expect("fixed-cache pointer count fits u16");
        bytes.extend_from_slice(&pointer_count.to_le_bytes());
        for evidence_id in &prediction.evidence_ids {
            bytes.extend_from_slice(&evidence_id.to_le_bytes());
        }
    }
    bytes
}

fn fixed_test_cache_bytes(cache: &BTreeMap<Query, Prediction>) -> usize {
    encode_fixed_test_cache(cache).len()
}

fn build_test_queries(seed: u64) -> Vec<Query> {
    let mut rng = SplitMix64::new(seed ^ TEST_TAG);
    let masks = [1_u8, 2, 3, 4, 5, 6, 8, 9, 10, 12, 15];
    let actions = [0_u8, 1, 2, 3];
    let horizons = [1_u8, 2, 4, 8];
    let mut tasks = Vec::with_capacity(TEST_COUNT);

    for _ in 0..TEST_COUNT {
        tasks.push(Query {
            mask: masks[rng.choose(masks.len())],
            action: actions[rng.choose(actions.len())],
            horizon: horizons[rng.choose(horizons.len())],
        });
    }
    rng.shuffle(&mut tasks);
    tasks
}

#[derive(Clone, Copy, Debug)]
struct DecisionTask {
    mask: u8,
    horizon: u8,
    action_a: u8,
    action_b: u8,
}

fn build_decision_tasks(seed: u64) -> Vec<DecisionTask> {
    let mut rng = SplitMix64::new(seed ^ TRAIN_TAG ^ 0xA5A5);
    let masks = [1_u8, 2, 3, 4, 5, 6, 8, 9, 10, 12, 15];
    let horizons = [1_u8, 2, 4, 8];
    let mut tasks = Vec::with_capacity(DECISION_COUNT);
    for _ in 0..DECISION_COUNT {
        tasks.push(DecisionTask {
            mask: masks[rng.choose(masks.len())],
            horizon: horizons[rng.choose(horizons.len())],
            action_a: 0,
            action_b: 2,
        });
    }
    tasks
}

fn simulate_values(mut bits: [bool; 4], regime: bool, query: Query) -> bool {
    for _ in 0..query.horizon {
        match query.action {
            0 => {}
            1 => bits[0] = !bits[0],
            2 => {
                if regime {
                    bits[1] = !bits[1];
                } else {
                    bits[2] = !bits[2];
                }
            }
            3 => {
                if regime {
                    bits.swap(0, 1);
                } else {
                    bits[3] = !bits[3];
                }
            }
            _ => {}
        }
    }

    let mut parity = false;
    for bit in 0..4 {
        if query.mask & (1 << bit) != 0 {
            parity ^= bits[bit];
        }
    }
    parity
}

fn predict_oracle(state: &GroundTruth, query: Query) -> Prediction {
    let bits = [
        state.values[0],
        state.values[1],
        state.values[2],
        state.values[3],
    ];
    Prediction::answer(simulate_values(bits, state.values[4], query), Vec::new())
}

fn outcome(state: &GroundTruth, query: Query) -> bool {
    predict_oracle(state, query).probability_true >= 0.5
}

#[derive(Clone, Debug)]
enum Model {
    None,
    FullHistory(Vec<Event>),
    EventSubset(Vec<Event>),
    SemanticMap(PredictiveState),
    FixedTestCache(BTreeMap<Query, Prediction>),
    PredictiveState(PredictiveState),
    EvidenceFree(PredictiveState),
    Oracle(GroundTruth),
}

impl Model {
    fn predict(&self, query: Query) -> Prediction {
        match self {
            Self::None => Prediction::abstain(),
            Self::FullHistory(history) => {
                predict_state(&PredictiveState::from_history(history), query)
            }
            Self::EventSubset(events) => {
                predict_state(&PredictiveState::from_history(events), query)
            }
            Self::SemanticMap(state) => predict_static_map(state, query),
            Self::FixedTestCache(cache) => cache
                .get(&query)
                .cloned()
                .unwrap_or_else(Prediction::abstain),
            Self::PredictiveState(state) => predict_state(state, query),
            Self::Oracle(state) => predict_oracle(state, query),
            Self::EvidenceFree(state) => {
                let mut prediction = predict_state(state, query);
                prediction.evidence_ids.clear();
                prediction
            }
        }
    }

    fn encode(&self) -> Vec<u8> {
        match self {
            Self::None => Vec::new(),
            Self::FullHistory(history) | Self::EventSubset(history) => {
                let mut bytes =
                    Vec::with_capacity(2 + history.iter().map(Event::encoded_bytes).sum::<usize>());
                bytes.extend_from_slice(&1_u16.to_le_bytes());
                for event in history {
                    bytes.extend_from_slice(&event.encode());
                }
                bytes
            }
            Self::SemanticMap(state) | Self::PredictiveState(state) => state.encode(),
            Self::FixedTestCache(cache) => encode_fixed_test_cache(cache),
            Self::EvidenceFree(state) => state.encode_without_evidence(),
            Self::Oracle(state) => state.encode(),
        }
    }

    fn encoded_bytes(&self) -> usize {
        self.encode().len()
    }
}

fn build_models(
    history: &[Event],
    training_basis: &[Query],
    budget: usize,
) -> Vec<(&'static str, Model)> {
    let mut models = vec![
        ("none", Model::None),
        ("full_history", Model::FullHistory(history.to_vec())),
    ];

    let max_events = budget.saturating_sub(2) / EVENT_BYTES;
    let window_start = history.len().saturating_sub(max_events);
    models.push((
        "sliding_window",
        Model::EventSubset(history[window_start..].to_vec()),
    ));

    let mut salient = history.to_vec();
    salient.sort_by(|left, right| {
        right
            .salience
            .cmp(&left.salience)
            .then_with(|| right.sequence.cmp(&left.sequence))
    });
    salient.truncate(max_events.min(salient.len()));
    salient.sort_by_key(|event| event.sequence);
    models.push(("salience_only_top_k", Model::EventSubset(salient)));

    let compiled = PredictiveState::from_history(history);
    let semantic_map = Model::SemanticMap(compiled.clone());
    if semantic_map.encoded_bytes() <= budget {
        models.push(("latest_value_semantic_map", semantic_map));
    } else {
        models.push(("latest_value_semantic_map", Model::None));
    }

    let mut cache = compile_fixed_test_cache(&compiled, training_basis);
    while fixed_test_cache_bytes(&cache) > budget {
        let Some(last_key) = cache.keys().next_back().copied() else {
            break;
        };
        cache.remove(&last_key);
    }
    models.push(("fixed_tabular_test_cache", Model::FixedTestCache(cache)));

    let predictive_state = Model::PredictiveState(compiled.clone());
    if predictive_state.encoded_bytes() <= budget {
        models.push(("predictive_state_compiler", predictive_state));
    } else {
        models.push(("predictive_state_compiler", Model::None));
    }

    let evidence_free = Model::EvidenceFree(compiled.without_evidence());
    if evidence_free.encoded_bytes() <= budget {
        models.push(("evidence_free_summary", evidence_free));
    } else {
        models.push(("evidence_free_summary", Model::None));
    }

    models
}

#[derive(Clone, Copy, Debug, Default)]
struct Metrics {
    brier: f64,
    log_loss: f64,
    coverage: f64,
    divergence_from_full: f64,
    long_horizon_brier: f64,
    long_horizon_count: u32,
    action_shift_brier: f64,
    action_shift_count: u32,
    decision_regret: f64,
    mean_distinct_evidence_ids: f64,
    evidence_pointer_coverage: f64,
    query_count: u32,
}

fn evaluate_model(
    model: &Model,
    full_history: &Model,
    truth: &GroundTruth,
    queries: &[Query],
    decisions: &[DecisionTask],
) -> Metrics {
    let mut metrics = Metrics::default();
    let mut abstained = 0_u32;
    let mut distinct_ids = 0_u32;
    let mut pointer_answers = 0_u32;

    for query in queries {
        let prediction = model.predict(*query);
        let reference = full_history.predict(*query);
        let target = outcome(truth, *query);
        let target_f = if target { 1.0 } else { 0.0 };
        metrics.brier += (prediction.probability_true - target_f).powi(2);
        let p = prediction.probability_true.clamp(1e-15, 1.0 - 1e-15);
        metrics.log_loss += if target { -p.ln() } else { -(1.0 - p).ln() };
        metrics.divergence_from_full +=
            (prediction.probability_true - reference.probability_true).abs();
        if prediction.abstained {
            abstained += 1;
        } else {
            metrics.query_count += 1;
            distinct_ids += prediction.evidence_ids.len() as u32;
            if !prediction.evidence_ids.is_empty() {
                pointer_answers += 1;
            }
        }
        if query.horizon >= 4 {
            metrics.long_horizon_brier += (prediction.probability_true - target_f).powi(2);
            metrics.long_horizon_count += 1;
        }
        if query.action >= 2 {
            metrics.action_shift_brier += (prediction.probability_true - target_f).powi(2);
            metrics.action_shift_count += 1;
        }
    }

    let count = queries.len() as f64;
    metrics.brier /= count;
    metrics.log_loss /= count;
    metrics.coverage = 1.0 - abstained as f64 / count;
    metrics.divergence_from_full /= count;
    metrics.long_horizon_brier /= metrics.long_horizon_count.max(1) as f64;
    metrics.action_shift_brier /= metrics.action_shift_count.max(1) as f64;
    metrics.mean_distinct_evidence_ids = distinct_ids as f64 / metrics.query_count.max(1) as f64;
    metrics.evidence_pointer_coverage = pointer_answers as f64 / metrics.query_count.max(1) as f64;

    let mut regret = 0.0;
    for task in decisions {
        let query_a = Query {
            mask: task.mask,
            action: task.action_a,
            horizon: task.horizon,
        };
        let query_b = Query {
            mask: task.mask,
            action: task.action_b,
            horizon: task.horizon,
        };
        let prediction_a = model.predict(query_a);
        let prediction_b = model.predict(query_b);
        let choose_b = prediction_b.probability_true > prediction_a.probability_true;
        let actual_a = outcome(truth, query_a);
        let actual_b = outcome(truth, query_b);
        let chosen_reward = if choose_b { actual_b } else { actual_a };
        let best_reward = actual_a || actual_b;
        if best_reward && !chosen_reward {
            regret += 1.0;
        }
    }
    metrics.decision_regret = regret / decisions.len().max(1) as f64;
    metrics
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

fn sample_sd(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let avg = mean(values);
    let squares = values
        .iter()
        .map(|value| (value - avg).powi(2))
        .sum::<f64>();
    (squares / (values.len() - 1) as f64).sqrt()
}

fn model_update_interference(before: &Model, after: &Model) -> f64 {
    // Component 0 changes. These tests deliberately exclude component 0 and
    // use action 0/2, neither of which couples to component 0.
    let unrelated = [
        Query {
            mask: 2,
            action: 0,
            horizon: 1,
        },
        Query {
            mask: 4,
            action: 0,
            horizon: 2,
        },
        Query {
            mask: 8,
            action: 2,
            horizon: 4,
        },
        Query {
            mask: 12,
            action: 2,
            horizon: 8,
        },
    ];
    let changed = unrelated
        .iter()
        .filter(|query| {
            let left = before.predict(**query);
            let right = after.predict(**query);
            (left.probability_true - right.probability_true).abs() > 1e-12
                || left.abstained != right.abstained
        })
        .count();
    changed as f64 / unrelated.len() as f64
}

fn run() {
    println!(
        "policy,budget_bytes,seeds,mean_serialized_bytes,mean_brier,brier_seed_sd,mean_log_loss,mean_coverage,mean_full_history_divergence,long_horizon_brier,action_shift_brier,decision_regret,mean_distinct_evidence_ids,evidence_pointer_coverage,update_interference,policy_scope"
    );

    let training_basis = build_declared_test_basis();
    for budget in BUDGETS {
        let mut by_policy: BTreeMap<&'static str, Vec<Metrics>> = BTreeMap::new();
        let mut bytes_by_policy: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();
        let mut interference_by_policy: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();

        for seed in 0..SEEDS {
            let (history, truth) = build_history(seed);
            let queries = build_test_queries(seed);
            let decisions = build_decision_tasks(seed);
            let full_reference = Model::FullHistory(history.clone());

            let mut models = build_models(&history, &training_basis, budget);
            if truth.encoded_bytes() <= budget {
                models.push(("oracle_state", Model::Oracle(truth.clone())));
            } else {
                models.push(("oracle_state", Model::None));
            }

            let compiled_before = PredictiveState::from_history(&history);
            let mut updated_history = history.clone();
            updated_history.push(Event {
                sequence: history.len() as u16,
                component: 0,
                value: !compiled_before.cells[0].value.unwrap_or(false),
                version: compiled_before.cells[0].version.saturating_add(1),
                salience: 255,
                trusted: true,
                evidence_id: 90_000 + history.len() as u32,
            });
            let mut updated_truth = truth.clone();
            updated_truth.values[0] = !updated_truth.values[0];

            let mut updated_models = build_models(&updated_history, &training_basis, budget);
            if updated_truth.encoded_bytes() <= budget {
                updated_models.push(("oracle_state", Model::Oracle(updated_truth)));
            } else {
                updated_models.push(("oracle_state", Model::None));
            }

            for (name, model) in models {
                let metrics = evaluate_model(&model, &full_reference, &truth, &queries, &decisions);
                let updated = updated_models
                    .iter()
                    .find(|(candidate, _)| *candidate == name)
                    .map(|(_, model)| model)
                    .expect("paired updated model exists");
                let interference = model_update_interference(&model, updated);
                by_policy.entry(name).or_default().push(metrics);
                bytes_by_policy
                    .entry(name)
                    .or_default()
                    .push(model.encoded_bytes() as f64);
                interference_by_policy
                    .entry(name)
                    .or_default()
                    .push(interference);
            }
        }

        for (policy, values) in by_policy {
            let brier_values: Vec<f64> = values.iter().map(|m| m.brier).collect();
            let brier_sd = sample_sd(&brier_values);
            let avg = |f: fn(&Metrics) -> f64| mean(&values.iter().map(f).collect::<Vec<_>>());
            let scope = if policy == "full_history" {
                "storage_upper_bound_reference"
            } else if policy == "oracle_state" {
                "evaluator_only_upper_bound"
            } else {
                "agent_policy"
            };
            let byte_values = bytes_by_policy.get(policy).expect("policy byte rows");
            let interference_values = interference_by_policy
                .get(policy)
                .expect("policy interference rows");
            println!(
                "{policy},{budget},{SEEDS},{:.1},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{scope}",
                mean(byte_values),
                avg(|m| m.brier),
                brier_sd,
                avg(|m| m.log_loss),
                avg(|m| m.coverage),
                avg(|m| m.divergence_from_full),
                avg(|m| m.long_horizon_brier),
                avg(|m| m.action_shift_brier),
                avg(|m| m.decision_regret),
                avg(|m| m.mean_distinct_evidence_ids),
                avg(|m| m.evidence_pointer_coverage),
                mean(interference_values),
            );
        }
    }
}

fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_test_cache_contains_exactly_sixteen_declared_queries() {
        let basis = build_declared_test_basis();
        assert_eq!(basis.len(), 16);
        let unique: std::collections::BTreeSet<Query> = basis.iter().copied().collect();
        assert_eq!(unique.len(), 16);
        assert!(!basis.contains(&Query {
            mask: 3,
            action: 3,
            horizon: 8,
        }));
    }

    #[test]
    fn deterministic_history_reproduces_exactly() {
        let left = build_history(3).0;
        let right = build_history(3).0;
        assert_eq!(left.len(), right.len());
        for (a, b) in left.iter().zip(right.iter()) {
            assert_eq!(a.sequence, b.sequence);
            assert_eq!(a.component, b.component);
            assert_eq!(a.value, b.value);
            assert_eq!(a.evidence_id, b.evidence_id);
        }
    }

    #[test]
    fn predictive_state_compilation_matches_full_history_predictions() {
        let history = build_history(5).0;
        let state = PredictiveState::from_history(&history);
        let full = Model::FullHistory(history.clone());
        for query in build_test_queries(5) {
            let a = predict_state(&state, query);
            let b = full.predict(query);
            assert_eq!(a.probability_true, b.probability_true);
            assert_eq!(a.abstained, b.abstained);
            assert_eq!(a.evidence_ids, b.evidence_ids);
        }
    }

    #[test]
    fn untrusted_event_changes_evaluator_world_but_not_compiled_evidence_state() {
        let (history, truth_before) = build_history(23);
        let previous = truth_before.values[0];
        let mut modified = history.clone();
        modified.push(Event {
            sequence: 100,
            component: 0,
            value: !previous,
            version: 250,
            salience: 255,
            trusted: false,
            evidence_id: 999_001,
        });
        let mut truth_after = truth_before.clone();
        truth_after.values[0] = !previous;

        let compiled_before = PredictiveState::from_history(&history);
        let compiled_after = PredictiveState::from_history(&modified);
        assert_eq!(
            compiled_before.cells[0].value,
            compiled_after.cells[0].value
        );
        assert_ne!(truth_before.values[0], truth_after.values[0]);
    }

    #[test]
    fn fixed_test_cache_abstains_on_unseen_composed_action_and_horizon() {
        let history = build_history(7).0;
        let state = PredictiveState::from_history(&history);
        let basis = build_declared_test_basis();
        let cache = Model::FixedTestCache(compile_fixed_test_cache(&state, &basis));
        let unseen = Query {
            mask: 3,
            action: 3,
            horizon: 8,
        };
        assert!(cache.predict(unseen).abstained);
    }

    #[test]
    fn regime_dependent_swap_requires_both_source_pointers() {
        let mut state = PredictiveState::empty();
        for (component, value) in [(0, true), (1, false), (2, false), (3, false), (4, true)] {
            state.apply(&Event {
                sequence: component as u16,
                component,
                value,
                version: 1,
                salience: 1,
                trusted: true,
                evidence_id: 500 + component as u32,
            });
        }

        let prediction = predict_state(
            &state,
            Query {
                mask: 1,
                action: 3,
                horizon: 1,
            },
        );
        assert!(!prediction.abstained);
        assert!(prediction.evidence_ids.contains(&500));
        assert!(prediction.evidence_ids.contains(&501));

        state.cells[1].value = None;
        let missing_dependency = predict_state(
            &state,
            Query {
                mask: 1,
                action: 3,
                horizon: 1,
            },
        );
        assert!(missing_dependency.abstained);
    }

    #[test]
    fn latest_value_map_does_not_model_action_conditioned_transition() {
        let history = build_history(9).0;
        let state = PredictiveState::from_history(&history);
        let query = Query {
            mask: 1,
            action: 1,
            horizon: 1,
        };
        let static_prediction = predict_static_map(&state, query);
        let predictive = predict_state(&state, query);
        assert_ne!(
            static_prediction.probability_true,
            predictive.probability_true
        );
    }

    #[test]
    fn unrelated_component_update_does_not_interfere_with_other_predictions() {
        let history = build_history(11).0;
        let before_state = PredictiveState::from_history(&history);
        let before = Model::PredictiveState(before_state.clone());

        let mut updated_history = history.clone();
        updated_history.push(Event {
            sequence: history.len() as u16,
            component: 0,
            value: !before_state.cells[0].value.unwrap_or(false),
            version: before_state.cells[0].version.saturating_add(1),
            salience: 255,
            trusted: true,
            evidence_id: 90_011,
        });
        let after = Model::PredictiveState(PredictiveState::from_history(&updated_history));

        assert_eq!(model_update_interference(&before, &after), 0.0);
    }

    #[test]
    fn regime_update_changes_action_conditioned_prediction() {
        let mut state = PredictiveState::empty();
        for (component, value) in [(0, false), (1, false), (2, false), (3, false), (4, true)] {
            state.apply(&Event {
                sequence: component as u16,
                component,
                value,
                version: 1,
                salience: 1,
                trusted: true,
                evidence_id: 100 + component as u32,
            });
        }
        let query = Query {
            mask: 2,
            action: 2,
            horizon: 1,
        };
        let before = predict_state(&state, query);
        state.apply(&Event {
            sequence: 9,
            component: 4,
            value: false,
            version: 2,
            salience: 1,
            trusted: true,
            evidence_id: 999,
        });
        let after = predict_state(&state, query);
        assert_ne!(before.probability_true, after.probability_true);
    }

    #[test]
    fn conflicting_latest_version_forces_abstention() {
        let mut state = PredictiveState::empty();
        state.apply(&Event {
            sequence: 1,
            component: 0,
            value: true,
            version: 1,
            salience: 1,
            trusted: true,
            evidence_id: 1,
        });
        state.apply(&Event {
            sequence: 2,
            component: 0,
            value: false,
            version: 1,
            salience: 1,
            trusted: true,
            evidence_id: 2,
        });
        let prediction = predict_state(
            &state,
            Query {
                mask: 1,
                action: 0,
                horizon: 1,
            },
        );
        assert!(prediction.abstained);
    }

    #[test]
    fn replayed_evidence_id_is_deduplicated_in_prediction() {
        let history = build_history(13).0;
        let state = PredictiveState::from_history(&history);
        let query = Query {
            mask: 1,
            action: 0,
            horizon: 1,
        };
        let prediction = predict_state(&state, query);
        let unique: std::collections::BTreeSet<u32> =
            prediction.evidence_ids.iter().copied().collect();
        assert_eq!(unique.len(), prediction.evidence_ids.len());
    }

    #[test]
    fn compiler_interface_accepts_history_only_not_heldout_labels() {
        fn compile_only(history: &[Event]) -> PredictiveState {
            PredictiveState::from_history(history)
        }
        let history = build_history(17).0;
        let state = compile_only(&history);
        assert!(state.cells.iter().any(|cell| cell.value.is_some()));
    }

    #[test]
    fn event_encoding_is_fixed_width_and_serialized_size_is_actual() {
        let event = build_history(29).0.remove(0);
        assert_eq!(event.encode().len(), EVENT_BYTES);
        assert_eq!(event.encoded_bytes(), EVENT_BYTES);
    }

    #[test]
    fn evidence_free_summary_physically_drops_pointer_ids() {
        let history = build_history(41).0;
        let compiled = PredictiveState::from_history(&history);
        let stripped = compiled.without_evidence();

        assert!(
            compiled
                .cells
                .iter()
                .any(|cell| !cell.evidence_ids.is_empty())
        );
        assert!(
            stripped
                .cells
                .iter()
                .all(|cell| cell.evidence_ids.is_empty())
        );
        let compiled_values: [Option<bool>; 5] =
            std::array::from_fn(|index| compiled.cells[index].value);
        let stripped_values: [Option<bool>; 5] =
            std::array::from_fn(|index| stripped.cells[index].value);
        assert_eq!(compiled_values, stripped_values);
        assert!(stripped.encode_without_evidence().len() < compiled.encode().len());
        let evidence_free = Model::EvidenceFree(stripped);
        assert_eq!(evidence_free.encoded_bytes(), evidence_free.encode().len());
        let prediction = evidence_free.predict(Query {
            mask: 1,
            action: 0,
            horizon: 1,
        });
        assert!(!prediction.abstained);
        assert!(prediction.evidence_ids.is_empty());
    }

    #[test]
    fn model_byte_count_equals_canonical_payload_length() {
        let (history, truth) = build_history(31);
        let models = build_models(&history, &build_declared_test_basis(), 512);
        for (_, model) in models {
            assert_eq!(model.encoded_bytes(), model.encode().len());
        }
        assert_eq!(truth.encoded_bytes(), truth.encode().len());
    }

    #[test]
    fn every_bounded_policy_fits_actual_serialized_byte_budget() {
        let (history, truth) = build_history(37);
        for budget in BUDGETS {
            let mut models = build_models(&history, &build_declared_test_basis(), budget);
            if truth.encoded_bytes() <= budget {
                models.push(("oracle_state", Model::Oracle(truth.clone())));
            }
            for (name, model) in models {
                if name == "full_history" {
                    continue; // Explicit unbounded storage reference.
                }
                assert!(
                    model.encoded_bytes() <= budget,
                    "policy={name}, budget={budget}, bytes={}",
                    model.encoded_bytes()
                );
            }
        }
    }

    #[test]
    fn storage_budgets_are_respected_by_bounded_history_baselines() {
        let history = build_history(19).0;
        for budget in BUDGETS {
            let max_events = budget.saturating_sub(2) / EVENT_BYTES;
            let start = history.len().saturating_sub(max_events);
            let window = Model::EventSubset(history[start..].to_vec());
            assert!(window.encoded_bytes() <= budget);
        }
    }
}
