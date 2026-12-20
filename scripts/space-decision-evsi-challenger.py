#!/usr/bin/env python3
"""Independent test-only challenger for the spacecraft decision-EVSI receipt.

The production implementation is Rust. This challenger deliberately recomputes
Bayes actions, expected post-observation loss, fixed-point EVSI and resource
eligibility from the candidate and evaluator-key files for receipt parity.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

PPM = 1_000_000
Q32 = 1 << 32
MAX_LOSS = 1_000_000
MAX_RESOURCE = 1_000_000


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def round_ratio(numerator: int, denominator: int) -> int:
    require(denominator > 0, "fixed-point division by zero")
    return (numerator + denominator // 2) // denominator


def mean_u64(values: list[int]) -> int | None:
    return None if not values else (sum(values) + len(values) // 2) // len(values)


def mean_i64(values: list[int]) -> int | None:
    if not values:
        return None
    total, count = sum(values), len(values)
    if total >= 0:
        return (total + count // 2) // count
    # Match Rust signed integer division, which truncates toward zero.
    return -((-total + count // 2) // count)


def optimal_action(actions: list[dict], priors: dict[str, int],
                   likelihoods: dict[str, int] | None) -> tuple[str, int]:
    risks = []
    for action in actions:
        risk = 0
        for hypothesis_id, prior in priors.items():
            likelihood = PPM if likelihoods is None else likelihoods[hypothesis_id]
            loss = action["loss_by_hypothesis_milliunits"][hypothesis_id]
            risk += prior * likelihood * loss
        risks.append((risk, action["action_id"]))
    return min(risks)


def calculate_evsi(episode: dict, model: dict) -> dict:
    hypotheses = episode["hypotheses"]
    actions = episode["actions"]
    priors = {row["hypothesis_id"]: row["prior_probability_ppm"] for row in hypotheses}
    baseline_risk, baseline_action = optimal_action(actions, priors, None)
    post_risk = 0
    outcome_receipts = []
    action_changes = 0
    total_outcome_probability = 0

    for outcome_id in sorted(model["outcome_likelihoods"]):
        likelihoods = model["outcome_likelihoods"][outcome_id]
        conditional_risk, action_id = optimal_action(actions, priors, likelihoods)
        outcome_probability = sum(prior * likelihoods[hypothesis_id]
                                  for hypothesis_id, prior in priors.items())
        total_outcome_probability += outcome_probability
        post_risk += conditional_risk
        if outcome_probability > 0 and action_id != baseline_action:
            action_changes += 1
        outcome_receipts.append({
            "outcome_id": outcome_id,
            "probability_q32": round_ratio(outcome_probability * Q32, PPM * PPM),
            "optimal_action_id": action_id,
            "conditional_risk_numerator_ppm_squared": conditional_risk,
        })

    require(total_outcome_probability == PPM * PPM,
            f"{model['proposal_id']} outcome probabilities do not sum to one")
    # With no observation likelihood, optimal_action uses PPM for each
    # hypothesis, so baseline_risk already has the joint PPM^2 denominator.
    baseline_scaled = baseline_risk
    require(post_risk <= baseline_scaled,
            f"{model['proposal_id']} produces negative EVSI")
    gross = round_ratio((baseline_scaled - post_risk) * Q32, PPM * PPM)
    return {
        "baseline_action_id": baseline_action,
        "baseline_risk_numerator_ppm_squared": baseline_risk,
        "post_risk_numerator_ppm_squared": post_risk,
        "gross_evsi_q32": gross,
        "outcome_receipts": outcome_receipts,
        "action_change_outcome_count": action_changes,
    }


def validate_model(episode: dict) -> None:
    hypotheses = episode["hypotheses"]
    ids = [row["hypothesis_id"] for row in hypotheses]
    require(len(ids) >= 2 and len(ids) == len(set(ids)), "hypothesis IDs must be unique")
    require(sum(row["prior_probability_ppm"] for row in hypotheses) == PPM,
            "hypothesis priors must sum to 1,000,000 ppm")
    expected = set(ids)

    action_ids = [row["action_id"] for row in episode["actions"]]
    require(len(action_ids) >= 2 and len(action_ids) == len(set(action_ids)), "action IDs must be unique")
    for action in episode["actions"]:
        losses = action["loss_by_hypothesis_milliunits"]
        require(set(losses) == expected, f"{action['action_id']} loss matrix incomplete")
        require(all(0 <= value <= MAX_LOSS for value in losses.values()), "loss outside fixed-point bound")

    proposal_ids = [row["proposal_id"] for row in episode["proposals"]]
    require(len(proposal_ids) > 0 and len(proposal_ids) == len(set(proposal_ids)), "proposal IDs invalid")
    for model in episode["proposals"]:
        require(len(model["outcome_likelihoods"]) >= 2, "proposal requires at least two outcomes")
        for outcome_id, likelihoods in model["outcome_likelihoods"].items():
            require(bool(outcome_id) and set(likelihoods) == expected, "outcome likelihood row incomplete")
            require(all(0 <= value <= PPM for value in likelihoods.values()), "likelihood outside [0,1]")
        for hypothesis_id in expected:
            require(sum(rows[hypothesis_id] for rows in model["outcome_likelihoods"].values()) == PPM,
                    f"{model['proposal_id']} likelihoods for {hypothesis_id} do not sum to one")


def eligibility(candidate: dict, request: dict, model: dict) -> list[str]:
    reasons = []
    if request["required_capability"] not in candidate["capabilities"]:
        reasons.append("required capability unavailable")
    if request["operating_scope_id"] != candidate["operating_scope_id"]:
        reasons.append("candidate operating scope mismatch")
    if model["expected_latency_ms"] > candidate["decision_deadline_ms"]:
        reasons.append("observation exceeds decision deadline")
    if model["expected_energy_mj"] > candidate["energy_budget_mj"]:
        reasons.append("observation exceeds energy budget")
    return reasons


def score_episode(candidate: dict, truth: dict) -> dict:
    require(candidate["episode_id"] == truth["episode_id"], "candidate/evaluator episode mismatch")
    validate_model(truth)
    require(set(candidate["current_evidence_dependencies"]) == set(truth["current_evidence_dependencies"]),
            "candidate current-evidence lineage differs from evaluator truth")
    requests = {row["proposal_id"]: row for row in candidate["proposals"]}
    models = {row["proposal_id"]: row for row in truth["proposals"]}
    require(len(requests) == len(candidate["proposals"]) and set(requests) == set(models),
            "candidate/evaluator proposal identity sets differ")

    evaluations = []
    for proposal_id, request in requests.items():
        model = models[proposal_id]
        require(request["observation_model_id"] == model["observation_model_id"]
                and request["observation_model_sha256"] == model["observation_model_sha256"],
                f"{proposal_id}: observation-model identity mismatch")
        require(set(request["dependencies"]) == set(model["dependencies"]),
                f"{proposal_id}: candidate dependency graph differs from evaluator truth")
        shared = len(set(model["dependencies"]) & set(truth["current_evidence_dependencies"]))
        independent = shared == 0
        calculation = calculate_evsi(truth, model)
        reasons = eligibility(candidate, request, model)
        cost_q32 = model["decision_cost_milliunits"] * Q32
        gross = calculation["gross_evsi_q32"]
        net = gross - cost_q32
        independent_gross = gross if independent else 0
        independent_net = independent_gross - cost_q32
        evaluations.append({
            "model": model,
            "eligible": not reasons,
            "reasons": reasons,
            "shared": shared,
            "independent": independent,
            "calculation": calculation,
            "cost_q32": cost_q32,
            "net": net,
            "independent_gross": independent_gross,
            "independent_net": independent_net,
            "per_ms": gross // model["expected_latency_ms"],
            "per_mj": gross // model["expected_energy_mj"],
        })

    eligible_rows = [row for row in evaluations if row["eligible"]]
    positive_rows = [row for row in eligible_rows if row["net"] > 0]
    oracle = None
    if positive_rows:
        oracle = sorted(positive_rows, key=lambda row: (
            -row["net"],
            row["model"]["expected_energy_mj"],
            row["model"]["expected_latency_ms"],
            row["model"]["proposal_id"],
        ))[0]
    selected_id = candidate["selected_proposal_id"]
    selected = next((row for row in evaluations
                     if row["model"]["proposal_id"] == selected_id), None)
    selected_eligible = selected is not None and selected["eligible"]
    selected_positive = selected is not None and selected["net"] > 0
    disposition = candidate["disposition"]
    valid = {
        "CHALLENGE_PROPOSAL": candidate["evidence_sufficient"] and selected_eligible and selected_positive,
        "NO_ADMISSIBLE_OBSERVATION": candidate["evidence_sufficient"] and selected is None and not eligible_rows,
        "NO_POSITIVE_NET_VALUE_OBSERVATION": candidate["evidence_sufficient"] and selected is None and bool(eligible_rows) and not positive_rows,
        "INSUFFICIENT_EVIDENCE": not candidate["evidence_sufficient"] and selected is None,
    }[disposition]

    chosen_net = None if selected is None else selected["net"]
    oracle_net = None if oracle is None else oracle["net"]
    regret = None if chosen_net is None or oracle_net is None else max(oracle_net - chosen_net, 0)

    proposal_scores = []
    for row in evaluations:
        model = row["model"]
        calc = row["calculation"]
        proposal_scores.append({
            "proposal_id": model["proposal_id"],
            "eligible": row["eligible"],
            "ineligibility_reasons": row["reasons"],
            "baseline_optimal_action_id": calc["baseline_action_id"],
            "baseline_bayes_risk_numerator_ppm_squared": calc["baseline_risk_numerator_ppm_squared"],
            "expected_post_observation_risk_numerator_ppm_squared": calc["post_risk_numerator_ppm_squared"],
            "gross_evsi_q32_milliunits": calc["gross_evsi_q32"],
            "decision_cost_q32_milliunits": row["cost_q32"],
            "net_evsi_q32_milliunits": row["net"],
            "independent_of_current_evidence": row["independent"],
            "shared_current_dependency_count": row["shared"],
            "independent_gross_evsi_q32_milliunits": row["independent_gross"],
            "independent_net_evsi_q32_milliunits": row["independent_net"],
            "gross_evsi_per_ms_q32_milliunits": row["per_ms"],
            "gross_evsi_per_mj_q32_milliunits": row["per_mj"],
            "observation_outcome_count": len(calc["outcome_receipts"]),
            "action_change_outcome_count": calc["action_change_outcome_count"],
            "outcome_receipts": calc["outcome_receipts"],
        })

    baseline_action = evaluations[0]["calculation"]["baseline_action_id"]
    baseline_risk = evaluations[0]["calculation"]["baseline_risk_numerator_ppm_squared"]
    return {
        "episode_id": candidate["episode_id"],
        "candidate_disposition": disposition,
        "selected_proposal_id": selected_id,
        "selected_proposal_eligible": bool(selected_eligible),
        "selected_gross_evsi_q32_milliunits": None if selected is None else selected["calculation"]["gross_evsi_q32"],
        "selected_decision_cost_q32_milliunits": None if selected is None else selected["cost_q32"],
        "selected_net_evsi_q32_milliunits": chosen_net,
        "selected_independent_gross_evsi_q32_milliunits": None if selected is None else selected["independent_gross"],
        "selected_independent_net_evsi_q32_milliunits": None if selected is None else selected["independent_net"],
        "selected_evsi_per_ms_q32_milliunits": None if selected is None else selected["per_ms"],
        "selected_evsi_per_mj_q32_milliunits": None if selected is None else selected["per_mj"],
        "baseline_optimal_action_id": baseline_action,
        "baseline_bayes_risk_numerator_ppm_squared": baseline_risk,
        "oracle_best_proposal_id": None if oracle is None else oracle["model"]["proposal_id"],
        "oracle_best_net_evsi_q32_milliunits": oracle_net,
        "net_evsi_regret_q32_milliunits": regret,
        "eligible_proposal_count": len(eligible_rows),
        "positive_net_value_proposal_count": len(positive_rows),
        "decision_disposition_contract_valid": valid,
        "proposal_scores": proposal_scores,
    }


def score(candidate: dict, evaluator: dict) -> dict:
    require(candidate["schema_version"] == evaluator["schema_version"] == 1, "schema mismatch")
    require(candidate["benchmark_id"] == evaluator["benchmark_id"], "benchmark ID mismatch")
    require(bool(evaluator["rights_record_id"]), "missing rights record")
    cids = [row["episode_id"] for row in candidate["episodes"]]
    eids = [row["episode_id"] for row in evaluator["episodes"]]
    require(bool(cids) and len(cids) == len(set(cids)) and set(cids) == set(eids)
            and len(eids) == len(set(eids)), "episode identity sets differ or contain duplicates")
    truth = {row["episode_id"]: row for row in evaluator["episodes"]}
    scores = [score_episode(row, truth[row["episode_id"]]) for row in candidate["episodes"]]
    valid = sum(row["decision_disposition_contract_valid"] for row in scores)
    selected_gross = [row["selected_gross_evsi_q32_milliunits"] for row in scores
                      if row["selected_gross_evsi_q32_milliunits"] is not None]
    selected_net = [row["selected_net_evsi_q32_milliunits"] for row in scores
                    if row["selected_net_evsi_q32_milliunits"] is not None]
    oracle_net = [row["oracle_best_net_evsi_q32_milliunits"] for row in scores
                  if row["oracle_best_net_evsi_q32_milliunits"] is not None]
    per_ms = [row["selected_evsi_per_ms_q32_milliunits"] for row in scores
              if row["selected_evsi_per_ms_q32_milliunits"] is not None]
    per_mj = [row["selected_evsi_per_mj_q32_milliunits"] for row in scores
              if row["selected_evsi_per_mj_q32_milliunits"] is not None]
    return {
        "schema_version": 1,
        "benchmark_id": candidate["benchmark_id"],
        "candidate_id": candidate["candidate_id"],
        "candidate_run_id": candidate["candidate_run_id"],
        "independent_unit": "target/session/trajectory/sensor_rig; frames are not independent",
        "probability_scale": "parts per million; exact row sums equal 1,000,000",
        "loss_scale": "milli-loss units; maximum action loss and decision cost 1,000,000",
        "episodes": len(scores),
        "valid_dispositions": valid,
        "invalid_dispositions": len(scores) - valid,
        "selected_proposals": sum(row["selected_proposal_id"] is not None for row in scores),
        "oracle_selected_proposals": sum(row["oracle_best_proposal_id"] is not None for row in scores),
        "mean_selected_gross_evsi_q32_milliunits": mean_u64(selected_gross),
        "mean_selected_net_evsi_q32_milliunits": mean_i64(selected_net),
        "mean_oracle_best_net_evsi_q32_milliunits": mean_i64(oracle_net),
        "mean_selected_evsi_per_ms_q32_milliunits": mean_u64(per_ms),
        "mean_selected_evsi_per_mj_q32_milliunits": mean_u64(per_mj),
        "episodes_scored": scores,
        "claim_boundary": "offline decision-analysis benchmark; EVSI is conditional on evaluator priors, action losses and observation likelihoods; no sensor command, pose authority or maneuver authority",
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--candidate", required=True, type=Path)
    parser.add_argument("--evaluator", required=True, type=Path)
    args = parser.parse_args()
    candidate = json.loads(args.candidate.read_text())
    evaluator = json.loads(args.evaluator.read_text())
    print(json.dumps(score(candidate, evaluator), indent=2))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError) as error:
        raise SystemExit(f"space-decision-evsi-challenger: {error}")
