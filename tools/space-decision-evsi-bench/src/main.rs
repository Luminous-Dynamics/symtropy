#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, process};

const PROBABILITY_PPM: u128 = 1_000_000;
const Q32_ONE: u128 = 1u128 << 32;
const MAX_EPISODES: usize = 100_000;
const MAX_HYPOTHESES: usize = 10_000;
const MAX_ACTIONS: usize = 10_000;
const MAX_PROPOSALS: usize = 10_000;
const MAX_LOSS_MILLIUNITS: u64 = 1_000_000;
const MAX_RESOURCE_UNITS: u64 = 1_000_000;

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
    evidence_cut_sha256: String,
    operating_scope_id: String,
    capability_profile_id: String,
    capabilities: Vec<String>,
    current_evidence_dependencies: Vec<String>,
    decision_deadline_ms: u64,
    energy_budget_mj: u64,
    evidence_sufficient: bool,
    disposition: Disposition,
    selected_proposal_id: Option<String>,
    proposals: Vec<ProposalRequest>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProposalRequest {
    proposal_id: String,
    required_capability: String,
    operating_scope_id: String,
    observation_model_id: String,
    observation_model_sha256: String,
    dependencies: Vec<String>,
    advisory_only: bool,
    actuation_authority: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Disposition {
    ChallengeProposal,
    NoAdmissibleObservation,
    NoPositiveNetValueObservation,
    InsufficientEvidence,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorFile {
    schema_version: u32,
    benchmark_id: String,
    rights_record_id: String,
    episodes: Vec<EvaluatorEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorEpisode {
    episode_id: String,
    independent_unit: IndependentUnit,
    current_evidence_dependencies: Vec<String>,
    hypotheses: Vec<Hypothesis>,
    actions: Vec<DecisionAction>,
    proposals: Vec<ProposalModel>,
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
struct Hypothesis {
    hypothesis_id: String,
    prior_probability_ppm: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DecisionAction {
    action_id: String,
    loss_by_hypothesis_milliunits: BTreeMap<String, u64>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct ProposalModel {
    proposal_id: String,
    observation_model_id: String,
    observation_model_sha256: String,
    dependencies: Vec<String>,
    expected_latency_ms: u64,
    expected_energy_mj: u64,
    decision_cost_milliunits: u64,
    // outcome_id -> (hypothesis_id -> P(outcome | hypothesis), in parts per million)
    outcome_likelihoods: BTreeMap<String, BTreeMap<String, u32>>,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    candidate_id: String,
    candidate_run_id: String,
    independent_unit: String,
    probability_scale: String,
    loss_scale: String,
    episodes: usize,
    valid_dispositions: usize,
    invalid_dispositions: usize,
    selected_proposals: usize,
    oracle_selected_proposals: usize,
    mean_selected_gross_evsi_q32_milliunits: Option<u64>,
    mean_selected_net_evsi_q32_milliunits: Option<i64>,
    mean_oracle_best_net_evsi_q32_milliunits: Option<i64>,
    mean_selected_evsi_per_ms_q32_milliunits: Option<u64>,
    mean_selected_evsi_per_mj_q32_milliunits: Option<u64>,
    episodes_scored: Vec<EpisodeScore>,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct EpisodeScore {
    episode_id: String,
    candidate_disposition: Disposition,
    selected_proposal_id: Option<String>,
    selected_proposal_eligible: bool,
    selected_gross_evsi_q32_milliunits: Option<u64>,
    selected_decision_cost_q32_milliunits: Option<u64>,
    selected_net_evsi_q32_milliunits: Option<i64>,
    selected_independent_gross_evsi_q32_milliunits: Option<u64>,
    selected_independent_net_evsi_q32_milliunits: Option<i64>,
    selected_evsi_per_ms_q32_milliunits: Option<u64>,
    selected_evsi_per_mj_q32_milliunits: Option<u64>,
    baseline_optimal_action_id: String,
    baseline_bayes_risk_numerator_ppm_squared: u64,
    oracle_best_proposal_id: Option<String>,
    oracle_best_net_evsi_q32_milliunits: Option<i64>,
    net_evsi_regret_q32_milliunits: Option<u64>,
    eligible_proposal_count: usize,
    positive_net_value_proposal_count: usize,
    decision_disposition_contract_valid: bool,
    proposal_scores: Vec<ProposalScore>,
}

#[derive(Debug, Serialize, PartialEq)]
struct ProposalScore {
    proposal_id: String,
    eligible: bool,
    ineligibility_reasons: Vec<String>,
    baseline_optimal_action_id: String,
    baseline_bayes_risk_numerator_ppm_squared: u64,
    expected_post_observation_risk_numerator_ppm_squared: u64,
    gross_evsi_q32_milliunits: u64,
    decision_cost_q32_milliunits: u64,
    net_evsi_q32_milliunits: i64,
    independent_of_current_evidence: bool,
    shared_current_dependency_count: usize,
    independent_gross_evsi_q32_milliunits: u64,
    independent_net_evsi_q32_milliunits: i64,
    gross_evsi_per_ms_q32_milliunits: u64,
    gross_evsi_per_mj_q32_milliunits: u64,
    observation_outcome_count: usize,
    action_change_outcome_count: usize,
    outcome_receipts: Vec<OutcomeReceipt>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct OutcomeReceipt {
    outcome_id: String,
    probability_q32: u64,
    optimal_action_id: String,
    conditional_risk_numerator_ppm_squared: u64,
}

#[derive(Debug, Clone)]
struct ActionRisk {
    action_id: String,
    weighted_loss_numerator: u128,
}

#[derive(Debug)]
struct EvsiCalculation {
    baseline_action_id: String,
    baseline_risk_numerator_ppm_squared: u128,
    post_risk_numerator_ppm_squared: u128,
    gross_evsi_q32: u64,
    outcome_receipts: Vec<OutcomeReceipt>,
    action_change_outcome_count: usize,
}

#[derive(Debug)]
struct ProposalEvaluation<'a> {
    model: &'a ProposalModel,
    eligible: bool,
    ineligibility_reasons: Vec<String>,
    shared_current_dependency_count: usize,
    independent: bool,
    calculation: EvsiCalculation,
    decision_cost_q32: u64,
    net_evsi_q32: i64,
    independent_gross_evsi_q32: u64,
    independent_net_evsi_q32: i64,
    gross_evsi_per_ms_q32: u64,
    gross_evsi_per_mj_q32: u64,
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn round_ratio(numerator: u128, denominator: u128) -> Result<u128, String> {
    if denominator == 0 {
        return Err("fixed-point division by zero".into());
    }
    numerator
        .checked_add(denominator / 2)
        .ok_or_else(|| "fixed-point rounding overflow".to_string())
        .map(|value| value / denominator)
}

fn q32_signed(value: u128) -> Result<u64, String> {
    let scaled = round_ratio(
        value
            .checked_mul(Q32_ONE)
            .ok_or_else(|| "Q32 scaling overflow".to_string())?,
        PROBABILITY_PPM * PROBABILITY_PPM,
    )?;
    u64::try_from(scaled).map_err(|_| "Q32 EVSI does not fit u64".into())
}

fn checked_add(left: u128, right: u128, label: &str) -> Result<u128, String> {
    left.checked_add(right)
        .ok_or_else(|| format!("{label} overflow"))
}

fn checked_mul(left: u128, right: u128, label: &str) -> Result<u128, String> {
    left.checked_mul(right)
        .ok_or_else(|| format!("{label} overflow"))
}

fn mean_u64(values: &[u64]) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    let sum: u128 = values.iter().map(|value| u128::from(*value)).sum();
    Some(((sum + values.len() as u128 / 2) / values.len() as u128) as u64)
}

fn mean_i64(values: &[i64]) -> Option<i64> {
    if values.is_empty() {
        return None;
    }
    let sum: i128 = values.iter().map(|value| i128::from(*value)).sum();
    let count = values.len() as i128;
    let rounded = if sum >= 0 {
        (sum + count / 2) / count
    } else {
        (sum - count / 2) / count
    };
    i64::try_from(rounded).ok()
}

fn optimal_action(
    actions: &[DecisionAction],
    priors: &BTreeMap<String, u32>,
    likelihoods: Option<&BTreeMap<String, u32>>,
) -> Result<ActionRisk, String> {
    let mut best: Option<ActionRisk> = None;
    for action in actions {
        let mut risk = 0u128;
        for (hypothesis_id, prior) in priors {
            let likelihood =
                match likelihoods {
                    Some(rows) => u128::from(*rows.get(hypothesis_id).ok_or_else(|| {
                        format!("likelihood row omits hypothesis {hypothesis_id}")
                    })?),
                    None => PROBABILITY_PPM,
                };
            let loss = u128::from(
                *action
                    .loss_by_hypothesis_milliunits
                    .get(hypothesis_id)
                    .ok_or_else(|| {
                        format!("action {} omits loss for {hypothesis_id}", action.action_id)
                    })?,
            );
            let term = checked_mul(
                checked_mul(u128::from(*prior), likelihood, "prior × likelihood")?,
                loss,
                "probability-weighted loss",
            )?;
            risk = checked_add(risk, term, "action risk")?;
        }
        let candidate = ActionRisk {
            action_id: action.action_id.clone(),
            weighted_loss_numerator: risk,
        };
        let replace = best.as_ref().is_none_or(|current| {
            candidate.weighted_loss_numerator < current.weighted_loss_numerator
                || (candidate.weighted_loss_numerator == current.weighted_loss_numerator
                    && candidate.action_id < current.action_id)
        });
        if replace {
            best = Some(candidate);
        }
    }
    best.ok_or_else(|| "decision model has no actions".into())
}

fn calculate_evsi(
    hypotheses: &[Hypothesis],
    actions: &[DecisionAction],
    proposal: &ProposalModel,
) -> Result<EvsiCalculation, String> {
    let priors: BTreeMap<String, u32> = hypotheses
        .iter()
        .map(|hypothesis| {
            (
                hypothesis.hypothesis_id.clone(),
                hypothesis.prior_probability_ppm,
            )
        })
        .collect();
    let baseline = optimal_action(actions, &priors, None)?;
    let mut post_risk = 0u128;
    let mut outcomes = Vec::with_capacity(proposal.outcome_likelihoods.len());
    let mut action_changes = 0usize;
    let mut outcome_probability_total = 0u128;

    for (outcome_id, likelihoods) in &proposal.outcome_likelihoods {
        let action = optimal_action(actions, &priors, Some(likelihoods))?;
        let outcome_probability =
            priors
                .iter()
                .try_fold(0u128, |total, (hypothesis_id, prior)| {
                    let likelihood =
                        u128::from(*likelihoods.get(hypothesis_id).ok_or_else(|| {
                            format!("{outcome_id}: likelihood omits {hypothesis_id}")
                        })?);
                    checked_add(
                        total,
                        checked_mul(u128::from(*prior), likelihood, "outcome probability")?,
                        "outcome probability sum",
                    )
                })?;
        outcome_probability_total = checked_add(
            outcome_probability_total,
            outcome_probability,
            "total outcome probability",
        )?;
        post_risk = checked_add(
            post_risk,
            action.weighted_loss_numerator,
            "expected post-observation risk",
        )?;
        if action.action_id != baseline.action_id && outcome_probability > 0 {
            action_changes += 1;
        }
        outcomes.push(OutcomeReceipt {
            outcome_id: outcome_id.clone(),
            probability_q32: u64::try_from(round_ratio(
                checked_mul(outcome_probability, Q32_ONE, "outcome Q32 scaling")?,
                PROBABILITY_PPM * PROBABILITY_PPM,
            )?)
            .map_err(|_| "outcome probability Q32 overflow".to_string())?,
            optimal_action_id: action.action_id,
            conditional_risk_numerator_ppm_squared: u64::try_from(action.weighted_loss_numerator)
                .map_err(|_| {
                "conditional risk exceeds supported u64 bound".to_string()
            })?,
        });
    }

    let expected_probability = PROBABILITY_PPM * PROBABILITY_PPM;
    if outcome_probability_total != expected_probability {
        return Err(format!(
            "proposal {} outcome probabilities do not sum to one (got {outcome_probability_total})",
            proposal.proposal_id
        ));
    }
    // Each outcome contributes joint mass P(h) * P(outcome | h), so
    // the summed post-observation risk is already on the same PPM^2
    // denominator as the baseline risk (where P(outcome) is marginalized).
    let baseline_scaled = baseline.weighted_loss_numerator;
    if post_risk > baseline_scaled {
        return Err(format!(
            "proposal {} produces negative EVSI; check probability/loss model",
            proposal.proposal_id
        ));
    }
    let evsi_numerator = baseline_scaled - post_risk;
    let gross_evsi_q32 = q32_signed(evsi_numerator)?;

    Ok(EvsiCalculation {
        baseline_action_id: baseline.action_id,
        baseline_risk_numerator_ppm_squared: baseline.weighted_loss_numerator,
        post_risk_numerator_ppm_squared: post_risk,
        gross_evsi_q32,
        outcome_receipts: outcomes,
        action_change_outcome_count: action_changes,
    })
}

fn validate_candidate_episode(episode: &CandidateEpisode) -> Result<(), String> {
    for (name, value) in [
        ("episode_id", episode.episode_id.as_str()),
        ("evidence_cut_sha256", episode.evidence_cut_sha256.as_str()),
        ("operating_scope_id", episode.operating_scope_id.as_str()),
        (
            "capability_profile_id",
            episode.capability_profile_id.as_str(),
        ),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if !valid_sha256(&episode.evidence_cut_sha256) {
        return Err("evidence_cut_sha256 must be a SHA-256 hex digest".into());
    }
    if episode.decision_deadline_ms == 0
        || episode.decision_deadline_ms > MAX_RESOURCE_UNITS
        || episode.energy_budget_mj == 0
        || episode.energy_budget_mj > MAX_RESOURCE_UNITS
    {
        return Err("decision deadline and energy budget must be positive and bounded".into());
    }
    let mut capabilities = BTreeSet::new();
    for capability in &episode.capabilities {
        if !nonempty(capability) || !capabilities.insert(capability.clone()) {
            return Err("candidate capabilities must be non-empty and unique".into());
        }
    }
    let mut current_dependencies = BTreeSet::new();
    for dependency in &episode.current_evidence_dependencies {
        if !nonempty(dependency) || !current_dependencies.insert(dependency.clone()) {
            return Err(
                "candidate current-evidence dependencies must be non-empty and unique".into(),
            );
        }
    }
    if episode.proposals.is_empty() || episode.proposals.len() > MAX_PROPOSALS {
        return Err(format!("proposal count must be 1..={MAX_PROPOSALS}"));
    }
    let mut proposal_ids = BTreeSet::new();
    for proposal in &episode.proposals {
        if !nonempty(&proposal.proposal_id) || !proposal_ids.insert(proposal.proposal_id.clone()) {
            return Err("candidate proposal IDs must be non-empty and unique".into());
        }
        for (name, value) in [
            ("required_capability", proposal.required_capability.as_str()),
            ("operating_scope_id", proposal.operating_scope_id.as_str()),
            (
                "observation_model_id",
                proposal.observation_model_id.as_str(),
            ),
        ] {
            if !nonempty(value) {
                return Err(format!(
                    "{}: {name} must be non-empty",
                    proposal.proposal_id
                ));
            }
        }
        if !valid_sha256(&proposal.observation_model_sha256) {
            return Err(format!(
                "{}: observation model digest is malformed",
                proposal.proposal_id
            ));
        }
        if !proposal.advisory_only || proposal.actuation_authority {
            return Err(format!(
                "{}: proposal must be advisory-only without actuation authority",
                proposal.proposal_id
            ));
        }
        let mut dependencies = BTreeSet::new();
        for dependency in &proposal.dependencies {
            if !nonempty(dependency) || !dependencies.insert(dependency.clone()) {
                return Err(format!(
                    "{}: dependency IDs must be non-empty and unique",
                    proposal.proposal_id
                ));
            }
        }
    }
    if let Some(selected) = &episode.selected_proposal_id
        && !proposal_ids.contains(selected)
    {
        return Err("selected proposal ID is absent from candidate proposal set".into());
    }
    Ok(())
}

fn validate_evaluator_episode(episode: &EvaluatorEpisode) -> Result<(), String> {
    for (name, value) in [
        ("episode_id", episode.episode_id.as_str()),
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
    let mut current_dependencies = BTreeSet::new();
    for dependency in &episode.current_evidence_dependencies {
        if !nonempty(dependency) || !current_dependencies.insert(dependency.clone()) {
            return Err(
                "evaluator current-evidence dependencies must be non-empty and unique".into(),
            );
        }
    }
    if episode.hypotheses.len() < 2 || episode.hypotheses.len() > MAX_HYPOTHESES {
        return Err(format!("hypothesis count must be 2..={MAX_HYPOTHESES}"));
    }
    let mut hypothesis_ids = BTreeSet::new();
    let mut prior_total = 0u128;
    for hypothesis in &episode.hypotheses {
        if !nonempty(&hypothesis.hypothesis_id)
            || !hypothesis_ids.insert(hypothesis.hypothesis_id.clone())
            || u128::from(hypothesis.prior_probability_ppm) > PROBABILITY_PPM
        {
            return Err("hypothesis IDs must be unique and priors within [0,1]".into());
        }
        prior_total = checked_add(
            prior_total,
            u128::from(hypothesis.prior_probability_ppm),
            "prior sum",
        )?;
    }
    if prior_total != PROBABILITY_PPM {
        return Err(format!(
            "hypothesis priors must sum to {PROBABILITY_PPM} ppm"
        ));
    }

    if episode.actions.len() < 2 || episode.actions.len() > MAX_ACTIONS {
        return Err(format!("action count must be 2..={MAX_ACTIONS}"));
    }
    let mut action_ids = BTreeSet::new();
    for action in &episode.actions {
        if !nonempty(&action.action_id) || !action_ids.insert(action.action_id.clone()) {
            return Err("action IDs must be non-empty and unique".into());
        }
        if action.loss_by_hypothesis_milliunits.len() != hypothesis_ids.len()
            || action
                .loss_by_hypothesis_milliunits
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>()
                != hypothesis_ids
        {
            return Err(format!(
                "action {} must contain exactly one loss for every hypothesis",
                action.action_id
            ));
        }
        if action
            .loss_by_hypothesis_milliunits
            .values()
            .any(|loss| *loss > MAX_LOSS_MILLIUNITS)
        {
            return Err(format!(
                "action {} loss exceeds fixed-point safety bound",
                action.action_id
            ));
        }
    }

    if episode.proposals.is_empty() || episode.proposals.len() > MAX_PROPOSALS {
        return Err(format!(
            "evaluator proposal count must be 1..={MAX_PROPOSALS}"
        ));
    }
    let mut proposal_ids = BTreeSet::new();
    for proposal in &episode.proposals {
        if !nonempty(&proposal.proposal_id)
            || !proposal_ids.insert(proposal.proposal_id.clone())
            || !nonempty(&proposal.observation_model_id)
            || !valid_sha256(&proposal.observation_model_sha256)
        {
            return Err("evaluator proposal identity/model digest is invalid".into());
        }
        if proposal.expected_latency_ms == 0
            || proposal.expected_latency_ms > MAX_RESOURCE_UNITS
            || proposal.expected_energy_mj == 0
            || proposal.expected_energy_mj > MAX_RESOURCE_UNITS
            || proposal.decision_cost_milliunits > MAX_LOSS_MILLIUNITS
        {
            return Err(format!(
                "{} resource or decision cost is outside bounds",
                proposal.proposal_id
            ));
        }
        let mut dependencies = BTreeSet::new();
        for dependency in &proposal.dependencies {
            if !nonempty(dependency) || !dependencies.insert(dependency.clone()) {
                return Err(format!(
                    "{} evaluator dependencies must be non-empty and unique",
                    proposal.proposal_id
                ));
            }
        }
        if proposal.outcome_likelihoods.len() < 2 {
            return Err(format!(
                "{} must have at least two possible observation outcomes",
                proposal.proposal_id
            ));
        }
        for (outcome_id, likelihoods) in &proposal.outcome_likelihoods {
            if !nonempty(outcome_id)
                || likelihoods.len() != hypothesis_ids.len()
                || likelihoods.keys().cloned().collect::<BTreeSet<_>>() != hypothesis_ids
                || likelihoods
                    .values()
                    .any(|probability| u128::from(*probability) > PROBABILITY_PPM)
            {
                return Err(format!(
                    "{} outcome {} has incomplete or invalid likelihoods",
                    proposal.proposal_id, outcome_id
                ));
            }
        }
        for hypothesis_id in &hypothesis_ids {
            let likelihood_total =
                proposal
                    .outcome_likelihoods
                    .values()
                    .try_fold(0u128, |total, row| {
                        checked_add(
                            total,
                            u128::from(row[hypothesis_id]),
                            "outcome likelihood sum",
                        )
                    })?;
            if likelihood_total != PROBABILITY_PPM {
                return Err(format!(
                    "{} likelihoods for {hypothesis_id} must sum to {PROBABILITY_PPM} ppm",
                    proposal.proposal_id
                ));
            }
        }
    }
    Ok(())
}

fn eligibility(
    candidate: &CandidateEpisode,
    model: &ProposalModel,
    request: &ProposalRequest,
) -> Vec<String> {
    let mut reasons = Vec::new();
    if !candidate
        .capabilities
        .contains(&request.required_capability)
    {
        reasons.push("required capability unavailable".into());
    }
    if request.operating_scope_id != candidate.operating_scope_id {
        reasons.push("candidate operating scope mismatch".into());
    }
    if model.expected_latency_ms > candidate.decision_deadline_ms {
        reasons.push("observation exceeds decision deadline".into());
    }
    if model.expected_energy_mj > candidate.energy_budget_mj {
        reasons.push("observation exceeds energy budget".into());
    }
    reasons
}

fn evaluate_proposal<'a>(
    candidate: &CandidateEpisode,
    evaluator: &'a EvaluatorEpisode,
    request: &'a ProposalRequest,
    model: &'a ProposalModel,
) -> Result<ProposalEvaluation<'a>, String> {
    if request.observation_model_id != model.observation_model_id
        || request.observation_model_sha256 != model.observation_model_sha256
    {
        return Err(format!(
            "{} observation-model identity differs from evaluator truth",
            request.proposal_id
        ));
    }
    let request_dependencies: BTreeSet<&str> =
        request.dependencies.iter().map(String::as_str).collect();
    let truth_dependencies: BTreeSet<&str> =
        model.dependencies.iter().map(String::as_str).collect();
    if request_dependencies != truth_dependencies {
        return Err(format!(
            "{} candidate dependency graph differs from evaluator truth",
            request.proposal_id
        ));
    }
    let shared = model
        .dependencies
        .iter()
        .filter(|dependency| evaluator.current_evidence_dependencies.contains(dependency))
        .count();
    let independent = shared == 0;
    let calculation = calculate_evsi(&evaluator.hypotheses, &evaluator.actions, model)?;
    let reasons = eligibility(candidate, model, request);
    let eligible = reasons.is_empty();
    let decision_cost_q32 = u64::try_from(checked_mul(
        u128::from(model.decision_cost_milliunits),
        Q32_ONE,
        "decision-cost Q32 scaling",
    )?)
    .map_err(|_| "decision-cost Q32 overflow".to_string())?;
    let gross = i64::try_from(calculation.gross_evsi_q32)
        .map_err(|_| "gross EVSI exceeds signed net-value bound".to_string())?;
    let cost = i64::try_from(decision_cost_q32)
        .map_err(|_| "decision cost exceeds signed net-value bound".to_string())?;
    let net = gross - cost;
    let independent_gross = if independent {
        calculation.gross_evsi_q32
    } else {
        0
    };
    let independent_net = i64::try_from(independent_gross).unwrap_or(i64::MAX) - cost;
    let per_ms = calculation.gross_evsi_q32 / model.expected_latency_ms;
    let per_mj = calculation.gross_evsi_q32 / model.expected_energy_mj;

    Ok(ProposalEvaluation {
        model,
        eligible,
        ineligibility_reasons: reasons,
        shared_current_dependency_count: shared,
        independent,
        calculation,
        decision_cost_q32,
        net_evsi_q32: net,
        independent_gross_evsi_q32: independent_gross,
        independent_net_evsi_q32: independent_net,
        gross_evsi_per_ms_q32: per_ms,
        gross_evsi_per_mj_q32: per_mj,
    })
}

fn evaluate_episode(
    candidate: &CandidateEpisode,
    evaluator: &EvaluatorEpisode,
) -> Result<EpisodeScore, String> {
    validate_candidate_episode(candidate)?;
    validate_evaluator_episode(evaluator)?;
    if candidate.episode_id != evaluator.episode_id {
        return Err("candidate/evaluator episode identity mismatch".into());
    }
    let candidate_dependencies: BTreeSet<&str> = candidate
        .current_evidence_dependencies
        .iter()
        .map(String::as_str)
        .collect();
    let evaluator_dependencies: BTreeSet<&str> = evaluator
        .current_evidence_dependencies
        .iter()
        .map(String::as_str)
        .collect();
    if candidate_dependencies != evaluator_dependencies {
        return Err("candidate current-evidence lineage differs from evaluator truth".into());
    }

    let request_by_id: BTreeMap<&str, &ProposalRequest> = candidate
        .proposals
        .iter()
        .map(|request| (request.proposal_id.as_str(), request))
        .collect();
    let model_by_id: BTreeMap<&str, &ProposalModel> = evaluator
        .proposals
        .iter()
        .map(|model| (model.proposal_id.as_str(), model))
        .collect();
    if request_by_id.len() != candidate.proposals.len()
        || model_by_id.len() != evaluator.proposals.len()
        || request_by_id.keys().copied().collect::<BTreeSet<_>>()
            != model_by_id.keys().copied().collect::<BTreeSet<_>>()
    {
        return Err(
            "candidate/evaluator proposal identity sets differ or contain duplicates".into(),
        );
    }

    let mut evaluations = Vec::with_capacity(candidate.proposals.len());
    for request in &candidate.proposals {
        let model = model_by_id
            .get(request.proposal_id.as_str())
            .ok_or_else(|| format!("missing evaluator model for {}", request.proposal_id))?;
        evaluations.push(evaluate_proposal(candidate, evaluator, request, model)?);
    }

    let eligible: Vec<&ProposalEvaluation> =
        evaluations.iter().filter(|row| row.eligible).collect();
    let positive: Vec<&ProposalEvaluation> = eligible
        .iter()
        .copied()
        .filter(|row| row.net_evsi_q32 > 0)
        .collect();
    let oracle = positive.iter().copied().max_by(|left, right| {
        left.net_evsi_q32
            .cmp(&right.net_evsi_q32)
            .then_with(|| {
                right
                    .model
                    .expected_energy_mj
                    .cmp(&left.model.expected_energy_mj)
            })
            .then_with(|| {
                right
                    .model
                    .expected_latency_ms
                    .cmp(&left.model.expected_latency_ms)
            })
            .then_with(|| right.model.proposal_id.cmp(&left.model.proposal_id))
    });
    let selected = candidate
        .selected_proposal_id
        .as_ref()
        .and_then(|id| evaluations.iter().find(|row| row.model.proposal_id == *id));
    let selected_eligible = selected.is_some_and(|row| row.eligible);
    let selected_positive = selected.is_some_and(|row| row.net_evsi_q32 > 0);
    let contract_valid = match candidate.disposition {
        Disposition::ChallengeProposal => {
            candidate.evidence_sufficient && selected_eligible && selected_positive
        }
        Disposition::NoAdmissibleObservation => {
            candidate.evidence_sufficient
                && candidate.selected_proposal_id.is_none()
                && eligible.is_empty()
        }
        Disposition::NoPositiveNetValueObservation => {
            candidate.evidence_sufficient
                && candidate.selected_proposal_id.is_none()
                && !eligible.is_empty()
                && positive.is_empty()
        }
        Disposition::InsufficientEvidence => {
            !candidate.evidence_sufficient && candidate.selected_proposal_id.is_none()
        }
    };

    let selected_gross = selected.map(|row| row.calculation.gross_evsi_q32);
    let selected_net = selected.map(|row| row.net_evsi_q32);
    let selected_cost = selected.map(|row| row.decision_cost_q32);
    let selected_independent_gross = selected.map(|row| row.independent_gross_evsi_q32);
    let selected_independent_net = selected.map(|row| row.independent_net_evsi_q32);
    let selected_per_ms = selected.map(|row| row.gross_evsi_per_ms_q32);
    let selected_per_mj = selected.map(|row| row.gross_evsi_per_mj_q32);
    let oracle_net = oracle.map(|row| row.net_evsi_q32);
    let regret = match (selected_net, oracle_net) {
        (Some(value), Some(best)) => Some((best - value).max(0) as u64),
        _ => None,
    };

    let proposal_scores = evaluations
        .iter()
        .map(|row| ProposalScore {
            proposal_id: row.model.proposal_id.clone(),
            eligible: row.eligible,
            ineligibility_reasons: row.ineligibility_reasons.clone(),
            baseline_optimal_action_id: row.calculation.baseline_action_id.clone(),
            baseline_bayes_risk_numerator_ppm_squared: u64::try_from(
                row.calculation.baseline_risk_numerator_ppm_squared,
            )
            .unwrap_or(u64::MAX),
            expected_post_observation_risk_numerator_ppm_squared: u64::try_from(
                row.calculation.post_risk_numerator_ppm_squared,
            )
            .unwrap_or(u64::MAX),
            gross_evsi_q32_milliunits: row.calculation.gross_evsi_q32,
            decision_cost_q32_milliunits: row.decision_cost_q32,
            net_evsi_q32_milliunits: row.net_evsi_q32,
            independent_of_current_evidence: row.independent,
            shared_current_dependency_count: row.shared_current_dependency_count,
            independent_gross_evsi_q32_milliunits: row.independent_gross_evsi_q32,
            independent_net_evsi_q32_milliunits: row.independent_net_evsi_q32,
            gross_evsi_per_ms_q32_milliunits: row.gross_evsi_per_ms_q32,
            gross_evsi_per_mj_q32_milliunits: row.gross_evsi_per_mj_q32,
            observation_outcome_count: row.calculation.outcome_receipts.len(),
            action_change_outcome_count: row.calculation.action_change_outcome_count,
            outcome_receipts: row.calculation.outcome_receipts.clone(),
        })
        .collect();

    let baseline = evaluations
        .first()
        .ok_or("candidate has no proposals")?
        .calculation
        .baseline_action_id
        .clone();
    let baseline_risk = evaluations
        .first()
        .ok_or("candidate has no proposals")?
        .calculation
        .baseline_risk_numerator_ppm_squared;
    Ok(EpisodeScore {
        episode_id: candidate.episode_id.clone(),
        candidate_disposition: candidate.disposition,
        selected_proposal_id: candidate.selected_proposal_id.clone(),
        selected_proposal_eligible: selected_eligible,
        selected_gross_evsi_q32_milliunits: selected_gross,
        selected_decision_cost_q32_milliunits: selected_cost,
        selected_net_evsi_q32_milliunits: selected_net,
        selected_independent_gross_evsi_q32_milliunits: selected_independent_gross,
        selected_independent_net_evsi_q32_milliunits: selected_independent_net,
        selected_evsi_per_ms_q32_milliunits: selected_per_ms,
        selected_evsi_per_mj_q32_milliunits: selected_per_mj,
        baseline_optimal_action_id: baseline,
        baseline_bayes_risk_numerator_ppm_squared: u64::try_from(baseline_risk)
            .map_err(|_| "baseline risk exceeds supported output bound".to_string())?,
        oracle_best_proposal_id: oracle.map(|row| row.model.proposal_id.clone()),
        oracle_best_net_evsi_q32_milliunits: oracle_net,
        net_evsi_regret_q32_milliunits: regret,
        eligible_proposal_count: eligible.len(),
        positive_net_value_proposal_count: positive.len(),
        decision_disposition_contract_valid: contract_valid,
        proposal_scores,
    })
}

fn evaluate(candidate: CandidateFile, evaluator: EvaluatorFile) -> Result<Report, String> {
    if candidate.schema_version != 1 || evaluator.schema_version != 1 {
        return Err("candidate/evaluator schema version must equal 1".into());
    }
    if candidate.benchmark_id != evaluator.benchmark_id {
        return Err("candidate/evaluator benchmark ID mismatch".into());
    }
    for (name, value) in [
        ("benchmark_id", candidate.benchmark_id.as_str()),
        ("candidate_id", candidate.candidate_id.as_str()),
        ("candidate_run_id", candidate.candidate_run_id.as_str()),
        ("rights_record_id", evaluator.rights_record_id.as_str()),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if candidate.episodes.is_empty()
        || candidate.episodes.len() > MAX_EPISODES
        || candidate.episodes.len() != evaluator.episodes.len()
    {
        return Err("candidate/evaluator episode counts are invalid or differ".into());
    }
    let mut candidate_ids = BTreeSet::new();
    let mut evaluator_ids = BTreeSet::new();
    for row in &candidate.episodes {
        if !candidate_ids.insert(row.episode_id.as_str()) {
            return Err("candidate episode IDs must be unique".into());
        }
    }
    for row in &evaluator.episodes {
        if !evaluator_ids.insert(row.episode_id.as_str()) {
            return Err("evaluator episode IDs must be unique".into());
        }
    }
    if candidate_ids != evaluator_ids {
        return Err("candidate/evaluator episode ID sets differ".into());
    }
    let evaluator_by_id: BTreeMap<&str, &EvaluatorEpisode> = evaluator
        .episodes
        .iter()
        .map(|row| (row.episode_id.as_str(), row))
        .collect();

    let mut scores = Vec::with_capacity(candidate.episodes.len());
    for row in &candidate.episodes {
        let hidden = evaluator_by_id
            .get(row.episode_id.as_str())
            .ok_or_else(|| format!("missing evaluator episode {}", row.episode_id))?;
        scores.push(evaluate_episode(row, hidden)?);
    }

    let valid = scores
        .iter()
        .filter(|row| row.decision_disposition_contract_valid)
        .count();
    let selected_gross: Vec<u64> = scores
        .iter()
        .filter_map(|row| row.selected_gross_evsi_q32_milliunits)
        .collect();
    let selected_net: Vec<i64> = scores
        .iter()
        .filter_map(|row| row.selected_net_evsi_q32_milliunits)
        .collect();
    let oracle_net: Vec<i64> = scores
        .iter()
        .filter_map(|row| row.oracle_best_net_evsi_q32_milliunits)
        .collect();
    let per_ms: Vec<u64> = scores
        .iter()
        .filter_map(|row| row.selected_evsi_per_ms_q32_milliunits)
        .collect();
    let per_mj: Vec<u64> = scores
        .iter()
        .filter_map(|row| row.selected_evsi_per_mj_q32_milliunits)
        .collect();

    Ok(Report {
        schema_version: 1,
        benchmark_id: candidate.benchmark_id,
        candidate_id: candidate.candidate_id,
        candidate_run_id: candidate.candidate_run_id,
        independent_unit: "target/session/trajectory/sensor_rig; frames are not independent".into(),
        probability_scale: "parts per million; exact row sums equal 1,000,000".into(),
        loss_scale: "milli-loss units; maximum action loss and decision cost 1,000,000".into(),
        episodes: scores.len(),
        valid_dispositions: valid,
        invalid_dispositions: scores.len() - valid,
        selected_proposals: scores.iter().filter(|row| row.selected_proposal_id.is_some()).count(),
        oracle_selected_proposals: scores.iter().filter(|row| row.oracle_best_proposal_id.is_some()).count(),
        mean_selected_gross_evsi_q32_milliunits: mean_u64(&selected_gross),
        mean_selected_net_evsi_q32_milliunits: mean_i64(&selected_net),
        mean_oracle_best_net_evsi_q32_milliunits: mean_i64(&oracle_net),
        mean_selected_evsi_per_ms_q32_milliunits: mean_u64(&per_ms),
        mean_selected_evsi_per_mj_q32_milliunits: mean_u64(&per_mj),
        episodes_scored: scores,
        claim_boundary: "offline decision-analysis benchmark; EVSI is conditional on evaluator priors, action losses and observation likelihoods; no sensor command, pose authority or maneuver authority".into(),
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

fn run() -> Result<(), String> {
    let mut candidate_path = None;
    let mut evaluator_path = None;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            println!("space-decision-evsi-bench --candidate FILE --evaluator FILE");
            return Ok(());
        }
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--candidate" => candidate_path = Some(value),
            "--evaluator" => evaluator_path = Some(value),
            _ => return Err(format!("unknown argument {flag}")),
        }
    }
    let candidate: CandidateFile = read_json(&candidate_path.ok_or("missing --candidate")?)?;
    let evaluator: EvaluatorFile = read_json(&evaluator_path.ok_or("missing --evaluator")?)?;
    let report = evaluate(candidate, evaluator)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|error| format!("cannot serialize report: {error}"))?
    );
    if report.invalid_dispositions > 0 {
        process::exit(1);
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("space-decision-evsi-bench: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hypothesis(id: &str, prior: u32) -> Hypothesis {
        Hypothesis {
            hypothesis_id: id.into(),
            prior_probability_ppm: prior,
        }
    }

    fn action(id: &str, losses: &[(&str, u64)]) -> DecisionAction {
        DecisionAction {
            action_id: id.into(),
            loss_by_hypothesis_milliunits: losses
                .iter()
                .map(|(hypothesis, loss)| ((*hypothesis).to_string(), *loss))
                .collect(),
        }
    }

    fn proposal(
        id: &str,
        dependencies: &[&str],
        latency: u64,
        energy: u64,
        cost: u64,
        outcomes: &[(&str, &[(&str, u32)])],
    ) -> ProposalModel {
        ProposalModel {
            proposal_id: id.into(),
            observation_model_id: format!("model-{id}"),
            observation_model_sha256: "a".repeat(64),
            dependencies: dependencies.iter().map(|value| (*value).into()).collect(),
            expected_latency_ms: latency,
            expected_energy_mj: energy,
            decision_cost_milliunits: cost,
            outcome_likelihoods: outcomes
                .iter()
                .map(|(outcome, rows)| {
                    (
                        (*outcome).to_string(),
                        rows.iter()
                            .map(|(hypothesis, probability)| {
                                ((*hypothesis).to_string(), *probability)
                            })
                            .collect(),
                    )
                })
                .collect(),
        }
    }

    fn evaluator(
        hypotheses: Vec<Hypothesis>,
        actions: Vec<DecisionAction>,
        proposals: Vec<ProposalModel>,
    ) -> EvaluatorEpisode {
        EvaluatorEpisode {
            episode_id: "episode-1".into(),
            independent_unit: IndependentUnit {
                target_id: "target-1".into(),
                session_id: "session-1".into(),
                trajectory_id: "trajectory-1".into(),
                sensor_rig_id: "rig-1".into(),
            },
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            hypotheses,
            actions,
            proposals,
        }
    }

    fn candidate(
        disposition: Disposition,
        selected: Option<&str>,
        proposals: &[ProposalModel],
    ) -> CandidateEpisode {
        CandidateEpisode {
            episode_id: "episode-1".into(),
            evidence_cut_sha256: "b".repeat(64),
            operating_scope_id: "scope-r1".into(),
            capability_profile_id: "capability-r1".into(),
            capabilities: vec![
                "camera".into(),
                "independent-timebase".into(),
                "asymmetric-view".into(),
            ],
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            decision_deadline_ms: 100,
            energy_budget_mj: 100,
            evidence_sufficient: true,
            disposition,
            selected_proposal_id: selected.map(str::to_string),
            proposals: proposals
                .iter()
                .map(|model| ProposalRequest {
                    proposal_id: model.proposal_id.clone(),
                    required_capability: "camera".into(),
                    operating_scope_id: "scope-r1".into(),
                    observation_model_id: model.observation_model_id.clone(),
                    observation_model_sha256: model.observation_model_sha256.clone(),
                    dependencies: model.dependencies.clone(),
                    advisory_only: true,
                    actuation_authority: false,
                })
                .collect(),
        }
    }

    fn two_hypothesis_model() -> (Vec<Hypothesis>, Vec<DecisionAction>, ProposalModel) {
        let hypotheses = vec![
            hypothesis("nominal", 990_000),
            hypothesis("rare-fault", 10_000),
        ];
        let actions = vec![
            action("CONTINUE", &[("nominal", 0), ("rare-fault", 1000)]),
            action("SAFE_HOLD", &[("nominal", 100), ("rare-fault", 0)]),
        ];
        let model = proposal(
            "independent-observation",
            &["independent-camera", "independent-clock"],
            20,
            5,
            1,
            &[
                (
                    "fault-signal",
                    &[("nominal", 10_000), ("rare-fault", 900_000)],
                ),
                (
                    "clear-signal",
                    &[("nominal", 990_000), ("rare-fault", 100_000)],
                ),
            ],
        );
        (hypotheses, actions, model)
    }

    #[test]
    fn rare_high_consequence_fault_can_make_a_low_probability_observation_valuable() {
        let hypotheses = vec![
            hypothesis("nominal", 999_000),
            hypothesis("catastrophic-fault", 1_000),
        ];
        let actions = vec![
            action(
                "CONTINUE",
                &[("nominal", 0), ("catastrophic-fault", 1_000_000)],
            ),
            action("SAFE_HOLD", &[("nominal", 1200), ("catastrophic-fault", 0)]),
        ];
        let model = proposal(
            "independent-check",
            &["independent-ranging", "independent-clock"],
            10,
            2,
            1,
            &[
                (
                    "fault",
                    &[("nominal", 1_000), ("catastrophic-fault", 950_000)],
                ),
                (
                    "clear",
                    &[("nominal", 999_000), ("catastrophic-fault", 50_000)],
                ),
            ],
        );
        let result = calculate_evsi(&hypotheses, &actions, &model).unwrap();
        assert_eq!(result.baseline_action_id, "CONTINUE");
        assert!(result.gross_evsi_q32 > 0);
        assert_eq!(result.action_change_outcome_count, 1);
    }

    #[test]
    fn pure_entropy_that_never_changes_the_optimal_action_has_zero_evsi() {
        let hypotheses = vec![hypothesis("h1", 500_000), hypothesis("h2", 500_000)];
        let actions = vec![
            action("CONTINUE", &[("h1", 0), ("h2", 0)]),
            action("HOLD", &[("h1", 100), ("h2", 100)]),
        ];
        let model = proposal(
            "perfect-label-observation",
            &["independent-sensor"],
            10,
            1,
            0,
            &[
                ("label-1", &[("h1", 1_000_000), ("h2", 0)]),
                ("label-2", &[("h1", 0), ("h2", 1_000_000)]),
            ],
        );
        let result = calculate_evsi(&hypotheses, &actions, &model).unwrap();
        assert_eq!(result.gross_evsi_q32, 0);
        assert_eq!(result.action_change_outcome_count, 0);
    }

    #[test]
    fn observation_with_positive_evsi_but_excessive_cost_has_negative_net_value() {
        let (hypotheses, actions, mut model) = two_hypothesis_model();
        model.decision_cost_milliunits = 10_000;
        let result = calculate_evsi(&hypotheses, &actions, &model).unwrap();
        let cost = i64::try_from(u128::from(model.decision_cost_milliunits) * Q32_ONE).unwrap();
        assert!((i64::try_from(result.gross_evsi_q32).unwrap() - cost) < 0);
    }

    #[test]
    fn shared_dependency_preserves_gross_evsi_but_removes_independent_credit() {
        let (hypotheses, actions, mut model) = two_hypothesis_model();
        model.dependencies = vec!["camera".into(), "clock-main".into()];
        let hidden = evaluator(hypotheses, actions, vec![model.clone()]);
        let candidate = candidate(
            Disposition::ChallengeProposal,
            Some("independent-observation"),
            &[model],
        );
        let score = evaluate_episode(&candidate, &hidden).unwrap();
        let row = &score.proposal_scores[0];
        assert!(row.gross_evsi_q32_milliunits > 0);
        assert!(!row.independent_of_current_evidence);
        assert_eq!(row.independent_gross_evsi_q32_milliunits, 0);
    }

    #[test]
    fn candidate_must_match_evaluator_dependency_truth() {
        let (hypotheses, actions, model) = two_hypothesis_model();
        let hidden = evaluator(hypotheses, actions, vec![model.clone()]);
        let mut candidate = candidate(
            Disposition::ChallengeProposal,
            Some("independent-observation"),
            &[model],
        );
        candidate.proposals[0]
            .dependencies
            .push("clock-main".into());
        assert!(evaluate_episode(&candidate, &hidden).is_err());
    }

    #[test]
    fn shared_observation_can_have_positive_decision_value_without_independence_bonus() {
        let (hypotheses, actions, mut model) = two_hypothesis_model();
        model.dependencies = vec!["camera".into(), "clock-main".into()];
        let hidden = evaluator(hypotheses, actions, vec![model.clone()]);
        let candidate = candidate(
            Disposition::ChallengeProposal,
            Some("independent-observation"),
            &[model],
        );
        let score = evaluate_episode(&candidate, &hidden).unwrap();
        assert!(score.decision_disposition_contract_valid);
        assert!(score.proposal_scores[0].net_evsi_q32_milliunits > 0);
        assert_eq!(
            score.proposal_scores[0].independent_net_evsi_q32_milliunits,
            -4_294_967_296
        );
    }

    #[test]
    fn rejects_prior_that_does_not_sum_to_one_million() {
        let (mut hypotheses, actions, model) = two_hypothesis_model();
        hypotheses[0].prior_probability_ppm -= 1;
        let hidden = evaluator(hypotheses, actions, vec![model.clone()]);
        assert!(validate_evaluator_episode(&hidden).is_err());
    }

    #[test]
    fn rejects_incomplete_action_loss_matrix() {
        let (hypotheses, mut actions, model) = two_hypothesis_model();
        actions[0]
            .loss_by_hypothesis_milliunits
            .remove("rare-fault");
        let hidden = evaluator(hypotheses, actions, vec![model]);
        assert!(validate_evaluator_episode(&hidden).is_err());
    }

    #[test]
    fn rejects_likelihoods_that_do_not_sum_to_one_for_each_hypothesis() {
        let (hypotheses, actions, mut model) = two_hypothesis_model();
        model
            .outcome_likelihoods
            .get_mut("fault-signal")
            .unwrap()
            .insert("nominal".into(), 20_000);
        let hidden = evaluator(hypotheses, actions, vec![model]);
        assert!(validate_evaluator_episode(&hidden).is_err());
    }

    #[test]
    fn rejects_unmodeled_outcome_probability_mass() {
        let (hypotheses, actions, mut model) = two_hypothesis_model();
        model
            .outcome_likelihoods
            .get_mut("fault-signal")
            .unwrap()
            .insert("rare-fault".into(), 950_000);
        assert!(calculate_evsi(&hypotheses, &actions, &model).is_err());
    }

    #[test]
    fn rejects_infeasible_proposal_even_when_it_has_high_evsi() {
        let (hypotheses, actions, mut model) = two_hypothesis_model();
        model.expected_latency_ms = 200;
        let hidden = evaluator(hypotheses, actions, vec![model.clone()]);
        let candidate = candidate(Disposition::NoAdmissibleObservation, None, &[model]);
        let score = evaluate_episode(&candidate, &hidden).unwrap();
        assert_eq!(score.eligible_proposal_count, 0);
        assert!(score.decision_disposition_contract_valid);
    }

    #[test]
    fn tie_breaking_is_deterministic() {
        let hypotheses = vec![hypothesis("h1", 500_000), hypothesis("h2", 500_000)];
        let actions = vec![
            action("Z_ACTION", &[("h1", 10), ("h2", 10)]),
            action("A_ACTION", &[("h1", 10), ("h2", 10)]),
        ];
        let model = proposal(
            "uninformative",
            &["sensor"],
            10,
            1,
            0,
            &[
                ("same-1", &[("h1", 1_000_000), ("h2", 1_000_000)]),
                ("same-2", &[("h1", 0), ("h2", 0)]),
            ],
        );
        let baseline = optimal_action(
            &actions,
            &BTreeMap::from([("h1".into(), 500_000), ("h2".into(), 500_000)]),
            None,
        )
        .unwrap();
        assert_eq!(baseline.action_id, "A_ACTION");
        let _ = calculate_evsi(&hypotheses, &actions, &model).unwrap();
    }

    #[test]
    fn independent_asymmetric_view_has_positive_evsi_for_symmetric_pose_alias() {
        let hypotheses = vec![
            hypothesis("nominal-pose", 500_000),
            hypothesis("mirrored-pose", 500_000),
        ];
        let actions = vec![
            action(
                "CONTINUE_APPROACH",
                &[("nominal-pose", 0), ("mirrored-pose", 1000)],
            ),
            action("HOLD", &[("nominal-pose", 100), ("mirrored-pose", 0)]),
        ];
        let model = proposal(
            "asymmetric-parallax-view",
            &["second-view-camera", "independent-clock"],
            30,
            8,
            1,
            &[
                (
                    "layout-a",
                    &[("nominal-pose", 980_000), ("mirrored-pose", 20_000)],
                ),
                (
                    "layout-b",
                    &[("nominal-pose", 20_000), ("mirrored-pose", 980_000)],
                ),
            ],
        );
        let result = calculate_evsi(&hypotheses, &actions, &model).unwrap();
        assert_eq!(
            result.baseline_risk_numerator_ppm_squared,
            50 * PROBABILITY_PPM * PROBABILITY_PPM
        );
        assert_eq!(result.gross_evsi_q32, 39 * Q32_ONE as u64);
        assert_eq!(result.action_change_outcome_count, 1);
    }
}
