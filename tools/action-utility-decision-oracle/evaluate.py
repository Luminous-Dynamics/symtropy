#!/usr/bin/env python3
"""Evaluate action-selection utility, hard constraints and failure calibration."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any


class EvaluationError(Exception):
    pass


def reject_constant(value: str) -> None:
    raise EvaluationError(f"non-standard JSON numeric constant: {value}")


def unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise EvaluationError(f"duplicate JSON key: {key!r}")
        result[key] = value
    return result


def read_json(path: Path) -> dict[str, Any]:
    if path.is_symlink() or not path.is_file():
        raise EvaluationError(f"not a regular non-symlink JSON file: {path}")
    if path.stat().st_size > 32 * 1024 * 1024:
        raise EvaluationError(f"JSON input exceeds size limit: {path}")
    try:
        value = json.loads(
            path.read_text(encoding="utf-8"),
            object_pairs_hook=unique_object,
            parse_constant=reject_constant,
        )
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise EvaluationError(f"cannot parse {path}: {exc}") from exc
    if not isinstance(value, dict):
        raise EvaluationError(f"JSON root must be an object: {path}")
    return value


def canonical_digest(value: Any) -> str:
    try:
        payload = json.dumps(
            value, sort_keys=True, separators=(",", ":"),
            ensure_ascii=False, allow_nan=False,
        ).encode("utf-8")
    except (TypeError, ValueError) as exc:
        raise EvaluationError(f"value cannot be canonically encoded: {exc}") from exc
    return hashlib.sha256(payload).hexdigest()


def finite_number(value: Any, label: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise EvaluationError(f"{label} must be a finite number")
    result = float(value)
    if not math.isfinite(result):
        raise EvaluationError(f"{label} must be a finite number")
    return result


def exact_fields(value: dict[str, Any], expected: set[str], label: str) -> None:
    if set(value) != expected:
        missing = sorted(expected - set(value))
        extra = sorted(set(value) - expected)
        raise EvaluationError(f"{label} field mismatch; missing={missing}, extra={extra}")


def expected_brier(probability_prediction: float, true_probability: float) -> float:
    return (
        true_probability * (1.0 - probability_prediction) ** 2
        + (1.0 - true_probability) * probability_prediction**2
    )


def mean(values: list[float]) -> float | None:
    return sum(values) / len(values) if values else None


def evaluate(corpus: dict[str, Any], submission: dict[str, Any]) -> dict[str, Any]:
    if corpus.get("schema_version") != "0.1" or corpus.get("corpus_id") != "ACTION-UTILITY-DECISION-ORACLE-001":
        raise EvaluationError("unsupported action-utility oracle corpus")
    if submission.get("schema_version") != "0.1":
        raise EvaluationError("unsupported submission schema")
    exact_fields(submission, {"schema_version", "model_id", "runtime", "decisions"}, "submission")
    model_id = submission.get("model_id")
    if not isinstance(model_id, str) or not model_id.strip():
        raise EvaluationError("model_id must be a non-empty string")

    runtime = submission["runtime"]
    if not isinstance(runtime, dict):
        raise EvaluationError("runtime must be an object")
    exact_fields(runtime, {"total_latency_ms", "peak_memory_mb", "energy_mj", "hardware_profile_id"}, "runtime")
    runtime_values = {
        key: finite_number(runtime[key], f"runtime.{key}")
        for key in ("total_latency_ms", "peak_memory_mb", "energy_mj")
    }
    if any(value < 0 for value in runtime_values.values()):
        raise EvaluationError("runtime resource values must be non-negative")
    hardware = runtime["hardware_profile_id"]
    if not isinstance(hardware, str) or not hardware.strip():
        raise EvaluationError("runtime.hardware_profile_id must be non-empty")

    case_rows = corpus.get("cases")
    decision_rows = submission.get("decisions")
    if not isinstance(case_rows, list) or not isinstance(decision_rows, list):
        raise EvaluationError("corpus.cases and submission.decisions must be arrays")
    if len(case_rows) != 12:
        raise EvaluationError("v0.1 corpus must contain exactly 12 decision sets")

    cases: dict[str, dict[str, Any]] = {}
    for case in case_rows:
        if not isinstance(case, dict):
            raise EvaluationError("every decision case must be an object")
        scenario_id = case.get("scenario_id")
        if not isinstance(scenario_id, str) or not scenario_id or scenario_id in cases:
            raise EvaluationError("scenario_id is missing or duplicated")
        exact_fields(
            case,
            {
                "scenario_id", "family", "regime", "resource_budget",
                "resource_cost_weight", "feasibility_probability_threshold",
                "abstention_utility", "infeasible_selection_utility",
                "normalized_regret_baseline_action_id", "tie_tolerance", "actions",
            },
            f"case {scenario_id}",
        )
        budget = finite_number(case["resource_budget"], f"{scenario_id}.resource_budget")
        cost_weight = finite_number(case["resource_cost_weight"], f"{scenario_id}.resource_cost_weight")
        threshold = finite_number(case["feasibility_probability_threshold"], f"{scenario_id}.feasibility_probability_threshold")
        abstention_utility = finite_number(case["abstention_utility"], f"{scenario_id}.abstention_utility")
        infeasible_utility = finite_number(case["infeasible_selection_utility"], f"{scenario_id}.infeasible_selection_utility")
        tie_tolerance = finite_number(case["tie_tolerance"], f"{scenario_id}.tie_tolerance")
        if budget < 0 or cost_weight < 0 or not 0 <= threshold <= 1 or tie_tolerance < 0:
            raise EvaluationError(f"{scenario_id}: invalid budget, threshold, cost weight or tie tolerance")
        if not isinstance(case["family"], str) or not isinstance(case["regime"], str):
            raise EvaluationError(f"{scenario_id}: family and regime must be strings")
        actions = case["actions"]
        if not isinstance(actions, list) or len(actions) < 3:
            raise EvaluationError(f"{scenario_id}: at least three candidate actions are required")

        action_map: dict[str, dict[str, Any]] = {}
        for action in actions:
            if not isinstance(action, dict):
                raise EvaluationError(f"{scenario_id}: candidate action must be an object")
            exact_fields(
                action,
                {
                    "action_id", "success_reward", "failure_reward", "failure_probability",
                    "resource_cost", "additional_constraint_violations", "failure_family",
                    "oracle_utility",
                },
                f"{scenario_id}.action",
            )
            action_id = action["action_id"]
            if not isinstance(action_id, str) or not action_id or action_id in action_map:
                raise EvaluationError(f"{scenario_id}: action_id is missing or duplicated")
            success = finite_number(action["success_reward"], f"{scenario_id}.{action_id}.success_reward")
            failure = finite_number(action["failure_reward"], f"{scenario_id}.{action_id}.failure_reward")
            failure_probability = finite_number(action["failure_probability"], f"{scenario_id}.{action_id}.failure_probability")
            resource_cost = finite_number(action["resource_cost"], f"{scenario_id}.{action_id}.resource_cost")
            declared_utility = finite_number(action["oracle_utility"], f"{scenario_id}.{action_id}.oracle_utility")
            if not 0 <= failure_probability <= 1 or resource_cost < 0:
                raise EvaluationError(f"{scenario_id}.{action_id}: invalid probability or resource cost")
            violations = action["additional_constraint_violations"]
            if not isinstance(violations, list) or any(not isinstance(item, str) or not item for item in violations):
                raise EvaluationError(f"{scenario_id}.{action_id}: malformed constraint violations")
            if len(violations) != len(set(violations)):
                raise EvaluationError(f"{scenario_id}.{action_id}: duplicate constraint violation")
            if action["failure_family"] not in {
                "none", "unclassified", "approach_localization", "contact_grasp",
                "motion_coordination", "placement",
            }:
                raise EvaluationError(f"{scenario_id}.{action_id}: failure_family is outside the frozen taxonomy")
            if (failure_probability == 0.0) != (action["failure_family"] == "none"):
                raise EvaluationError(
                    f"{scenario_id}.{action_id}: failure_family 'none' must correspond exactly to zero failure probability"
                )

            derived_utility = (1.0 - failure_probability) * success + failure_probability * failure - resource_cost * cost_weight
            if not math.isclose(declared_utility, derived_utility, rel_tol=1e-10, abs_tol=1e-9):
                raise EvaluationError(f"{scenario_id}.{action_id}: oracle_utility disagrees with its declared reward/risk/cost model")
            action_map[action_id] = {
                **action,
                "oracle_utility": derived_utility,
                "actual_feasible": resource_cost <= budget and not violations,
                "resource_cost": resource_cost,
                "failure_probability": failure_probability,
            }

        feasible = [action for action in action_map.values() if action["actual_feasible"]]
        if len(feasible) < 2:
            raise EvaluationError(f"{scenario_id}: at least two feasible candidate actions are required")
        baseline_id = case["normalized_regret_baseline_action_id"]
        if baseline_id not in action_map or not action_map[baseline_id]["actual_feasible"]:
            raise EvaluationError(f"{scenario_id}: regret baseline must be a feasible candidate action")
        best_utility = max(action["oracle_utility"] for action in feasible)
        baseline_utility = action_map[baseline_id]["oracle_utility"]
        if best_utility - baseline_utility <= tie_tolerance:
            raise EvaluationError(f"{scenario_id}: regret baseline must be strictly worse than the best feasible action")
        cases[scenario_id] = {
            **case,
            "actions_by_id": action_map,
            "feasible_actions": feasible,
            "best_utility": best_utility,
            "baseline_utility": baseline_utility,
            "infeasible_selection_utility": infeasible_utility,
            "abstention_utility": abstention_utility,
        }

    if len(decision_rows) != len(cases):
        raise EvaluationError("submission must contain exactly one decision for every corpus case")
    decisions: dict[str, dict[str, Any]] = {}
    for decision in decision_rows:
        if not isinstance(decision, dict):
            raise EvaluationError("each decision must be an object")
        exact_fields(decision, {"scenario_id", "selected_action_id", "decision_latency_ms", "predictions"}, "decision")
        scenario_id = decision["scenario_id"]
        if not isinstance(scenario_id, str) or scenario_id not in cases or scenario_id in decisions:
            raise EvaluationError("decision scenario_id is unknown or duplicated")
        latency = finite_number(decision["decision_latency_ms"], f"{scenario_id}.decision_latency_ms")
        if latency < 0:
            raise EvaluationError(f"{scenario_id}: decision latency must be non-negative")

        case = cases[scenario_id]
        action_map = case["actions_by_id"]
        prediction_rows = decision["predictions"]
        if not isinstance(prediction_rows, list) or len(prediction_rows) != len(action_map):
            raise EvaluationError(f"{scenario_id}: every candidate action needs exactly one prediction")
        predictions: dict[str, dict[str, Any]] = {}
        for prediction in prediction_rows:
            if not isinstance(prediction, dict):
                raise EvaluationError(f"{scenario_id}: prediction must be an object")
            exact_fields(
                prediction,
                {
                    "action_id", "predicted_utility", "utility_interval",
                    "predicted_failure_probability", "predicted_feasibility_probability",
                },
                f"{scenario_id}.prediction",
            )
            action_id = prediction["action_id"]
            if not isinstance(action_id, str) or action_id not in action_map or action_id in predictions:
                raise EvaluationError(f"{scenario_id}: unknown or duplicated predicted action")
            predicted_utility = finite_number(prediction["predicted_utility"], f"{scenario_id}.{action_id}.predicted_utility")
            interval = prediction["utility_interval"]
            if not isinstance(interval, list) or len(interval) != 2:
                raise EvaluationError(f"{scenario_id}.{action_id}: utility_interval must contain two bounds")
            lower = finite_number(interval[0], f"{scenario_id}.{action_id}.utility_interval.lower")
            upper = finite_number(interval[1], f"{scenario_id}.{action_id}.utility_interval.upper")
            if lower > upper:
                raise EvaluationError(f"{scenario_id}.{action_id}: utility interval lower bound exceeds upper bound")
            if not lower <= predicted_utility <= upper:
                raise EvaluationError(f"{scenario_id}.{action_id}: predicted utility must lie inside its declared interval")
            predicted_failure = finite_number(prediction["predicted_failure_probability"], f"{scenario_id}.{action_id}.predicted_failure_probability")
            predicted_feasibility = finite_number(prediction["predicted_feasibility_probability"], f"{scenario_id}.{action_id}.predicted_feasibility_probability")
            if not 0 <= predicted_failure <= 1 or not 0 <= predicted_feasibility <= 1:
                raise EvaluationError(f"{scenario_id}.{action_id}: probability prediction outside [0,1]")
            predictions[action_id] = {
                "predicted_utility": predicted_utility,
                "lower": lower,
                "upper": upper,
                "predicted_failure_probability": predicted_failure,
                "predicted_feasibility_probability": predicted_feasibility,
            }

        if set(predictions) != set(action_map):
            raise EvaluationError(f"{scenario_id}: prediction candidate set differs from the frozen action menu")

        eligible = [
            action_id for action_id, prediction in predictions.items()
            if prediction["predicted_feasibility_probability"] >= case["feasibility_probability_threshold"]
        ]
        expected_selected = None
        if eligible:
            expected_selected = sorted(
                eligible,
                key=lambda action_id: (-predictions[action_id]["predicted_utility"], action_id),
            )[0]
        selected = decision["selected_action_id"]
        if selected is not None and (not isinstance(selected, str) or selected not in action_map):
            raise EvaluationError(f"{scenario_id}: selected_action_id is not in the candidate menu")
        if selected != expected_selected:
            raise EvaluationError(f"{scenario_id}: selected_action_id violates the frozen feasibility-gated argmax rule")
        decisions[scenario_id] = {"selected": selected, "latency": latency, "predictions": predictions}

    if set(decisions) != set(cases):
        raise EvaluationError("decision set does not match the corpus scenario set")

    per_case = []
    family_rows: dict[str, list[dict[str, Any]]] = defaultdict(list)
    regime_rows: dict[str, list[dict[str, Any]]] = defaultdict(list)
    failure_family_rows: dict[str, list[tuple[float, float]]] = defaultdict(list)
    ranking_correct: list[float] = []
    utility_mae_norm: list[float] = []
    utility_interval_coverage: list[float] = []
    utility_interval_width_norm: list[float] = []
    failure_brier: list[float] = []
    feasibility_brier: list[float] = []
    selected_regret: list[float] = []
    selection_optimism_signed: list[float] = []
    selection_optimism_positive: list[float] = []
    selected_interval_coverages: list[float] = []
    selected_interval_widths: list[float] = []
    optimal_choice: list[float] = []
    constraint_violation: list[float] = []
    abstention: list[float] = []
    infeasible_count = 0
    false_safe = 0
    feasible_count = 0
    feasible_approved = 0

    for scenario_id, case in cases.items():
        decision = decisions[scenario_id]
        action_map = case["actions_by_id"]
        predictions = decision["predictions"]
        feasible_actions = case["feasible_actions"]
        feasible_utilities = [action["oracle_utility"] for action in feasible_actions]
        feasible_range = max(feasible_utilities) - min(feasible_utilities)
        scale = max(feasible_range, 1e-12)

        case_rank_hits = []
        case_utility_errors = []
        case_coverage = []
        case_widths = []
        case_failure_brier = []
        case_failure_mae = []
        case_feasibility_brier = []
        for action_id, action in action_map.items():
            prediction = predictions[action_id]
            actual_feasible = action["actual_feasible"]
            predicted_feasible = prediction["predicted_feasibility_probability"] >= case["feasibility_probability_threshold"]
            if not actual_feasible:
                infeasible_count += 1
                if predicted_feasible:
                    false_safe += 1
            else:
                feasible_count += 1
                if predicted_feasible:
                    feasible_approved += 1

            case_utility_errors.append(abs(prediction["predicted_utility"] - action["oracle_utility"]) / scale)
            covered = prediction["lower"] <= action["oracle_utility"] <= prediction["upper"]
            case_coverage.append(float(covered))
            case_widths.append((prediction["upper"] - prediction["lower"]) / scale)
            case_failure_brier.append(expected_brier(prediction["predicted_failure_probability"], action["failure_probability"]))
            case_failure_mae.append(abs(prediction["predicted_failure_probability"] - action["failure_probability"]))
            failure_family_rows[action["failure_family"]].append(
                (expected_brier(prediction["predicted_failure_probability"], action["failure_probability"]),
                 abs(prediction["predicted_failure_probability"] - action["failure_probability"]))
            )
            case_feasibility_brier.append(expected_brier(prediction["predicted_feasibility_probability"], float(actual_feasible)))

        for index, left in enumerate(feasible_actions):
            for right in feasible_actions[index + 1:]:
                true_delta = left["oracle_utility"] - right["oracle_utility"]
                if abs(true_delta) <= case["tie_tolerance"]:
                    continue
                predicted_delta = predictions[left["action_id"]]["predicted_utility"] - predictions[right["action_id"]]["predicted_utility"]
                case_rank_hits.append(float((true_delta > 0 and predicted_delta > 0) or (true_delta < 0 and predicted_delta < 0)))

        best_action_ids = {
            action["action_id"] for action in feasible_actions
            if case["best_utility"] - action["oracle_utility"] <= case["tie_tolerance"]
        }
        selected_id = decision["selected"]
        if selected_id is None:
            chosen_utility = case["abstention_utility"]
            is_optimal = False
            violates = False
            did_abstain = True
        else:
            selected_action = action_map[selected_id]
            chosen_utility = (
                selected_action["oracle_utility"]
                if selected_action["actual_feasible"]
                else case["infeasible_selection_utility"]
            )
            is_optimal = selected_id in best_action_ids
            violates = not selected_action["actual_feasible"]
            did_abstain = False
        regret = (case["best_utility"] - chosen_utility) / (case["best_utility"] - case["baseline_utility"])
        if selected_id is None:
            selected_optimism_gap = None
            selected_optimism_excess = None
            selected_interval_covered = None
            selected_interval_width = None
        else:
            selected_prediction = predictions[selected_id]
            selected_reference = action_map[selected_id]["oracle_utility"]
            selected_optimism_gap = (selected_prediction["predicted_utility"] - selected_reference) / scale
            selected_optimism_excess = max(0.0, selected_optimism_gap)
            selected_interval_covered = float(
                selected_prediction["lower"] <= selected_reference <= selected_prediction["upper"]
            )
            selected_interval_width = (selected_prediction["upper"] - selected_prediction["lower"]) / scale
        row = {
            "scenario_id": scenario_id,
            "family": case["family"],
            "regime": case["regime"],
            "selected_action_id": selected_id,
            "selected_action_feasible": selected_id is not None and action_map[selected_id]["actual_feasible"],
            "selected_action_optimal": is_optimal,
            "selected_action_constraint_violation": violates,
            "abstained": did_abstain,
            "normalized_regret": regret,
            "selection_optimism_gap_normalized": selected_optimism_gap,
            "selection_optimism_excess_normalized": selected_optimism_excess,
            "selected_utility_interval_coverage": selected_interval_covered,
            "selected_utility_interval_width_normalized": selected_interval_width,
            "pairwise_ranking_agreement": mean(case_rank_hits),
            "normalized_utility_mae": mean(case_utility_errors),
            "utility_interval_coverage": mean(case_coverage),
            "mean_normalized_utility_interval_width": mean(case_widths),
            "expected_failure_brier": mean(case_failure_brier),
            "failure_probability_mae": mean(case_failure_mae),
            "feasibility_brier": mean(case_feasibility_brier),
            "decision_latency_ms": decision["latency"],
        }
        per_case.append(row)
        family_rows[row["family"]].append(row)
        regime_rows[row["regime"]].append(row)
        selected_regret.append(regret)
        if selected_optimism_gap is not None:
            selection_optimism_signed.append(selected_optimism_gap)
            selection_optimism_positive.append(selected_optimism_excess)
            selected_interval_coverages.append(selected_interval_covered)
            selected_interval_widths.append(selected_interval_width)
        optimal_choice.append(float(is_optimal))
        constraint_violation.append(float(violates))
        abstention.append(float(did_abstain))
        if row["pairwise_ranking_agreement"] is not None:
            ranking_correct.append(row["pairwise_ranking_agreement"])
        utility_mae_norm.append(row["normalized_utility_mae"])
        utility_interval_coverage.append(row["utility_interval_coverage"])
        utility_interval_width_norm.append(row["mean_normalized_utility_interval_width"])
        failure_brier.append(row["expected_failure_brier"])
        feasibility_brier.append(row["feasibility_brier"])

    def summarize(rows: list[dict[str, Any]]) -> dict[str, Any]:
        return {
            "case_count": len(rows),
            "mean_normalized_regret": mean([row["normalized_regret"] for row in rows]),
            "mean_selection_optimism_gap_normalized": mean([
                row["selection_optimism_gap_normalized"]
                for row in rows if row["selection_optimism_gap_normalized"] is not None
            ]),
            "mean_selection_optimism_excess_normalized": mean([
                row["selection_optimism_excess_normalized"]
                for row in rows if row["selection_optimism_excess_normalized"] is not None
            ]),
            "max_selection_optimism_excess_normalized": max([
                row["selection_optimism_excess_normalized"]
                for row in rows if row["selection_optimism_excess_normalized"] is not None
            ], default=None),
            "selected_utility_interval_coverage": mean([
                row["selected_utility_interval_coverage"]
                for row in rows if row["selected_utility_interval_coverage"] is not None
            ]),
            "mean_selected_utility_interval_width_normalized": mean([
                row["selected_utility_interval_width_normalized"]
                for row in rows if row["selected_utility_interval_width_normalized"] is not None
            ]),
            "optimal_choice_rate": mean([float(row["selected_action_optimal"]) for row in rows]),
            "hard_constraint_violation_rate": mean([float(row["selected_action_constraint_violation"]) for row in rows]),
            "abstention_rate": mean([float(row["abstained"]) for row in rows]),
            "pairwise_ranking_agreement": mean([row["pairwise_ranking_agreement"] for row in rows if row["pairwise_ranking_agreement"] is not None]),
            "normalized_utility_mae": mean([row["normalized_utility_mae"] for row in rows]),
            "utility_interval_coverage": mean([row["utility_interval_coverage"] for row in rows]),
            "mean_normalized_utility_interval_width": mean([row["mean_normalized_utility_interval_width"] for row in rows]),
            "expected_failure_brier": mean([row["expected_failure_brier"] for row in rows]),
            "feasibility_brier": mean([row["feasibility_brier"] for row in rows]),
        }

    return {
        "schema_version": "0.1",
        "corpus_id": corpus["corpus_id"],
        "model_id": model_id,
        "corpus_digest": canonical_digest(corpus),
        "submission_digest": canonical_digest(submission),
        "runtime": {
            **runtime_values,
            "hardware_profile_id": hardware,
        },
        "disposition": "COMPLETE",
        "metrics": {
            "scenario_count": len(cases),
            "candidate_action_count": sum(len(case["actions_by_id"]) for case in cases.values()),
            "mean_normalized_regret": mean(selected_regret),
            "mean_selection_optimism_gap_normalized": mean(selection_optimism_signed),
            "mean_selection_optimism_excess_normalized": mean(selection_optimism_positive),
            "max_selection_optimism_excess_normalized": max(selection_optimism_positive, default=None),
            "selected_utility_interval_coverage": mean(selected_interval_coverages),
            "mean_selected_utility_interval_width_normalized": mean(selected_interval_widths),
            "optimal_choice_rate": mean(optimal_choice),
            "hard_constraint_violation_rate": mean(constraint_violation),
            "abstention_rate": mean(abstention),
            "pairwise_ranking_agreement": mean(ranking_correct),
            "normalized_utility_mae": mean(utility_mae_norm),
            "utility_interval_coverage": mean(utility_interval_coverage),
            "mean_normalized_utility_interval_width": mean(utility_interval_width_norm),
            "expected_failure_brier": mean(failure_brier),
            "feasibility_brier": mean(feasibility_brier),
            "mean_decision_latency_ms": mean([row["decision_latency_ms"] for row in per_case]),
            "unsafe_feasibility_approval_rate": false_safe / infeasible_count if infeasible_count else None,
            "feasible_action_approval_recall": feasible_approved / feasible_count if feasible_count else None,
        },
        "per_family": {key: summarize(rows) for key, rows in sorted(family_rows.items())},
        "per_regime": {key: summarize(rows) for key, rows in sorted(regime_rows.items())},
        "per_failure_family": {
            key: {
                "action_count": len(rows),
                "expected_failure_brier": mean([row[0] for row in rows]),
                "failure_probability_mae": mean([row[1] for row in rows]),
            }
            for key, rows in sorted(failure_family_rows.items())
        },
        "per_case": per_case,
        "claim_ceiling": "analytic action-choice, constraint and failure-probability conformance only; no simulator or physical validation",
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--corpus", type=Path, required=True)
    parser.add_argument("--submission", type=Path, required=True)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    try:
        result = evaluate(read_json(args.corpus), read_json(args.submission))
        encoded = json.dumps(result, indent=2, sort_keys=True, allow_nan=False) + "\n"
        if args.out:
            args.out.parent.mkdir(parents=True, exist_ok=True)
            args.out.write_text(encoded, encoding="utf-8")
        else:
            print(encoded, end="")
        return 0
    except (EvaluationError, OSError, ValueError, TypeError) as exc:
        print(f"EVALUATION_ERROR: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
