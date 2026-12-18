// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Set-valued information-state robust viability for GRO-Bench.
//!
//! The controller acts on a belief set of (model structure, latent state)
//! pairs. One action must preserve safety for every pair and disturbance,
//! and every possible next observation must lead to a viable posterior belief.
//! No probability distribution is assigned to model structures or observations.
//!
//! This finite synthetic kernel is a research prototype. It is not a POMDP
//! policy for a real infrastructure system, a safety certificate, or a source
//! of authority to execute physical interventions.

use super::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Formatter};

const EXPECTED_SCHEMA_VERSION: &str = "GRO-PARTIAL-OBSERVABILITY-VIABILITY-ORACLE-V0.1";
const EXPECTED_STATUS: &str = "synthetic_fixture";
const EXPECTED_CLAIM_CEILING: &str = "synthetic_contract_consistency";
const MAX_LATENT_MODEL_STATE_PAIRS: usize = 12;
const MAX_ACTIONS: usize = 32;
const MAX_DISTURBANCES_PER_MODEL: usize = 64;
const MAX_TOTAL_TRANSITIONS: usize = 100_000;
const MAX_OBSERVATION_MODES: usize = 8;
const MAX_OBSERVATION_TOKENS: usize = 256;
const MAX_OBSERVATIONS_PER_STATE: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformationStateError(String);

impl InformationStateError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl Display for InformationStateError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for InformationStateError {}

