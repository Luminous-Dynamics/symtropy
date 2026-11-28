#!/usr/bin/env python3
"""Independent test-only challenger for adaptive two-stage spacecraft EVSI."""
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


def q32_unsigned(numerator: int, denominator: int) -> int:
    return round_ratio(numerator * Q32, denominator)


def q32_signed(numerator: int, denominator: int) -> int:
    magnitude = round_ratio(abs(numerator) * Q32, denominator)
    return -magnitude if numerator < 0 else magnitude


def leaf_key(root_outcome: str, follow_outcome: str | None) -> str:
    return f"{root_outcome}::{follow_outcome if follow_outcome is not None else 'STOP'}"


def optimal_action(actions: list[dict], joint_mass: dict[str, int]) -> tuple[int, str]:
    risks = []
    for action in actions:
        risk = sum(
            mass * action["loss_by_hypothesis_milliunits"][hypothesis]
            for hypothesis, mass in joint_mass.items()
        )
        risks.append((risk, action["action_id"]))
    return min(risks)


def validate_model(model: dict, hypothesis_ids: set[str]) -> None:
    require(bool(model["proposal_id"]) and bool(model["observation_model_id"]),
            "observation model identity missing")
    digest = model["observation_model_sha256"]
    require(len(digest) == 64 and all(char in "0123456789abcdef" for char in digest),
            "observation model digest malformed")
    require(0 < model["expected_latency_ms"] <= MAX_RESOURCE
            and 0 < model["expected_energy_mj"] <= MAX_RESOURCE,
            "observation resource bounds invalid")
    require(0 <= model["decision_cost_milliunits"] <= MAX_LOSS, "observation cost outside bound")
    deps = model["dependencies"]
    require(len(deps) == len(set(deps)) and all(bool(dep.strip()) for dep in deps),
            "observation dependencies invalid")
    likelihoods = model["outcome_likelihoods"]
    require(2 <= len(likelihoods) <= 10_000, "outcome count invalid")
    for outcome, rows in likelihoods.items():
        require(bool(outcome.strip()) and "::" not in outcome and outcome != "STOP",
                "outcome ID empty or reserved")
        require(set(rows) == hypothesis_ids
                and all(0 <= probability <= PPM for probability in rows.values()),
                "conditional likelihood row incomplete or out of range")
    for hypothesis in hypothesis_ids:
        require(sum(rows[hypothesis] for rows in likelihoods.values()) == PPM,
                f"likelihoods for {hypothesis} do not sum to one million")


