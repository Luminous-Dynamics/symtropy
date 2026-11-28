#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, process};

const PPM: u128 = 1_000_000;
const Q32: u128 = 1u128 << 32;
const CVAR_TAIL_PPM: u128 = 50_000;
const MAX_LOSS: u64 = 1_000_000;
const MAX_RESOURCE: u64 = 1_000_000;
const MAX_SCENARIOS: usize = 10_000;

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
    current_evidence_dependencies: Vec<String>,
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    scenario_id: String,
    scenario_weight_ppm: u32,
    hypotheses: Vec<Hypothesis>,
    actions: Vec<DecisionAction>,
    proposals: Vec<ProposalModel>,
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProposalModel {
    proposal_id: String,
    observation_model_id: String,
    observation_model_sha256: String,
    dependencies: Vec<String>,
    expected_latency_ms: u64,
    expected_energy_mj: u64,
    decision_cost_milliunits: u64,
    outcome_likelihoods: BTreeMap<String, BTreeMap<String, u32>>,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    candidate_id: String,
    candidate_run_id: String,
    probability_scale: String,
    loss_scale: String,
    robustness_rule: String,
    cvar_tail_probability_ppm: u32,
    episodes: usize,
    valid_dispositions: usize,
    invalid_dispositions: usize,
    selected_proposals: usize,
    robust_oracle_selected_proposals: usize,
    mean_selected_worst_case_net_evsi_q32_milliunits: Option<i64>,
    mean_selected_weighted_net_evsi_q32_milliunits: Option<i64>,
    mean_robust_oracle_net_evsi_q32_milliunits: Option<i64>,
    episodes_scored: Vec<EpisodeScore>,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct EpisodeScore {
    episode_id: String,
    candidate_disposition: Disposition,
    selected_proposal_id: Option<String>,
    selected_robustly_feasible: bool,
    selected_worst_case_gross_evsi_q32_milliunits: Option<u64>,
    selected_worst_case_net_evsi_q32_milliunits: Option<i64>,
    selected_weighted_mean_net_evsi_q32_milliunits: Option<i64>,
    selected_lower_tail_cvar_5pct_net_evsi_q32_milliunits: Option<i64>,
    selected_negative_net_scenario_count: Option<usize>,
    selected_worst_case_independent_net_evsi_q32_milliunits: Option<i64>,
    robust_oracle_best_proposal_id: Option<String>,
    robust_oracle_worst_case_net_evsi_q32_milliunits: Option<i64>,
    robust_net_evsi_regret_q32_milliunits: Option<u64>,
    robustly_feasible_proposal_count: usize,
    robustly_positive_proposal_count: usize,
    decision_disposition_contract_valid: bool,
    proposal_scores: Vec<ProposalScore>,
}

#[derive(Debug, Serialize, PartialEq)]
struct ProposalScore {
    proposal_id: String,
    robustly_feasible: bool,
    worst_case_latency_ms: u64,
    worst_case_energy_mj: u64,
    ineligibility_reasons: Vec<String>,
    worst_case_gross_evsi_q32_milliunits: u64,
    worst_case_net_evsi_q32_milliunits: i64,
    weighted_mean_gross_evsi_q32_milliunits: u64,
    weighted_mean_net_evsi_q32_milliunits: i64,
    lower_tail_cvar_5pct_net_evsi_q32_milliunits: i64,
    negative_net_scenario_count: usize,
    negative_net_scenario_weight_ppm: u32,
    worst_case_independent_net_evsi_q32_milliunits: i64,
    scenario_receipts: Vec<ScenarioReceipt>,
}

#[derive(Debug, Serialize, PartialEq)]
struct ScenarioReceipt {
    scenario_id: String,
    scenario_weight_ppm: u32,
    feasible: bool,
    ineligibility_reasons: Vec<String>,
    baseline_optimal_action_id: String,
    gross_evsi_q32_milliunits: u64,
    decision_cost_q32_milliunits: u64,
    net_evsi_q32_milliunits: i64,
    independent_of_current_evidence: bool,
    independent_net_evsi_q32_milliunits: i64,
    action_change_outcome_count: usize,
}

#[derive(Debug)]
struct Calculation {
    baseline_action_id: String,
    gross_evsi_q32: u64,
    action_change_outcome_count: usize,
}

#[derive(Debug)]
struct ActionRisk {
    action_id: String,
    weighted_loss: u128,
}

fn fail(message: &str) -> ! {
    eprintln!("space-robust-evsi-bench: {message}");
    process::exit(2);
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
    numerator.checked_add(denominator / 2)
        .ok_or_else(|| "fixed-point rounding overflow".to_string())
        .map(|value| value / denominator)
}

fn q32(value: u128) -> Result<u64, String> {
    let scaled = round_ratio(
        value.checked_mul(Q32).ok_or_else(|| "Q32 scaling overflow".to_string())?,
        PPM * PPM,
    )?;
    u64::try_from(scaled).map_err(|_| "Q32 result exceeds u64".into())
}

fn mean_i64(values: &[i64]) -> Option<i64> {
    if values.is_empty() {
        return None;
    }
    let sum: i128 = values.iter().map(|value| i128::from(*value)).sum();
    let count = values.len() as i128;
    let result = if sum >= 0 {
        (sum + count / 2) / count
    } else {
        (sum - count / 2) / count
    };
    i64::try_from(result).ok()
}


fn weighted_mean_i64(rows: &[(i64, u32)]) -> Result<i64, String> {
    let numerator = rows.iter().try_fold(0i128, |sum, (value, weight)| {
        sum.checked_add(i128::from(*value) * i128::from(*weight))
            .ok_or_else(|| "weighted EVSI sum overflow".to_string())
    })?;
    let denominator = PPM as i128;
    let rounded = if numerator >= 0 {
        (numerator + denominator / 2) / denominator
    } else {
        (numerator - denominator / 2) / denominator
    };
    i64::try_from(rounded).map_err(|_| "weighted EVSI result exceeds i64".into())
}

fn weighted_mean_u64(rows: &[(u64, u32)]) -> Result<u64, String> {
    let numerator = rows.iter().try_fold(0u128, |sum, (value, weight)| {
        sum.checked_add(u128::from(*value) * u128::from(*weight))
            .ok_or_else(|| "weighted gross EVSI sum overflow".to_string())
    })?;
    u64::try_from(round_ratio(numerator, PPM)?)
        .map_err(|_| "weighted gross EVSI result exceeds u64".into())
}

fn lower_tail_cvar(rows: &[(i64, u32)]) -> Result<i64, String> {
    if rows.is_empty() {
        return Err("cannot compute CVaR without scenarios".into());
    }
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|row| row.0);
    let mut remaining = CVAR_TAIL_PPM;
    let mut weighted_sum = 0i128;
    for (value, weight) in sorted {
        if remaining == 0 {
            break;
        }
        let used = remaining.min(u128::from(weight));
        weighted_sum = weighted_sum.checked_add(
            i128::from(value) * i128::try_from(used).map_err(|_| "CVaR weight overflow")?
        ).ok_or_else(|| "CVaR accumulation overflow".to_string())?;
        remaining -= used;
    }
    if remaining != 0 {
        return Err("scenario weights do not cover CVaR tail".into());
    }
    let denominator = CVAR_TAIL_PPM as i128;
    let rounded = if weighted_sum >= 0 {
        (weighted_sum + denominator / 2) / denominator
    } else {
        (weighted_sum - denominator / 2) / denominator
    };
    i64::try_from(rounded).map_err(|_| "CVaR result exceeds i64".into())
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
            let likelihood = match likelihoods {
                Some(row) => u128::from(*row.get(hypothesis_id)
                    .ok_or_else(|| format!("likelihood omits {hypothesis_id}"))?),
                None => PPM,
            };
            let loss = u128::from(*action.loss_by_hypothesis_milliunits.get(hypothesis_id)
                .ok_or_else(|| format!("action {} omits {hypothesis_id}", action.action_id))?);
            let term = u128::from(*prior) * likelihood * loss;
            risk = risk.checked_add(term).ok_or_else(|| "action risk overflow".to_string())?;
        }
        let row = ActionRisk { action_id: action.action_id.clone(), weighted_loss: risk };
        let replace = best.as_ref().is_none_or(|current| {
            row.weighted_loss < current.weighted_loss
                || (row.weighted_loss == current.weighted_loss && row.action_id < current.action_id)
        });
        if replace {
            best = Some(row);
        }
    }
    best.ok_or_else(|| "scenario has no decision actions".into())
}

