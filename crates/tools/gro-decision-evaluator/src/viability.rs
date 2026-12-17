// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Finite-horizon robust viability evaluation for synthetic GRO fixtures.
//!
//! The same state-feedback action is tested against every declared model and
//! disturbance at each state. The policy does not observe model identity or
//! future disturbances. This is a finite, fully observed teaching oracle, not
//! a physical resilience model or safety certification.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Formatter};

const EXPECTED_SCHEMA_VERSION: &str = "GRO-ROBUST-VIABILITY-ORACLE-V0.1";
const EXPECTED_STATUS: &str = "synthetic_fixture";
const EXPECTED_CLAIM_CEILING: &str = "synthetic_contract_consistency";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViabilityError(String);

impl ViabilityError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl Display for ViabilityError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ViabilityError {}

pub type ViabilityResult<T> = Result<T, ViabilityError>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ViabilityProblem {
    schema_version: String,
    status: String,
    claim_ceiling: String,
    fixture_id: String,
    purpose: String,
    horizon_steps: usize,
    initial_state_ids: Vec<String>,
    states: Vec<State>,
    actions: Vec<Action>,
    models: Vec<Model>,
    transition_semantics: String,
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
struct Model {
    model_id: String,
    description: String,
    disturbances: Vec<String>,
    transitions: Vec<Transition>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Transition {
    state_id: String,
    action_id: String,
    disturbance_id: String,
    next_state_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ViabilityReceipt {
    pub schema_version: String,
    pub evaluator: String,
    pub evaluator_version: String,
    pub fixture_id: String,
    pub input_sha256: String,
    pub status: String,
    pub claim_ceiling: String,
    pub horizon_steps: usize,
    pub model_count: usize,
    pub action_count: usize,
    pub disturbance_cases_per_model: BTreeMap<String, usize>,
    pub initial_state_count: usize,
    pub robust_viable_initial_states: Vec<String>,
    pub robust_viability_fraction: f64,
    pub viable_state_ids_by_step: Vec<StepViability>,
    pub non_anticipative_policy: Vec<PolicyRule>,
    pub policy_model_scope: String,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct StepViability {
    pub step: usize,
    pub viable_state_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PolicyRule {
    pub step: usize,
    pub observed_state_id: String,
    pub selected_action_id: String,
}

/// Parse and evaluate raw synthetic viability fixture bytes.
pub fn evaluate_viability_json(input: &[u8]) -> ViabilityResult<ViabilityReceipt> {
    let problem: ViabilityProblem = serde_json::from_slice(input)
        .map_err(|error| ViabilityError::new(format!("GRO-VIABILITY-JSON: {error}")))?;
    let input_sha256 = sha256_hex(input);
    evaluate_problem(&problem, input_sha256)
}

fn evaluate_problem(
    problem: &ViabilityProblem,
    input_sha256: String,
) -> ViabilityResult<ViabilityReceipt> {
    validate_problem(problem)?;

    let states: BTreeMap<&str, &State> = problem
        .states
        .iter()
        .map(|state| (state.state_id.as_str(), state))
        .collect();
    let actions: BTreeSet<&str> = problem
        .actions
        .iter()
        .map(|action| action.action_id.as_str())
        .collect();

    let mut transition_tables: BTreeMap<
        &str,
        BTreeMap<(&str, &str, &str), &str>,
    > = BTreeMap::new();
    let mut disturbance_cases_per_model = BTreeMap::new();
    for model in &problem.models {
        let mut table = BTreeMap::new();
        for transition in &model.transitions {
            table.insert(
                (
                    transition.state_id.as_str(),
                    transition.action_id.as_str(),
                    transition.disturbance_id.as_str(),
                ),
                transition.next_state_id.as_str(),
            );
        }
        transition_tables.insert(model.model_id.as_str(), table);
        disturbance_cases_per_model.insert(model.model_id.clone(), model.disturbances.len());
    }

    // At the terminal step, every state inside the declared safe set is viable.
    let mut viable_next: BTreeSet<String> = problem
        .states
        .iter()
        .filter(|state| state.inside_safe_set)
        .map(|state| state.state_id.clone())
        .collect();

    let mut viable_state_ids_by_step = vec![
        StepViability {
            step: problem.horizon_steps,
            viable_state_ids: viable_next.iter().cloned().collect(),
        };
        problem.horizon_steps + 1
    ];
    let mut policy_by_step: Vec<Vec<PolicyRule>> = vec![Vec::new(); problem.horizon_steps];

    for step in (0..problem.horizon_steps).rev() {
        let mut viable_now = BTreeSet::new();
        let mut policy_rules = Vec::new();

        for state_id in states.keys() {
            let state = states
                .get(state_id)
                .ok_or_else(|| ViabilityError::new("GRO-VIABILITY-STATE-MISSING"))?;
            if !state.inside_safe_set {
                continue;
            }

            // Action selection is performed once per observed state, then
            // checked against all models and disturbances. Model identity and
            // future disturbance are deliberately absent from the policy key.
            let mut selected_action = None;
            for action_id in &actions {
                let robust_successor_set_is_viable = problem.models.iter().all(|model| {
                    let Some(table) = transition_tables.get(model.model_id.as_str()) else {
                        return false;
                    };
                    model.disturbances.iter().all(|disturbance_id| {
                        table
                            .get(&(
                                state.state_id.as_str(),
                                *action_id,
                                disturbance_id.as_str(),
                            ))
                            .is_some_and(|next_state_id| viable_next.contains(*next_state_id))
                    })
                });

                if robust_successor_set_is_viable {
                    selected_action = Some(*action_id);
                    break;
                }
            }

            if let Some(action_id) = selected_action {
                viable_now.insert(state.state_id.clone());
                policy_rules.push(PolicyRule {
                    step,
                    observed_state_id: state.state_id.clone(),
                    selected_action_id: action_id.to_string(),
                });
            }
        }

        policy_rules.sort_by(|left, right| {
            left.observed_state_id
                .cmp(&right.observed_state_id)
                .then_with(|| left.selected_action_id.cmp(&right.selected_action_id))
        });
        policy_by_step[step] = policy_rules;
        viable_state_ids_by_step[step] = StepViability {
            step,
            viable_state_ids: viable_now.iter().cloned().collect(),
        };
        viable_next = viable_now;
    }

    let robust_viable_initial_states: Vec<String> = problem
        .initial_state_ids
        .iter()
        .filter(|state_id| viable_next.contains(*state_id))
        .cloned()
        .collect();
    let robust_viability_fraction =
        robust_viable_initial_states.len() as f64 / problem.initial_state_ids.len() as f64;
    let non_anticipative_policy = policy_by_step.into_iter().flatten().collect();

    let mut limitations = problem.limitations.clone();
    limitations.push(
        "The viability result applies only to this finite state space, declared disturbance set, horizon, and transition table."
            .to_string(),
    );
    limitations.push(
        "A policy row is indexed by the observed state, not by hidden model identity; partial observability requires an information-state or belief-state extension."
            .to_string(),
    );

    Ok(ViabilityReceipt {
        schema_version: "GRO-VIABILITY-RECEIPT-V0.1".to_string(),
        evaluator: "gro-decision-evaluator::viability".to_string(),
        evaluator_version: env!("CARGO_PKG_VERSION").to_string(),
        fixture_id: problem.fixture_id.clone(),
        input_sha256,
        status: "synthetic_viability_evaluation".to_string(),
        claim_ceiling: problem.claim_ceiling.clone(),
        horizon_steps: problem.horizon_steps,
        model_count: problem.models.len(),
        action_count: problem.actions.len(),
        disturbance_cases_per_model,
        initial_state_count: problem.initial_state_ids.len(),
        robust_viable_initial_states,
        robust_viability_fraction,
        viable_state_ids_by_step,
        non_anticipative_policy,
        policy_model_scope: "One action per observed state and time step, valid for all listed model structures and all listed disturbances; no model identity or future disturbance is revealed to the policy.".to_string(),
        limitations,
    })
}

fn validate_problem(problem: &ViabilityProblem) -> ViabilityResult<()> {
    if problem.schema_version != EXPECTED_SCHEMA_VERSION {
        return Err(ViabilityError::new("GRO-VIABILITY-SCHEMA-VERSION"));
    }
    if problem.status != EXPECTED_STATUS || problem.claim_ceiling != EXPECTED_CLAIM_CEILING {
        return Err(ViabilityError::new("GRO-VIABILITY-CLAIM-CEILING"));
    }
    if problem.fixture_id.trim().is_empty()
        || problem.purpose.trim().is_empty()
        || problem.transition_semantics.trim().is_empty()
    {
        return Err(ViabilityError::new("GRO-VIABILITY-MISSING-METADATA"));
    }
    if !(1..=100).contains(&problem.horizon_steps) {
        return Err(ViabilityError::new("GRO-VIABILITY-HORIZON: expected 1..=100 steps"));
    }
    if problem.states.is_empty() || problem.actions.is_empty() || problem.models.is_empty() {
        return Err(ViabilityError::new("GRO-VIABILITY-EMPTY-DIMENSION"));
    }
    if problem.initial_state_ids.is_empty() {
        return Err(ViabilityError::new("GRO-VIABILITY-INITIAL-STATES-EMPTY"));
    }
    if problem.limitations.is_empty()
        || problem.limitations.iter().any(|limitation| limitation.trim().is_empty())
    {
        return Err(ViabilityError::new("GRO-VIABILITY-LIMITATIONS"));
    }

    let mut state_ids = BTreeSet::new();
    for state in &problem.states {
        if state.state_id.trim().is_empty() || state.description.trim().is_empty() {
            return Err(ViabilityError::new("GRO-VIABILITY-STATE-METADATA"));
        }
        if !state_ids.insert(state.state_id.as_str()) {
            return Err(ViabilityError::new("GRO-VIABILITY-DUPLICATE-STATE"));
        }
    }

    let mut action_ids = BTreeSet::new();
    for action in &problem.actions {
        if action.action_id.trim().is_empty() || action.description.trim().is_empty() {
            return Err(ViabilityError::new("GRO-VIABILITY-ACTION-METADATA"));
        }
        if !action_ids.insert(action.action_id.as_str()) {
            return Err(ViabilityError::new("GRO-VIABILITY-DUPLICATE-ACTION"));
        }
    }

    let mut initial_seen = BTreeSet::new();
    for initial_state in &problem.initial_state_ids {
        if !state_ids.contains(initial_state.as_str()) {
            return Err(ViabilityError::new("GRO-VIABILITY-UNKNOWN-INITIAL-STATE"));
        }
        if !initial_seen.insert(initial_state.as_str()) {
            return Err(ViabilityError::new("GRO-VIABILITY-DUPLICATE-INITIAL-STATE"));
        }
    }

    let mut model_ids = BTreeSet::new();
    let expected_state_ids: BTreeSet<&str> = state_ids.iter().copied().collect();
    let expected_action_ids: BTreeSet<&str> = action_ids.iter().copied().collect();

    for model in &problem.models {
        if model.model_id.trim().is_empty() || model.description.trim().is_empty() {
            return Err(ViabilityError::new("GRO-VIABILITY-MODEL-METADATA"));
        }
        if !model_ids.insert(model.model_id.as_str()) {
            return Err(ViabilityError::new("GRO-VIABILITY-DUPLICATE-MODEL"));
        }
        if model.disturbances.is_empty() {
            return Err(ViabilityError::new("GRO-VIABILITY-DISTURBANCES-EMPTY"));
        }
        let mut disturbance_ids = BTreeSet::new();
        for disturbance in &model.disturbances {
            if disturbance.trim().is_empty() || !disturbance_ids.insert(disturbance.as_str()) {
                return Err(ViabilityError::new("GRO-VIABILITY-DUPLICATE-OR-EMPTY-DISTURBANCE"));
            }
        }

        let expected_count = problem.states.len() * problem.actions.len() * model.disturbances.len();
        if model.transitions.len() != expected_count {
            return Err(ViabilityError::new(format!(
                "GRO-VIABILITY-TRANSITION-MATRIX-INCOMPLETE: model {} expected {}, found {}",
                model.model_id,
                expected_count,
                model.transitions.len()
            )));
        }

        let mut transition_keys = BTreeSet::new();
        for transition in &model.transitions {
            if !expected_state_ids.contains(transition.state_id.as_str())
                || !expected_action_ids.contains(transition.action_id.as_str())
                || !disturbance_ids.contains(transition.disturbance_id.as_str())
                || !state_ids.contains(transition.next_state_id.as_str())
            {
                return Err(ViabilityError::new("GRO-VIABILITY-UNKNOWN-TRANSITION-REFERENCE"));
            }
            let key = (
                transition.state_id.as_str(),
                transition.action_id.as_str(),
                transition.disturbance_id.as_str(),
            );
            if !transition_keys.insert(key) {
                return Err(ViabilityError::new("GRO-VIABILITY-DUPLICATE-TRANSITION"));
            }
        }
        if transition_keys.len() != expected_count {
            return Err(ViabilityError::new("GRO-VIABILITY-TRANSITION-MATRIX-INCOMPLETE"));
        }
    }
    Ok(())
}

pub fn sha256_hex(input: &[u8]) -> String {
    let digest = Sha256::digest(input);
    let mut result = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(result, "{byte:02x}");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const FIXTURE_JSON: &str =
        include_str!("../../../../docs/research/global-resilience-observatory/GRO_ROBUST_VIABILITY_ORACLE_SYNTHETIC_V0_1.json");

    fn fixture_value() -> Value {
        serde_json::from_str(FIXTURE_JSON).expect("checked-in viability fixture must parse")
    }

    #[test]
    fn checked_in_fixture_finds_one_common_non_anticipative_policy() {
        let receipt =
            evaluate_viability_json(FIXTURE_JSON.as_bytes()).expect("fixture should evaluate");
        assert_eq!(receipt.model_count, 3);
        assert_eq!(receipt.action_count, 3);
        assert_eq!(receipt.horizon_steps, 2);
        assert_eq!(
            receipt.robust_viable_initial_states,
            vec!["healthy".to_string(), "strained".to_string()]
        );
        assert!((receipt.robust_viability_fraction - 1.0).abs() < 1.0e-12);
        assert_eq!(receipt.non_anticipative_policy.len(), 4);
        assert!(receipt
            .non_anticipative_policy
            .iter()
            .all(|rule| rule.selected_action_id == "independent_reserve"));
    }

    #[test]
    fn rejects_incomplete_transition_matrix() {
        let mut value = fixture_value();
        value["models"][0]["transitions"]
            .as_array_mut()
            .expect("transitions array")
            .pop();
        let bytes = serde_json::to_vec(&value).expect("serialize mutated fixture");
        let error = evaluate_viability_json(&bytes).expect_err("incomplete matrix must fail");
        assert!(error
            .to_string()
            .starts_with("GRO-VIABILITY-TRANSITION-MATRIX-INCOMPLETE"));
    }

    #[test]
    fn rejects_unknown_successor_state() {
        let mut value = fixture_value();
        value["models"][0]["transitions"][0]["next_state_id"] =
            Value::String("unregistered_state".to_string());
        let bytes = serde_json::to_vec(&value).expect("serialize mutated fixture");
        let error = evaluate_viability_json(&bytes).expect_err("unknown successor must fail");
        assert!(error
            .to_string()
            .starts_with("GRO-VIABILITY-UNKNOWN-TRANSITION-REFERENCE"));
    }

    #[test]
    fn one_common_cause_counterexample_can_destroy_viability() {
        let mut value = fixture_value();
        value["models"][2]["transitions"]
            .as_array_mut()
            .expect("transitions array")
            .iter_mut()
            .filter(|transition| {
                transition["action_id"] == "independent_reserve"
                    && transition["disturbance_id"] == "compound_disruption"
            })
            .for_each(|transition| {
                transition["next_state_id"] = Value::String("failed".to_string());
            });
        let bytes = serde_json::to_vec(&value).expect("serialize mutated fixture");
        let receipt = evaluate_viability_json(&bytes).expect("complete counterexample fixture");
        assert!(receipt.robust_viable_initial_states.is_empty());
        assert_eq!(receipt.robust_viability_fraction, 0.0);
    }
}