def validate_episode(candidate: dict, evaluator: dict) -> None:
    require(candidate["episode_id"] == evaluator["episode_id"], "episode identity mismatch")
    unit = evaluator["independent_unit"]
    require(all(bool(unit[key].strip()) for key in ("target_id", "session_id", "trajectory_id", "sensor_rig_id")),
            "independent unit identity missing")
    current = candidate["current_evidence_dependencies"]
    hidden_current = evaluator["current_evidence_dependencies"]
    require(len(current) == len(set(current)) and len(hidden_current) == len(set(hidden_current))
            and set(current) == set(hidden_current), "current evidence dependencies mismatch or duplicate")

    hypotheses = evaluator["hypotheses"]
    hypothesis_ids_list = [row["hypothesis_id"] for row in hypotheses]
    require(len(hypothesis_ids_list) >= 2 and len(hypothesis_ids_list) == len(set(hypothesis_ids_list)),
            "hypothesis IDs invalid")
    hypothesis_ids = set(hypothesis_ids_list)
    require(all(bool(row["hypothesis_id"].strip()) and 0 <= row["prior_probability_ppm"] <= PPM for row in hypotheses)
            and sum(row["prior_probability_ppm"] for row in hypotheses) == PPM,
            "prior probabilities must sum to one million")
    actions = evaluator["actions"]
    action_ids = [row["action_id"] for row in actions]
    require(len(action_ids) >= 2 and len(action_ids) == len(set(action_ids)), "action IDs invalid")
    for action in actions:
        require(bool(action["action_id"].strip())
                and set(action["loss_by_hypothesis_milliunits"]) == hypothesis_ids
                and all(0 <= loss <= MAX_LOSS for loss in action["loss_by_hypothesis_milliunits"].values()),
                "action loss matrix incomplete or out of range")

    root_ids = [row["proposal_id"] for row in evaluator["root_models"]]
    require(bool(root_ids) and len(root_ids) == len(set(root_ids)), "root proposal IDs invalid")
    for model in evaluator["root_models"]:
        validate_model(model, hypothesis_ids)
    root = next((model for model in evaluator["root_models"]
                 if model["proposal_id"] == candidate["root_proposal_id"]), None)
    require(root is not None, "selected root proposal is not in evaluator catalogue")
    root_outcomes = set(root["outcome_likelihoods"])
    choices = candidate["follow_up_by_root_outcome"]
    require(set(choices) == root_outcomes, "follow-up policy must cover every root outcome")
    follow_catalogue = evaluator["follow_up_models_by_root_outcome"]
    require(set(follow_catalogue) == root_outcomes, "follow-up catalogue must cover every root outcome")

    selected_ids = {candidate["root_proposal_id"]}
    for root_outcome, models in follow_catalogue.items():
        ids = [model["proposal_id"] for model in models]
        require(len(ids) == len(set(ids)), "follow-up proposal IDs duplicate under one root outcome")
        for model in models:
            validate_model(model, hypothesis_ids)
        selected = choices[root_outcome]
        if selected is not None:
            require(selected != candidate["root_proposal_id"], "root ID cannot be reused as second-stage acquisition")
            require(selected in set(ids), f"selected follow-up {selected} unavailable after {root_outcome}")
            selected_ids.add(selected)

    requests = candidate["proposals"]
    request_ids = [row["proposal_id"] for row in requests]
    require(len(request_ids) == len(set(request_ids)) and set(request_ids) == selected_ids,
            "candidate proposal registry must exactly match selected tree models")

    def compare_request(request: dict, model: dict) -> None:
        require(request["observation_model_id"] == model["observation_model_id"]
                and request["observation_model_sha256"] == model["observation_model_sha256"]
                and set(request["dependencies"]) == set(model["dependencies"]),
                f"{request['proposal_id']}: candidate/evaluator model or dependency mismatch")
        require(bool(request["required_capability"].strip()) and bool(request["operating_scope_id"].strip())
                and request["advisory_only"] and not request["actuation_authority"],
                f"{request['proposal_id']}: capability/scope/authority contract invalid")

    request_by_id = {row["proposal_id"]: row for row in requests}
    require(all(bool(row["proposal_id"].strip()) for row in requests), "empty candidate proposal ID")
    compare_request(request_by_id[candidate["root_proposal_id"]], root)
    for root_outcome, selected in choices.items():
        if selected is not None:
            model = next(row for row in follow_catalogue[root_outcome] if row["proposal_id"] == selected)
            compare_request(request_by_id[selected], model)

    expected_leaf_keys = set()
    for root_outcome, selected in choices.items():
        if selected is None:
            expected_leaf_keys.add(leaf_key(root_outcome, None))
        else:
            model = next(row for row in follow_catalogue[root_outcome] if row["proposal_id"] == selected)
            expected_leaf_keys.update(leaf_key(root_outcome, outcome) for outcome in model["outcome_likelihoods"])
    require(set(candidate["terminal_action_by_leaf"]) == expected_leaf_keys,
            "terminal action map has missing or extra leaf keys")
    require(set(candidate["terminal_action_by_leaf"].values()).issubset(set(action_ids)),
            "terminal action map references unknown action")


