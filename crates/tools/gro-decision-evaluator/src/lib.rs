// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Deterministic evaluator for the GRO-Bench synthetic decision oracle.
//!
//! This crate evaluates a declared finite model/action fixture. It does not
//! establish probabilities over epistemically distinct model structures,
//! physical validity, field performance, or an admissible real-world action.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Formatter};

pub mod viability;
pub mod manifest;
pub mod information_state;
pub mod objective_regime;

pub const EVALUATOR_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const EXPECTED_SCHEMA_VERSION: &str = "GRO-DECISION-ORACLE-V0.1";
pub const EXPECTED_FIXTURE_STATUS: &str = "synthetic_fixture";
pub const EXPECTED_CLAIM_CEILING: &str = "synthetic_contract_consistency";
const WEIGHT_STATUS_UNQUALIFIED: &str = "illustrative_only_not_qualified";
const NUMERIC_TOLERANCE: f64 = 1.0e-9;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationError(String);

impl EvaluationError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl Display for EvaluationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for EvaluationError {}

pub type EvaluationResult<T> = Result<T, EvaluationError>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionOracle {
    schema_version: String,
    status: String,
    claim_ceiling: String,
    fixture_id: String,
    purpose: String,
    units: Units,
    model_probability_assumption: ModelProbabilityAssumption,
    constraints: Constraints,
    cost_budget_envelopes_units: Vec<f64>,
    population_slices: Vec<String>,
    models: Vec<Model>,
    actions: Vec<Action>,
    outputs: Vec<ModelActionOutput>,
    interpretation_rules: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Units {
    loss: String,
    probabilities: String,
    service_availability: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelProbabilityAssumption {
    status: String,
    weights: BTreeMap<String, f64>,
    warning: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Constraints {
    minimum_service_availability_by_service: BTreeMap<String, f64>,
    rule: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Model {
    model_id: String,
    description: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    action_id: String,
    description: String,
    lifecycle_cost_units: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelActionOutput {
    model_id: String,
    action_id: String,
    loss_units: f64,
    hard_feasible: bool,
    violations: Vec<String>,
    service_availability_by_group: BTreeMap<String, BTreeMap<String, f64>>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EvaluationReceipt {
    pub schema_version: String,
    pub evaluator: String,
    pub evaluator_version: String,
    pub fixture_id: String,
    pub input_sha256: String,
    pub status: String,
    pub claim_ceiling: String,
    pub recommendation_authorized: bool,
    pub probability_status: String,
    pub probability_warning: String,
    pub counts: EvaluationCounts,
    pub robust_feasible_actions: Vec<String>,
    pub budgeted_decisions: Vec<BudgetDecisionResult>,
    pub non_robust_actions: Vec<NonRobustAction>,
    pub per_model_feasible_actions: BTreeMap<String, Vec<String>>,
    pub action_summaries: Vec<ActionSummary>,
    pub decisions: DecisionMethodResults,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EvaluationCounts {
    pub model_count: usize,
    pub action_count: usize,
    pub model_action_pairs_expected: usize,
    pub model_action_pairs_evaluated: usize,
    pub population_slice_count: usize,
    pub essential_service_count: usize,
    pub cost_budget_envelope_count: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NonRobustAction {
    pub action_id: String,
    pub failing_models: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ActionSummary {
    pub action_id: String,
    pub lifecycle_cost_units: f64,
    pub model_losses: BTreeMap<String, f64>,
    pub model_regrets: BTreeMap<String, f64>,
    pub worst_case_loss: f64,
    pub maximum_model_regret: f64,
    pub illustrative_expected_loss_only: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BudgetDecisionResult {
    pub lifecycle_cost_budget_units: f64,
    pub eligible_robust_actions: Vec<String>,
    pub model_best_feasible_loss_within_budget: BTreeMap<String, f64>,
    pub maximum_model_regret_by_action: BTreeMap<String, f64>,
    pub expected_loss_demonstration_only: Option<String>,
    pub minimax_loss: Option<String>,
    pub minimax_regret: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DecisionMethodResults {
    pub expected_loss_demonstration_only: Option<String>,
    pub minimax_loss: Option<String>,
    pub minimax_regret: Option<String>,
    pub explanation: String,
}

/// Parse and evaluate raw fixture bytes. The receipt binds the exact input
/// bytes, so whitespace or content changes produce a different SHA-256.
pub fn evaluate_json(input: &[u8]) -> EvaluationResult<EvaluationReceipt> {
    let oracle: DecisionOracle = serde_json::from_slice(input)
        .map_err(|error| EvaluationError::new(format!("GRO-INPUT-JSON: {error}")))?;
    let input_sha256 = sha256_hex(input);
    evaluate_oracle(&oracle, input_sha256)
}

/// Evaluate an already parsed oracle with a caller-supplied input digest.
/// Prefer evaluate_json for ordinary use.
fn evaluate_oracle(
    oracle: &DecisionOracle,
    input_sha256: String,
) -> EvaluationResult<EvaluationReceipt> {
    validate_oracle(oracle)?;
    let models: Vec<String> = oracle.models.iter().map(|model| model.model_id.clone()).collect();
    let actions: Vec<String> = oracle.actions.iter().map(|action| action.action_id.clone()).collect();

    let mut outputs = BTreeMap::new();
    for output in &oracle.outputs {
        outputs.insert(
            (output.model_id.as_str(), output.action_id.as_str()),
            output,
        );
    }

    let mut per_model_feasible_actions = BTreeMap::new();
    for model_id in &models {
        let mut feasible = Vec::new();
        for action_id in &actions {
            let output = outputs
                .get(&(model_id.as_str(), action_id.as_str()))
                .ok_or_else(|| EvaluationError::new("GRO-MATRIX-INCOMPLETE: missing pair"))?;
            if output.hard_feasible {
                feasible.push(action_id.clone());
            }
        }
        feasible.sort();
        per_model_feasible_actions.insert(model_id.clone(), feasible);
    }

    let robust_feasible_actions: Vec<String> = actions
        .iter()
        .filter(|action_id| {
            models.iter().all(|model_id| {
                outputs
                    .get(&(model_id.as_str(), action_id.as_str()))
                    .is_some_and(|output| output.hard_feasible)
            })
        })
        .cloned()
        .collect();

    let mut non_robust_actions = Vec::new();
    for action_id in &actions {
        let failing_models: Vec<String> = models
            .iter()
            .filter(|model_id| {
                outputs
                    .get(&(model_id.as_str(), action_id.as_str()))
                    .is_none_or(|output| !output.hard_feasible)
            })
            .cloned()
            .collect();
        if !failing_models.is_empty() {
            non_robust_actions.push(NonRobustAction {
                action_id: action_id.clone(),
                failing_models,
            });
        }
    }
    non_robust_actions.sort_by(|left, right| left.action_id.cmp(&right.action_id));

    let mut model_best_feasible_loss = BTreeMap::new();
    for model_id in &models {
        let best = actions
            .iter()
            .filter_map(|action_id| {
                outputs
                    .get(&(model_id.as_str(), action_id.as_str()))
                    .filter(|output| output.hard_feasible)
                    .map(|output| output.loss_units)
            })
            .min_by(f64::total_cmp);
        model_best_feasible_loss.insert(model_id.clone(), best);
    }

    let action_costs: BTreeMap<&str, f64> = oracle
        .actions
        .iter()
        .map(|action| (action.action_id.as_str(), action.lifecycle_cost_units))
        .collect();

    let mut action_summaries = Vec::new();
    for action_id in &robust_feasible_actions {
        let mut model_losses = BTreeMap::new();
        let mut model_regrets = BTreeMap::new();
        for model_id in &models {
            let output = outputs
                .get(&(model_id.as_str(), action_id.as_str()))
                .ok_or_else(|| EvaluationError::new("GRO-MATRIX-INCOMPLETE: missing pair"))?;
            let best_loss = model_best_feasible_loss
                .get(model_id)
                .and_then(|value| *value)
                .ok_or_else(|| {
                    EvaluationError::new(format!(
                        "GRO-NO-FEASIBLE-ACTION: model {model_id} has no feasible action"
                    ))
                })?;
            model_losses.insert(model_id.clone(), output.loss_units);
            model_regrets.insert(model_id.clone(), output.loss_units - best_loss);
        }
        let worst_case_loss = model_losses
            .values()
            .copied()
            .max_by(f64::total_cmp)
            .ok_or_else(|| EvaluationError::new("GRO-EMPTY-MODEL-SET"))?;
        let maximum_model_regret = model_regrets
            .values()
            .copied()
            .max_by(f64::total_cmp)
            .ok_or_else(|| EvaluationError::new("GRO-EMPTY-REGRET-SET"))?;
        let illustrative_expected_loss_only = models
            .iter()
            .map(|model_id| {
                let weight = oracle
                    .model_probability_assumption
                    .weights
                    .get(model_id)
                    .copied()
                    .unwrap_or(0.0);
                let loss = model_losses.get(model_id).copied().unwrap_or(0.0);
                weight * loss
            })
            .sum();
        let lifecycle_cost_units = action_costs
            .get(action_id.as_str())
            .copied()
            .ok_or_else(|| EvaluationError::new("GRO-ACTION-COST-MISSING"))?;
        action_summaries.push(ActionSummary {
            action_id: action_id.clone(),
            lifecycle_cost_units,
            model_losses,
            model_regrets,
            worst_case_loss,
            maximum_model_regret,
            illustrative_expected_loss_only,
        });
    }
    action_summaries.sort_by(|left, right| left.action_id.cmp(&right.action_id));

    let expected_loss_demonstration_only = best_action(
        &action_summaries,
        |summary| summary.illustrative_expected_loss_only,
    );
    let minimax_loss = best_action(&action_summaries, |summary| summary.worst_case_loss);
    let minimax_regret = best_action(&action_summaries, |summary| summary.maximum_model_regret);

    let budgeted_decisions: Vec<BudgetDecisionResult> = oracle
        .cost_budget_envelopes_units
        .iter()
        .map(|budget| -> EvaluationResult<BudgetDecisionResult> {
            let mut eligible: Vec<ActionSummary> = action_summaries
                .iter()
                .filter(|summary| {
                    summary.lifecycle_cost_units <= *budget + NUMERIC_TOLERANCE
                })
                .cloned()
                .collect();

            // An envelope with no robust-feasible action is a valid benchmark
            // result, not a reason to abort evaluation of other envelopes.
            if eligible.is_empty() {
                return Ok(BudgetDecisionResult {
                    lifecycle_cost_budget_units: *budget,
                    eligible_robust_actions: Vec::new(),
                    model_best_feasible_loss_within_budget: BTreeMap::new(),
                    maximum_model_regret_by_action: BTreeMap::new(),
                    expected_loss_demonstration_only: None,
                    minimax_loss: None,
                    minimax_regret: None,
                });
            }

            // The regret comparator must obey the same cost ceiling as the
            // candidate action. Otherwise the benchmark compares a budgeted
            // policy against an infeasible, over-budget hindsight option.
            let mut model_best_feasible_loss_within_budget = BTreeMap::new();
            for model_id in &models {
                let best = actions
                    .iter()
                    .filter(|action_id| {
                        action_costs
                            .get(action_id.as_str())
                            .is_some_and(|cost| *cost <= *budget + NUMERIC_TOLERANCE)
                    })
                    .filter_map(|action_id| {
                        outputs
                            .get(&(model_id.as_str(), action_id.as_str()))
                            .filter(|output| output.hard_feasible)
                            .map(|output| output.loss_units)
                    })
                    .min_by(f64::total_cmp)
                    .ok_or_else(|| {
                        EvaluationError::new(format!(
                            "GRO-BUDGET-NO-FEASIBLE-ACTION: model {model_id}, budget {budget}"
                        ))
                    })?;
                model_best_feasible_loss_within_budget.insert(model_id.clone(), best);
            }

            for summary in &mut eligible {
                let mut regrets = BTreeMap::new();
                for (model_id, loss) in &summary.model_losses {
                    let reference = model_best_feasible_loss_within_budget
                        .get(model_id)
                        .copied()
                        .ok_or_else(|| {
                            EvaluationError::new(format!(
                                "GRO-BUDGET-REGRET-REFERENCE-MISSING: {model_id}"
                            ))
                        })?;
                    let regret = loss - reference;
                    if regret < -NUMERIC_TOLERANCE {
                        return Err(EvaluationError::new(format!(
                            "GRO-BUDGET-NEGATIVE-REGRET: {}/{}",
                            summary.action_id, model_id
                        )));
                    }
                    regrets.insert(model_id.clone(), regret.max(0.0));
                }
                summary.model_regrets = regrets;
                summary.maximum_model_regret = summary
                    .model_regrets
                    .values()
                    .copied()
                    .max_by(f64::total_cmp)
                    .ok_or_else(|| EvaluationError::new("GRO-BUDGET-EMPTY-REGRET-SET"))?;
            }

            let maximum_model_regret_by_action = eligible
                .iter()
                .map(|summary| {
                    (
                        summary.action_id.clone(),
                        summary.maximum_model_regret,
                    )
                })
                .collect();
            Ok(BudgetDecisionResult {
                lifecycle_cost_budget_units: *budget,
                eligible_robust_actions: eligible
                    .iter()
                    .map(|summary| summary.action_id.clone())
                    .collect(),
                model_best_feasible_loss_within_budget,
                maximum_model_regret_by_action,
                expected_loss_demonstration_only: best_action(
                    &eligible,
                    |summary| summary.illustrative_expected_loss_only,
                ),
                minimax_loss: best_action(&eligible, |summary| summary.worst_case_loss),
                minimax_regret: best_action(&eligible, |summary| summary.maximum_model_regret),
            })
        })
        .collect::<EvaluationResult<Vec<_>>>()?;

    let expected_pairs = models.len() * actions.len();
    let limitations = vec![
        "Synthetic fixture only; not a geographic, climate, engineering, field, or institutional assessment."
            .to_string(),
        "Model structures are epistemic alternatives. The supplied weights are unqualified and are used only for a labelled sensitivity demonstration."
            .to_string(),
        "No probability measure is supplied for within-model stochastic outcomes; CVaR is not calculated."
            .to_string(),
        "Static outcome matrix only; adaptive triggers, time-series service deficits, viability kernels, and counterfactual outcomes are not evaluated."
            .to_string(),
        "A robust-feasible action is feasible only under this finite declared model set and its declared synthetic service floors."
            .to_string(),
    ];

    Ok(EvaluationReceipt {
        schema_version: "GRO-DECISION-RECEIPT-V0.1".to_string(),
        evaluator: "gro-decision-evaluator".to_string(),
        evaluator_version: EVALUATOR_VERSION.to_string(),
        fixture_id: oracle.fixture_id.clone(),
        input_sha256,
        status: "synthetic_evaluation".to_string(),
        claim_ceiling: oracle.claim_ceiling.clone(),
        recommendation_authorized: false,
        probability_status: oracle.model_probability_assumption.status.clone(),
        probability_warning: oracle.model_probability_assumption.warning.clone(),
        counts: EvaluationCounts {
            model_count: models.len(),
            action_count: actions.len(),
            model_action_pairs_expected: expected_pairs,
            model_action_pairs_evaluated: oracle.outputs.len(),
            population_slice_count: oracle.population_slices.len(),
            essential_service_count: oracle
                .constraints
                .minimum_service_availability_by_service
                .len(),
            cost_budget_envelope_count: oracle.cost_budget_envelopes_units.len(),
        },
        robust_feasible_actions,
        budgeted_decisions,
        non_robust_actions,
        per_model_feasible_actions,
        action_summaries,
        decisions: DecisionMethodResults {
            expected_loss_demonstration_only,
            minimax_loss,
            minimax_regret,
            explanation: "The top-level methods are unbudgeted comparisons over all robust-feasible synthetic actions. Use budgeted_decisions for matched-cost comparisons; each budget computes a per-model best-feasible regret reference within that same cost ceiling. Expected loss uses unqualified illustrative weights and is only a sensitivity demonstration. No real-world recommendation is authorized.".to_string(),
        },
        limitations,
    })
}

fn best_action(
    summaries: &[ActionSummary],
    score: impl Fn(&ActionSummary) -> f64,
) -> Option<String> {
    summaries
        .iter()
        .min_by(|left, right| {
            score(left)
                .total_cmp(&score(right))
                .then_with(|| left.action_id.cmp(&right.action_id))
        })
        .map(|summary| summary.action_id.clone())
}

fn validate_oracle(oracle: &DecisionOracle) -> EvaluationResult<()> {
    if oracle.schema_version != EXPECTED_SCHEMA_VERSION {
        return Err(EvaluationError::new("GRO-SCHEMA-VERSION: unsupported schema version"));
    }
    if oracle.status != EXPECTED_FIXTURE_STATUS {
        return Err(EvaluationError::new("GRO-STATUS: evaluator accepts synthetic fixtures only"));
    }
    if oracle.claim_ceiling != EXPECTED_CLAIM_CEILING {
        return Err(EvaluationError::new("GRO-CLAIM-CEILING: synthetic fixture has an invalid claim ceiling"));
    }
    for (name, value) in [
        ("purpose", oracle.purpose.as_str()),
        ("loss unit", oracle.units.loss.as_str()),
        ("probability unit", oracle.units.probabilities.as_str()),
        ("service availability unit", oracle.units.service_availability.as_str()),
        ("constraint rule", oracle.constraints.rule.as_str()),
        ("probability warning", oracle.model_probability_assumption.warning.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(EvaluationError::new(format!("GRO-EMPTY-FIELD: {name}")));
        }
    }
    if oracle.model_probability_assumption.status != WEIGHT_STATUS_UNQUALIFIED {
        return Err(EvaluationError::new(
            "GRO-PROBABILITY-STATUS: v0.1 accepts unqualified weights for demonstration only",
        ));
    }
    if oracle.population_slices.is_empty() {
        return Err(EvaluationError::new("GRO-POPULATION-SLICES-EMPTY"));
    }
    validate_unique(
        oracle.population_slices.iter().map(String::as_str),
        "population slice",
    )?;
    if oracle.models.is_empty() || oracle.actions.is_empty() {
        return Err(EvaluationError::new("GRO-MODEL-OR-ACTION-SET-EMPTY"));
    }
    validate_unique(oracle.models.iter().map(|item| item.model_id.as_str()), "model id")?;
    validate_unique(oracle.actions.iter().map(|item| item.action_id.as_str()), "action id")?;
    if oracle.models.iter().any(|model| model.description.trim().is_empty()) {
        return Err(EvaluationError::new("GRO-MODEL-DESCRIPTION-EMPTY"));
    }
    if oracle.actions.iter().any(|action| action.description.trim().is_empty()) {
        return Err(EvaluationError::new("GRO-ACTION-DESCRIPTION-EMPTY"));
    }

    if oracle.cost_budget_envelopes_units.is_empty() {
        return Err(EvaluationError::new("GRO-COST-BUDGETS-EMPTY"));
    }
    let mut previous_budget = -1.0_f64;
    for budget in &oracle.cost_budget_envelopes_units {
        if !budget.is_finite() || *budget < 0.0 || *budget <= previous_budget {
            return Err(EvaluationError::new(
                "GRO-COST-BUDGETS: budgets must be finite, non-negative, unique, and strictly increasing",
            ));
        }
        previous_budget = *budget;
    }

    let floors = &oracle.constraints.minimum_service_availability_by_service;
    if floors.is_empty() {
        return Err(EvaluationError::new("GRO-SERVICE-FLOORS-EMPTY"));
    }
    for (service, floor) in floors {
        if !floor.is_finite() || !(0.0..=1.0).contains(floor) {
            return Err(EvaluationError::new(format!(
                "GRO-SERVICE-FLOOR-RANGE: {service}"
            )));
        }
    }

    for action in &oracle.actions {
        if !action.lifecycle_cost_units.is_finite() || action.lifecycle_cost_units < 0.0 {
            return Err(EvaluationError::new(format!(
                "GRO-ACTION-COST: {}",
                action.action_id
            )));
        }
    }

    let model_ids: BTreeSet<&str> = oracle.models.iter().map(|item| item.model_id.as_str()).collect();
    let weight_ids: BTreeSet<&str> = oracle
        .model_probability_assumption
        .weights
        .keys()
        .map(String::as_str)
        .collect();
    if model_ids != weight_ids {
        return Err(EvaluationError::new(
            "GRO-WEIGHT-MODEL-SET: weights must cover exactly the declared model structures",
        ));
    }
    let mut weight_sum = 0.0;
    for (model_id, weight) in &oracle.model_probability_assumption.weights {
        if !weight.is_finite() || !(0.0..=1.0).contains(weight) {
            return Err(EvaluationError::new(format!(
                "GRO-WEIGHT-RANGE: {model_id}"
            )));
        }
        weight_sum += weight;
    }
    if (weight_sum - 1.0).abs() > NUMERIC_TOLERANCE {
        return Err(EvaluationError::new("GRO-WEIGHT-SUM: illustrative weights must sum to one"));
    }

    let expected_groups: BTreeSet<&str> = oracle
        .population_slices
        .iter()
        .map(String::as_str)
        .collect();
    let expected_services: BTreeSet<&str> = floors.keys().map(String::as_str).collect();
    let expected_model_ids: BTreeSet<&str> = model_ids;
    let expected_action_ids: BTreeSet<&str> = oracle
        .actions
        .iter()
        .map(|item| item.action_id.as_str())
        .collect();

    let mut seen_pairs = BTreeSet::new();
    for output in &oracle.outputs {
        if !expected_model_ids.contains(output.model_id.as_str())
            || !expected_action_ids.contains(output.action_id.as_str())
        {
            return Err(EvaluationError::new(format!(
                "GRO-UNKNOWN-MODEL-ACTION-PAIR: {}/{}",
                output.model_id, output.action_id
            )));
        }
        let pair = (output.model_id.as_str(), output.action_id.as_str());
        if !seen_pairs.insert(pair) {
            return Err(EvaluationError::new(format!(
                "GRO-DUPLICATE-MODEL-ACTION-PAIR: {}/{}",
                output.model_id, output.action_id
            )));
        }
        if !output.loss_units.is_finite() || output.loss_units < 0.0 {
            return Err(EvaluationError::new(format!(
                "GRO-LOSS-RANGE: {}/{}",
                output.model_id, output.action_id
            )));
        }
        let actual_groups: BTreeSet<&str> = output
            .service_availability_by_group
            .keys()
            .map(String::as_str)
            .collect();
        if actual_groups != expected_groups {
            return Err(EvaluationError::new(format!(
                "GRO-POPULATION-COVERAGE: {}/{}",
                output.model_id, output.action_id
            )));
        }

        let mut expected_violations = Vec::new();
        for (group_id, service_values) in &output.service_availability_by_group {
            let actual_services: BTreeSet<&str> =
                service_values.keys().map(String::as_str).collect();
            if actual_services != expected_services {
                return Err(EvaluationError::new(format!(
                    "GRO-SERVICE-COVERAGE: {}/{}/{}",
                    output.model_id, output.action_id, group_id
                )));
            }
            for (service_id, availability) in service_values {
                if !availability.is_finite() || !(0.0..=1.0).contains(availability) {
                    return Err(EvaluationError::new(format!(
                        "GRO-SERVICE-AVAILABILITY-RANGE: {}/{}/{}/{}",
                        output.model_id, output.action_id, group_id, service_id
                    )));
                }
                let floor = floors.get(service_id).copied().ok_or_else(|| {
                    EvaluationError::new(format!("GRO-SERVICE-FLOOR-MISSING: {service_id}"))
                })?;
                if availability + NUMERIC_TOLERANCE < floor {
                    expected_violations.push(format!("{service_id}_floor"));
                }
            }
        }
        expected_violations.sort();
        expected_violations.dedup();
        let mut declared_violations = output.violations.clone();
        declared_violations.sort();
        if declared_violations.windows(2).any(|window| window[0] == window[1]) {
            return Err(EvaluationError::new(format!(
                "GRO-DUPLICATE-VIOLATION: {}/{}",
                output.model_id, output.action_id
            )));
        }
        if declared_violations != expected_violations {
            return Err(EvaluationError::new(format!(
                "GRO-VIOLATION-MISMATCH: {}/{}",
                output.model_id, output.action_id
            )));
        }
        let computed_feasible = expected_violations.is_empty();
        if output.hard_feasible != computed_feasible {
            return Err(EvaluationError::new(format!(
                "GRO-FEASIBILITY-MISMATCH: {}/{}",
                output.model_id, output.action_id
            )));
        }
    }

    let expected_pair_count = oracle.models.len() * oracle.actions.len();
    if oracle.outputs.len() != expected_pair_count || seen_pairs.len() != expected_pair_count {
        return Err(EvaluationError::new(format!(
            "GRO-MATRIX-INCOMPLETE: expected {expected_pair_count} model/action pairs, found {}",
            oracle.outputs.len()
        )));
    }
    if oracle.interpretation_rules.is_empty()
        || oracle.interpretation_rules.iter().any(|rule| rule.trim().is_empty())
    {
        return Err(EvaluationError::new("GRO-INTERPRETATION-RULES: missing or empty rule"));
    }
    Ok(())
}

fn validate_unique<'a>(
    values: impl Iterator<Item = &'a str>,
    label: &str,
) -> EvaluationResult<()> {
    let mut seen = BTreeSet::new();
    for value in values {
        if value.trim().is_empty() {
            return Err(EvaluationError::new(format!("GRO-EMPTY-ID: {label}")));
        }
        if !seen.insert(value) {
            return Err(EvaluationError::new(format!("GRO-DUPLICATE-ID: {label} {value}")));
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

    const ORACLE_JSON: &str =
        include_str!("../../../../docs/research/global-resilience-observatory/GRO_DECISION_ORACLE_SYNTHETIC_V0_1.json");

    fn evaluate_value(value: &Value) -> EvaluationResult<EvaluationReceipt> {
        let bytes = serde_json::to_vec(value)
            .map_err(|error| EvaluationError::new(error.to_string()))?;
        evaluate_json(&bytes)
    }

    fn oracle_value() -> Value {
        serde_json::from_str(ORACLE_JSON).expect("checked-in synthetic oracle must parse")
    }

    #[test]
    fn checked_in_oracle_produces_expected_decision_sensitivity() {
        let receipt = evaluate_json(ORACLE_JSON.as_bytes()).expect("oracle should evaluate");
        assert_eq!(receipt.counts.model_count, 3);
        assert_eq!(receipt.counts.action_count, 5);
        assert_eq!(receipt.counts.model_action_pairs_expected, 15);
        assert_eq!(receipt.counts.model_action_pairs_evaluated, 15);
        assert_eq!(receipt.counts.cost_budget_envelope_count, 3);
        assert_eq!(
            receipt.robust_feasible_actions,
            vec![
                "distributed_reserve".to_string(),
                "diversified_reserve".to_string(),
                "adaptive_portfolio".to_string()
            ]
        );
        assert_eq!(
            receipt.decisions.expected_loss_demonstration_only.as_deref(),
            Some("distributed_reserve")
        );
        assert_eq!(
            receipt.decisions.minimax_loss.as_deref(),
            Some("diversified_reserve")
        );
        assert_eq!(
            receipt.decisions.minimax_regret.as_deref(),
            Some("adaptive_portfolio")
        );
        assert_eq!(receipt.budgeted_decisions.len(), 3);
        assert_eq!(
            receipt.budgeted_decisions[0].eligible_robust_actions,
            vec!["distributed_reserve".to_string()]
        );
        assert_eq!(
            receipt.budgeted_decisions[1].minimax_loss.as_deref(),
            Some("adaptive_portfolio")
        );
        assert_eq!(
            receipt.budgeted_decisions[2].minimax_loss.as_deref(),
            Some("diversified_reserve")
        );
        assert_eq!(
            receipt.budgeted_decisions[0].model_best_feasible_loss_within_budget
                ["dependency_cascade"],
            70.0
        );
        assert_eq!(
            receipt.budgeted_decisions[1].model_best_feasible_loss_within_budget
                ["dependency_cascade"],
            55.0
        );
        assert_eq!(
            receipt.budgeted_decisions[1].maximum_model_regret_by_action
                ["distributed_reserve"],
            15.0
        );
        assert_eq!(
            receipt.budgeted_decisions[1].maximum_model_regret_by_action
                ["adaptive_portfolio"],
            15.0
        );
        assert!(!receipt.recommendation_authorized);
        assert_eq!(receipt.claim_ceiling, EXPECTED_CLAIM_CEILING.to_string());
    }

    #[test]
    fn empty_robust_budget_is_reported_without_aborting_other_budgets() {
        let mut value = oracle_value();
        value["cost_budget_envelopes_units"] = Value::Array(vec![
            Value::from(0.0),
            Value::from(40.0),
        ]);
        let receipt = evaluate_value(&value).expect("empty budget is a valid result");
        assert!(receipt.budgeted_decisions[0].eligible_robust_actions.is_empty());
        assert!(receipt.budgeted_decisions[0].minimax_regret.is_none());
        assert_eq!(
            receipt.budgeted_decisions[1].eligible_robust_actions,
            vec!["distributed_reserve".to_string()]
        );
    }

    #[test]
    fn receipt_binds_exact_input_bytes_and_is_deterministic() {
        let first = evaluate_json(ORACLE_JSON.as_bytes()).expect("first run");
        let second = evaluate_json(ORACLE_JSON.as_bytes()).expect("second run");
        assert_eq!(first, second);
        assert_eq!(first.input_sha256, sha256_hex(ORACLE_JSON.as_bytes()));
    }

    #[test]
    fn rejects_missing_model_action_pair() {
        let mut value = oracle_value();
        value["outputs"].as_array_mut().expect("outputs array").pop();
        let error = evaluate_value(&value).expect_err("missing pair must fail closed");
        assert!(error.to_string().starts_with("GRO-MATRIX-INCOMPLETE"));
    }

    #[test]
    fn rejects_duplicate_model_action_pair() {
        let mut value = oracle_value();
        let first = value["outputs"][0].clone();
        value["outputs"]
            .as_array_mut()
            .expect("outputs array")
            .push(first);
        let error = evaluate_value(&value).expect_err("duplicate pair must fail closed");
        assert!(error.to_string().starts_with("GRO-DUPLICATE-MODEL-ACTION-PAIR"));
    }

    #[test]
    fn rejects_feasibility_flag_that_disagrees_with_service_floors() {
        let mut value = oracle_value();
        value["outputs"][1]["hard_feasible"] = Value::Bool(false);
        let error = evaluate_value(&value).expect_err("mismatch must fail closed");
        assert!(error.to_string().starts_with("GRO-FEASIBILITY-MISMATCH"));
    }

    #[test]
    fn rejects_service_floor_violation_that_is_not_declared() {
        let mut value = oracle_value();
        value["outputs"][1]["service_availability_by_group"]["remote"]["water"] =
            Value::from(0.79);
        let error = evaluate_value(&value).expect_err("undeclared violation must fail closed");
        assert!(error.to_string().starts_with("GRO-VIOLATION-MISMATCH"));
    }

    #[test]
    fn rejects_missing_population_slice() {
        let mut value = oracle_value();
        value["outputs"][1]["service_availability_by_group"]
            .as_object_mut()
            .expect("group map")
            .remove("remote");
        let error = evaluate_value(&value).expect_err("missing group must fail closed");
        assert!(error.to_string().starts_with("GRO-POPULATION-COVERAGE"));
    }

    #[test]
    fn rejects_unqualified_probability_weights_claimed_as_qualified() {
        let mut value = oracle_value();
        value["model_probability_assumption"]["status"] = Value::String("qualified".to_string());
        let error = evaluate_value(&value).expect_err("unqualified weights cannot be promoted");
        assert!(error.to_string().starts_with("GRO-PROBABILITY-STATUS"));
    }

    #[test]
    fn rejects_probability_weights_that_do_not_cover_model_set() {
        let mut value = oracle_value();
        value["model_probability_assumption"]["weights"]
            .as_object_mut()
            .expect("weights map")
            .remove("common_cause");
        let error = evaluate_value(&value).expect_err("partial weights must fail closed");
        assert!(error.to_string().starts_with("GRO-WEIGHT-MODEL-SET"));
    }

    #[test]
    fn rejects_unknown_fields() {
        let mut value = oracle_value();
        value["unexpected_field"] = Value::Bool(true);
        let error = evaluate_value(&value).expect_err("unknown field must fail closed");
        assert!(error.to_string().starts_with("GRO-INPUT-JSON"));
    }

    #[test]
    fn rejects_out_of_range_service_availability() {
        let mut value = oracle_value();
        value["outputs"][1]["service_availability_by_group"]["remote"]["water"] =
            Value::from(1.01);
        let error = evaluate_value(&value).expect_err("availability above one must fail");
        assert!(error.to_string().starts_with("GRO-SERVICE-AVAILABILITY-RANGE"));
    }

    #[test]
    fn sha256_matches_known_empty_input_vector() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
