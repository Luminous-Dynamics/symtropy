#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, process};

const PPM: u128 = 1_000_000;
const Q32: u128 = 1u128 << 32;
const MAX_LOSS: u64 = 1_000_000;
const MAX_RESOURCE: u64 = 1_000_000;
const MAX_OUTCOMES: usize = 10_000;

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
    root_proposal_id: String,
    follow_up_by_root_outcome: BTreeMap<String, Option<String>>,
    terminal_action_by_leaf: BTreeMap<String, String>,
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorFile {
    schema_version: u32,
    benchmark_id: String,
    rights_record_id: String,
    episodes: Vec<EvaluatorEpisode>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct IndependentUnit {
    target_id: String,
    session_id: String,
    trajectory_id: String,
    sensor_rig_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorEpisode {
    episode_id: String,
    independent_unit: IndependentUnit,
    current_evidence_dependencies: Vec<String>,
    hypotheses: Vec<Hypothesis>,
    actions: Vec<DecisionAction>,
    root_models: Vec<ObservationModel>,
    follow_up_models_by_root_outcome: BTreeMap<String, Vec<ObservationModel>>,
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
struct ObservationModel {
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
    independent_unit: String,
    episodes: usize,
    policy_receipts: Vec<PolicyReceipt>,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct PolicyReceipt {
    episode_id: String,
    independent_unit: IndependentUnit,
    root_proposal_id: String,
    baseline_optimal_action_id: String,
    baseline_bayes_risk_numerator_ppm_cubed: u128,
    candidate_expected_terminal_risk_numerator_ppm_cubed: u128,
    oracle_terminal_risk_numerator_ppm_cubed: u128,
    root_only_oracle_risk_numerator_ppm_cubed: u128,
    sequential_gross_evsi_q32_milliunits: i64,
    oracle_sequential_gross_evsi_q32_milliunits: i64,
    second_stage_incremental_oracle_value_q32_milliunits: u64,
    terminal_action_regret_q32_milliunits: u64,
    root_decision_cost_q32_milliunits: u64,
    expected_follow_up_decision_cost_q32_milliunits: u64,
    total_expected_decision_cost_q32_milliunits: u64,
    sequential_net_evsi_q32_milliunits: i64,
    expected_follow_up_count_q32: u64,
    expected_latency_ms: u64,
    worst_path_latency_ms: u64,
    expected_energy_mj: u64,
    worst_path_energy_mj: u64,
    resource_feasible_on_all_positive_probability_paths: bool,
    independent_root_from_current_evidence: bool,
    paths: Vec<RootPathReceipt>,
}

#[derive(Debug, Serialize, PartialEq)]
struct RootPathReceipt {
    root_outcome_id: String,
    root_outcome_probability_q32: u64,
    follow_up_proposal_id: Option<String>,
    follow_up_independent_of_current_evidence: Option<bool>,
    follow_up_independent_of_root_observation: Option<bool>,
    path_latency_ms: u64,
    path_energy_mj: u64,
    path_resource_feasible: bool,
    leaves: Vec<LeafReceipt>,
}

#[derive(Debug, Serialize, PartialEq)]
struct LeafReceipt {
    leaf_id: String,
    outcome_probability_q32: u64,
    terminal_action_id: String,
    oracle_optimal_action_id: String,
    candidate_loss_numerator_ppm_cubed: u128,
    oracle_loss_numerator_ppm_cubed: u128,
}

#[derive(Debug)]
struct ActionRisk {
    action_id: String,
    numerator: u128,
}

#[derive(Debug)]
struct CheckedProposal<'a> {
    request: &'a ProposalRequest,
    model: &'a ObservationModel,
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("space-sequential-evsi-bench: {message}");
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
    numerator
        .checked_add(denominator / 2)
        .ok_or_else(|| "fixed-point rounding overflow".to_string())
        .map(|value| value / denominator)
}

fn q32_unsigned(numerator: u128, denominator: u128) -> Result<u64, String> {
    let value = round_ratio(
        numerator
            .checked_mul(Q32)
            .ok_or_else(|| "Q32 scaling overflow".to_string())?,
        denominator,
    )?;
    u64::try_from(value).map_err(|_| "Q32 result exceeds u64".into())
}

fn q32_signed(numerator: i128, denominator: i128) -> Result<i64, String> {
    if denominator <= 0 {
        return Err("signed fixed-point division requires positive denominator".into());
    }
    let magnitude = numerator
        .unsigned_abs()
        .checked_mul(Q32)
        .ok_or_else(|| "signed Q32 scaling overflow".to_string())?;
    let rounded = round_ratio(magnitude, denominator as u128)?;
    let signed =
        i128::try_from(rounded).map_err(|_| "signed Q32 result exceeds i128".to_string())?;
    let result = if numerator < 0 { -signed } else { signed };
    i64::try_from(result).map_err(|_| "signed Q32 result exceeds i64".into())
}

fn checked_add(left: u128, right: u128, label: &str) -> Result<u128, String> {
    left.checked_add(right)
        .ok_or_else(|| format!("{label} overflow"))
}

fn checked_mul(left: u128, right: u128, label: &str) -> Result<u128, String> {
    left.checked_mul(right)
        .ok_or_else(|| format!("{label} overflow"))
}

fn optimal_action_from_joint_mass(
    actions: &[DecisionAction],
    joint_mass_by_hypothesis: &BTreeMap<String, u128>,
) -> Result<ActionRisk, String> {
    let mut best: Option<ActionRisk> = None;
    for action in actions {
        let mut risk = 0u128;
        for (hypothesis_id, joint_mass) in joint_mass_by_hypothesis {
            let loss = *action
                .loss_by_hypothesis_milliunits
                .get(hypothesis_id)
                .ok_or_else(|| format!("action {} omits {hypothesis_id}", action.action_id))?;
            let term = checked_mul(
                *joint_mass,
                u128::from(loss),
                "joint probability × action loss",
            )?;
            risk = checked_add(risk, term, "action risk")?;
        }
        let candidate = ActionRisk {
            action_id: action.action_id.clone(),
            numerator: risk,
        };
        let replace = best.as_ref().is_none_or(|current| {
            candidate.numerator < current.numerator
                || (candidate.numerator == current.numerator
                    && candidate.action_id < current.action_id)
        });
        if replace {
            best = Some(candidate);
        }
    }
    best.ok_or_else(|| "decision action set is empty".into())
}

fn make_root_joint_masses(
    hypotheses: &[Hypothesis],
    root_likelihoods: &BTreeMap<String, u32>,
) -> BTreeMap<String, u128> {
    hypotheses
        .iter()
        .map(|hypothesis| {
            (
                hypothesis.hypothesis_id.clone(),
                u128::from(hypothesis.prior_probability_ppm)
                    * u128::from(root_likelihoods[&hypothesis.hypothesis_id]),
            )
        })
        .collect()
}

fn make_leaf_joint_masses(
    root_joint: &BTreeMap<String, u128>,
    follow_up_likelihoods: Option<&BTreeMap<String, u32>>,
) -> BTreeMap<String, u128> {
    root_joint
        .iter()
        .map(|(hypothesis, mass)| {
            let adjusted = match follow_up_likelihoods {
                Some(likelihoods) => *mass * u128::from(likelihoods[hypothesis]),
                None => *mass * PPM,
            };
            (hypothesis.clone(), adjusted)
        })
        .collect()
}

fn validate_proposal_request(request: &ProposalRequest) -> Result<(), String> {
    if !nonempty(&request.proposal_id)
        || !nonempty(&request.required_capability)
        || !nonempty(&request.operating_scope_id)
        || !nonempty(&request.observation_model_id)
        || !valid_sha256(&request.observation_model_sha256)
        || !request.advisory_only
        || request.actuation_authority
    {
        return Err(format!(
            "{} candidate proposal identity/authority invalid",
            request.proposal_id
        ));
    }
    let dependencies: BTreeSet<&str> = request.dependencies.iter().map(String::as_str).collect();
    if dependencies.len() != request.dependencies.len()
        || dependencies.iter().any(|value| !nonempty(value))
    {
        return Err(format!(
            "{} candidate dependency list invalid",
            request.proposal_id
        ));
    }
    Ok(())
}

fn validate_model(
    model: &ObservationModel,
    hypothesis_ids: &BTreeSet<String>,
) -> Result<(), String> {
    if !nonempty(&model.proposal_id)
        || !nonempty(&model.observation_model_id)
        || !valid_sha256(&model.observation_model_sha256)
        || model.expected_latency_ms == 0
        || model.expected_latency_ms > MAX_RESOURCE
        || model.expected_energy_mj == 0
        || model.expected_energy_mj > MAX_RESOURCE
        || model.decision_cost_milliunits > MAX_LOSS
    {
        return Err(format!(
            "{} observation model identity/resource bounds invalid",
            model.proposal_id
        ));
    }
    let dependencies: BTreeSet<&str> = model.dependencies.iter().map(String::as_str).collect();
    if dependencies.len() != model.dependencies.len()
        || dependencies.iter().any(|value| !nonempty(value))
    {
        return Err(format!(
            "{} evaluator dependencies invalid",
            model.proposal_id
        ));
    }
    if model.outcome_likelihoods.len() < 2 || model.outcome_likelihoods.len() > MAX_OUTCOMES {
        return Err(format!("{} outcome count invalid", model.proposal_id));
    }
    let mut outcome_ids = BTreeSet::new();
    for (outcome_id, likelihoods) in &model.outcome_likelihoods {
        if !nonempty(outcome_id)
            || outcome_id.contains("::")
            || !outcome_ids.insert(outcome_id.as_str())
        {
            return Err(format!(
                "{} outcome ID invalid or reserved delimiter present",
                model.proposal_id
            ));
        }
        if likelihoods.len() != hypothesis_ids.len()
            || likelihoods.keys().cloned().collect::<BTreeSet<_>>() != *hypothesis_ids
            || likelihoods.values().any(|value| u128::from(*value) > PPM)
        {
            return Err(format!(
                "{} / {} likelihood vector incomplete or out of range",
                model.proposal_id, outcome_id
            ));
        }
    }
    for hypothesis_id in hypothesis_ids {
        let sum: u128 = model
            .outcome_likelihoods
            .values()
            .map(|rows| u128::from(rows[hypothesis_id]))
            .sum();
        if sum != PPM {
            return Err(format!(
                "{} likelihoods for {} must sum to one million ppm",
                model.proposal_id, hypothesis_id
            ));
        }
    }
    Ok(())
}

fn validate_episode(
    candidate: &CandidateEpisode,
    evaluator: &EvaluatorEpisode,
) -> Result<(), String> {
    if candidate.episode_id != evaluator.episode_id {
        return Err("candidate/evaluator episode mismatch".into());
    }
    for (name, value) in [
        ("target_id", evaluator.independent_unit.target_id.as_str()),
        ("session_id", evaluator.independent_unit.session_id.as_str()),
        (
            "trajectory_id",
            evaluator.independent_unit.trajectory_id.as_str(),
        ),
        (
            "sensor_rig_id",
            evaluator.independent_unit.sensor_rig_id.as_str(),
        ),
    ] {
        if !nonempty(value) {
            return Err(format!(
                "{} evaluator independent-unit {name} is empty",
                candidate.episode_id
            ));
        }
    }
    for (name, value) in [
        ("episode_id", candidate.episode_id.as_str()),
        (
            "evidence_cut_sha256",
            candidate.evidence_cut_sha256.as_str(),
        ),
        ("operating_scope_id", candidate.operating_scope_id.as_str()),
        (
            "capability_profile_id",
            candidate.capability_profile_id.as_str(),
        ),
    ] {
        if !nonempty(value) {
            return Err(format!("candidate {name} must be non-empty"));
        }
    }
    if !valid_sha256(&candidate.evidence_cut_sha256)
        || candidate.decision_deadline_ms == 0
        || candidate.decision_deadline_ms > MAX_RESOURCE
        || candidate.energy_budget_mj == 0
        || candidate.energy_budget_mj > MAX_RESOURCE
    {
        return Err(format!(
            "{} candidate evidence/resource bounds invalid",
            candidate.episode_id
        ));
    }
    let capabilities: BTreeSet<&str> = candidate.capabilities.iter().map(String::as_str).collect();
    if capabilities.len() != candidate.capabilities.len()
        || capabilities.iter().any(|value| !nonempty(value))
    {
        return Err(format!(
            "{} candidate capability set invalid",
            candidate.episode_id
        ));
    }
    let current_dependencies: BTreeSet<&str> = candidate
        .current_evidence_dependencies
        .iter()
        .map(String::as_str)
        .collect();
    let evaluator_dependencies: BTreeSet<&str> = evaluator
        .current_evidence_dependencies
        .iter()
        .map(String::as_str)
        .collect();
    if current_dependencies.len() != candidate.current_evidence_dependencies.len()
        || evaluator_dependencies.len() != evaluator.current_evidence_dependencies.len()
        || current_dependencies.iter().any(|value| !nonempty(value))
        || evaluator_dependencies.iter().any(|value| !nonempty(value))
        || current_dependencies != evaluator_dependencies
    {
        return Err(format!(
            "{} current evidence dependency set mismatch or duplicate",
            candidate.episode_id
        ));
    }

    if evaluator.hypotheses.len() < 2
        || evaluator.actions.len() < 2
        || evaluator.root_models.is_empty()
    {
        return Err(format!(
            "{} evaluator decision model incomplete",
            candidate.episode_id
        ));
    }
    let hypothesis_ids: BTreeSet<String> = evaluator
        .hypotheses
        .iter()
        .map(|row| row.hypothesis_id.clone())
        .collect();
    if hypothesis_ids.len() != evaluator.hypotheses.len()
        || evaluator
            .hypotheses
            .iter()
            .any(|row| !nonempty(&row.hypothesis_id) || u128::from(row.prior_probability_ppm) > PPM)
        || evaluator
            .hypotheses
            .iter()
            .map(|row| u128::from(row.prior_probability_ppm))
            .sum::<u128>()
            != PPM
    {
        return Err(format!(
            "{} evaluator hypothesis IDs/prior distribution invalid",
            candidate.episode_id
        ));
    }
    let action_ids: BTreeSet<String> = evaluator
        .actions
        .iter()
        .map(|row| row.action_id.clone())
        .collect();
    if action_ids.len() != evaluator.actions.len() {
        return Err(format!(
            "{} evaluator action IDs duplicated",
            candidate.episode_id
        ));
    }
    for action in &evaluator.actions {
        if !nonempty(&action.action_id)
            || action.loss_by_hypothesis_milliunits.len() != hypothesis_ids.len()
            || action
                .loss_by_hypothesis_milliunits
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>()
                != hypothesis_ids
            || action
                .loss_by_hypothesis_milliunits
                .values()
                .any(|loss| *loss > MAX_LOSS)
        {
            return Err(format!(
                "{} action {} loss matrix invalid",
                candidate.episode_id, action.action_id
            ));
        }
    }

    if evaluator.root_models.is_empty() {
        return Err(format!("{} root model set is empty", candidate.episode_id));
    }
    let mut root_model_ids = BTreeSet::new();
    for model in &evaluator.root_models {
        validate_model(model, &hypothesis_ids)?;
        if !root_model_ids.insert(model.proposal_id.as_str()) {
            return Err(format!(
                "{} root proposal IDs duplicated",
                candidate.episode_id
            ));
        }
    }
    let selected_root = evaluator
        .root_models
        .iter()
        .find(|model| model.proposal_id == candidate.root_proposal_id)
        .ok_or_else(|| {
            format!(
                "{} selected root proposal absent from evaluator catalogue",
                candidate.episode_id
            )
        })?;
    if candidate
        .follow_up_by_root_outcome
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>()
        != selected_root
            .outcome_likelihoods
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>()
    {
        return Err(format!(
            "{} follow-up choice keys must exactly cover root outcomes",
            candidate.episode_id
        ));
    }

    let mut all_model_ids = BTreeSet::from([selected_root.proposal_id.as_str()]);
    let mut follow_outcome_keys = BTreeSet::new();
    for (root_outcome, models) in &evaluator.follow_up_models_by_root_outcome {
        if !selected_root.outcome_likelihoods.contains_key(root_outcome) {
            return Err(format!(
                "{} follow-up catalogue contains unknown root outcome",
                candidate.episode_id
            ));
        }
        if !follow_outcome_keys.insert(root_outcome.as_str()) {
            return Err(format!(
                "{} duplicate follow-up catalogue outcome",
                candidate.episode_id
            ));
        }
        let mut model_ids = BTreeSet::new();
        for model in models {
            validate_model(model, &hypothesis_ids)?;
            if !model_ids.insert(model.proposal_id.as_str()) {
                return Err(format!(
                    "{} duplicate follow-up proposal under root outcome {root_outcome}",
                    candidate.episode_id
                ));
            }
        }
    }
    if follow_outcome_keys
        != selected_root
            .outcome_likelihoods
            .keys()
            .map(String::as_str)
            .collect()
    {
        return Err(format!(
            "{} follow-up model catalogue must cover every root outcome",
            candidate.episode_id
        ));
    }

    for (root_outcome, selected_follow_up) in &candidate.follow_up_by_root_outcome {
        if let Some(proposal_id) = selected_follow_up {
            if proposal_id == &candidate.root_proposal_id {
                return Err(format!(
                    "{} cannot reuse the root proposal ID for a second-stage acquisition",
                    candidate.episode_id
                ));
            }
            let available = evaluator
                .follow_up_models_by_root_outcome
                .get(root_outcome)
                .ok_or_else(|| {
                    format!(
                        "{} no follow-up catalogue for {root_outcome}",
                        candidate.episode_id
                    )
                })?;
            let model = available
                .iter()
                .find(|model| &model.proposal_id == proposal_id)
                .ok_or_else(|| {
                    format!(
                        "{} selected follow-up {proposal_id} is unavailable after {root_outcome}",
                        candidate.episode_id
                    )
                })?;
            let _ = model;
            all_model_ids.insert(proposal_id.as_str());
        }
    }

    let requests: BTreeMap<&str, &ProposalRequest> = candidate
        .proposals
        .iter()
        .map(|request| (request.proposal_id.as_str(), request))
        .collect();
    let expected_model_ids: BTreeSet<&str> = all_model_ids.clone();
    if requests.len() != candidate.proposals.len()
        || requests.keys().copied().collect::<BTreeSet<_>>() != expected_model_ids
    {
        return Err(format!(
            "{} candidate proposal registry must exactly match selected root/follow-up models",
            candidate.episode_id
        ));
    }
    for request in &candidate.proposals {
        validate_proposal_request(request)?;
        if request.proposal_id == candidate.root_proposal_id {
            if request.observation_model_id != selected_root.observation_model_id
                || request.observation_model_sha256 != selected_root.observation_model_sha256
                || request
                    .dependencies
                    .iter()
                    .cloned()
                    .collect::<BTreeSet<_>>()
                    != selected_root
                        .dependencies
                        .iter()
                        .cloned()
                        .collect::<BTreeSet<_>>()
            {
                return Err(format!(
                    "{} root proposal identity or dependencies mismatch",
                    request.proposal_id
                ));
            }
        } else {
            let selected_models: Vec<&ObservationModel> = candidate
                .follow_up_by_root_outcome
                .iter()
                .filter_map(|(root_outcome, selection)| {
                    if selection.as_deref() == Some(request.proposal_id.as_str()) {
                        evaluator
                            .follow_up_models_by_root_outcome
                            .get(root_outcome)
                            .and_then(|models| {
                                models
                                    .iter()
                                    .find(|model| model.proposal_id == request.proposal_id)
                            })
                    } else {
                        None
                    }
                })
                .collect();
            if selected_models.is_empty() {
                return Err(format!(
                    "{} candidate follow-up proposal is not selected on any branch",
                    request.proposal_id
                ));
            }
            for model in selected_models {
                if request.observation_model_id != model.observation_model_id
                    || request.observation_model_sha256 != model.observation_model_sha256
                    || request
                        .dependencies
                        .iter()
                        .cloned()
                        .collect::<BTreeSet<_>>()
                        != model.dependencies.iter().cloned().collect::<BTreeSet<_>>()
                {
                    return Err(format!(
                        "{} candidate/evaluator conditional follow-up identity or dependencies mismatch",
                        request.proposal_id
                    ));
                }
            }
        }
    }
    Ok(())
}

fn leaf_key(root_outcome: &str, follow_up_outcome: Option<&str>) -> String {
    match follow_up_outcome {
        Some(value) => format!("{root_outcome}::{value}"),
        None => format!("{root_outcome}::STOP"),
    }
}

fn evaluate_episode(
    candidate: &CandidateEpisode,
    evaluator: &EvaluatorEpisode,
) -> Result<PolicyReceipt, String> {
    validate_episode(candidate, evaluator)?;
    let request_by_id: BTreeMap<&str, &ProposalRequest> = candidate
        .proposals
        .iter()
        .map(|request| (request.proposal_id.as_str(), request))
        .collect();
    let root = evaluator
        .root_models
        .iter()
        .find(|model| model.proposal_id == candidate.root_proposal_id)
        .ok_or_else(|| format!("{} root proposal missing", candidate.episode_id))?;
    let root_request = request_by_id[root.proposal_id.as_str()];
    let root_capable = candidate
        .capabilities
        .contains(&root_request.required_capability);
    let root_scope_ok = root_request.operating_scope_id == candidate.operating_scope_id;
    let root_path_feasible = root.expected_latency_ms <= candidate.decision_deadline_ms
        && root.expected_energy_mj <= candidate.energy_budget_mj;
    let root_eligible = root_capable && root_scope_ok && root_path_feasible;

    let priors: BTreeMap<String, u32> = evaluator
        .hypotheses
        .iter()
        .map(|row| (row.hypothesis_id.clone(), row.prior_probability_ppm))
        .collect();
    let baseline_joint: BTreeMap<String, u128> = priors
        .iter()
        .map(|(hypothesis, prior)| (hypothesis.clone(), u128::from(*prior) * PPM * PPM))
        .collect();
    let baseline = optimal_action_from_joint_mass(&evaluator.actions, &baseline_joint)?;
    let baseline_numerator = baseline.numerator;

    let mut candidate_risk = 0u128;
    let mut oracle_risk = 0u128;
    let mut root_only_oracle_risk = 0u128;
    let mut total_leaf_probability = 0u128;
    let mut expected_follow_up_cost_numerator = 0u128;
    let mut expected_follow_up_latency_numerator = 0u128;
    let mut expected_follow_up_energy_numerator = 0u128;
    let mut follow_up_probability_numerator = 0u128;
    let mut worst_path_latency = root.expected_latency_ms;
    let mut worst_path_energy = root.expected_energy_mj;
    let mut all_paths_feasible = root_eligible;
    let mut paths = Vec::new();

    for (root_outcome, root_likelihoods) in &root.outcome_likelihoods {
        let root_joint = make_root_joint_masses(&evaluator.hypotheses, root_likelihoods);
        let root_probability_numerator = root_joint.values().sum::<u128>();
        let root_probability_q32 = q32_unsigned(root_probability_numerator, PPM * PPM)?;
        let root_probability_positive = root_probability_numerator > 0;
        let follow_up_id = candidate
            .follow_up_by_root_outcome
            .get(root_outcome)
            .ok_or_else(|| {
                format!(
                    "{} missing follow-up choice for {root_outcome}",
                    candidate.episode_id
                )
            })?;
        let follow_up_model = match follow_up_id {
            Some(id) => Some(
                evaluator.follow_up_models_by_root_outcome[root_outcome]
                    .iter()
                    .find(|model| &model.proposal_id == id)
                    .ok_or_else(|| {
                        format!("{} follow-up model {id} not found", candidate.episode_id)
                    })?,
            ),
            None => None,
        };

        let root_only_oracle = optimal_action_from_joint_mass(
            &evaluator.actions,
            &make_leaf_joint_masses(&root_joint, None),
        )?;
        root_only_oracle_risk = checked_add(
            root_only_oracle_risk,
            root_only_oracle.numerator,
            "root-only risk",
        )?;

        let mut path_latency = root.expected_latency_ms;
        let mut path_energy = root.expected_energy_mj;
        let mut follow_up_independent_current = None;
        let mut follow_up_independent_root = None;
        let mut follow_up_cost = 0u64;
        let mut follow_up_eligible = true;
        let mut leaf_receipts = Vec::new();

        if let Some(model) = follow_up_model {
            let request = request_by_id[model.proposal_id.as_str()];
            let capable = candidate
                .capabilities
                .contains(&request.required_capability);
            let scope_ok = request.operating_scope_id == candidate.operating_scope_id;
            follow_up_eligible = capable && scope_ok;
            path_latency = path_latency
                .checked_add(model.expected_latency_ms)
                .ok_or_else(|| "path latency overflow".to_string())?;
            path_energy = path_energy
                .checked_add(model.expected_energy_mj)
                .ok_or_else(|| "path energy overflow".to_string())?;
            follow_up_cost = model.decision_cost_milliunits;
            let current_overlap = model
                .dependencies
                .iter()
                .any(|dependency| evaluator.current_evidence_dependencies.contains(dependency));
            let root_overlap = model
                .dependencies
                .iter()
                .any(|dependency| root.dependencies.contains(dependency));
            follow_up_independent_current = Some(!current_overlap);
            follow_up_independent_root = Some(!root_overlap);
            if root_probability_positive {
                follow_up_probability_numerator = checked_add(
                    follow_up_probability_numerator,
                    root_probability_numerator,
                    "follow-up probability",
                )?;
                expected_follow_up_cost_numerator = checked_add(
                    expected_follow_up_cost_numerator,
                    checked_mul(
                        root_probability_numerator,
                        u128::from(model.decision_cost_milliunits),
                        "follow-up cost × root probability",
                    )?,
                    "expected follow-up cost",
                )?;
                expected_follow_up_latency_numerator = checked_add(
                    expected_follow_up_latency_numerator,
                    checked_mul(
                        root_probability_numerator,
                        u128::from(model.expected_latency_ms),
                        "follow-up latency × root probability",
                    )?,
                    "expected follow-up latency",
                )?;
                expected_follow_up_energy_numerator = checked_add(
                    expected_follow_up_energy_numerator,
                    checked_mul(
                        root_probability_numerator,
                        u128::from(model.expected_energy_mj),
                        "follow-up energy × root probability",
                    )?,
                    "expected follow-up energy",
                )?;
                if path_latency > candidate.decision_deadline_ms
                    || path_energy > candidate.energy_budget_mj
                    || !follow_up_eligible
                {
                    all_paths_feasible = false;
                }
                worst_path_latency = worst_path_latency.max(path_latency);
                worst_path_energy = worst_path_energy.max(path_energy);
            }
            for (follow_outcome, follow_likelihoods) in &model.outcome_likelihoods {
                let joint = make_leaf_joint_masses(&root_joint, Some(follow_likelihoods));
                let probability = joint.values().sum::<u128>();
                let key = leaf_key(root_outcome, Some(follow_outcome));
                let selected_action_id =
                    candidate.terminal_action_by_leaf.get(&key).ok_or_else(|| {
                        format!(
                            "{} missing terminal action for leaf {key}",
                            candidate.episode_id
                        )
                    })?;
                let selected_action = evaluator
                    .actions
                    .iter()
                    .find(|action| &action.action_id == selected_action_id)
                    .ok_or_else(|| {
                        format!(
                            "{} unknown terminal action {selected_action_id}",
                            candidate.episode_id
                        )
                    })?;
                let selected_loss = joint.iter().try_fold(0u128, |sum, (hypothesis, mass)| {
                    checked_add(
                        sum,
                        checked_mul(
                            *mass,
                            u128::from(selected_action.loss_by_hypothesis_milliunits[hypothesis]),
                            "selected leaf loss",
                        )?,
                        "selected leaf loss sum",
                    )
                })?;
                let oracle_action = optimal_action_from_joint_mass(&evaluator.actions, &joint)?;
                candidate_risk =
                    checked_add(candidate_risk, selected_loss, "candidate terminal risk")?;
                oracle_risk =
                    checked_add(oracle_risk, oracle_action.numerator, "oracle terminal risk")?;
                total_leaf_probability =
                    checked_add(total_leaf_probability, probability, "leaf probability mass")?;
                leaf_receipts.push(LeafReceipt {
                    leaf_id: key,
                    outcome_probability_q32: q32_unsigned(probability, PPM * PPM * PPM)?,
                    terminal_action_id: selected_action_id.clone(),
                    oracle_optimal_action_id: oracle_action.action_id,
                    candidate_loss_numerator_ppm_cubed: selected_loss,
                    oracle_loss_numerator_ppm_cubed: oracle_action.numerator,
                });
            }
        } else {
            let key = leaf_key(root_outcome, None);
            let selected_action_id =
                candidate.terminal_action_by_leaf.get(&key).ok_or_else(|| {
                    format!(
                        "{} missing terminal action for leaf {key}",
                        candidate.episode_id
                    )
                })?;
            let selected_action = evaluator
                .actions
                .iter()
                .find(|action| &action.action_id == selected_action_id)
                .ok_or_else(|| {
                    format!(
                        "{} unknown terminal action {selected_action_id}",
                        candidate.episode_id
                    )
                })?;
            let joint = make_leaf_joint_masses(&root_joint, None);
            let probability = joint.values().sum::<u128>();
            let selected_loss = joint.iter().try_fold(0u128, |sum, (hypothesis, mass)| {
                checked_add(
                    sum,
                    checked_mul(
                        *mass,
                        u128::from(selected_action.loss_by_hypothesis_milliunits[hypothesis]),
                        "selected stop loss",
                    )?,
                    "selected stop loss sum",
                )
            })?;
            let oracle_action = root_only_oracle;
            candidate_risk = checked_add(candidate_risk, selected_loss, "candidate terminal risk")?;
            oracle_risk =
                checked_add(oracle_risk, oracle_action.numerator, "oracle terminal risk")?;
            total_leaf_probability =
                checked_add(total_leaf_probability, probability, "leaf probability mass")?;
            leaf_receipts.push(LeafReceipt {
                leaf_id: key,
                outcome_probability_q32: q32_unsigned(probability, PPM * PPM * PPM)?,
                terminal_action_id: selected_action_id.clone(),
                oracle_optimal_action_id: oracle_action.action_id,
                candidate_loss_numerator_ppm_cubed: selected_loss,
                oracle_loss_numerator_ppm_cubed: oracle_action.numerator,
            });
        }

        paths.push(RootPathReceipt {
            root_outcome_id: root_outcome.clone(),
            root_outcome_probability_q32: root_probability_q32,
            follow_up_proposal_id: follow_up_id.clone(),
            follow_up_independent_of_current_evidence: follow_up_independent_current,
            follow_up_independent_of_root_observation: follow_up_independent_root,
            path_latency_ms: path_latency,
            path_energy_mj: path_energy,
            path_resource_feasible: path_latency <= candidate.decision_deadline_ms
                && path_energy <= candidate.energy_budget_mj
                && root_eligible
                && follow_up_eligible,
            leaves: leaf_receipts,
        });
    }

    if total_leaf_probability != PPM * PPM * PPM {
        return Err(format!(
            "{} terminal path probability mass does not sum to one",
            candidate.episode_id
        ));
    }
    if candidate.terminal_action_by_leaf.len()
        != paths.iter().map(|path| path.leaves.len()).sum::<usize>()
        || candidate
            .terminal_action_by_leaf
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>()
            != paths
                .iter()
                .flat_map(|path| path.leaves.iter().map(|leaf| leaf.leaf_id.clone()))
                .collect()
    {
        return Err(format!(
            "{} terminal action mapping has missing or extra leaf keys",
            candidate.episode_id
        ));
    }

    let denominator = PPM * PPM * PPM;
    let baseline_diff = i128::try_from(baseline_numerator).map_err(|_| "baseline risk overflow")?
        - i128::try_from(candidate_risk).map_err(|_| "candidate risk overflow")?;
    let oracle_diff = i128::try_from(baseline_numerator).map_err(|_| "baseline risk overflow")?
        - i128::try_from(oracle_risk).map_err(|_| "oracle risk overflow")?;
    let second_stage_incremental = i128::try_from(root_only_oracle_risk)
        .map_err(|_| "root-only risk overflow")?
        - i128::try_from(oracle_risk).map_err(|_| "oracle risk overflow")?;
    let terminal_regret = i128::try_from(candidate_risk).map_err(|_| "candidate risk overflow")?
        - i128::try_from(oracle_risk).map_err(|_| "oracle risk overflow")?;
    if second_stage_incremental < 0 || terminal_regret < 0 {
        return Err(format!(
            "{} oracle risk monotonicity violated",
            candidate.episode_id
        ));
    }

    let root_cost_q32 = u64::try_from(u128::from(root.decision_cost_milliunits) * Q32)
        .map_err(|_| "root decision cost Q32 overflow")?;
    let expected_follow_up_cost_q32 = q32_unsigned(expected_follow_up_cost_numerator, PPM * PPM)?;
    let total_cost_q32 = root_cost_q32
        .checked_add(expected_follow_up_cost_q32)
        .ok_or_else(|| "total expected decision cost overflow".to_string())?;
    let gross_q32 = q32_signed(baseline_diff, denominator as i128)?;
    let oracle_gross_q32 = q32_signed(oracle_diff, denominator as i128)?;
    let second_stage_q32 = q32_unsigned(second_stage_incremental as u128, denominator)?;
    let terminal_regret_q32 = q32_unsigned(terminal_regret as u128, denominator)?;
    let net_q32 = gross_q32
        .checked_sub(i64::try_from(total_cost_q32).map_err(|_| "cost exceeds signed Q32")?)
        .ok_or_else(|| "net EVSI overflow".to_string())?;

    let root_cost_denominator = PPM * PPM;
    let expected_follow_up_count_q32 =
        q32_unsigned(follow_up_probability_numerator, root_cost_denominator)?;
    let expected_latency_follow_up =
        round_ratio(expected_follow_up_latency_numerator, root_cost_denominator)?;
    let expected_energy_follow_up =
        round_ratio(expected_follow_up_energy_numerator, root_cost_denominator)?;
    let expected_latency = root.expected_latency_ms as u128 + expected_latency_follow_up;
    let expected_energy = root.expected_energy_mj as u128 + expected_energy_follow_up;

    Ok(PolicyReceipt {
        episode_id: candidate.episode_id.clone(),
        independent_unit: evaluator.independent_unit.clone(),
        root_proposal_id: candidate.root_proposal_id.clone(),
        baseline_optimal_action_id: baseline.action_id,
        baseline_bayes_risk_numerator_ppm_cubed: baseline_numerator,
        candidate_expected_terminal_risk_numerator_ppm_cubed: candidate_risk,
        oracle_terminal_risk_numerator_ppm_cubed: oracle_risk,
        root_only_oracle_risk_numerator_ppm_cubed: root_only_oracle_risk,
        sequential_gross_evsi_q32_milliunits: gross_q32,
        oracle_sequential_gross_evsi_q32_milliunits: oracle_gross_q32,
        second_stage_incremental_oracle_value_q32_milliunits: second_stage_q32,
        terminal_action_regret_q32_milliunits: terminal_regret_q32,
        root_decision_cost_q32_milliunits: root_cost_q32,
        expected_follow_up_decision_cost_q32_milliunits: expected_follow_up_cost_q32,
        total_expected_decision_cost_q32_milliunits: total_cost_q32,
        sequential_net_evsi_q32_milliunits: net_q32,
        expected_follow_up_count_q32,
        expected_latency_ms: u64::try_from(expected_latency)
            .map_err(|_| "expected latency overflow")?,
        worst_path_latency_ms: worst_path_latency,
        expected_energy_mj: u64::try_from(expected_energy)
            .map_err(|_| "expected energy overflow")?,
        worst_path_energy_mj: worst_path_energy,
        resource_feasible_on_all_positive_probability_paths: all_paths_feasible,
        independent_root_from_current_evidence: !root
            .dependencies
            .iter()
            .any(|dependency| evaluator.current_evidence_dependencies.contains(dependency)),
        paths,
    })
}

fn evaluate(candidate: CandidateFile, evaluator: EvaluatorFile) -> Result<Report, String> {
    if candidate.schema_version != 1
        || evaluator.schema_version != 1
        || candidate.benchmark_id != evaluator.benchmark_id
    {
        return Err("schema or benchmark identity mismatch".into());
    }
    if !nonempty(&candidate.candidate_id)
        || !nonempty(&candidate.candidate_run_id)
        || !nonempty(&evaluator.rights_record_id)
        || candidate.episodes.is_empty()
        || candidate.episodes.len() != evaluator.episodes.len()
    {
        return Err("candidate/evaluator file identity or episode count invalid".into());
    }
    let candidate_ids: BTreeSet<&str> = candidate
        .episodes
        .iter()
        .map(|row| row.episode_id.as_str())
        .collect();
    let evaluator_ids: BTreeSet<&str> = evaluator
        .episodes
        .iter()
        .map(|row| row.episode_id.as_str())
        .collect();
    if candidate_ids.len() != candidate.episodes.len()
        || evaluator_ids.len() != evaluator.episodes.len()
        || candidate_ids != evaluator_ids
    {
        return Err("candidate/evaluator episode IDs differ or duplicate".into());
    }
    let evaluator_by_id: BTreeMap<&str, &EvaluatorEpisode> = evaluator
        .episodes
        .iter()
        .map(|row| (row.episode_id.as_str(), row))
        .collect();
    let mut receipts = Vec::with_capacity(candidate.episodes.len());
    for row in &candidate.episodes {
        let hidden = evaluator_by_id
            .get(row.episode_id.as_str())
            .ok_or_else(|| format!("missing evaluator episode {}", row.episode_id))?;
        receipts.push(evaluate_episode(row, hidden)?);
    }
    Ok(Report {
        schema_version: 1,
        benchmark_id: candidate.benchmark_id,
        candidate_id: candidate.candidate_id,
        candidate_run_id: candidate.candidate_run_id,
        probability_scale: "PPM; priors and each conditional outcome likelihood vector sum to 1,000,000".into(),
        loss_scale: "milli-loss units for action losses and observation costs".into(),
        independent_unit: "evaluator-owned target/session/trajectory/sensor_rig; frames are not independent".into(),
        episodes: receipts.len(),
        policy_receipts: receipts,
        claim_boundary: "offline two-stage policy evaluator; values are conditional on hidden priors, losses and conditional likelihoods; no runtime sensor command or maneuver authority".into(),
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
            println!("space-sequential-evsi-bench --candidate FILE --evaluator FILE");
            return;
        }
        let value = args
            .next()
            .unwrap_or_else(|| fail(&format!("missing value for {flag}")));
        match flag.as_str() {
            "--candidate" => candidate = Some(value),
            "--evaluator" => evaluator = Some(value),
            _ => fail(&format!("unknown argument {flag}")),
        }
    }
    let candidate: CandidateFile =
        read_json(&candidate.unwrap_or_else(|| fail("missing --candidate")))
            .unwrap_or_else(|error| fail(&error));
    let evaluator: EvaluatorFile =
        read_json(&evaluator.unwrap_or_else(|| fail("missing --evaluator")))
            .unwrap_or_else(|error| fail(&error));
    let report = evaluate(candidate, evaluator).unwrap_or_else(|error| fail(&error));
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_else(|error| fail(&error))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(
        id: &str,
        deps: &[&str],
        latency: u64,
        energy: u64,
        cost: u64,
        outcomes: &[(&str, &[(&str, u32)])],
    ) -> ObservationModel {
        ObservationModel {
            proposal_id: id.into(),
            observation_model_id: format!("model-{id}"),
            observation_model_sha256: "a".repeat(64),
            dependencies: deps.iter().map(|value| (*value).into()).collect(),
            expected_latency_ms: latency,
            expected_energy_mj: energy,
            decision_cost_milliunits: cost,
            outcome_likelihoods: outcomes
                .iter()
                .map(|(outcome, rows)| {
                    (
                        (*outcome).into(),
                        rows.iter()
                            .map(|(hypothesis, probability)| ((*hypothesis).into(), *probability))
                            .collect(),
                    )
                })
                .collect(),
        }
    }

    fn actions() -> Vec<DecisionAction> {
        vec![
            DecisionAction {
                action_id: "CONTINUE".into(),
                loss_by_hypothesis_milliunits: BTreeMap::from([
                    ("nominal".into(), 0),
                    ("fault".into(), 1000),
                ]),
            },
            DecisionAction {
                action_id: "HOLD".into(),
                loss_by_hypothesis_milliunits: BTreeMap::from([
                    ("nominal".into(), 100),
                    ("fault".into(), 0),
                ]),
            },
        ]
    }

    fn candidate(deadline: u64, followup_deps: &[&str]) -> CandidateEpisode {
        let root = model(
            "root-camera",
            &["camera", "clock-main"],
            10,
            2,
            1,
            &[
                ("clear", &[("nominal", 900_000), ("fault", 200_000)]),
                ("uncertain", &[("nominal", 100_000), ("fault", 800_000)]),
            ],
        );
        let follow = model(
            "independent-range",
            followup_deps,
            20,
            5,
            2,
            &[
                ("range-fault", &[("nominal", 10_000), ("fault", 950_000)]),
                ("range-clear", &[("nominal", 990_000), ("fault", 50_000)]),
            ],
        );
        CandidateEpisode {
            episode_id: "episode-1".into(),
            evidence_cut_sha256: "b".repeat(64),
            operating_scope_id: "scope-r1".into(),
            capability_profile_id: "capability-r1".into(),
            capabilities: vec!["camera".into(), "independent-range".into()],
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            decision_deadline_ms: deadline,
            energy_budget_mj: 20,
            root_proposal_id: "root-camera".into(),
            follow_up_by_root_outcome: BTreeMap::from([
                ("clear".into(), None),
                ("uncertain".into(), Some("independent-range".into())),
            ]),
            terminal_action_by_leaf: BTreeMap::from([
                ("clear::STOP".into(), "CONTINUE".into()),
                ("uncertain::range-fault".into(), "HOLD".into()),
                ("uncertain::range-clear".into(), "CONTINUE".into()),
            ]),
            proposals: vec![
                ProposalRequest {
                    proposal_id: root.proposal_id.clone(),
                    required_capability: "camera".into(),
                    operating_scope_id: "scope-r1".into(),
                    observation_model_id: root.observation_model_id.clone(),
                    observation_model_sha256: root.observation_model_sha256.clone(),
                    dependencies: root.dependencies.clone(),
                    advisory_only: true,
                    actuation_authority: false,
                },
                ProposalRequest {
                    proposal_id: follow.proposal_id.clone(),
                    required_capability: "independent-range".into(),
                    operating_scope_id: "scope-r1".into(),
                    observation_model_id: follow.observation_model_id.clone(),
                    observation_model_sha256: follow.observation_model_sha256.clone(),
                    dependencies: follow.dependencies.clone(),
                    advisory_only: true,
                    actuation_authority: false,
                },
            ],
        }
    }

    fn evaluator() -> EvaluatorEpisode {
        EvaluatorEpisode {
            episode_id: "episode-1".into(),
            independent_unit: IndependentUnit {
                target_id: "target-01".into(),
                session_id: "session-01".into(),
                trajectory_id: "trajectory-01".into(),
                sensor_rig_id: "camera-rig-01".into(),
            },
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            hypotheses: vec![
                Hypothesis {
                    hypothesis_id: "nominal".into(),
                    prior_probability_ppm: 900_000,
                },
                Hypothesis {
                    hypothesis_id: "fault".into(),
                    prior_probability_ppm: 100_000,
                },
            ],
            actions: actions(),
            root_models: vec![model(
                "root-camera",
                &["camera", "clock-main"],
                10,
                2,
                1,
                &[
                    ("clear", &[("nominal", 900_000), ("fault", 200_000)]),
                    ("uncertain", &[("nominal", 100_000), ("fault", 800_000)]),
                ],
            )],
            follow_up_models_by_root_outcome: BTreeMap::from([
                ("clear".into(), Vec::new()),
                (
                    "uncertain".into(),
                    vec![model(
                        "independent-range",
                        &["range-head", "independent-clock"],
                        20,
                        5,
                        2,
                        &[
                            ("range-fault", &[("nominal", 10_000), ("fault", 950_000)]),
                            ("range-clear", &[("nominal", 990_000), ("fault", 50_000)]),
                        ],
                    )],
                ),
            ]),
        }
    }

    #[test]
    fn conditional_followup_is_used_only_after_uncertain_root_outcome() {
        let receipt = evaluate_episode(
            &candidate(100, &["range-head", "independent-clock"]),
            &evaluator(),
        )
        .unwrap();
        assert!(receipt.sequential_gross_evsi_q32_milliunits > 0);
        assert!(receipt.second_stage_incremental_oracle_value_q32_milliunits > 0);
        assert_eq!(receipt.paths[0].root_outcome_id, "clear");
        assert_eq!(receipt.paths[0].follow_up_proposal_id, None);
        assert_eq!(receipt.paths[1].root_outcome_id, "uncertain");
        assert_eq!(
            receipt.paths[1].follow_up_proposal_id.as_deref(),
            Some("independent-range")
        );
        assert!(receipt.expected_follow_up_count_q32 > 0);
        assert!(receipt.expected_follow_up_count_q32 < Q32 as u64);
        assert!(receipt.resource_feasible_on_all_positive_probability_paths);
    }

    #[test]
    fn root_only_policy_stops_after_both_root_outcomes() {
        let mut policy = candidate(100, &["range-head", "independent-clock"]);
        policy.follow_up_by_root_outcome =
            BTreeMap::from([("clear".into(), None), ("uncertain".into(), None)]);
        policy.terminal_action_by_leaf = BTreeMap::from([
            ("clear::STOP".into(), "CONTINUE".into()),
            ("uncertain::STOP".into(), "HOLD".into()),
        ]);
        policy.proposals.pop();
        let receipt = evaluate_episode(&policy, &evaluator()).unwrap();
        assert_eq!(receipt.expected_follow_up_count_q32, 0);
        assert_eq!(
            receipt.second_stage_incremental_oracle_value_q32_milliunits,
            0
        );
        assert!(receipt.resource_feasible_on_all_positive_probability_paths);
    }

    #[test]
    fn energy_budget_is_checked_on_the_followup_path() {
        let mut policy = candidate(100, &["range-head", "independent-clock"]);
        policy.energy_budget_mj = 6;
        let receipt = evaluate_episode(&policy, &evaluator()).unwrap();
        assert!(!receipt.resource_feasible_on_all_positive_probability_paths);
        assert_eq!(receipt.worst_path_energy_mj, 7);
    }

    #[test]
    fn rejects_followup_model_digest_mismatch() {
        let mut policy = candidate(100, &["range-head", "independent-clock"]);
        policy.proposals[1].observation_model_sha256 = "c".repeat(64);
        assert!(evaluate_episode(&policy, &evaluator()).is_err());
    }

    #[test]
    fn second_stage_deadline_violation_on_one_path_is_reported_infeasible() {
        let receipt = evaluate_episode(
            &candidate(25, &["range-head", "independent-clock"]),
            &evaluator(),
        )
        .unwrap();
        assert!(!receipt.resource_feasible_on_all_positive_probability_paths);
        assert_eq!(receipt.worst_path_latency_ms, 30);
    }

    #[test]
    fn followup_sharing_root_dependencies_is_not_independent() {
        let mut evaluator_truth = evaluator();
        let follow_up = evaluator_truth
            .follow_up_models_by_root_outcome
            .get_mut("uncertain")
            .and_then(|models| models.first_mut())
            .unwrap();
        follow_up.dependencies = vec![
            "camera".into(),
            "clock-main".into(),
            "range-head".into(),
        ];

        let receipt = evaluate_episode(
            &candidate(100, &["camera", "clock-main", "range-head"]),
            &evaluator_truth,
        )
        .unwrap();
        let uncertain = receipt
            .paths
            .iter()
            .find(|path| path.root_outcome_id == "uncertain")
            .unwrap();
        assert_eq!(
            uncertain.follow_up_independent_of_root_observation,
            Some(false)
        );
        assert_eq!(
            uncertain.follow_up_independent_of_current_evidence,
            Some(false)
        );
    }

    #[test]
    fn reports_terminal_action_regret_against_leafwise_oracle() {
        let mut policy = candidate(100, &["range-head", "independent-clock"]);
        policy
            .terminal_action_by_leaf
            .insert("uncertain::range-fault".into(), "CONTINUE".into());
        let receipt = evaluate_episode(&policy, &evaluator()).unwrap();
        assert!(receipt.terminal_action_regret_q32_milliunits > 0);
        assert!(
            receipt.oracle_terminal_risk_numerator_ppm_cubed
                < receipt.candidate_expected_terminal_risk_numerator_ppm_cubed
        );
    }

    #[test]
    fn rejects_missing_or_extra_terminal_path_action() {
        let mut policy = candidate(100, &["range-head", "independent-clock"]);
        policy
            .terminal_action_by_leaf
            .remove("uncertain::range-fault");
        assert!(evaluate_episode(&policy, &evaluator()).is_err());
    }

    #[test]
    fn rejects_incomplete_root_outcome_followup_map() {
        let mut policy = candidate(100, &["range-head", "independent-clock"]);
        policy.follow_up_by_root_outcome.remove("clear");
        assert!(evaluate_episode(&policy, &evaluator()).is_err());
    }

    #[test]
    fn rejects_dependency_mismatch_against_evaluator_truth() {
        let mut policy = candidate(100, &["range-head", "independent-clock"]);
        policy.proposals[1].dependencies.push("clock-main".into());
        assert!(evaluate_episode(&policy, &evaluator()).is_err());
    }
}