def evaluate_episode(candidate: dict, evaluator: dict) -> dict:
    validate_episode(candidate, evaluator)
    request_by_id = {row["proposal_id"]: row for row in candidate["proposals"]}
    root = next(row for row in evaluator["root_models"] if row["proposal_id"] == candidate["root_proposal_id"])
    root_request = request_by_id[root["proposal_id"]]
    actions = evaluator["actions"]
    priors = {row["hypothesis_id"]: row["prior_probability_ppm"] for row in evaluator["hypotheses"]}

    baseline_joint = {hypothesis: prior * PPM * PPM for hypothesis, prior in priors.items()}
    baseline_risk, baseline_action = optimal_action(actions, baseline_joint)

    root_only_risk = 0
    candidate_risk = 0
    oracle_risk = 0
    total_leaf_probability = 0
    expected_followup_cost_numerator = 0
    expected_followup_latency_numerator = 0
    expected_followup_energy_numerator = 0
    followup_probability_numerator = 0
    worst_path_latency = root["expected_latency_ms"]
    worst_path_energy = root["expected_energy_mj"]
    capabilities = set(candidate["capabilities"])
    root_eligible = (
        root_request["required_capability"] in capabilities
        and root_request["operating_scope_id"] == candidate["operating_scope_id"]
        and root["expected_latency_ms"] <= candidate["decision_deadline_ms"]
        and root["expected_energy_mj"] <= candidate["energy_budget_mj"]
    )
    all_paths_feasible = root_eligible
    paths = []

    for root_outcome in sorted(root["outcome_likelihoods"]):
        root_likelihoods = root["outcome_likelihoods"][root_outcome]
        root_joint = {hypothesis: priors[hypothesis] * root_likelihoods[hypothesis]
                      for hypothesis in priors}
        root_probability_numerator = sum(root_joint.values())
        root_probability_q32 = q32_unsigned(root_probability_numerator, PPM * PPM)
        root_probability_positive = root_probability_numerator > 0
        selected_followup = candidate["follow_up_by_root_outcome"][root_outcome]
        followup_model = None
        if selected_followup is not None:
            followup_model = next(row for row in evaluator["follow_up_models_by_root_outcome"][root_outcome]
                                  if row["proposal_id"] == selected_followup)

        root_only_joint = {hypothesis: mass * PPM for hypothesis, mass in root_joint.items()}
        root_only_path_risk, root_only_action = optimal_action(actions, root_only_joint)
        root_only_risk += root_only_path_risk

        path_latency = root["expected_latency_ms"]
        path_energy = root["expected_energy_mj"]
        followup_independent_current = None
        followup_independent_root = None
        followup_eligible = True
        leaves = []

        if followup_model is not None:
            request = request_by_id[followup_model["proposal_id"]]
            followup_eligible = (
                request["required_capability"] in capabilities
                and request["operating_scope_id"] == candidate["operating_scope_id"]
            )
            path_latency += followup_model["expected_latency_ms"]
            path_energy += followup_model["expected_energy_mj"]
            followup_deps = set(followup_model["dependencies"])
            followup_independent_current = not bool(followup_deps & set(evaluator["current_evidence_dependencies"]))
            followup_independent_root = not bool(followup_deps & set(root["dependencies"]))

            if root_probability_positive:
                followup_probability_numerator += root_probability_numerator
                expected_followup_cost_numerator += root_probability_numerator * followup_model["decision_cost_milliunits"]
                expected_followup_latency_numerator += root_probability_numerator * followup_model["expected_latency_ms"]
                expected_followup_energy_numerator += root_probability_numerator * followup_model["expected_energy_mj"]
                if (path_latency > candidate["decision_deadline_ms"]
                        or path_energy > candidate["energy_budget_mj"]
                        or not followup_eligible):
                    all_paths_feasible = False
                worst_path_latency = max(worst_path_latency, path_latency)
                worst_path_energy = max(worst_path_energy, path_energy)

            for follow_outcome in sorted(followup_model["outcome_likelihoods"]):
                likelihoods = followup_model["outcome_likelihoods"][follow_outcome]
                joint = {hypothesis: root_joint[hypothesis] * likelihoods[hypothesis]
                         for hypothesis in priors}
                probability = sum(joint.values())
                key = leaf_key(root_outcome, follow_outcome)
                selected_action_id = candidate["terminal_action_by_leaf"][key]
                selected_action = next(row for row in actions if row["action_id"] == selected_action_id)
                selected_loss = sum(joint[hypothesis] * selected_action["loss_by_hypothesis_milliunits"][hypothesis]
                                    for hypothesis in priors)
                oracle_action_numerator, oracle_action_id = optimal_action(actions, joint)
                candidate_risk += selected_loss
                oracle_risk += oracle_action_numerator
                total_leaf_probability += probability
                leaves.append({
                    "leaf_id": key,
                    "outcome_probability_q32": q32_unsigned(probability, PPM * PPM * PPM),
                    "terminal_action_id": selected_action_id,
                    "oracle_optimal_action_id": oracle_action_id,
                    "candidate_loss_numerator_ppm_cubed": selected_loss,
                    "oracle_loss_numerator_ppm_cubed": oracle_action_numerator,
                })
        else:
            key = leaf_key(root_outcome, None)
            selected_action_id = candidate["terminal_action_by_leaf"][key]
            selected_action = next(row for row in actions if row["action_id"] == selected_action_id)
            joint = root_only_joint
            probability = sum(joint.values())
            selected_loss = sum(joint[hypothesis] * selected_action["loss_by_hypothesis_milliunits"][hypothesis]
                                for hypothesis in priors)
            candidate_risk += selected_loss
            oracle_risk += root_only_path_risk
            total_leaf_probability += probability
            leaves.append({
                "leaf_id": key,
                "outcome_probability_q32": q32_unsigned(probability, PPM * PPM * PPM),
                "terminal_action_id": selected_action_id,
                "oracle_optimal_action_id": root_only_action,
                "candidate_loss_numerator_ppm_cubed": selected_loss,
                "oracle_loss_numerator_ppm_cubed": root_only_path_risk,
            })

        paths.append({
            "root_outcome_id": root_outcome,
            "root_outcome_probability_q32": root_probability_q32,
            "follow_up_proposal_id": selected_followup,
            "follow_up_independent_of_current_evidence": followup_independent_current,
            "follow_up_independent_of_root_observation": followup_independent_root,
            "path_latency_ms": path_latency,
            "path_energy_mj": path_energy,
            "path_resource_feasible": (
                path_latency <= candidate["decision_deadline_ms"]
                and path_energy <= candidate["energy_budget_mj"]
                and root_eligible and followup_eligible
            ),
            "leaves": leaves,
        })

    require(total_leaf_probability == PPM * PPM * PPM, "terminal path probability mass does not sum to one")
    expected_leaf_ids = {leaf["leaf_id"] for path in paths for leaf in path["leaves"]}
    require(set(candidate["terminal_action_by_leaf"]) == expected_leaf_ids, "terminal action leaf map mismatch")

    denominator = PPM * PPM * PPM
    gross = q32_signed(baseline_risk - candidate_risk, denominator)
    oracle_gross = q32_signed(baseline_risk - oracle_risk, denominator)
    second_stage = q32_unsigned(root_only_risk - oracle_risk, denominator)
    terminal_regret = q32_unsigned(candidate_risk - oracle_risk, denominator)
    root_cost = root["decision_cost_milliunits"] * Q32
    expected_followup_cost = q32_unsigned(expected_followup_cost_numerator, PPM * PPM)
    total_cost = root_cost + expected_followup_cost
    net = gross - total_cost
    expected_followup_count = q32_unsigned(followup_probability_numerator, PPM * PPM)
    expected_latency = root["expected_latency_ms"] + round_ratio(expected_followup_latency_numerator, PPM * PPM)
    expected_energy = root["expected_energy_mj"] + round_ratio(expected_followup_energy_numerator, PPM * PPM)
    unit = evaluator["independent_unit"]

    return {
        "episode_id": candidate["episode_id"],
        "independent_unit": {
            "target_id": unit["target_id"],
            "session_id": unit["session_id"],
            "trajectory_id": unit["trajectory_id"],
            "sensor_rig_id": unit["sensor_rig_id"],
        },
        "root_proposal_id": candidate["root_proposal_id"],
        "baseline_optimal_action_id": baseline_action,
        "baseline_bayes_risk_numerator_ppm_cubed": baseline_risk,
        "candidate_expected_terminal_risk_numerator_ppm_cubed": candidate_risk,
        "oracle_terminal_risk_numerator_ppm_cubed": oracle_risk,
        "root_only_oracle_risk_numerator_ppm_cubed": root_only_risk,
        "sequential_gross_evsi_q32_milliunits": gross,
        "oracle_sequential_gross_evsi_q32_milliunits": oracle_gross,
        "second_stage_incremental_oracle_value_q32_milliunits": second_stage,
        "terminal_action_regret_q32_milliunits": terminal_regret,
        "root_decision_cost_q32_milliunits": root_cost,
        "expected_follow_up_decision_cost_q32_milliunits": expected_followup_cost,
        "total_expected_decision_cost_q32_milliunits": total_cost,
        "sequential_net_evsi_q32_milliunits": net,
        "expected_follow_up_count_q32": expected_followup_count,
        "expected_latency_ms": expected_latency,
        "worst_path_latency_ms": worst_path_latency,
        "expected_energy_mj": expected_energy,
        "worst_path_energy_mj": worst_path_energy,
        "resource_feasible_on_all_positive_probability_paths": all_paths_feasible,
        "independent_root_from_current_evidence": not bool(set(root["dependencies"]) & set(evaluator["current_evidence_dependencies"])),
        "paths": paths,
    }