fn calculate_evsi(scenario: &Scenario, model: &ProposalModel) -> Result<Calculation, String> {
    let priors: BTreeMap<String, u32> = scenario.hypotheses.iter()
        .map(|row| (row.hypothesis_id.clone(), row.prior_probability_ppm)).collect();
    let baseline = optimal_action(&scenario.actions, &priors, None)?;
    let mut post_risk = 0u128;
    let mut outcome_probability_total = 0u128;
    let mut action_changes = 0usize;

    for likelihoods in model.outcome_likelihoods.values() {
        let posterior_action = optimal_action(&scenario.actions, &priors, Some(likelihoods))?;
        let probability = priors.iter().try_fold(0u128, |sum, (hypothesis, prior)| {
            let likelihood = u128::from(*likelihoods.get(hypothesis)
                .ok_or_else(|| format!("outcome omits {hypothesis}"))?);
            sum.checked_add(u128::from(*prior) * likelihood)
                .ok_or_else(|| "outcome probability overflow".to_string())
        })?;
        outcome_probability_total = outcome_probability_total.checked_add(probability)
            .ok_or_else(|| "outcome probability sum overflow".to_string())?;
        post_risk = post_risk.checked_add(posterior_action.weighted_loss)
            .ok_or_else(|| "post-observation risk overflow".to_string())?;
        if probability > 0 && posterior_action.action_id != baseline.action_id {
            action_changes += 1;
        }
    }
    if outcome_probability_total != PPM * PPM {
        return Err(format!("{} scenario {} outcome mass is not one",
            model.proposal_id, scenario.scenario_id));
    }
    let baseline_scaled = baseline.weighted_loss.checked_mul(PPM)
        .ok_or_else(|| "baseline risk scaling overflow".to_string())?;
    if post_risk > baseline_scaled {
        return Err(format!("{} scenario {} has negative EVSI", model.proposal_id, scenario.scenario_id));
    }
    let gross = q32(baseline_scaled - post_risk)?;
    Ok(Calculation {
        baseline_action_id: baseline.action_id,
        gross_evsi_q32: gross,
        action_change_outcome_count: action_changes,
    })
}

