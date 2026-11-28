#!/usr/bin/env python3
"""Independent test-only challenger for robust spacecraft decision EVSI.

Recomputes fixed-point EVSI, robust feasibility, scenario-weighted net value,
worst-case net value and lower-tail CVaR from the candidate receipt and
evaluator-owned ambiguity set. Not a production dependency.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

PPM = 1_000_000
Q32 = 1 << 32
CVAR_TAIL_PPM = 50_000
MAX_LOSS = 1_000_000
MAX_RESOURCE = 1_000_000


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def round_ratio(numerator: int, denominator: int) -> int:
    require(denominator > 0, "fixed-point division by zero")
    return (numerator + denominator // 2) // denominator


def trunc_div(numerator: int, denominator: int) -> int:
    require(denominator > 0, "fixed-point division by zero")
    return (abs(numerator) // denominator) * (1 if numerator >= 0 else -1)


def mean_i64(values: list[int]) -> int | None:
    if not values:
        return None
    total, count = sum(values), len(values)
    rounded = total + count // 2 if total >= 0 else total - count // 2
    return trunc_div(rounded, count)


def weighted_mean_i64(rows: list[tuple[int, int]]) -> int:
    numerator = sum(value * weight for value, weight in rows)
    denominator = PPM
    rounded = numerator + denominator // 2 if numerator >= 0 else numerator - denominator // 2
    return trunc_div(rounded, denominator)


def weighted_mean_u64(rows: list[tuple[int, int]]) -> int:
    return round_ratio(sum(value * weight for value, weight in rows), PPM)


def lower_tail_cvar(rows: list[tuple[int, int]]) -> int:
    require(bool(rows), "cannot compute CVaR without scenarios")
    remaining = CVAR_TAIL_PPM
    weighted_sum = 0
    for value, weight in sorted(rows, key=lambda row: row[0]):
        if remaining == 0:
            break
        used = min(remaining, weight)
        weighted_sum += value * used
        remaining -= used
    require(remaining == 0, "scenario weights do not cover CVaR tail")
    rounded = weighted_sum + CVAR_TAIL_PPM // 2 if weighted_sum >= 0 else weighted_sum - CVAR_TAIL_PPM // 2
    return trunc_div(rounded, CVAR_TAIL_PPM)


def optimal_action(actions: list[dict], priors: dict[str, int],
                   likelihoods: dict[str, int] | None) -> tuple[int, str]:
    risks = []
    for action in actions:
        risk = 0
        for hypothesis_id, prior in priors.items():
            likelihood = PPM if likelihoods is None else likelihoods[hypothesis_id]
            loss = action["loss_by_hypothesis_milliunits"][hypothesis_id]
            risk += prior * likelihood * loss
        risks.append((risk, action["action_id"]))
    return min(risks)


def validate_scenario(scenario: dict) -> None:
    require(bool(scenario["scenario_id"]), "empty scenario ID")
    require(0 < scenario["scenario_weight_ppm"] <= PPM, "scenario weight out of range")
    hypotheses = scenario["hypotheses"]
    hypothesis_ids = [row["hypothesis_id"] for row in hypotheses]
    require(len(hypothesis_ids) >= 2 and len(hypothesis_ids) == len(set(hypothesis_ids)),
            "hypothesis IDs invalid or duplicated")
    require(sum(row["prior_probability_ppm"] for row in hypotheses) == PPM,
            "scenario priors do not sum to one million")
    expected_hypotheses = set(hypothesis_ids)

    actions = scenario["actions"]
    action_ids = [row["action_id"] for row in actions]
    require(len(action_ids) >= 2 and len(action_ids) == len(set(action_ids)),
            "action IDs invalid or duplicated")
    for action in actions:
        losses = action["loss_by_hypothesis_milliunits"]
        require(set(losses) == expected_hypotheses, f"{action['action_id']}: incomplete loss matrix")
        require(all(0 <= value <= MAX_LOSS for value in losses.values()), "action loss outside bound")

    proposals = scenario["proposals"]
    proposal_ids = [row["proposal_id"] for row in proposals]
    require(bool(proposal_ids) and len(proposal_ids) == len(set(proposal_ids)),
            "scenario proposal IDs invalid or duplicated")
    for model in proposals:
        require(bool(model["observation_model_id"]), "empty observation model ID")
        require(len(model["observation_model_sha256"]) == 64, "invalid observation model digest")
        require(0 < model["expected_latency_ms"] <= MAX_RESOURCE, "scenario latency outside bound")
        require(0 < model["expected_energy_mj"] <= MAX_RESOURCE, "scenario energy outside bound")
        require(0 <= model["decision_cost_milliunits"] <= MAX_LOSS, "scenario cost outside bound")
        require(len(model["dependencies"]) == len(set(model["dependencies"])), "duplicate model dependencies")
        require(len(model["outcome_likelihoods"]) >= 2, "at least two outcomes required")
        for likelihoods in model["outcome_likelihoods"].values():
            require(set(likelihoods) == expected_hypotheses, "incomplete hypothesis likelihood row")
            require(all(0 <= value <= PPM for value in likelihoods.values()), "likelihood outside [0,1]")
        for hypothesis_id in expected_hypotheses:
            total = sum(row[hypothesis_id] for row in model["outcome_likelihoods"].values())
            require(total == PPM, f"{model['proposal_id']}: likelihoods for {hypothesis_id} do not sum to one")


def calculate_evsi(scenario: dict, model: dict) -> dict:
    priors = {row["hypothesis_id"]: row["prior_probability_ppm"] for row in scenario["hypotheses"]}
    baseline_risk, baseline_action = optimal_action(scenario["actions"], priors, None)
    post_risk = 0
    action_changes = 0
    probability_total = 0
    for outcome_id in sorted(model["outcome_likelihoods"]):
        likelihoods = model["outcome_likelihoods"][outcome_id]
        action_risk, action_id = optimal_action(scenario["actions"], priors, likelihoods)
        probability = sum(prior * likelihoods[hypothesis] for hypothesis, prior in priors.items())
        probability_total += probability
        post_risk += action_risk
        if probability > 0 and action_id != baseline_action:
            action_changes += 1
    require(probability_total == PPM * PPM, f"{model['proposal_id']}: outcome mass is not one")
    baseline_scaled = baseline_risk * PPM
    require(post_risk <= baseline_scaled, f"{model['proposal_id']}: negative gross EVSI")
    gross = round_ratio((baseline_scaled - post_risk) * Q32, PPM * PPM)
    return {
        "baseline_action_id": baseline_action,
        "gross_evsi_q32": gross,
        "action_change_outcome_count": action_changes,
    }


def scenario_feasibility(candidate: dict, request: dict, model: dict) -> list[str]:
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


def validate_episode(candidate: dict, truth: dict) -> None:
    require(candidate["episode_id"] == truth["episode_id"], "episode identity mismatch")
    candidate_current = candidate["current_evidence_dependencies"]
    evaluator_current = truth["current_evidence_dependencies"]
    require(len(candidate_current) == len(set(candidate_current))
            and len(evaluator_current) == len(set(evaluator_current))
            and set(candidate_current) == set(evaluator_current),
            "current evidence dependency set mismatch or duplicate")
    scenarios = truth["scenarios"]
    require(0 < len(scenarios) <= 10_000, "scenario count invalid")
    require(sum(row["scenario_weight_ppm"] for row in scenarios) == PPM,
            "scenario weights must sum to one million")
    scenario_ids = [row["scenario_id"] for row in scenarios]
    require(len(scenario_ids) == len(set(scenario_ids)), "duplicate scenario IDs")
    for scenario in scenarios:
        validate_scenario(scenario)

    first_hypotheses = {row["hypothesis_id"] for row in scenarios[0]["hypotheses"]}
    first_actions = {row["action_id"] for row in scenarios[0]["actions"]}
    first_proposals = {row["proposal_id"] for row in scenarios[0]["proposals"]}
    for scenario in scenarios[1:]:
        require({row["hypothesis_id"] for row in scenario["hypotheses"]} == first_hypotheses,
                "hypothesis identities must remain stable across scenarios")
        require({row["action_id"] for row in scenario["actions"]} == first_actions,
                "action identities must remain stable across scenarios")
        require({row["proposal_id"] for row in scenario["proposals"]} == first_proposals,
                "proposal identities must remain stable across scenarios")

    requests = candidate["proposals"]
    request_ids = [row["proposal_id"] for row in requests]
    require(len(request_ids) == len(set(request_ids)) and set(request_ids) == first_proposals,
            "candidate/evaluator proposal IDs differ or duplicate")
    require(candidate["selected_proposal_id"] is None
            or candidate["selected_proposal_id"] in set(request_ids),
            "selected proposal is absent")


def score_episode(candidate: dict, truth: dict) -> dict:
    validate_episode(candidate, truth)
    proposal_scores = []
    for request in candidate["proposals"]:
        receipts = []
        feasible_everywhere = True
        reasons_union = set()
        gross_scenarios = []
        net_scenarios = []
        independent_net_scenarios = []
        weighted_gross = []
        weighted_net = []
        worst_latency = 0
        worst_energy = 0
        negative_net_count = 0
        negative_net_weight = 0

        for scenario in truth["scenarios"]:
            model = next(row for row in scenario["proposals"] if row["proposal_id"] == request["proposal_id"])
            require(request["observation_model_id"] == model["observation_model_id"]
                    and request["observation_model_sha256"] == model["observation_model_sha256"],
                    f"{request['proposal_id']}: observation model revision mismatch")
            require(set(request["dependencies"]) == set(model["dependencies"]),
                    f"{request['proposal_id']}: dependency lineage mismatch")
            reasons = scenario_feasibility(candidate, request, model)
            feasible_everywhere = feasible_everywhere and not reasons
            reasons_union.update(reasons)
            worst_latency = max(worst_latency, model["expected_latency_ms"])
            worst_energy = max(worst_energy, model["expected_energy_mj"])
            independent = not (set(model["dependencies"]) & set(truth["current_evidence_dependencies"]))
            calculation = calculate_evsi(scenario, model)
            cost_q32 = model["decision_cost_milliunits"] * Q32
            net = calculation["gross_evsi_q32"] - cost_q32
            independent_gross = calculation["gross_evsi_q32"] if independent else 0
            independent_net = independent_gross - cost_q32

            gross_scenarios.append(calculation["gross_evsi_q32"])
            net_scenarios.append(net)
            independent_net_scenarios.append(independent_net)
            weight = scenario["scenario_weight_ppm"]
            weighted_gross.append((calculation["gross_evsi_q32"], weight))
            weighted_net.append((net, weight))
            if net < 0:
                negative_net_count += 1
                negative_net_weight += weight

            receipts.append({
                "scenario_id": scenario["scenario_id"],
                "scenario_weight_ppm": weight,
                "feasible": not reasons,
                "ineligibility_reasons": reasons,
                "baseline_optimal_action_id": calculation["baseline_action_id"],
                "gross_evsi_q32_milliunits": calculation["gross_evsi_q32"],
                "decision_cost_q32_milliunits": cost_q32,
                "net_evsi_q32_milliunits": net,
                "independent_of_current_evidence": independent,
                "independent_net_evsi_q32_milliunits": independent_net,
                "action_change_outcome_count": calculation["action_change_outcome_count"],
            })

        proposal_scores.append({
            "proposal_id": request["proposal_id"],
            "robustly_feasible": feasible_everywhere,
            "worst_case_latency_ms": worst_latency,
            "worst_case_energy_mj": worst_energy,
            "ineligibility_reasons": sorted(reasons_union),
            "worst_case_gross_evsi_q32_milliunits": min(gross_scenarios),
            "weighted_mean_gross_evsi_q32_milliunits": weighted_mean_u64(weighted_gross),
            "worst_case_net_evsi_q32_milliunits": min(net_scenarios),
            "weighted_mean_net_evsi_q32_milliunits": weighted_mean_i64(weighted_net),
            "lower_tail_cvar_5pct_net_evsi_q32_milliunits": lower_tail_cvar(weighted_net),
            "negative_net_scenario_count": negative_net_count,
            "negative_net_scenario_weight_ppm": negative_net_weight,
            "worst_case_independent_net_evsi_q32_milliunits": min(independent_net_scenarios),
            "scenario_receipts": receipts,
        })

    feasible = [row for row in proposal_scores if row["robustly_feasible"]]
    positive = [row for row in feasible if row["worst_case_net_evsi_q32_milliunits"] > 0]
    oracle = None
    if positive:
        oracle = sorted(positive, key=lambda row: (
            -row["worst_case_net_evsi_q32_milliunits"],
            row["worst_case_energy_mj"],
            row["worst_case_latency_ms"],
            row["proposal_id"],
        ))[0]
    selected_id = candidate["selected_proposal_id"]
    selected = next((row for row in proposal_scores if row["proposal_id"] == selected_id), None)
    selected_feasible = selected is not None and selected["robustly_feasible"]
    selected_positive = selected is not None and selected["worst_case_net_evsi_q32_milliunits"] > 0

    disposition = candidate["disposition"]
    valid = {
        "CHALLENGE_PROPOSAL": candidate["evidence_sufficient"] and selected_feasible and selected_positive,
        "NO_ADMISSIBLE_OBSERVATION": candidate["evidence_sufficient"] and selected is None and not feasible,
        "NO_POSITIVE_NET_VALUE_OBSERVATION": candidate["evidence_sufficient"] and selected is None and bool(feasible) and not positive,
        "INSUFFICIENT_EVIDENCE": not candidate["evidence_sufficient"] and selected is None,
    }[disposition]

    selected_worst_gross = None if selected is None else selected["worst_case_gross_evsi_q32_milliunits"]
    selected_worst_net = None if selected is None else selected["worst_case_net_evsi_q32_milliunits"]
    selected_weighted_net = None if selected is None else selected["weighted_mean_net_evsi_q32_milliunits"]
    selected_cvar = None if selected is None else selected["lower_tail_cvar_5pct_net_evsi_q32_milliunits"]
    selected_negative = None if selected is None else selected["negative_net_scenario_count"]
    selected_independent = None if selected is None else selected["worst_case_independent_net_evsi_q32_milliunits"]
    oracle_net = None if oracle is None else oracle["worst_case_net_evsi_q32_milliunits"]
    regret = None if selected_worst_net is None or oracle_net is None else max(oracle_net - selected_worst_net, 0)

    return {
        "episode_id": candidate["episode_id"],
        "candidate_disposition": disposition,
        "selected_proposal_id": selected_id,
        "selected_robustly_feasible": bool(selected_feasible),
        "selected_worst_case_gross_evsi_q32_milliunits": selected_worst_gross,
        "selected_worst_case_net_evsi_q32_milliunits": selected_worst_net,
        "selected_weighted_mean_net_evsi_q32_milliunits": selected_weighted_net,
        "selected_lower_tail_cvar_5pct_net_evsi_q32_milliunits": selected_cvar,
        "selected_negative_net_scenario_count": selected_negative,
        "selected_worst_case_independent_net_evsi_q32_milliunits": selected_independent,
        "robust_oracle_best_proposal_id": None if oracle is None else oracle["proposal_id"],
        "robust_oracle_worst_case_net_evsi_q32_milliunits": oracle_net,
        "robust_net_evsi_regret_q32_milliunits": regret,
        "robustly_feasible_proposal_count": len(feasible),
        "robustly_positive_proposal_count": len(positive),
        "decision_disposition_contract_valid": valid,
        "proposal_scores": proposal_scores,
    }


def score(candidate: dict, evaluator: dict) -> dict:
    require(candidate["schema_version"] == evaluator["schema_version"] == 1, "schema mismatch")
    require(candidate["benchmark_id"] == evaluator["benchmark_id"], "benchmark ID mismatch")
    require(bool(candidate["candidate_id"]) and bool(candidate["candidate_run_id"])
            and bool(evaluator["rights_record_id"]), "candidate/evaluator ID missing")
    cids = [row["episode_id"] for row in candidate["episodes"]]
    eids = [row["episode_id"] for row in evaluator["episodes"]]
    require(bool(cids) and len(cids) == len(set(cids))
            and len(eids) == len(set(eids)) and set(cids) == set(eids),
            "candidate/evaluator episode IDs differ or duplicate")
    truth = {row["episode_id"]: row for row in evaluator["episodes"]}
    scored = [score_episode(row, truth[row["episode_id"]]) for row in candidate["episodes"]]
    valid = sum(row["decision_disposition_contract_valid"] for row in scored)
    selected_worst = [row["selected_worst_case_net_evsi_q32_milliunits"] for row in scored
                      if row["selected_worst_case_net_evsi_q32_milliunits"] is not None]
    selected_mean = [row["selected_weighted_mean_net_evsi_q32_milliunits"] for row in scored
                     if row["selected_weighted_mean_net_evsi_q32_milliunits"] is not None]
    oracle = [row["robust_oracle_worst_case_net_evsi_q32_milliunits"] for row in scored
              if row["robust_oracle_worst_case_net_evsi_q32_milliunits"] is not None]
    return {
        "schema_version": 1,
        "benchmark_id": candidate["benchmark_id"],
        "candidate_id": candidate["candidate_id"],
        "candidate_run_id": candidate["candidate_run_id"],
        "probability_scale": "parts per million; priors, likelihood rows and scenario weights sum to 1,000,000",
        "loss_scale": "milli-loss units; maximum loss and decision cost 1,000,000",
        "robustness_rule": "selected observation must have positive net EVSI and be resource-feasible in every evaluator scenario",
        "cvar_tail_probability_ppm": CVAR_TAIL_PPM,
        "episodes": len(scored),
        "valid_dispositions": valid,
        "invalid_dispositions": len(scored) - valid,
        "selected_proposals": sum(row["selected_proposal_id"] is not None for row in scored),
        "robust_oracle_selected_proposals": sum(row["robust_oracle_best_proposal_id"] is not None for row in scored),
        "mean_selected_worst_case_net_evsi_q32_milliunits": mean_i64(selected_worst),
        "mean_selected_weighted_net_evsi_q32_milliunits": mean_i64(selected_mean),
        "mean_robust_oracle_net_evsi_q32_milliunits": mean_i64(oracle),
        "episodes_scored": scored,
        "claim_boundary": "robust decision-analysis benchmark; worst-case and CVaR values are conditional on the declared evaluator scenario set; no sensor command, pose authority or maneuver authority",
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
    except (ValueError, KeyError, OSError, TypeError) as error:
        raise SystemExit(f"space-robust-evsi-challenger: {error}")