def score(candidate: dict, evaluator: dict) -> dict:
    require(candidate["schema_version"] == evaluator["schema_version"] == 1, "schema mismatch")
    require(candidate["benchmark_id"] == evaluator["benchmark_id"], "benchmark identity mismatch")
    require(bool(candidate["candidate_id"]) and bool(candidate["candidate_run_id"])
            and bool(evaluator["rights_record_id"]), "candidate/evaluator identity missing")
    cids = [row["episode_id"] for row in candidate["episodes"]]
    eids = [row["episode_id"] for row in evaluator["episodes"]]
    require(bool(cids) and len(cids) == len(set(cids))
            and len(eids) == len(set(eids)) and set(cids) == set(eids),
            "candidate/evaluator episode IDs differ or duplicate")
    hidden = {row["episode_id"]: row for row in evaluator["episodes"]}
    receipts = [evaluate_episode(row, hidden[row["episode_id"]]) for row in candidate["episodes"]]
    return {
        "schema_version": 1,
        "benchmark_id": candidate["benchmark_id"],
        "candidate_id": candidate["candidate_id"],
        "candidate_run_id": candidate["candidate_run_id"],
        "probability_scale": "PPM; priors and each conditional outcome likelihood vector sum to 1,000,000",
        "loss_scale": "milli-loss units for action losses and observation costs",
        "independent_unit": "evaluator-owned target/session/trajectory/sensor_rig; frames are not independent",
        "episodes": len(receipts),
        "policy_receipts": receipts,
        "claim_boundary": "offline two-stage policy evaluator; values are conditional on hidden priors, losses and conditional likelihoods; no runtime sensor command or maneuver authority",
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
        raise SystemExit(f"space-sequential-evsi-challenger: {error}")