fn validate_candidate_episode(row: &CandidateEpisode) -> Result<(), String> {
    for (name, value) in [
        ("episode_id", row.episode_id.as_str()),
        ("evidence_cut_sha256", row.evidence_cut_sha256.as_str()),
        ("operating_scope_id", row.operating_scope_id.as_str()),
        ("capability_profile_id", row.capability_profile_id.as_str()),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if !valid_sha256(&row.evidence_cut_sha256)
        || row.decision_deadline_ms == 0 || row.decision_deadline_ms > MAX_RESOURCE
        || row.energy_budget_mj == 0 || row.energy_budget_mj > MAX_RESOURCE
    {
        return Err(format!("{} candidate evidence/resource envelope invalid", row.episode_id));
    }
    let capabilities: BTreeSet<&str> = row.capabilities.iter().map(String::as_str).collect();
    if capabilities.len() != row.capabilities.len() || capabilities.iter().any(|value| !nonempty(value)) {
        return Err(format!("{} candidate capability set invalid", row.episode_id));
    }
    let current: BTreeSet<&str> = row.current_evidence_dependencies.iter().map(String::as_str).collect();
    if current.len() != row.current_evidence_dependencies.len() || current.iter().any(|value| !nonempty(value)) {
        return Err(format!("{} candidate current dependency set invalid", row.episode_id));
    }
    if row.proposals.is_empty() {
        return Err(format!("{} has no candidate proposals", row.episode_id));
    }
    let mut proposal_ids = BTreeSet::new();
    for proposal in &row.proposals {
        if !nonempty(&proposal.proposal_id) || !proposal_ids.insert(proposal.proposal_id.as_str())
            || !nonempty(&proposal.required_capability) || !nonempty(&proposal.operating_scope_id)
            || !nonempty(&proposal.observation_model_id) || !valid_sha256(&proposal.observation_model_sha256)
            || !proposal.advisory_only || proposal.actuation_authority
        {
            return Err(format!("{} candidate proposal identity/authority invalid", row.episode_id));
        }
        let deps: BTreeSet<&str> = proposal.dependencies.iter().map(String::as_str).collect();
        if deps.len() != proposal.dependencies.len() || deps.iter().any(|value| !nonempty(value)) {
            return Err(format!("{} candidate proposal dependencies invalid", proposal.proposal_id));
        }
    }
    if row.selected_proposal_id.as_ref().is_some_and(|id| !proposal_ids.contains(id.as_str())) {
        return Err(format!("{} selected proposal is absent", row.episode_id));
    }
    Ok(())
}

fn validate_scenario(scenario: &Scenario) -> Result<(), String> {
    if !nonempty(&scenario.scenario_id) || scenario.scenario_weight_ppm == 0
        || u128::from(scenario.scenario_weight_ppm) > PPM
    {
        return Err("scenario ID or weight invalid".into());
    }
    if scenario.hypotheses.len() < 2 || scenario.actions.len() < 2 || scenario.proposals.is_empty() {
        return Err(format!("{} scenario requires >=2 hypotheses/actions and >=1 proposal", scenario.scenario_id));
    }
    let hypothesis_ids: BTreeSet<String> = scenario.hypotheses.iter()
        .map(|row| row.hypothesis_id.clone()).collect();
    if hypothesis_ids.len() != scenario.hypotheses.len() {
        return Err(format!("{} hypothesis IDs duplicated", scenario.scenario_id));
    }
    let prior_sum: u128 = scenario.hypotheses.iter()
        .map(|row| u128::from(row.prior_probability_ppm)).sum();
    if prior_sum != PPM {
        return Err(format!("{} scenario priors must sum to one million ppm", scenario.scenario_id));
    }
    let mut actions = BTreeSet::new();
    for action in &scenario.actions {
        if !nonempty(&action.action_id) || !actions.insert(action.action_id.as_str())
            || action.loss_by_hypothesis_milliunits.len() != hypothesis_ids.len()
            || action.loss_by_hypothesis_milliunits.keys().cloned().collect::<BTreeSet<_>>() != hypothesis_ids
            || action.loss_by_hypothesis_milliunits.values().any(|loss| *loss > MAX_LOSS)
        {
            return Err(format!("{} action loss matrix invalid", scenario.scenario_id));
        }
    }
    let mut proposals = BTreeSet::new();
    for model in &scenario.proposals {
        if !nonempty(&model.proposal_id) || !proposals.insert(model.proposal_id.as_str())
            || !nonempty(&model.observation_model_id) || !valid_sha256(&model.observation_model_sha256)
            || model.expected_latency_ms == 0 || model.expected_latency_ms > MAX_RESOURCE
            || model.expected_energy_mj == 0 || model.expected_energy_mj > MAX_RESOURCE
            || model.decision_cost_milliunits > MAX_LOSS
        {
            return Err(format!("{} scenario proposal contract invalid", scenario.scenario_id));
        }
        let dependencies: BTreeSet<&str> = model.dependencies.iter().map(String::as_str).collect();
        if dependencies.len() != model.dependencies.len() || dependencies.iter().any(|value| !nonempty(value)) {
            return Err(format!("{} scenario proposal dependency set invalid", model.proposal_id));
        }
        if model.outcome_likelihoods.len() < 2 {
            return Err(format!("{} needs at least two outcomes", model.proposal_id));
        }
        for likelihoods in model.outcome_likelihoods.values() {
            if likelihoods.len() != hypothesis_ids.len()
                || likelihoods.keys().cloned().collect::<BTreeSet<_>>() != hypothesis_ids
                || likelihoods.values().any(|value| u128::from(*value) > PPM)
            {
                return Err(format!("{} outcome likelihood vector incomplete", model.proposal_id));
            }
        }
        for hypothesis_id in &hypothesis_ids {
            let sum: u128 = model.outcome_likelihoods.values()
                .map(|row| u128::from(row[hypothesis_id])).sum();
            if sum != PPM {
                return Err(format!("{} likelihoods for {} do not sum to one", model.proposal_id, hypothesis_id));
            }
        }
    }
    Ok(())
}

fn scenario_feasibility(
    candidate: &CandidateEpisode,
    request: &ProposalRequest,
    model: &ProposalModel,
) -> Vec<String> {
    let mut reasons = Vec::new();
    if !candidate.capabilities.contains(&request.required_capability) {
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

fn evaluate_episode(candidate: &CandidateEpisode, evaluator: &EvaluatorEpisode) -> Result<EpisodeScore, String> {
    validate_candidate_episode(candidate)?;
    if candidate.episode_id != evaluator.episode_id {
        return Err("candidate/evaluator episode identity mismatch".into());
    }
    if evaluator.scenarios.is_empty() || evaluator.scenarios.len() > MAX_SCENARIOS {
        return Err(format!("{} scenario count invalid", candidate.episode_id));
    }
    let candidate_current: BTreeSet<&str> = candidate.current_evidence_dependencies.iter().map(String::as_str).collect();
    let evaluator_current: BTreeSet<&str> = evaluator.current_evidence_dependencies.iter().map(String::as_str).collect();
    if candidate_current.len() != candidate.current_evidence_dependencies.len()
        || evaluator_current.len() != evaluator.current_evidence_dependencies.len()
        || candidate_current.iter().any(|value| !nonempty(value))
        || evaluator_current.iter().any(|value| !nonempty(value))
        || candidate_current != evaluator_current
    {
        return Err(format!("{} current evidence dependency mismatch or duplicate", candidate.episode_id));
    }
    let scenario_weight_sum: u128 = evaluator.scenarios.iter()
        .map(|scenario| u128::from(scenario.scenario_weight_ppm)).sum();
    if scenario_weight_sum != PPM {
        return Err(format!("{} scenario weights must sum to one million ppm", candidate.episode_id));
    }
    let mut scenario_ids = BTreeSet::new();
    let mut proposal_ids: Option<BTreeSet<&str>> = None;
    let first_hypotheses: BTreeSet<String> = evaluator.scenarios[0].hypotheses.iter()
        .map(|row| row.hypothesis_id.clone()).collect();
    let first_actions: BTreeSet<String> = evaluator.scenarios[0].actions.iter()
        .map(|row| row.action_id.clone()).collect();

    for scenario in &evaluator.scenarios {
        validate_scenario(scenario)?;
        if !scenario_ids.insert(scenario.scenario_id.as_str()) {
            return Err(format!("{} duplicate ambiguity scenario ID", candidate.episode_id));
        }
        let hypotheses: BTreeSet<String> = scenario.hypotheses.iter().map(|row| row.hypothesis_id.clone()).collect();
        let actions: BTreeSet<String> = scenario.actions.iter().map(|row| row.action_id.clone()).collect();
        if hypotheses != first_hypotheses || actions != first_actions {
            return Err(format!("{} scenario hypothesis/action identities must remain stable", candidate.episode_id));
        }
        let ids: BTreeSet<&str> = scenario.proposals.iter().map(|row| row.proposal_id.as_str()).collect();
        if proposal_ids.as_ref().is_some_and(|expected| *expected != ids) {
            return Err(format!("{} scenario proposal IDs differ", candidate.episode_id));
        }
        proposal_ids = Some(ids);
    }

    let requests: BTreeMap<&str, &ProposalRequest> = candidate.proposals.iter()
        .map(|row| (row.proposal_id.as_str(), row)).collect();
    let request_ids: BTreeSet<&str> = requests.keys().copied().collect();
    if requests.len() != candidate.proposals.len()
        || proposal_ids.as_ref().is_none_or(|ids| ids != &request_ids)
    {
        return Err(format!("{} candidate and evaluator proposal IDs differ", candidate.episode_id));
    }

    let mut proposal_scores = Vec::new();
    for request in &candidate.proposals {
        let mut receipts = Vec::new();
        let mut feasible_everywhere = true;
        let mut reasons_union = BTreeSet::new();
        let mut gross_by_scenario = Vec::new();
        let mut net_by_scenario = Vec::new();
        let mut independent_net_by_scenario = Vec::new();
        let mut weight_gross = Vec::new();
        let mut weight_net = Vec::new();
        let mut worst_latency = 0u64;
        let mut worst_energy = 0u64;
        let mut negative_net_count = 0usize;
        let mut negative_net_weight_ppm = 0u32;

        for scenario in &evaluator.scenarios {
            let model = scenario.proposals.iter()
                .find(|model| model.proposal_id == request.proposal_id)
                .ok_or_else(|| format!("missing {} in scenario {}", request.proposal_id, scenario.scenario_id))?;
            if request.observation_model_id != model.observation_model_id
                || request.observation_model_sha256 != model.observation_model_sha256
            {
                return Err(format!("{} model identity mismatch in scenario {}", request.proposal_id, scenario.scenario_id));
            }
            let req_deps: BTreeSet<&str> = request.dependencies.iter().map(String::as_str).collect();
            let truth_deps: BTreeSet<&str> = model.dependencies.iter().map(String::as_str).collect();
            if req_deps != truth_deps {
                return Err(format!("{} dependency lineage differs in scenario {}", request.proposal_id, scenario.scenario_id));
            }
            let reasons = scenario_feasibility(candidate, request, model);
            feasible_everywhere &= reasons.is_empty();
            reasons_union.extend(reasons.clone());
            worst_latency = worst_latency.max(model.expected_latency_ms);
            worst_energy = worst_energy.max(model.expected_energy_mj);
            let independent = !model.dependencies.iter()
                .any(|dependency| evaluator.current_evidence_dependencies.contains(dependency));
            let calculation = calculate_evsi(scenario, model)?;
            let cost_q32 = u64::try_from(u128::from(model.decision_cost_milliunits) * Q32)
                .map_err(|_| "scenario decision cost overflow".to_string())?;
            gross_by_scenario.push(calculation.gross_evsi_q32);
            let net = i64::try_from(calculation.gross_evsi_q32)
                .map_err(|_| "gross EVSI exceeds signed bound".to_string())?
                - i64::try_from(cost_q32).map_err(|_| "decision cost exceeds signed bound".to_string())?;
            let independent_gross = if independent { calculation.gross_evsi_q32 } else { 0 };
            let independent_net = i64::try_from(independent_gross).unwrap_or(i64::MAX)
                - i64::try_from(cost_q32).unwrap_or(i64::MAX);

            net_by_scenario.push(net);
            independent_net_by_scenario.push(independent_net);
            weight_gross.push((calculation.gross_evsi_q32, scenario.scenario_weight_ppm));
            weight_net.push((net, scenario.scenario_weight_ppm));
            if net < 0 {
                negative_net_count += 1;
                negative_net_weight_ppm = negative_net_weight_ppm
                    .checked_add(scenario.scenario_weight_ppm)
                    .ok_or_else(|| "negative-net scenario weight overflow".to_string())?;
            }
            receipts.push(ScenarioReceipt {
                scenario_id: scenario.scenario_id.clone(),
                scenario_weight_ppm: scenario.scenario_weight_ppm,
                feasible: reasons.is_empty(),
                ineligibility_reasons: reasons,
                baseline_optimal_action_id: calculation.baseline_action_id,
                gross_evsi_q32_milliunits: calculation.gross_evsi_q32,
                decision_cost_q32_milliunits: cost_q32,
                net_evsi_q32_milliunits: net,
                independent_of_current_evidence: independent,
                independent_net_evsi_q32_milliunits: independent_net,
                action_change_outcome_count: calculation.action_change_outcome_count,
            });
        }

        let worst_gross = *gross_by_scenario.iter().min().ok_or("no scenarios")?;
        let worst_net = *net_by_scenario.iter().min().ok_or("no scenarios")?;
        let worst_independent_net = *independent_net_by_scenario.iter().min().ok_or("no scenarios")?;
        let weighted_gross = weighted_mean_u64(&weight_gross)?;
        let weighted_net = weighted_mean_i64(&weight_net)?;
        let cvar = lower_tail_cvar(&weight_net)?;

        proposal_scores.push(ProposalScore {
            proposal_id: request.proposal_id.clone(),
            robustly_feasible: feasible_everywhere,
            worst_case_latency_ms: worst_latency,
            worst_case_energy_mj: worst_energy,
            ineligibility_reasons: reasons_union.into_iter().collect(),
            worst_case_gross_evsi_q32_milliunits: worst_gross,
            weighted_mean_gross_evsi_q32_milliunits: weighted_gross,
            worst_case_net_evsi_q32_milliunits: worst_net,
            weighted_mean_net_evsi_q32_milliunits: weighted_net,
            lower_tail_cvar_5pct_net_evsi_q32_milliunits: cvar,
            negative_net_scenario_count: negative_net_count,
            negative_net_scenario_weight_ppm: negative_net_weight_ppm,
            worst_case_independent_net_evsi_q32_milliunits: worst_independent_net,
            scenario_receipts: receipts,
        });
    }

    let feasible: Vec<&ProposalScore> = proposal_scores.iter().filter(|row| row.robustly_feasible).collect();
    let positive: Vec<&ProposalScore> = feasible.iter()
        .filter(|row| row.worst_case_net_evsi_q32_milliunits > 0).copied().collect();
    let oracle = positive.iter().copied().max_by(|left, right| {
        left.worst_case_net_evsi_q32_milliunits.cmp(&right.worst_case_net_evsi_q32_milliunits)
            .then_with(|| right.worst_case_energy_mj.cmp(&left.worst_case_energy_mj))
            .then_with(|| right.worst_case_latency_ms.cmp(&left.worst_case_latency_ms))
            .then_with(|| right.proposal_id.cmp(&left.proposal_id))
    });
    let selected = candidate.selected_proposal_id.as_ref()
        .and_then(|id| proposal_scores.iter().find(|row| &row.proposal_id == id));
    let selected_feasible = selected.is_some_and(|row| row.robustly_feasible);
    let selected_positive = selected.is_some_and(|row| row.worst_case_net_evsi_q32_milliunits > 0);
    let valid = match candidate.disposition {
        Disposition::ChallengeProposal => candidate.evidence_sufficient && selected_feasible && selected_positive,
        Disposition::NoAdmissibleObservation => candidate.evidence_sufficient
            && candidate.selected_proposal_id.is_none() && feasible.is_empty(),
        Disposition::NoPositiveNetValueObservation => candidate.evidence_sufficient
            && candidate.selected_proposal_id.is_none() && !feasible.is_empty() && positive.is_empty(),
        Disposition::InsufficientEvidence => !candidate.evidence_sufficient && candidate.selected_proposal_id.is_none(),
    };

    let selected_score = selected;
    let selected_worst_gross = selected_score.map(|row| row.worst_case_gross_evsi_q32_milliunits);
    let selected_worst_net = selected_score.map(|row| row.worst_case_net_evsi_q32_milliunits);
    let selected_mean_net = selected_score.map(|row| row.weighted_mean_net_evsi_q32_milliunits);
    let selected_cvar = selected_score.map(|row| row.lower_tail_cvar_5pct_net_evsi_q32_milliunits);
    let selected_neg = selected_score.map(|row| row.negative_net_scenario_count);
    let selected_independent = selected_score.map(|row| row.worst_case_independent_net_evsi_q32_milliunits);
    let oracle_net = oracle.map(|row| row.worst_case_net_evsi_q32_milliunits);
    let regret = match (selected_worst_net, oracle_net) {
        (Some(actual), Some(best)) => Some((best - actual).max(0) as u64),
        _ => None,
    };

    Ok(EpisodeScore {
        episode_id: candidate.episode_id.clone(),
        candidate_disposition: candidate.disposition,
        selected_proposal_id: candidate.selected_proposal_id.clone(),
        selected_robustly_feasible: selected_feasible,
        selected_worst_case_gross_evsi_q32_milliunits: selected_worst_gross,
        selected_worst_case_net_evsi_q32_milliunits: selected_worst_net,
        selected_weighted_mean_net_evsi_q32_milliunits: selected_mean_net,
        selected_lower_tail_cvar_5pct_net_evsi_q32_milliunits: selected_cvar,
        selected_negative_net_scenario_count: selected_neg,
        selected_worst_case_independent_net_evsi_q32_milliunits: selected_independent,
        robust_oracle_best_proposal_id: oracle.map(|row| row.proposal_id.clone()),
        robust_oracle_worst_case_net_evsi_q32_milliunits: oracle_net,
        robust_net_evsi_regret_q32_milliunits: regret,
        robustly_feasible_proposal_count: feasible.len(),
        robustly_positive_proposal_count: positive.len(),
        decision_disposition_contract_valid: valid,
        proposal_scores,
    })
}

fn evaluate(candidate: CandidateFile, evaluator: EvaluatorFile) -> Result<Report, String> {
    if candidate.schema_version != 1 || evaluator.schema_version != 1
        || candidate.benchmark_id != evaluator.benchmark_id
    {
        return Err("schema or benchmark identity mismatch".into());
    }
    if !nonempty(&candidate.candidate_id) || !nonempty(&candidate.candidate_run_id)
        || !nonempty(&evaluator.rights_record_id) || candidate.episodes.is_empty()
        || candidate.episodes.len() != evaluator.episodes.len()
    {
        return Err("candidate/evaluator file identity or episode count invalid".into());
    }
    let candidate_ids: BTreeSet<&str> = candidate.episodes.iter().map(|row| row.episode_id.as_str()).collect();
    let evaluator_ids: BTreeSet<&str> = evaluator.episodes.iter().map(|row| row.episode_id.as_str()).collect();
    if candidate_ids.len() != candidate.episodes.len()
        || evaluator_ids.len() != evaluator.episodes.len()
        || candidate_ids != evaluator_ids
    {
        return Err("candidate/evaluator episode IDs differ or duplicate".into());
    }
    let by_id: BTreeMap<&str, &EvaluatorEpisode> = evaluator.episodes.iter()
        .map(|row| (row.episode_id.as_str(), row)).collect();
    let mut scored = Vec::new();
    for row in &candidate.episodes {
        let truth = by_id.get(row.episode_id.as_str())
            .ok_or_else(|| format!("missing evaluator episode {}", row.episode_id))?;
        scored.push(evaluate_episode(row, truth)?);
    }
    let valid = scored.iter().filter(|row| row.decision_disposition_contract_valid).count();
    let selected_worst = scored.iter().filter_map(|row| row.selected_worst_case_net_evsi_q32_milliunits).collect::<Vec<_>>();
    let selected_mean = scored.iter().filter_map(|row| row.selected_weighted_mean_net_evsi_q32_milliunits).collect::<Vec<_>>();
    let oracle = scored.iter().filter_map(|row| row.robust_oracle_worst_case_net_evsi_q32_milliunits).collect::<Vec<_>>();
    Ok(Report {
        schema_version: 1,
        benchmark_id: candidate.benchmark_id,
        candidate_id: candidate.candidate_id,
        candidate_run_id: candidate.candidate_run_id,
        probability_scale: "parts per million; priors, likelihood rows and scenario weights sum to 1,000,000".into(),
        loss_scale: "milli-loss units; maximum loss and decision cost 1,000,000".into(),
        robustness_rule: "selected observation must have positive net EVSI and be resource-feasible in every evaluator scenario".into(),
        cvar_tail_probability_ppm: CVAR_TAIL_PPM as u32,
        episodes: scored.len(),
        valid_dispositions: valid,
        invalid_dispositions: scored.len() - valid,
        selected_proposals: scored.iter().filter(|row| row.selected_proposal_id.is_some()).count(),
        robust_oracle_selected_proposals: scored.iter().filter(|row| row.robust_oracle_best_proposal_id.is_some()).count(),
        mean_selected_worst_case_net_evsi_q32_milliunits: mean_i64(&selected_worst),
        mean_selected_weighted_net_evsi_q32_milliunits: mean_i64(&selected_mean),
        mean_robust_oracle_net_evsi_q32_milliunits: mean_i64(&oracle),
        episodes_scored: scored,
        claim_boundary: "robust decision-analysis benchmark; worst-case and CVaR values are conditional on the declared evaluator scenario set; no sensor command, pose authority or maneuver authority".into(),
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
            println!("space-robust-evsi-bench --candidate FILE --evaluator FILE");
            return;
        }
        let value = args.next().unwrap_or_else(|| fail(&format!("missing value for {flag}")));
        match flag.as_str() {
            "--candidate" => candidate = Some(value),
            "--evaluator" => evaluator = Some(value),
            _ => fail(&format!("unknown argument {flag}")),
        }
    }
    let candidate: CandidateFile = read_json(&candidate.unwrap_or_else(|| fail("missing --candidate")))
        .unwrap_or_else(|error| fail(&error));
    let evaluator: EvaluatorFile = read_json(&evaluator.unwrap_or_else(|| fail("missing --evaluator")))
        .unwrap_or_else(|error| fail(&error));
    let report = evaluate(candidate, evaluator).unwrap_or_else(|error| fail(&error));
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_else(|error| fail(&error)));
    if report.invalid_dispositions > 0 {
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenario(id: &str, weight: u32, rare_prior: u32, latency: u64, cost: u64) -> Scenario {
        Scenario {
            scenario_id: id.into(),
            scenario_weight_ppm: weight,
            hypotheses: vec![
                Hypothesis { hypothesis_id: "nominal".into(), prior_probability_ppm: 1_000_000 - rare_prior },
                Hypothesis { hypothesis_id: "fault".into(), prior_probability_ppm: rare_prior },
            ],
            actions: vec![
                DecisionAction { action_id: "CONTINUE".into(), loss_by_hypothesis_milliunits: BTreeMap::from([("nominal".into(), 0), ("fault".into(), 1_000_000)]) },
                DecisionAction { action_id: "HOLD".into(), loss_by_hypothesis_milliunits: BTreeMap::from([("nominal".into(), 1000), ("fault".into(), 0)]) },
            ],
            proposals: vec![ProposalModel {
                proposal_id: "sensor-check".into(),
                observation_model_id: "sensor-model-r1".into(),
                observation_model_sha256: "a".repeat(64),
                dependencies: vec!["independent-range".into(), "independent-clock".into()],
                expected_latency_ms: latency,
                expected_energy_mj: 2,
                decision_cost_milliunits: cost,
                outcome_likelihoods: BTreeMap::from([
                    ("fault".into(), BTreeMap::from([("nominal".into(), 1000), ("fault".into(), 950_000)])),
                    ("clear".into(), BTreeMap::from([("nominal".into(), 999_000), ("fault".into(), 50_000)])),
                ]),
            }],
        }
    }

    fn candidate(disposition: Disposition, selected: Option<&str>) -> CandidateEpisode {
        CandidateEpisode {
            episode_id: "episode-1".into(),
            evidence_cut_sha256: "b".repeat(64),
            operating_scope_id: "scope-r1".into(),
            capability_profile_id: "profile-r1".into(),
            capabilities: vec!["independent-range".into()],
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            decision_deadline_ms: 100,
            energy_budget_mj: 10,
            evidence_sufficient: true,
            disposition,
            selected_proposal_id: selected.map(str::to_string),
            proposals: vec![ProposalRequest {
                proposal_id: "sensor-check".into(),
                required_capability: "independent-range".into(),
                operating_scope_id: "scope-r1".into(),
                observation_model_id: "sensor-model-r1".into(),
                observation_model_sha256: "a".repeat(64),
                dependencies: vec!["independent-range".into(), "independent-clock".into()],
                advisory_only: true,
                actuation_authority: false,
            }],
        }
    }

    fn evaluator(scenarios: Vec<Scenario>) -> EvaluatorEpisode {
        EvaluatorEpisode {
            episode_id: "episode-1".into(),
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            scenarios,
        }
    }

    #[test]
    fn robust_policy_uses_worst_case_not_weighted_mean() {
        let scenarios = vec![
            scenario("nominal-good", 990_000, 1000, 10, 1),
            scenario("degraded-likelihood", 10_000, 1000, 10, 10_000),
        ];
        let row = evaluate_episode(
            &candidate(Disposition::NoPositiveNetValueObservation, None),
            &evaluator(scenarios),
        ).unwrap();
        assert_eq!(row.robustly_positive_proposal_count, 0);
        assert_eq!(row.proposal_scores[0].weighted_mean_net_evsi_q32_milliunits > 0, true);
        assert!(row.proposal_scores[0].worst_case_net_evsi_q32_milliunits < 0);
        assert!(row.decision_disposition_contract_valid);
    }

    #[test]
    fn reports_negative_net_scenario_probability_mass() {
        let scenarios = vec![
            scenario("good", 900_000, 1000, 10, 1),
            scenario("negative-net", 100_000, 1000, 10, 10_000),
        ];
        let row = evaluate_episode(
            &candidate(Disposition::NoPositiveNetValueObservation, None),
            &evaluator(scenarios),
        ).unwrap();
        assert_eq!(row.proposal_scores[0].negative_net_scenario_count, 1);
        assert_eq!(row.proposal_scores[0].negative_net_scenario_weight_ppm, 100_000);
    }

    #[test]
    fn action_loss_ambiguity_changes_gross_decision_value() {
        let nominal = scenario("nominal", 500_000, 5000, 10, 1);
        let mut alternative = scenario("alternative-loss-model", 500_000, 5000, 10, 1);
        alternative.actions.iter_mut()
            .find(|action| action.action_id == "CONTINUE").unwrap()
            .loss_by_hypothesis_milliunits.insert("fault".into(), 300_000);
        let nominal_value = calculate_evsi(&nominal, &nominal.proposals[0]).unwrap().gross_evsi_q32;
        let alternative_value = calculate_evsi(&alternative, &alternative.proposals[0]).unwrap().gross_evsi_q32;
        assert_ne!(nominal_value, alternative_value);
        assert!(alternative_value > 0);
    }

    #[test]
    fn late_observation_in_one_scenario_is_not_robustly_feasible() {
        let scenarios = vec![
            scenario("fast", 500_000, 1000, 10, 1),
            scenario("slow", 500_000, 1000, 101, 1),
        ];
        let row = evaluate_episode(
            &candidate(Disposition::NoAdmissibleObservation, None),
            &evaluator(scenarios),
        ).unwrap();
        assert_eq!(row.robustly_feasible_proposal_count, 0);
        assert_eq!(row.proposal_scores[0].ineligibility_reasons, vec!["observation exceeds decision deadline"]);
        assert!(row.decision_disposition_contract_valid);
    }

    #[test]
    fn scenario_weights_must_sum_to_one_million() {
        let scenarios = vec![
            scenario("a", 500_000, 1000, 10, 1),
            scenario("b", 499_999, 1000, 10, 1),
        ];
        let candidate = candidate(Disposition::ChallengeProposal, Some("sensor-check"));
        let hidden = evaluator(scenarios);
        assert!(evaluate_episode(&candidate, &hidden).is_err());
    }

    #[test]
    fn lower_tail_cvar_is_no_greater_than_weighted_mean_for_this_fixture() {
        let scenarios = vec![
            scenario("good", 900_000, 1000, 10, 1),
            scenario("bad", 100_000, 1000, 10, 10_000),
        ];
        let row = evaluate_episode(
            &candidate(Disposition::NoPositiveNetValueObservation, None),
            &evaluator(scenarios),
        ).unwrap();
        assert!(row.proposal_scores[0].lower_tail_cvar_5pct_net_evsi_q32_milliunits
            <= row.proposal_scores[0].weighted_mean_net_evsi_q32_milliunits);
    }
}