pub type InformationStateResult<T> = Result<T, InformationStateError>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Problem {
    schema_version: String,
    status: String,
    claim_ceiling: String,
    fixture_id: String,
    purpose: String,
    horizon_steps: usize,
    states: Vec<State>,
    actions: Vec<Action>,
    models: Vec<Model>,
    initial_latent_pairs: Vec<LatentPair>,
    observation_modes: Vec<String>,
    /// Shared meaning registry: observation IDs have one controller-visible
    /// interpretation across every model structure.
    observation_vocabulary: BTreeMap<String, String>,
    semantics: Semantics,
    limitations: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    state_id: String,
    inside_safe_set: bool,
    description: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    action_id: String,
    description: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LatentPair {
    model_id: String,
    state_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Model {
    model_id: String,
    description: String,
    disturbances: Vec<String>,
    transitions: Vec<Transition>,
    observation_profiles: Vec<ObservationProfile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Transition {
    state_id: String,
    action_id: String,
    disturbance_id: String,
    next_state_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservationProfile {
    observation_mode_id: String,
    state_observations: Vec<StateObservation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateObservation {
    state_id: String,
    observation_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Semantics {
    policy: String,
    belief_update: String,
    safety: String,
    probabilities: String,
    observations: String,
}

#[derive(Debug)]
struct ModelTables {
    disturbances: Vec<String>,
    transitions: Vec<usize>,
    observations_by_mode: Vec<Vec<Vec<String>>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct BeliefPairReceipt {
    pub model_id: String,
    pub state_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct InitialObservationBelief {
    pub observation_id: String,
    pub possible_latent_pairs: Vec<BeliefPairReceipt>,
    pub viable: bool,
    pub policy_action_for_belief: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BeliefPolicyRule {
    pub step: usize,
    pub observation_history_equivalence_class: Vec<BeliefPairReceipt>,
    pub selected_action_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ObservationModeResult {
    pub observation_mode_id: String,
    pub initial_observation_belief_count: usize,
    pub viable_initial_observation_beliefs: usize,
    pub all_initial_observation_beliefs_viable: bool,
    /// Count fraction only; no probabilities are assigned to observations.
    pub observation_support_coverage: f64,
    pub initial_observation_beliefs: Vec<InitialObservationBelief>,
    /// All viable belief masks in the finite universe at each step. This is
    /// not a count of reachable beliefs.
    pub viable_belief_count_by_step: Vec<usize>,
    /// Belief masks reachable from the initial observation partition under
    /// the selected non-anticipative policy at each step.
    pub reachable_belief_count_by_step: Vec<usize>,
    /// Complete reachable policy tree, including actions after later
    /// observations. Rules are keyed by time and observation-consistent
    /// latent-pair set, never by hidden model identity.
    pub reachable_policy_rules: Vec<BeliefPolicyRule>,
    /// Compatibility view of the policy actions at the initial observation.
    pub initial_policy_rules: Vec<BeliefPolicyRule>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct InformationStateViabilityReceipt {
    pub schema_version: String,
    pub evaluator: String,
    pub evaluator_version: String,
    pub fixture_id: String,
    pub input_sha256: String,
    pub status: String,
    pub claim_ceiling: String,
    pub horizon_steps: usize,
    pub model_count: usize,
    pub latent_state_count: usize,
    pub latent_model_state_pair_count: usize,
    pub action_count: usize,
    pub observation_mode_results: Vec<ObservationModeResult>,
    pub policy_scope: String,
    pub probabilities_used: bool,
    pub recommendation_authorized: bool,
    pub limitations: Vec<String>,
}

/// Parse and evaluate a partial-observation synthetic viability fixture.
pub fn evaluate_information_state_viability_json(
    input: &[u8],
) -> InformationStateResult<InformationStateViabilityReceipt> {
    let problem: Problem = serde_json::from_slice(input)
        .map_err(|error| InformationStateError::new(format!("GRO-INFO-STATE-JSON: {error}")))?;
    let input_sha256 = sha256_hex(input);
    evaluate_problem(&problem, input_sha256)
}

fn evaluate_problem(
    problem: &Problem,
    input_sha256: String,
) -> InformationStateResult<InformationStateViabilityReceipt> {
    validate_problem(problem)?;

    let state_indices: BTreeMap<String, usize> = problem
        .states
        .iter()
        .enumerate()
        .map(|(index, state)| (state.state_id.clone(), index))
        .collect();
    let action_indices: BTreeMap<String, usize> = problem
        .actions
        .iter()
        .enumerate()
        .map(|(index, action)| (action.action_id.clone(), index))
        .collect();
    let mode_indices: BTreeMap<String, usize> = problem
        .observation_modes
        .iter()
        .enumerate()
        .map(|(index, mode)| (mode.clone(), index))
        .collect();

    let state_count = problem.states.len();
    let action_count = problem.actions.len();
    let latent_pair_count = problem.models.len() * state_count;
    let maximum_mask = 1_u64 << latent_pair_count;

    let mut model_tables = Vec::with_capacity(problem.models.len());
    for model in &problem.models {
        let disturbance_indices: BTreeMap<&str, usize> = model
            .disturbances
            .iter()
            .enumerate()
            .map(|(index, disturbance)| (disturbance.as_str(), index))
            .collect();
        let mut transitions =
            vec![usize::MAX; state_count * action_count * model.disturbances.len()];

        for transition in &model.transitions {
            let state_index = *state_indices
                .get(&transition.state_id)
                .ok_or_else(|| InformationStateError::new("GRO-INFO-STATE-UNKNOWN-STATE"))?;
            let action_index = *action_indices
                .get(&transition.action_id)
                .ok_or_else(|| InformationStateError::new("GRO-INFO-STATE-UNKNOWN-ACTION"))?;
            let disturbance_index = *disturbance_indices
                .get(transition.disturbance_id.as_str())
                .ok_or_else(|| {
                    InformationStateError::new("GRO-INFO-STATE-UNKNOWN-DISTURBANCE")
                })?;
            let next_state_index = *state_indices
                .get(&transition.next_state_id)
                .ok_or_else(|| {
                    InformationStateError::new("GRO-INFO-STATE-UNKNOWN-SUCCESSOR")
                })?;
            let index = (state_index * action_count + action_index)
                * model.disturbances.len()
                + disturbance_index;
            transitions[index] = next_state_index;
        }

        let mut observations_by_mode = Vec::with_capacity(problem.observation_modes.len());
        for mode_id in &problem.observation_modes {
            let profile = model
                .observation_profiles
                .iter()
                .find(|profile| profile.observation_mode_id == *mode_id)
                .ok_or_else(|| {
                    InformationStateError::new("GRO-INFO-STATE-OBSERVATION-MODE-MISSING")
                })?;
            let mut profile_observations = vec![Vec::new(); state_count];
            for observation in &profile.state_observations {
                let state_index = *state_indices
                    .get(&observation.state_id)
                    .ok_or_else(|| {
                        InformationStateError::new("GRO-INFO-STATE-UNKNOWN-OBSERVATION-STATE")
                    })?;
                profile_observations[state_index] = observation.observation_ids.clone();
            }
            observations_by_mode.push(profile_observations);
        }

        model_tables.push(ModelTables {
            disturbances: model.disturbances.clone(),
            transitions,
            observations_by_mode,
        });
    }

    let mut initial_mask = 0_u64;
    for pair in &problem.initial_latent_pairs {
        let model_index = problem
            .models
            .iter()
            .position(|model| model.model_id == pair.model_id)
            .ok_or_else(|| {
                InformationStateError::new("GRO-INFO-STATE-UNKNOWN-INITIAL-MODEL")
            })?;
        let state_index = *state_indices
            .get(&pair.state_id)
            .ok_or_else(|| {
                InformationStateError::new("GRO-INFO-STATE-UNKNOWN-INITIAL-STATE")
            })?;
        let latent_index = model_index * state_count + state_index;
        initial_mask |= 1_u64 << latent_index;
    }

    let mut mode_results = Vec::with_capacity(problem.observation_modes.len());
    for mode_id in &problem.observation_modes {
        let mode_index = *mode_indices
            .get(mode_id)
            .ok_or_else(|| InformationStateError::new("GRO-INFO-STATE-MODE-INDEX"))?;

        // Initial observation partitions the prior set into observation-
        // consistent beliefs. A single physical state may appear in multiple
        // beliefs if the sensor can emit multiple possible observations.
        let mut initial_groups: BTreeMap<String, u64> = BTreeMap::new();
        for latent_index in 0..latent_pair_count {
            if initial_mask & (1_u64 << latent_index) == 0 {
                continue;
            }
            let model_index = latent_index / state_count;
            let state_index = latent_index % state_count;
            for observation_id in &model_tables[model_index].observations_by_mode[mode_index]
                [state_index]
            {
                *initial_groups.entry(observation_id.clone()).or_default() |=
                    1_u64 << latent_index;
            }
        }
        if initial_groups.is_empty() {
            return Err(InformationStateError::new(
                "GRO-INFO-STATE-INITIAL-OBSERVATIONS-EMPTY",
            ));
        }

        let is_safe_belief = |mask: u64| -> bool {
            if mask == 0 {
                return false;
            }
            (0..latent_pair_count).all(|latent_index| {
                if mask & (1_u64 << latent_index) == 0 {
                    return true;
                }
                let state_index = latent_index % state_count;
                problem.states[state_index].inside_safe_set
            })
        };

        let mut viable_by_step: Vec<BTreeSet<u64>> =
            vec![BTreeSet::new(); problem.horizon_steps + 1];
        let mut policy_by_step: Vec<BTreeMap<u64, String>> =
            vec![BTreeMap::new(); problem.horizon_steps];

        for mask in 1..maximum_mask {
            if is_safe_belief(mask) {
                viable_by_step[problem.horizon_steps].insert(mask);
            }
        }

        for step in (0..problem.horizon_steps).rev() {
            for belief_mask in 1..maximum_mask {
                if !is_safe_belief(belief_mask) {
                    continue;
                }

                let mut selected_action = None;
                for action_index in 0..action_count {
                    let successor_beliefs = successor_beliefs_for_action(
                        belief_mask,
                        action_index,
                        mode_index,
                        state_count,
                        action_count,
                        &model_tables,
                    )?;

                    let all_observation_beliefs_viable = !successor_beliefs.is_empty()
                        && successor_beliefs
                            .values()
                            .all(|belief| viable_by_step[step + 1].contains(belief));
                    if all_observation_beliefs_viable {
                        selected_action = Some(problem.actions[action_index].action_id.clone());
                        break;
                    }
                }

                if let Some(action_id) = selected_action {
                    viable_by_step[step].insert(belief_mask);
                    policy_by_step[step].insert(belief_mask, action_id);
                }
            }
        }

        let mut initial_observation_beliefs = Vec::new();
        let mut initial_policy_rules = Vec::new();
        let mut viable_initial_count = 0;

        for (observation_id, belief_mask) in &initial_groups {
            let viable = viable_by_step[0].contains(belief_mask);
            let selected_action = policy_by_step[0].get(belief_mask).cloned();
            if viable {
                viable_initial_count += 1;
                if let Some(action_id) = &selected_action {
                    initial_policy_rules.push(BeliefPolicyRule {
                        step: 0,
                        observation_history_equivalence_class: pairs_from_mask(
                            *belief_mask,
                            &problem.models,
                            &problem.states,
                        ),
                        selected_action_id: action_id.clone(),
                    });
                }
            }
            initial_observation_beliefs.push(InitialObservationBelief {
                observation_id: observation_id.clone(),
                possible_latent_pairs: pairs_from_mask(
                    *belief_mask,
                    &problem.models,
                    &problem.states,
                ),
                viable,
                policy_action_for_belief: selected_action,
            });
        }

        // Enumerate only beliefs reachable under the selected policy. The
        // DP above computes a policy for every possible mask; publishing all
        // such rules would overstate the implemented strategy and obscure
        // unreachable branches.
        let mut reachable_by_step: Vec<BTreeSet<u64>> =
            vec![BTreeSet::new(); problem.horizon_steps + 1];
        for belief_mask in initial_groups.values() {
            if viable_by_step[0].contains(belief_mask) {
                reachable_by_step[0].insert(*belief_mask);
            }
        }

        let mut reachable_policy_rules = Vec::new();
        for step in 0..problem.horizon_steps {
            let current_beliefs: Vec<u64> =
                reachable_by_step[step].iter().copied().collect();
            for belief_mask in current_beliefs {
                let action_id = policy_by_step[step]
                    .get(&belief_mask)
                    .ok_or_else(|| {
                        InformationStateError::new(
                            "GRO-INFO-STATE-REACHABLE-POLICY-MISSING",
                        )
                    })?
                    .clone();
                reachable_policy_rules.push(BeliefPolicyRule {
                    step,
                    observation_history_equivalence_class: pairs_from_mask(
                        belief_mask,
                        &problem.models,
                        &problem.states,
                    ),
                    selected_action_id: action_id.clone(),
                });

                let action_index = *action_indices.get(&action_id).ok_or_else(|| {
                    InformationStateError::new("GRO-INFO-STATE-POLICY-ACTION-UNKNOWN")
                })?;
                let successor_beliefs = successor_beliefs_for_action(
                    belief_mask,
                    action_index,
                    mode_index,
                    state_count,
                    action_count,
                    &model_tables,
                )?;
                if successor_beliefs.is_empty() {
                    return Err(InformationStateError::new(
                        "GRO-INFO-STATE-REACHABLE-OBSERVATIONS-EMPTY",
                    ));
                }
                for successor_mask in successor_beliefs.values() {
                    if !viable_by_step[step + 1].contains(successor_mask) {
                        return Err(InformationStateError::new(
                            "GRO-INFO-STATE-POLICY-VIABILITY-INCONSISTENT",
                        ));
                    }
                    reachable_by_step[step + 1].insert(*successor_mask);
                }
            }
        }
        reachable_policy_rules.sort_by(|left, right| {
            left.step
                .cmp(&right.step)
                .then_with(|| {
                    left.observation_history_equivalence_class
                        .cmp(&right.observation_history_equivalence_class)
                })
                .then_with(|| left.selected_action_id.cmp(&right.selected_action_id))
        });

        let initial_observation_belief_count = initial_groups.len();
        mode_results.push(ObservationModeResult {
            observation_mode_id: mode_id.clone(),
            initial_observation_belief_count,
            viable_initial_observation_beliefs: viable_initial_count,
            all_initial_observation_beliefs_viable: viable_initial_count
                == initial_observation_belief_count,
            observation_support_coverage: viable_initial_count as f64
                / initial_observation_belief_count as f64,
            initial_observation_beliefs,
            viable_belief_count_by_step: viable_by_step
                .iter()
                .map(BTreeSet::len)
                .collect(),
            reachable_belief_count_by_step: reachable_by_step
                .iter()
                .map(BTreeSet::len)
                .collect(),
            reachable_policy_rules,
            initial_policy_rules,
        });
    }

    let mut limitations = problem.limitations.clone();
    limitations.push(
        "Belief sets are finite sets of possible (model structure, latent state) pairs. No probabilities are assigned to models, observations or disturbances."
            .to_string(),
    );
    limitations.push(
        "The policy is non-anticipative: it is indexed by the observation-consistent belief set and time, not by hidden state or model identity."
            .to_string(),
    );

    Ok(InformationStateViabilityReceipt {
        schema_version: "GRO-INFO-STATE-VIABILITY-RECEIPT-V0.1".to_string(),
        evaluator: "gro-decision-evaluator::information_state".to_string(),
        evaluator_version: env!("CARGO_PKG_VERSION").to_string(),
        fixture_id: problem.fixture_id.clone(),
        input_sha256,
        status: "synthetic_information_state_viability_evaluation".to_string(),
        claim_ceiling: problem.claim_ceiling.clone(),
        horizon_steps: problem.horizon_steps,
        model_count: problem.models.len(),
        latent_state_count: problem.states.len(),
        latent_model_state_pair_count: latent_pair_count,
        action_count,
        observation_mode_results: mode_results,
        policy_scope: "One action per observation-consistent belief set and time step, robust to every latent (model,state) pair in the belief and every declared disturbance; no hidden model identity or future disturbance is exposed.".to_string(),
        probabilities_used: false,
        recommendation_authorized: false,
        limitations,
    })
}

/// Compute every observation-consistent successor belief for one
/// action. The same routine is used by the backward viability recursion and
/// the forward reachable-policy replay so the receipt cannot drift from the
/// evaluator's transition semantics.
fn successor_beliefs_for_action(
    belief_mask: u64,
    action_index: usize,
    mode_index: usize,
    state_count: usize,
    action_count: usize,
    model_tables: &[ModelTables],
) -> InformationStateResult<BTreeMap<String, u64>> {
    let mut successor_beliefs: BTreeMap<String, u64> = BTreeMap::new();
    for latent_index in 0..model_tables.len() * state_count {
        if belief_mask & (1_u64 << latent_index) == 0 {
            continue;
        }
        let model_index = latent_index / state_count;
        let state_index = latent_index % state_count;
        let model_table = &model_tables[model_index];

        for disturbance_index in 0..model_table.disturbances.len() {
            let transition_index = (state_index * action_count + action_index)
                * model_table.disturbances.len()
                + disturbance_index;
            let next_state_index = model_table.transitions[transition_index];
            if next_state_index == usize::MAX {
                return Err(InformationStateError::new(
                    "GRO-INFO-STATE-TRANSITION-MISSING",
                ));
            }
            let next_latent_index = model_index * state_count + next_state_index;
            for observation_id in &model_table.observations_by_mode[mode_index][next_state_index] {
                *successor_beliefs
                    .entry(observation_id.clone())
                    .or_default() |= 1_u64 << next_latent_index;
            }
        }
    }
    Ok(successor_beliefs)
}

fn pairs_from_mask(mask: u64, models: &[Model], states: &[State]) -> Vec<BeliefPairReceipt> {
    let state_count = states.len();
    let mut pairs = Vec::new();
    for latent_index in 0..models.len() * state_count {
        if mask & (1_u64 << latent_index) == 0 {
            continue;
        }
        let model_index = latent_index / state_count;
        let state_index = latent_index % state_count;
        pairs.push(BeliefPairReceipt {
            model_id: models[model_index].model_id.clone(),
            state_id: states[state_index].state_id.clone(),
        });
    }
    pairs
}

fn validate_problem(problem: &Problem) -> InformationStateResult<()> {
    if problem.schema_version != EXPECTED_SCHEMA_VERSION {
        return Err(InformationStateError::new("GRO-INFO-STATE-SCHEMA-VERSION"));
    }
    if problem.status != EXPECTED_STATUS || problem.claim_ceiling != EXPECTED_CLAIM_CEILING {
        return Err(InformationStateError::new("GRO-INFO-STATE-CLAIM-CEILING"));
    }
    if problem.fixture_id.trim().is_empty()
        || problem.purpose.trim().is_empty()
        || problem.semantics.policy.trim().is_empty()
        || problem.semantics.belief_update.trim().is_empty()
        || problem.semantics.safety.trim().is_empty()
        || problem.semantics.probabilities.trim().is_empty()
        || problem.semantics.observations.trim().is_empty()
    {
        return Err(InformationStateError::new("GRO-INFO-STATE-MISSING-METADATA"));
    }
    if !(1..=20).contains(&problem.horizon_steps) {
        return Err(InformationStateError::new("GRO-INFO-STATE-HORIZON: expected 1..=20 steps"));
    }
    if problem.states.is_empty()
        || problem.actions.is_empty()
        || problem.models.is_empty()
        || problem.observation_modes.is_empty()
        || problem.initial_latent_pairs.is_empty()
        || problem.observation_vocabulary.is_empty()
    {
        return Err(InformationStateError::new("GRO-INFO-STATE-EMPTY-DIMENSION"));
    }
    if problem.actions.len() > MAX_ACTIONS {
        return Err(InformationStateError::new(format!(
            "GRO-INFO-STATE-ACTION-LIMIT: maximum {MAX_ACTIONS} actions"
        )));
    }
    if problem.observation_modes.len() > MAX_OBSERVATION_MODES {
        return Err(InformationStateError::new(format!(
            "GRO-INFO-STATE-OBSERVATION-MODE-LIMIT: maximum {MAX_OBSERVATION_MODES}"
        )));
    }
    if problem.observation_vocabulary.len() > MAX_OBSERVATION_TOKENS {
        return Err(InformationStateError::new(format!(
            "GRO-INFO-STATE-OBSERVATION-VOCABULARY-LIMIT: maximum {MAX_OBSERVATION_TOKENS}"
        )));
    }
    let latent_pair_count = problem.states.len() * problem.models.len();
    if latent_pair_count > MAX_LATENT_MODEL_STATE_PAIRS {
        return Err(InformationStateError::new(format!(
            "GRO-INFO-STATE-LIMIT: maximum {MAX_LATENT_MODEL_STATE_PAIRS} model/state pairs"
        )));
    }
    if problem.limitations.is_empty()
        || problem.limitations.iter().any(|text| text.trim().is_empty())
    {
        return Err(InformationStateError::new("GRO-INFO-STATE-LIMITATIONS"));
    }

    let state_ids: BTreeSet<&str> = problem
        .states
        .iter()
        .map(|state| state.state_id.as_str())
        .collect();
    if state_ids.len() != problem.states.len()
        || problem
            .states
            .iter()
            .any(|state| state.state_id.trim().is_empty() || state.description.trim().is_empty())
    {
        return Err(InformationStateError::new("GRO-INFO-STATE-DUPLICATE-OR-EMPTY-STATE"));
    }

    let action_ids: BTreeSet<&str> = problem
        .actions
        .iter()
        .map(|action| action.action_id.as_str())
        .collect();
    if action_ids.len() != problem.actions.len()
        || problem
            .actions
            .iter()
            .any(|action| action.action_id.trim().is_empty() || action.description.trim().is_empty())
    {
        return Err(InformationStateError::new("GRO-INFO-STATE-DUPLICATE-OR-EMPTY-ACTION"));
    }

    let model_ids: BTreeSet<&str> = problem
        .models
        .iter()
        .map(|model| model.model_id.as_str())
        .collect();
    if model_ids.len() != problem.models.len()
        || problem
            .models
            .iter()
            .any(|model| model.model_id.trim().is_empty() || model.description.trim().is_empty())
    {
        return Err(InformationStateError::new("GRO-INFO-STATE-DUPLICATE-OR-EMPTY-MODEL"));
    }

    let mode_ids: BTreeSet<&str> = problem.observation_modes.iter().map(String::as_str).collect();
    if mode_ids.len() != problem.observation_modes.len()
        || problem.observation_modes.iter().any(|mode| mode.trim().is_empty())
    {
        return Err(InformationStateError::new("GRO-INFO-STATE-DUPLICATE-OR-EMPTY-MODE"));
    }

    let mut initial_pairs = BTreeSet::new();
    let mut initial_model_ids = BTreeSet::new();
    for pair in &problem.initial_latent_pairs {
        if !model_ids.contains(pair.model_id.as_str()) || !state_ids.contains(pair.state_id.as_str()) {
            return Err(InformationStateError::new("GRO-INFO-STATE-UNKNOWN-INITIAL-PAIR"));
        }
        if !initial_pairs.insert((pair.model_id.as_str(), pair.state_id.as_str())) {
            return Err(InformationStateError::new("GRO-INFO-STATE-DUPLICATE-INITIAL-PAIR"));
        }
        initial_model_ids.insert(pair.model_id.as_str());
    }
    if initial_model_ids != model_ids {
        return Err(InformationStateError::new(
            "GRO-INFO-STATE-INITIAL-MODEL-COVERAGE",
        ));
    }

    let observation_vocabulary: BTreeSet<&str> =
        problem.observation_vocabulary.keys().map(String::as_str).collect();
    if problem.observation_vocabulary.iter().any(|(id, meaning)| {
        id.trim().is_empty() || meaning.trim().is_empty()
    }) {
        return Err(InformationStateError::new(
            "GRO-INFO-STATE-OBSERVATION-VOCABULARY-METADATA",
        ));
    }

    let mut total_transition_count = 0usize;
    for model in &problem.models {
        if model.disturbances.is_empty() {
            return Err(InformationStateError::new("GRO-INFO-STATE-DISTURBANCES-EMPTY"));
        }
        let disturbance_ids: BTreeSet<&str> =
            model.disturbances.iter().map(String::as_str).collect();
        if disturbance_ids.len() != model.disturbances.len()
            || model.disturbances.iter().any(|id| id.trim().is_empty())
        {
            return Err(InformationStateError::new(
                "GRO-INFO-STATE-DUPLICATE-OR-EMPTY-DISTURBANCE",
            ));
        }

        if model.disturbances.len() > MAX_DISTURBANCES_PER_MODEL {
            return Err(InformationStateError::new(format!(
                "GRO-INFO-STATE-DISTURBANCE-LIMIT: maximum {MAX_DISTURBANCES_PER_MODEL} per model"
            )));
        }
        let expected_transition_count = problem
            .states
            .len()
            .checked_mul(problem.actions.len())
            .and_then(|value| value.checked_mul(model.disturbances.len()))
            .ok_or_else(|| InformationStateError::new("GRO-INFO-STATE-TRANSITION-COUNT-OVERFLOW"))?;
        total_transition_count = total_transition_count
            .checked_add(expected_transition_count)
            .ok_or_else(|| InformationStateError::new("GRO-INFO-STATE-TRANSITION-COUNT-OVERFLOW"))?;
        if total_transition_count > MAX_TOTAL_TRANSITIONS {
            return Err(InformationStateError::new(format!(
                "GRO-INFO-STATE-TOTAL-TRANSITION-LIMIT: maximum {MAX_TOTAL_TRANSITIONS}"
            )));
        }
        if model.transitions.len() != expected_transition_count {
            return Err(InformationStateError::new(
                "GRO-INFO-STATE-TRANSITION-MATRIX-INCOMPLETE",
            ));
        }
        let mut transition_keys = BTreeSet::new();
        for transition in &model.transitions {
            if !state_ids.contains(transition.state_id.as_str())
                || !action_ids.contains(transition.action_id.as_str())
                || !disturbance_ids.contains(transition.disturbance_id.as_str())
                || !state_ids.contains(transition.next_state_id.as_str())
            {
                return Err(InformationStateError::new(
                    "GRO-INFO-STATE-UNKNOWN-TRANSITION-REFERENCE",
                ));
            }
            if !transition_keys.insert((
                transition.state_id.as_str(),
                transition.action_id.as_str(),
                transition.disturbance_id.as_str(),
            )) {
                return Err(InformationStateError::new(
                    "GRO-INFO-STATE-DUPLICATE-TRANSITION",
                ));
            }
        }
        if transition_keys.len() != expected_transition_count {
            return Err(InformationStateError::new(
                "GRO-INFO-STATE-TRANSITION-MATRIX-INCOMPLETE",
            ));
        }

        if model.observation_profiles.len() != problem.observation_modes.len() {
            return Err(InformationStateError::new(
                "GRO-INFO-STATE-OBSERVATION-PROFILE-COVERAGE",
            ));
        }
        let mut seen_modes = BTreeSet::new();
        for profile in &model.observation_profiles {
            if !mode_ids.contains(profile.observation_mode_id.as_str())
                || !seen_modes.insert(profile.observation_mode_id.as_str())
            {
                return Err(InformationStateError::new(
                    "GRO-INFO-STATE-UNKNOWN-OR-DUPLICATE-OBSERVATION-MODE",
                ));
            }
            if profile.state_observations.len() != problem.states.len() {
                return Err(InformationStateError::new(
                    "GRO-INFO-STATE-OBSERVATION-COVERAGE",
                ));
            }
            let mut seen_states = BTreeSet::new();
            for state_observation in &profile.state_observations {
                if !state_ids.contains(state_observation.state_id.as_str())
                    || !seen_states.insert(state_observation.state_id.as_str())
                    || state_observation.observation_ids.is_empty()
                {
                    return Err(InformationStateError::new(
                        "GRO-INFO-STATE-OBSERVATION-COVERAGE",
                    ));
                }
                if state_observation.observation_ids.len() > MAX_OBSERVATIONS_PER_STATE {
                    return Err(InformationStateError::new(format!(
                        "GRO-INFO-STATE-OBSERVATIONS-PER-STATE-LIMIT: maximum {MAX_OBSERVATIONS_PER_STATE}"
                    )));
                }
                if state_observation
                    .observation_ids
                    .iter()
                    .any(|id| !observation_vocabulary.contains(id.as_str()))
                {
                    return Err(InformationStateError::new(
                        "GRO-INFO-STATE-UNKNOWN-OBSERVATION-ID",
                    ));
                }
                let observation_ids: BTreeSet<&str> = state_observation
                    .observation_ids
                    .iter()
                    .map(String::as_str)
                    .collect();
                if observation_ids.len() != state_observation.observation_ids.len()
                    || state_observation
                        .observation_ids
                        .iter()
                        .any(|id| id.trim().is_empty())
                {
                    return Err(InformationStateError::new(
                        "GRO-INFO-STATE-DUPLICATE-OR-EMPTY-OBSERVATION",
                    ));
                }
            }
            if seen_states.len() != problem.states.len() {
                return Err(InformationStateError::new(
                    "GRO-INFO-STATE-OBSERVATION-COVERAGE",
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const FIXTURE_JSON: &str =
        include_str!("../../../../docs/research/global-resilience-observatory/GRO_PARTIAL_OBSERVABILITY_VIABILITY_ORACLE_SYNTHETIC_V0_1.json");

    fn fixture_value() -> Value {
        serde_json::from_str(FIXTURE_JSON).expect("checked-in information-state fixture parses")
    }

    #[test]
    fn passive_ambiguity_loses_viability_while_active_observation_restores_it() {
        let receipt = evaluate_information_state_viability_json(FIXTURE_JSON.as_bytes())
            .expect("fixture evaluates");
        assert_eq!(receipt.model_count, 3);
        assert_eq!(receipt.latent_model_state_pair_count, 9);
        assert_eq!(receipt.observation_mode_results.len(), 2);

        let passive = receipt
            .observation_mode_results
            .iter()
            .find(|item| item.observation_mode_id == "passive_aggregate")
            .expect("passive mode");
        assert_eq!(passive.initial_observation_belief_count, 1);
        assert_eq!(passive.viable_initial_observation_beliefs, 0);
        assert!(!passive.all_initial_observation_beliefs_viable);
        assert_eq!(passive.observation_support_coverage, 0.0);

        let active = receipt
            .observation_mode_results
            .iter()
            .find(|item| item.observation_mode_id == "active_diagnostic")
            .expect("active mode");
        assert_eq!(active.initial_observation_belief_count, 2);
        assert_eq!(active.viable_initial_observation_beliefs, 2);
        assert!(active.all_initial_observation_beliefs_viable);
        assert_eq!(active.observation_support_coverage, 1.0);
        assert_eq!(active.initial_policy_rules.len(), 2);
        assert!(active.initial_policy_rules.iter().any(|rule| {
            rule.selected_action_id == "healthy_mode"
                && rule
                    .observation_history_equivalence_class
                    .iter()
                    .all(|pair| pair.state_id == "healthy")
        }));
        assert!(active.initial_policy_rules.iter().any(|rule| {
            rule.selected_action_id == "strained_mode"
                && rule
                    .observation_history_equivalence_class
                    .iter()
                    .all(|pair| pair.state_id == "strained")
        }));
        assert!(!receipt.probabilities_used);
        assert!(!receipt.recommendation_authorized);
    }

    #[test]
    fn rejects_incomplete_transition_matrix() {
        let mut value = fixture_value();
        value["models"][0]["transitions"]
            .as_array_mut()
            .expect("transition array")
            .pop();
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("missing transition must fail");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-TRANSITION-MATRIX-INCOMPLETE"));
    }

    #[test]
    fn rejects_missing_state_observation_mapping() {
        let mut value = fixture_value();
        value["models"][0]["observation_profiles"][0]["state_observations"]
            .as_array_mut()
            .expect("state observations")
            .pop();
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("missing observation map must fail");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-OBSERVATION-COVERAGE"));
    }

    #[test]
    fn rejects_unknown_initial_model_state_pair() {
        let mut value = fixture_value();
        value["initial_latent_pairs"][0]["state_id"] =
            Value::String("unregistered".to_string());
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("unknown latent state must fail");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-UNKNOWN-INITIAL-PAIR"));
    }

    #[test]
    fn rejects_registered_model_missing_from_initial_belief() {
        let mut value = fixture_value();
        value["initial_latent_pairs"]
            .as_array_mut()
            .expect("initial latent pairs")
            .retain(|pair| pair["model_id"] != "common_cause");
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("every registered model must be represented");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-INITIAL-MODEL-COVERAGE"));
    }

    #[test]
    fn receipt_contains_complete_reachable_policy_tree_not_only_root_actions() {
        let receipt = evaluate_information_state_viability_json(FIXTURE_JSON.as_bytes())
            .expect("fixture evaluates");
        let passive = receipt
            .observation_mode_results
            .iter()
            .find(|item| item.observation_mode_id == "passive_aggregate")
            .expect("passive mode");
        let active = receipt
            .observation_mode_results
            .iter()
            .find(|item| item.observation_mode_id == "active_diagnostic")
            .expect("active mode");

        assert_eq!(passive.reachable_belief_count_by_step, vec![0, 0, 0]);
        assert!(passive.reachable_policy_rules.is_empty());
        assert_eq!(active.reachable_belief_count_by_step, vec![2, 3, 4]);
        assert_eq!(active.reachable_policy_rules.len(), 5);
        assert!(active.reachable_policy_rules.iter().any(|rule| rule.step == 1));
        assert!(active
            .reachable_policy_rules
            .iter()
            .all(|rule| !rule.observation_history_equivalence_class.is_empty()));
        assert_eq!(
            active.reachable_policy_rules[0].selected_action_id,
            "healthy_mode"
        );
        assert_eq!(
            active.reachable_policy_rules[1].selected_action_id,
            "strained_mode"
        );
    }

    #[test]
    fn rejects_observation_id_missing_from_shared_vocabulary() {
        let mut value = fixture_value();
        value["models"][0]["observation_profiles"][0]["state_observations"][0]
            ["observation_ids"][0] = Value::String("model_specific_hidden_label".to_string());
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("unregistered observation token must fail closed");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-UNKNOWN-OBSERVATION-ID"));
    }

    #[test]
    fn rejects_excessive_action_dimension_before_transition_allocation() {
        let mut value = fixture_value();
        let existing = value["actions"][0].clone();
        let actions = value["actions"].as_array_mut().expect("actions array");
        while actions.len() <= MAX_ACTIONS {
            let mut action = existing.clone();
            action["action_id"] = Value::String(format!("action_{}", actions.len()));
            actions.push(action);
        }
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("excessive actions must fail closed");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-ACTION-LIMIT"));
    }

    #[test]
    fn rejects_excessive_observation_vocabulary_before_belief_enumeration() {
        let mut value = fixture_value();
        let vocabulary = value["observation_vocabulary"]
            .as_object_mut()
            .expect("observation vocabulary object");
        while vocabulary.len() <= MAX_OBSERVATION_TOKENS {
            vocabulary.insert(
                format!("extra_observation_{}", vocabulary.len()),
                Value::String("declared synthetic observation".to_string()),
            );
        }
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("excessive vocabulary must fail closed");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-OBSERVATION-VOCABULARY-LIMIT"));
    }

    #[test]
    fn rejects_empty_observation_set() {
        let mut value = fixture_value();
        value["models"][0]["observation_profiles"][0]["state_observations"][0]
            ["observation_ids"] = Value::Array(Vec::new());
        let bytes = serde_json::to_vec(&value).expect("serialize fixture");
        let error = evaluate_information_state_viability_json(&bytes)
            .expect_err("empty observation set must fail");
        assert!(error
            .to_string()
            .starts_with("GRO-INFO-STATE-OBSERVATION-COVERAGE"));
    }
}
