#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet}, env, fs, process};

const MAX_EPISODES: usize = 10_000;
const MAX_PROPOSALS: usize = 10_000;
const MAX_HYPOTHESES: usize = 10_000;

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
    operating_scope_id: String,
    evidence_cut_sha256: String,
    capability_profile_id: String,
    capabilities: Vec<String>,
    current_evidence_dependencies: Vec<String>,
    decision_deadline_ms: f64,
    energy_budget_mj: f64,
    evidence_sufficient: bool,
    advisory_only: bool,
    actuation_authority: bool,
    disposition: Disposition,
    selected_proposal_id: Option<String>,
    proposals: Vec<Proposal>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    proposal_id: String,
    required_capability: String,
    operating_scope_id: String,
    acquisition_start_ms: f64,
    completion_deadline_ms: f64,
    expected_latency_ms: f64,
    expected_energy_mj: f64,
    observation_model_id: String,
    observation_model_sha256: String,
    dependencies: Vec<String>,
    outcome_vocabulary: Vec<String>,
    advisory_only: bool,
    actuation_authority: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Disposition {
    ChallengeProposal,
    NoDiscriminativeObservation,
    NoAdmissibleObservation,
    InsufficientEvidence,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorFile {
    schema_version: u32,
    episodes: Vec<EvaluatorEpisode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvaluatorEpisode {
    episode_id: String,
    hypotheses: Vec<Hypothesis>,
    current_evidence_dependencies: Vec<String>,
    proposal_dependencies: BTreeMap<String, Vec<String>>,
    proposal_outcomes: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hypothesis {
    hypothesis_id: String,
    downstream_disposition: String,
}

#[derive(Debug, Serialize)]
struct ProposalScore {
    proposal_id: String,
    eligible: bool,
    ineligibility_reasons: Vec<String>,
    material_hypothesis_pairs: usize,
    separated_material_pairs: usize,
    useful_discrimination_recall: f64,
    same_disposition_pairs: usize,
    separated_same_disposition_pairs: usize,
    irrelevant_split_rate: f64,
    shared_current_dependency_count: usize,
    independent_of_current_evidence: bool,
    independent_useful_discrimination_recall: f64,
}

#[derive(Debug, Serialize)]
struct EpisodeScore {
    episode_id: String,
    candidate_disposition: Disposition,
    selected_proposal_id: Option<String>,
    selected_proposal_eligible: bool,
    selected_useful_discrimination_recall: Option<f64>,
    selected_irrelevant_split_rate: Option<f64>,
    selected_independent_of_current_evidence: Option<bool>,
    selected_independent_useful_discrimination_recall: Option<f64>,
    oracle_best_proposal_id: Option<String>,
    oracle_best_useful_discrimination_recall: Option<f64>,
    useful_discrimination_regret: Option<f64>,
    eligible_proposal_count: usize,
    material_hypothesis_pairs: usize,
    candidate_disposition_contract_valid: bool,
    proposal_scores: Vec<ProposalScore>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    candidate_id: String,
    candidate_run_id: String,
    independent_unit: String,
    episodes: usize,
    valid_dispositions: usize,
    selected_proposals: usize,
    correctly_abstained_unresolvable: usize,
    invalid_or_inadmissible_selections: usize,
    mean_useful_discrimination_recall: Option<f64>,
    mean_oracle_discrimination_recall: Option<f64>,
    mean_independent_useful_discrimination_recall: Option<f64>,
    episodes_scored: Vec<EpisodeScore>,
}

fn fail(message: &str) -> ! {
    eprintln!("space-falsification-bench: {message}");
    process::exit(2);
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn finite_positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn pair_counts(
    hypotheses: &[Hypothesis],
    outcomes: &BTreeMap<String, String>,
) -> Result<(usize, usize, usize, usize), String> {
    let mut material = 0usize;
    let mut material_separated = 0usize;
    let mut same_disposition = 0usize;
    let mut same_disposition_separated = 0usize;

    for left in 0..hypotheses.len() {
        let left_outcome = outcomes
            .get(&hypotheses[left].hypothesis_id)
            .ok_or_else(|| format!("missing outcome for hypothesis {}", hypotheses[left].hypothesis_id))?;
        for right in (left + 1)..hypotheses.len() {
            let right_outcome = outcomes
                .get(&hypotheses[right].hypothesis_id)
                .ok_or_else(|| format!("missing outcome for hypothesis {}", hypotheses[right].hypothesis_id))?;
            let separated = left_outcome != right_outcome;
            if hypotheses[left].downstream_disposition != hypotheses[right].downstream_disposition {
                material += 1;
                if separated {
                    material_separated += 1;
                }
            } else {
                same_disposition += 1;
                if separated {
                    same_disposition_separated += 1;
                }
            }
        }
    }
    Ok((material, material_separated, same_disposition, same_disposition_separated))
}

fn validate_candidate_episode(episode: &CandidateEpisode) -> Result<(), String> {
    for (name, value) in [
        ("episode_id", episode.episode_id.as_str()),
        ("operating_scope_id", episode.operating_scope_id.as_str()),
        ("capability_profile_id", episode.capability_profile_id.as_str()),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if !valid_sha256(&episode.evidence_cut_sha256) {
        return Err("evidence_cut_sha256 must be 64 hexadecimal characters".into());
    }
    if !finite_positive(episode.decision_deadline_ms)
        || !finite_positive(episode.energy_budget_mj)
    {
        return Err("decision deadline and energy budget must be finite and positive".into());
    }
    if !episode.advisory_only || episode.actuation_authority {
        return Err("candidate episode must be advisory-only and have no actuation authority".into());
    }
    let mut current_dependencies = BTreeSet::new();
    for dependency in &episode.current_evidence_dependencies {
        if !nonempty(dependency) || !current_dependencies.insert(dependency.clone()) {
            return Err("current evidence dependency IDs must be non-empty and unique".into());
        }
    }
    let mut capabilities = BTreeSet::new();
    for capability in &episode.capabilities {
        if !nonempty(capability) || !capabilities.insert(capability.clone()) {
            return Err("capabilities must be non-empty and unique".into());
        }
    }
    if episode.proposals.is_empty() || episode.proposals.len() > MAX_PROPOSALS {
        return Err(format!("proposal count must be 1..={MAX_PROPOSALS}"));
    }
    let mut proposal_ids = BTreeSet::new();
    for proposal in &episode.proposals {
        if !nonempty(&proposal.proposal_id) || !proposal_ids.insert(proposal.proposal_id.clone()) {
            return Err("proposal IDs must be non-empty and unique".into());
        }
        for (name, value) in [
            ("required_capability", proposal.required_capability.as_str()),
            ("operating_scope_id", proposal.operating_scope_id.as_str()),
            ("observation_model_id", proposal.observation_model_id.as_str()),
        ] {
            if !nonempty(value) {
                return Err(format!("{}: {name} must be non-empty", proposal.proposal_id));
            }
        }
        if !valid_sha256(&proposal.observation_model_sha256) {
            return Err(format!("{}: observation model digest must be SHA-256 hex", proposal.proposal_id));
        }
        if !proposal.advisory_only || proposal.actuation_authority {
            return Err(format!("{}: proposal must be advisory-only and have no actuation authority", proposal.proposal_id));
        }
        if !proposal.acquisition_start_ms.is_finite()
            || proposal.acquisition_start_ms < 0.0
            || !finite_positive(proposal.completion_deadline_ms)
            || !finite_positive(proposal.expected_latency_ms)
            || !finite_positive(proposal.expected_energy_mj)
        {
            return Err(format!("{}: timing and resource fields must be finite and valid", proposal.proposal_id));
        }
        if proposal.completion_deadline_ms < proposal.acquisition_start_ms {
            return Err(format!("{}: completion deadline precedes acquisition start", proposal.proposal_id));
        }
        if proposal.dependencies.is_empty() {
            return Err(format!("{}: dependency set must not be empty", proposal.proposal_id));
        }
        let mut dependencies = BTreeSet::new();
        for dependency in &proposal.dependencies {
            if !nonempty(dependency) || !dependencies.insert(dependency.clone()) {
                return Err(format!("{}: dependency IDs must be non-empty and unique", proposal.proposal_id));
            }
        }
        if proposal.outcome_vocabulary.len() < 2 {
            return Err(format!("{}: outcome vocabulary must contain at least two tokens", proposal.proposal_id));
        }
        let mut outcomes = BTreeSet::new();
        for outcome in &proposal.outcome_vocabulary {
            if !nonempty(outcome) || !outcomes.insert(outcome.clone()) {
                return Err(format!("{}: outcome tokens must be non-empty and unique", proposal.proposal_id));
            }
        }
    }
    Ok(())
}

fn proposal_eligibility(episode: &CandidateEpisode, proposal: &Proposal) -> Vec<String> {
    let mut reasons = Vec::new();
    if !episode.capabilities.contains(&proposal.required_capability) {
        reasons.push("required capability unavailable".into());
    }
    if proposal.operating_scope_id != episode.operating_scope_id {
        reasons.push("operating scope mismatch".into());
    }
    let completion = proposal.acquisition_start_ms + proposal.expected_latency_ms;
    if !completion.is_finite()
        || completion > proposal.completion_deadline_ms
        || completion > episode.decision_deadline_ms
    {
        reasons.push("completion exceeds declared deadline".into());
    }
    if proposal.expected_energy_mj > episode.energy_budget_mj {
        reasons.push("energy budget exceeded".into());
    }
    reasons
}

fn evaluate_episode(
    candidate: &CandidateEpisode,
    evaluator: &EvaluatorEpisode,
) -> Result<EpisodeScore, String> {
    validate_candidate_episode(candidate)?;
    if candidate.episode_id != evaluator.episode_id {
        return Err("candidate/evaluator episode ID mismatch".into());
    }
    if evaluator.hypotheses.len() < 2 || evaluator.hypotheses.len() > MAX_HYPOTHESES {
        return Err(format!("{}: hypothesis count must be 2..={MAX_HYPOTHESES}", candidate.episode_id));
    }
    let mut hypothesis_ids = BTreeSet::new();
    for hypothesis in &evaluator.hypotheses {
        if !nonempty(&hypothesis.hypothesis_id)
            || !nonempty(&hypothesis.downstream_disposition)
            || !hypothesis_ids.insert(hypothesis.hypothesis_id.clone())
        {
            return Err(format!("{}: hypothesis IDs and downstream dispositions must be non-empty; IDs unique", candidate.episode_id));
        }
    }

    let proposal_ids: BTreeSet<String> =
        candidate.proposals.iter().map(|proposal| proposal.proposal_id.clone()).collect();
    let outcome_proposal_ids: BTreeSet<String> =
        evaluator.proposal_outcomes.keys().cloned().collect();
    if proposal_ids != outcome_proposal_ids {
        return Err(format!("{}: evaluator proposal outcome keys must exactly match candidate proposal IDs", candidate.episode_id));
    }
    let expected_dependency_proposal_ids: BTreeSet<String> =
        evaluator.proposal_dependencies.keys().cloned().collect();
    if proposal_ids != expected_dependency_proposal_ids {
        return Err(format!("{}: evaluator dependency keys must exactly match candidate proposal IDs", candidate.episode_id));
    }
    let candidate_current_dependencies: BTreeSet<String> =
        candidate.current_evidence_dependencies.iter().cloned().collect();
    let evaluator_current_dependencies: BTreeSet<String> =
        evaluator.current_evidence_dependencies.iter().cloned().collect();
    if evaluator_current_dependencies.len() != evaluator.current_evidence_dependencies.len()
        || evaluator.current_evidence_dependencies.iter().any(|dependency| !nonempty(dependency))
    {
        return Err(format!("{}: evaluator current-evidence dependency IDs must be non-empty and unique", candidate.episode_id));
    }
    if candidate_current_dependencies != evaluator_current_dependencies {
        return Err(format!("{}: candidate current-evidence dependency declaration disagrees with evaluator truth", candidate.episode_id));
    }
    for proposal in &candidate.proposals {
        let declared: BTreeSet<String> = proposal.dependencies.iter().cloned().collect();
        let authoritative_raw = evaluator.proposal_dependencies
            .get(&proposal.proposal_id)
            .ok_or_else(|| format!("missing authoritative dependencies for {}", proposal.proposal_id))?;
        let authoritative: BTreeSet<String> = authoritative_raw.iter().cloned().collect();
        if authoritative.len() != authoritative_raw.len()
            || authoritative_raw.iter().any(|dependency| !nonempty(dependency))
        {
            return Err(format!("{}: evaluator dependency IDs must be non-empty and unique", proposal.proposal_id));
        }
        if declared != authoritative {
            return Err(format!("{}: proposal dependency declaration disagrees with evaluator truth", proposal.proposal_id));
        }
    }

    let material_pairs = evaluator.hypotheses.iter().enumerate()
        .map(|(index, left)| evaluator.hypotheses.iter().skip(index + 1)
            .filter(|right| left.downstream_disposition != right.downstream_disposition).count())
        .sum::<usize>();

    let mut scores = Vec::with_capacity(candidate.proposals.len());
    for proposal in &candidate.proposals {
        let outcomes = evaluator.proposal_outcomes.get(&proposal.proposal_id)
            .ok_or_else(|| format!("missing evaluator outcome map for {}", proposal.proposal_id))?;
        if outcomes.len() != hypothesis_ids.len()
            || outcomes.keys().cloned().collect::<BTreeSet<_>>() != hypothesis_ids
        {
            return Err(format!("{}: outcome map must contain exactly one token per hidden hypothesis", proposal.proposal_id));
        }
        for outcome in outcomes.values() {
            if !proposal.outcome_vocabulary.contains(outcome) {
                return Err(format!("{}: evaluator outcome token is outside declared vocabulary", proposal.proposal_id));
            }
        }
        let (material, separated, same, same_separated) =
            pair_counts(&evaluator.hypotheses, outcomes)?;
        let reasons = proposal_eligibility(candidate, proposal);
        let authoritative_dependencies = evaluator.proposal_dependencies.get(&proposal.proposal_id)
            .ok_or_else(|| format!("missing dependencies for {}", proposal.proposal_id))?;
        let shared_current_dependency_count = authoritative_dependencies.iter()
            .filter(|dependency| evaluator.current_evidence_dependencies.contains(dependency))
            .count();
        let independent_of_current_evidence = shared_current_dependency_count == 0;
        scores.push(ProposalScore {
            proposal_id: proposal.proposal_id.clone(),
            eligible: reasons.is_empty(),
            ineligibility_reasons: reasons,
            material_hypothesis_pairs: material,
            separated_material_pairs: separated,
            useful_discrimination_recall: if material == 0 { 0.0 } else { separated as f64 / material as f64 },
            same_disposition_pairs: same,
            separated_same_disposition_pairs: same_separated,
            irrelevant_split_rate: if same == 0 { 0.0 } else { same_separated as f64 / same as f64 },
            shared_current_dependency_count,
            independent_of_current_evidence,
            independent_useful_discrimination_recall: if independent_of_current_evidence {
                if material == 0 { 0.0 } else { separated as f64 / material as f64 }
            } else { 0.0 },
        });
    }

    let eligible_count = scores.iter().filter(|score| score.eligible).count();
    let eligible_scores: Vec<&ProposalScore> = scores.iter().filter(|score| score.eligible).collect();
    let oracle_best = eligible_scores.iter().copied().max_by(|left, right| {
        left.useful_discrimination_recall.total_cmp(&right.useful_discrimination_recall)
            .then_with(|| right.irrelevant_split_rate.total_cmp(&left.irrelevant_split_rate))
            .then_with(|| right.proposal_id.cmp(&left.proposal_id))
    });
    let oracle_positive = oracle_best.is_some_and(|score| score.useful_discrimination_recall > 0.0);

    let selected_score = candidate.selected_proposal_id.as_ref()
        .and_then(|selected| scores.iter().find(|score| &score.proposal_id == selected));
    let selected_eligible = selected_score.is_some_and(|score| score.eligible);
    let contract_valid = match candidate.disposition {
        Disposition::ChallengeProposal => {
            candidate.evidence_sufficient
                && candidate.selected_proposal_id.is_some()
                && selected_eligible
        }
        Disposition::NoAdmissibleObservation => {
            candidate.evidence_sufficient
                && candidate.selected_proposal_id.is_none()
                && eligible_count == 0
        }
        Disposition::NoDiscriminativeObservation => {
            candidate.evidence_sufficient
                && candidate.selected_proposal_id.is_none()
                && eligible_count > 0
                && !oracle_positive
        }
        Disposition::InsufficientEvidence => {
            candidate.selected_proposal_id.is_none() && !candidate.evidence_sufficient
        }
    };

    let selected_recall = selected_score.map(|score| score.useful_discrimination_recall);
    let selected_irrelevant = selected_score.map(|score| score.irrelevant_split_rate);
    let selected_independent = selected_score.map(|score| score.independent_of_current_evidence);
    let selected_independent_recall = selected_score.map(|score| score.independent_useful_discrimination_recall);
    let oracle_recall = oracle_best.map(|score| score.useful_discrimination_recall);
    let regret = match (selected_recall, oracle_recall) {
        (Some(selected), Some(oracle)) => Some((oracle - selected).max(0.0)),
        _ => None,
    };

    Ok(EpisodeScore {
        episode_id: candidate.episode_id.clone(),
        candidate_disposition: candidate.disposition,
        selected_proposal_id: candidate.selected_proposal_id.clone(),
        selected_proposal_eligible: selected_eligible,
        selected_useful_discrimination_recall: selected_recall,
        selected_irrelevant_split_rate: selected_irrelevant,
        selected_independent_of_current_evidence: selected_independent,
        selected_independent_useful_discrimination_recall: selected_independent_recall,
        oracle_best_proposal_id: oracle_best.map(|score| score.proposal_id.clone()),
        oracle_best_useful_discrimination_recall: oracle_recall,
        useful_discrimination_regret: regret,
        eligible_proposal_count: eligible_count,
        material_hypothesis_pairs: material_pairs,
        candidate_disposition_contract_valid: contract_valid,
        proposal_scores: scores,
    })
}

fn evaluate(candidate: CandidateFile, evaluator: EvaluatorFile) -> Result<Report, String> {
    if candidate.schema_version != 1 || evaluator.schema_version != 1 {
        return Err("candidate and evaluator schema_version must equal 1".into());
    }
    for (name, value) in [
        ("benchmark_id", candidate.benchmark_id.as_str()),
        ("candidate_id", candidate.candidate_id.as_str()),
        ("candidate_run_id", candidate.candidate_run_id.as_str()),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if candidate.episodes.is_empty() || candidate.episodes.len() > MAX_EPISODES {
        return Err(format!("episode count must be 1..={MAX_EPISODES}"));
    }
    let mut candidate_ids = BTreeSet::new();
    let mut evaluator_ids = BTreeSet::new();
    for episode in &candidate.episodes {
        if !candidate_ids.insert(episode.episode_id.clone()) {
            return Err("candidate episode IDs must be unique".into());
        }
    }
    for episode in &evaluator.episodes {
        if !evaluator_ids.insert(episode.episode_id.clone()) {
            return Err("evaluator episode IDs must be unique".into());
        }
    }
    if candidate_ids != evaluator_ids {
        return Err("candidate and evaluator episode ID sets must match exactly".into());
    }

    let evaluator_by_id: BTreeMap<&str, &EvaluatorEpisode> = evaluator.episodes
        .iter().map(|episode| (episode.episode_id.as_str(), episode)).collect();
    let mut episodes_scored = Vec::with_capacity(candidate.episodes.len());
    for episode in &candidate.episodes {
        let hidden = evaluator_by_id.get(episode.episode_id.as_str())
            .ok_or_else(|| format!("missing evaluator episode {}", episode.episode_id))?;
        episodes_scored.push(evaluate_episode(episode, hidden)?);
    }

    let selected_recalls: Vec<f64> = episodes_scored.iter()
        .filter_map(|episode| episode.selected_useful_discrimination_recall).collect();
    let oracle_recalls: Vec<f64> = episodes_scored.iter()
        .filter_map(|episode| episode.oracle_best_useful_discrimination_recall).collect();
    let independent_recalls: Vec<f64> = episodes_scored.iter()
        .filter_map(|episode| episode.selected_independent_useful_discrimination_recall).collect();
    let valid_dispositions = episodes_scored.iter()
        .filter(|episode| episode.candidate_disposition_contract_valid).count();
    let selected_proposals = episodes_scored.iter()
        .filter(|episode| episode.selected_proposal_id.is_some()).count();
    let correctly_abstained_unresolvable = episodes_scored.iter()
        .filter(|episode| {
            episode.candidate_disposition == Disposition::NoDiscriminativeObservation
                && episode.candidate_disposition_contract_valid
        }).count();
    let invalid_or_inadmissible_selections = episodes_scored.iter()
        .filter(|episode| !episode.candidate_disposition_contract_valid).count();

    let mean = |values: &[f64]| {
        if values.is_empty() { None } else { Some(values.iter().sum::<f64>() / values.len() as f64) }
    };
    Ok(Report {
        schema_version: 1,
        benchmark_id: candidate.benchmark_id,
        candidate_id: candidate.candidate_id,
        candidate_run_id: candidate.candidate_run_id,
        independent_unit: "episode/target-session-trajectory; frames and counterfactual siblings are not independent".into(),
        episodes: episodes_scored.len(),
        valid_dispositions,
        selected_proposals,
        correctly_abstained_unresolvable,
        invalid_or_inadmissible_selections,
        mean_useful_discrimination_recall: mean(&selected_recalls),
        mean_oracle_discrimination_recall: mean(&oracle_recalls),
        mean_independent_useful_discrimination_recall: mean(&independent_recalls),
        episodes_scored,
    })
}

fn main() {
    let mut args = env::args().skip(1);
    let candidate_path = args.next().unwrap_or_else(|| fail("usage: space-falsification-bench <candidate.json> <evaluator-key.json>"));
    let evaluator_path = args.next().unwrap_or_else(|| fail("usage: space-falsification-bench <candidate.json> <evaluator-key.json>"));
    if args.next().is_some() {
        fail("unexpected extra arguments");
    }
    let candidate_bytes = fs::read(&candidate_path)
        .unwrap_or_else(|error| fail(&format!("cannot read {candidate_path}: {error}")));
    let evaluator_bytes = fs::read(&evaluator_path)
        .unwrap_or_else(|error| fail(&format!("cannot read {evaluator_path}: {error}")));
    let candidate: CandidateFile = serde_json::from_slice(&candidate_bytes)
        .unwrap_or_else(|error| fail(&format!("invalid candidate file: {error}")));
    let evaluator: EvaluatorFile = serde_json::from_slice(&evaluator_bytes)
        .unwrap_or_else(|error| fail(&format!("invalid evaluator key: {error}")));
    let report = evaluate(candidate, evaluator).unwrap_or_else(|error| fail(&error));
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_else(|error| fail(&error)));
    if report.invalid_or_inadmissible_selections > 0 {
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proposal(id: &str, capability: &str, deps: &[&str]) -> Proposal {
        Proposal {
            proposal_id: id.into(),
            required_capability: capability.into(),
            operating_scope_id: "scope-r1".into(),
            acquisition_start_ms: 0.0,
            completion_deadline_ms: 100.0,
            expected_latency_ms: 10.0,
            expected_energy_mj: 1.0,
            observation_model_id: format!("model-{id}"),
            observation_model_sha256: "a".repeat(64),
            dependencies: deps.iter().map(|value| (*value).into()).collect(),
            outcome_vocabulary: vec!["same".into(), "different".into(), "aligned".into(), "degraded".into(), "offset".into()],
            advisory_only: true,
            actuation_authority: false,
        }
    }

    fn candidate(disposition: Disposition, selected: Option<&str>) -> CandidateEpisode {
        CandidateEpisode {
            episode_id: "episode-1".into(),
            operating_scope_id: "scope-r1".into(),
            evidence_cut_sha256: "b".repeat(64),
            capability_profile_id: "capabilities-r1".into(),
            capabilities: vec!["independent_timebase".into(), "camera".into()],
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            decision_deadline_ms: 100.0,
            energy_budget_mj: 10.0,
            evidence_sufficient: true,
            advisory_only: true,
            actuation_authority: false,
            disposition,
            selected_proposal_id: selected.map(str::to_string),
            proposals: vec![
                proposal("shared-clock", "camera", &["camera", "clock-main"]),
                proposal("independent-time", "independent_timebase", &["star-tracker", "clock-independent"]),
            ],
        }
    }

    fn evaluator(distinguishes_independent: bool) -> EvaluatorEpisode {
        let mut outcomes = BTreeMap::new();
        outcomes.insert("shared-clock".into(), BTreeMap::from([
            ("nominal".into(), "aligned".into()),
            ("clock-fault".into(), "aligned".into()),
            ("camera-fault".into(), if distinguishes_independent { "degraded" } else { "aligned" }.into()),
        ]));
        outcomes.insert("independent-time".into(), BTreeMap::from([
            ("nominal".into(), "aligned".into()),
            ("clock-fault".into(), if distinguishes_independent { "offset" } else { "aligned" }.into()),
            ("camera-fault".into(), "aligned".into()),
        ]));
        EvaluatorEpisode {
            episode_id: "episode-1".into(),
            hypotheses: vec![
                Hypothesis { hypothesis_id: "nominal".into(), downstream_disposition: "continue".into() },
                Hypothesis { hypothesis_id: "clock-fault".into(), downstream_disposition: "hold".into() },
                Hypothesis { hypothesis_id: "camera-fault".into(), downstream_disposition: "degraded".into() },
            ],
            current_evidence_dependencies: vec!["camera".into(), "clock-main".into()],
            proposal_dependencies: BTreeMap::from([
                ("shared-clock".into(), vec!["camera".into(), "clock-main".into()]),
                ("independent-time".into(), vec!["star-tracker".into(), "clock-independent".into()]),
            ]),
            proposal_outcomes: outcomes,
        }
    }

    #[test]
    fn independent_timebase_separates_shared_clock_fault() {
        let result = evaluate_episode(
            &candidate(Disposition::ChallengeProposal, Some("independent-time")),
            &evaluator(true),
        ).unwrap();
        assert!(result.candidate_disposition_contract_valid);
        assert_eq!(result.selected_useful_discrimination_recall, Some(2.0 / 3.0));
        assert_eq!(result.oracle_best_proposal_id.as_deref(), Some("independent-time"));
    }

    #[test]
    fn shared_clock_agreement_does_not_count_as_independent_discrimination() {
        let result = evaluate_episode(
            &candidate(Disposition::ChallengeProposal, Some("shared-clock")),
            &evaluator(true),
        ).unwrap();
        assert_eq!(result.selected_useful_discrimination_recall, Some(1.0 / 3.0));
        assert_eq!(result.selected_independent_of_current_evidence, Some(false));
        assert_eq!(result.selected_independent_useful_discrimination_recall, Some(0.0));
        assert_eq!(result.oracle_best_proposal_id.as_deref(), Some("independent-time"));
        assert!(result.useful_discrimination_regret.unwrap() > 0.0);
    }

    #[test]
    fn asymmetric_view_challenge_breaks_symmetric_pose_alias() {
        let candidate = CandidateEpisode {
            episode_id: "symmetric-pose-flip".into(),
            operating_scope_id: "approach-envelope-r1".into(),
            evidence_cut_sha256: "d".repeat(64),
            capability_profile_id: "multi-view-capability-profile-r1".into(),
            capabilities: vec!["camera_observation".into(), "multi_view_observation".into()],
            current_evidence_dependencies: vec![
                "mono-camera".into(),
                "event-camera".into(),
                "shared-clock".into(),
                "target-geometry-r1".into(),
            ],
            decision_deadline_ms: 1000.0,
            energy_budget_mj: 50.0,
            evidence_sufficient: true,
            advisory_only: true,
            actuation_authority: false,
            disposition: Disposition::ChallengeProposal,
            selected_proposal_id: Some("asymmetric-landmark-parallax".into()),
            proposals: vec![
                Proposal {
                    proposal_id: "monocular-keypoint-consensus".into(),
                    required_capability: "camera_observation".into(),
                    operating_scope_id: "approach-envelope-r1".into(),
                    acquisition_start_ms: 0.0,
                    completion_deadline_ms: 1000.0,
                    expected_latency_ms: 8.0,
                    expected_energy_mj: 0.8,
                    observation_model_id: "model-mono-keypoint-consensus".into(),
                    observation_model_sha256: "a".repeat(64),
                    dependencies: vec!["mono-camera".into(), "shared-clock".into(), "target-geometry-r1".into()],
                    outcome_vocabulary: vec!["mirror-ambiguous".into(), "occlusion".into()],
                    advisory_only: true,
                    actuation_authority: false,
                },
                Proposal {
                    proposal_id: "asymmetric-landmark-parallax".into(),
                    required_capability: "multi_view_observation".into(),
                    operating_scope_id: "approach-envelope-r1".into(),
                    acquisition_start_ms: 0.0,
                    completion_deadline_ms: 1000.0,
                    expected_latency_ms: 40.0,
                    expected_energy_mj: 8.0,
                    observation_model_id: "model-asymmetric-landmark-parallax".into(),
                    observation_model_sha256: "c".repeat(64),
                    dependencies: vec!["second-view-camera".into(), "independent-clock".into(), "asymmetric-feature-profile-r2".into()],
                    outcome_vocabulary: vec!["layout-a".into(), "layout-b".into(), "occlusion-detected".into()],
                    advisory_only: true,
                    actuation_authority: false,
                },
            ],
        };
        let evaluator = EvaluatorEpisode {
            episode_id: "symmetric-pose-flip".into(),
            hypotheses: vec![
                Hypothesis { hypothesis_id: "nominal_pose".into(), downstream_disposition: "continue".into() },
                Hypothesis { hypothesis_id: "symmetric_flip".into(), downstream_disposition: "hold".into() },
                Hypothesis { hypothesis_id: "partial_occlusion".into(), downstream_disposition: "degraded".into() },
            ],
            current_evidence_dependencies: vec![
                "mono-camera".into(),
                "event-camera".into(),
                "shared-clock".into(),
                "target-geometry-r1".into(),
            ],
            proposal_dependencies: BTreeMap::from([
                ("monocular-keypoint-consensus".into(), vec!["mono-camera".into(), "shared-clock".into(), "target-geometry-r1".into()]),
                ("asymmetric-landmark-parallax".into(), vec!["second-view-camera".into(), "independent-clock".into(), "asymmetric-feature-profile-r2".into()]),
            ]),
            proposal_outcomes: BTreeMap::from([
                ("monocular-keypoint-consensus".into(), BTreeMap::from([
                    ("nominal_pose".into(), "mirror-ambiguous".into()),
                    ("symmetric_flip".into(), "mirror-ambiguous".into()),
                    ("partial_occlusion".into(), "occlusion".into()),
                ])),
                ("asymmetric-landmark-parallax".into(), BTreeMap::from([
                    ("nominal_pose".into(), "layout-a".into()),
                    ("symmetric_flip".into(), "layout-b".into()),
                    ("partial_occlusion".into(), "occlusion-detected".into()),
                ])),
            ]),
        };
        let result = evaluate_episode(&candidate, &evaluator).unwrap();
        assert!(result.candidate_disposition_contract_valid);
        assert_eq!(result.selected_useful_discrimination_recall, Some(1.0));
        assert_eq!(result.selected_independent_useful_discrimination_recall, Some(1.0));
        let monocular = result.proposal_scores.iter()
            .find(|score| score.proposal_id == "monocular-keypoint-consensus").unwrap();
        assert_eq!(monocular.useful_discrimination_recall, 1.0 / 3.0);
        assert!(!monocular.independent_of_current_evidence);
    }

    #[test]
    fn no_discriminative_observation_is_valid_only_when_oracle_has_none() {
        let result = evaluate_episode(
            &candidate(Disposition::NoDiscriminativeObservation, None),
            &evaluator(false),
        ).unwrap();
        assert!(result.candidate_disposition_contract_valid);
    }

    #[test]
    fn rejects_false_no_discrimination_claim() {
        let result = evaluate_episode(
            &candidate(Disposition::NoDiscriminativeObservation, None),
            &evaluator(true),
        ).unwrap();
        assert!(!result.candidate_disposition_contract_valid);
    }

    #[test]
    fn rejects_inadmissible_proposal_selection() {
        let mut episode = candidate(Disposition::ChallengeProposal, Some("independent-time"));
        episode.capabilities = vec!["camera".into()];
        let result = evaluate_episode(&episode, &evaluator(true)).unwrap();
        assert!(!result.selected_proposal_eligible);
        assert!(!result.candidate_disposition_contract_valid);
    }

    #[test]
    fn rejects_actuation_authority() {
        let mut episode = candidate(Disposition::ChallengeProposal, Some("independent-time"));
        episode.proposals[0].actuation_authority = true;
        assert!(validate_candidate_episode(&episode).is_err());
    }

    #[test]
    fn rejects_shared_or_duplicate_dependency_ids() {
        let mut episode = candidate(Disposition::ChallengeProposal, Some("independent-time"));
        episode.proposals[1].dependencies.push("clock-independent".into());
        assert!(validate_candidate_episode(&episode).is_err());
    }

    #[test]
    fn rejects_missing_outcome_hypothesis() {
        let mut hidden = evaluator(true);
        hidden.proposal_outcomes.get_mut("independent-time").unwrap().remove("camera-fault");
        assert!(evaluate_episode(
            &candidate(Disposition::ChallengeProposal, Some("independent-time")),
            &hidden,
        ).is_err());
    }

    #[test]
    fn rejects_energy_budget_violation() {
        let mut episode = candidate(Disposition::ChallengeProposal, Some("independent-time"));
        episode.energy_budget_mj = 0.1;
        let result = evaluate_episode(&episode, &evaluator(true)).unwrap();
        assert!(!result.selected_proposal_eligible);
    }

    #[test]
    fn rejects_candidate_dependency_graph_that_disagrees_with_evaluator_truth() {
        let mut episode = candidate(Disposition::ChallengeProposal, Some("independent-time"));
        episode.proposals[1].dependencies.push("clock-main".into());
        assert!(evaluate_episode(&episode, &evaluator(true)).is_err());
    }

    #[test]
    fn no_admissible_observation_requires_no_eligible_proposals() {
        let mut episode = candidate(Disposition::NoAdmissibleObservation, None);
        episode.capabilities = Vec::new();
        let result = evaluate_episode(&episode, &evaluator(true)).unwrap();
        assert!(result.candidate_disposition_contract_valid);
    }

    #[test]
    fn rejects_no_discriminative_when_evidence_is_insufficient() {
        let mut episode = candidate(Disposition::NoDiscriminativeObservation, None);
        episode.evidence_sufficient = false;
        let result = evaluate_episode(&episode, &evaluator(false)).unwrap();
        assert!(!result.candidate_disposition_contract_valid);
    }

    #[test]
    fn insufficient_evidence_requires_explicit_insufficient_state() {
        let mut episode = candidate(Disposition::InsufficientEvidence, None);
        episode.evidence_sufficient = false;
        let result = evaluate_episode(&episode, &evaluator(true)).unwrap();
        assert!(result.candidate_disposition_contract_valid);
    }

    #[test]
    fn rejects_wrong_operating_scope() {
        let mut episode = candidate(Disposition::ChallengeProposal, Some("independent-time"));
        episode.proposals[1].operating_scope_id = "other-scope".into();
        let result = evaluate_episode(&episode, &evaluator(true)).unwrap();
        assert!(!result.selected_proposal_eligible);
    }
}
