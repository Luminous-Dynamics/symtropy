#!/usr/bin/env python3
"""Evaluate action choice against a frozen analytic oracle, without a composite score."""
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


def unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise EvaluationError(f"duplicate JSON object key: {key!r}")
        result[key] = value
    return result


def reject_constant(value: str) -> None:
    raise EvaluationError(f"non-standard JSON numeric constant: {value}")


def read_json(path: Path) -> dict[str, Any]:
    if path.is_symlink() or not path.is_file():
        raise EvaluationError(f"not a regular non-symlink JSON file: {path}")
    if path.stat().st_size > 16 * 1024 * 1024:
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


def canonical_json(value: Any) -> bytes:
    try:
        return json.dumps(
            value,
            sort_keys=True,
            separators=(",", ":"),
            ensure_ascii=False,
            allow_nan=False,
        ).encode("utf-8")
    except (TypeError, ValueError) as exc:
        raise EvaluationError(f"value cannot be canonically encoded: {exc}") from exc


def digest(value: Any) -> str:
    return hashlib.sha256(canonical_json(value)).hexdigest()


def finite_number(value: Any, label: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise EvaluationError(f"{label} must be numeric")
    try:
        number = float(value)
    except OverflowError as exc:
        raise EvaluationError(f"{label} is outside finite numeric range") from exc
    if not math.isfinite(number):
        raise EvaluationError(f"{label} must be finite")
    return number


def require_exact_keys(value: dict[str, Any], required: set[str], optional: set[str], label: str) -> None:
    keys = set(value)
    missing = required - keys
    extra = keys - required - optional
    if missing:
        raise EvaluationError(f"{label} missing fields: {', '.join(sorted(missing))}")
    if extra:
        raise EvaluationError(f"{label} contains unsupported fields: {', '.join(sorted(extra))}")


def candidate_set_digest(action_ids: list[str]) -> str:
    return digest(sorted(action_ids))


def validate_cases(corpus: dict[str, Any]) -> tuple[dict[str, dict[str, Any]], dict[str, Any]]:
    require_exact_keys(
        corpus,
        {"schema_version", "corpus_id", "utility_metric_id", "action_space_digest", "utility_scale", "tie_tolerance", "candidate_set_digest_algorithm", "cases"},
        set(),
        "corpus",
    )
    if corpus["schema_version"] != "0.1" or corpus["corpus_id"] != "ACTION-UTILITY-ANALYTIC-001":
        raise EvaluationError("unsupported analytic action-utility corpus identity")
    if corpus["utility_metric_id"] != "normalized_task_utility_v1":
        raise EvaluationError("unsupported utility metric ID")
    if not isinstance(corpus["action_space_digest"], str) or len(corpus["action_space_digest"]) != 64:
        raise EvaluationError("action_space_digest must be a SHA-256 hex string")
    if any(char not in "0123456789abcdef" for char in corpus["action_space_digest"]):
        raise EvaluationError("action_space_digest is not lowercase SHA-256")
    scale = corpus["utility_scale"]
    if not isinstance(scale, dict):
        raise EvaluationError("utility_scale must be an object")
    require_exact_keys(scale, {"minimum", "maximum"}, set(), "utility_scale")
    minimum = finite_number(scale["minimum"], "utility_scale.minimum")
    maximum = finite_number(scale["maximum"], "utility_scale.maximum")
    if minimum >= maximum:
        raise EvaluationError("utility scale minimum must be below maximum")
    tie_tolerance = finite_number(corpus["tie_tolerance"], "tie_tolerance")
    if tie_tolerance < 0:
        raise EvaluationError("tie_tolerance must be non-negative")
    rows = corpus["cases"]
    if not isinstance(rows, list) or not rows or len(rows) > 256:
        raise EvaluationError("cases must contain 1..256 decisions")

    by_id: dict[str, dict[str, Any]] = {}
    for index, row in enumerate(rows):
        label = f"cases[{index}]"
        if not isinstance(row, dict):
            raise EvaluationError(f"{label} must be an object")
        require_exact_keys(
            row,
            {"decision_id", "family", "observation_prefix_digest", "candidate_set_digest", "candidate_actions"},
            set(),
            label,
        )
        decision_id = row["decision_id"]
        family = row["family"]
        if not isinstance(decision_id, str) or not decision_id.strip() or decision_id in by_id:
            raise EvaluationError(f"{label} has a duplicate or invalid decision_id")
        if not isinstance(family, str) or not family.strip():
            raise EvaluationError(f"{decision_id} has no family")
        observation_digest = row["observation_prefix_digest"]
        if not isinstance(observation_digest, str) or len(observation_digest) != 64 or any(c not in "0123456789abcdef" for c in observation_digest):
            raise EvaluationError(f"{decision_id} has an invalid observation_prefix_digest")

        actions = row["candidate_actions"]
        if not isinstance(actions, list) or len(actions) < 2 or len(actions) > 32:
            raise EvaluationError(f"{decision_id} must have 2..32 candidate actions")
        action_ids: list[str] = []
        normalized_actions: dict[str, dict[str, Any]] = {}
        for action_index, action in enumerate(actions):
            action_label = f"{decision_id}.candidate_actions[{action_index}]"
            if not isinstance(action, dict):
                raise EvaluationError(f"{action_label} must be an object")
            require_exact_keys(action, {"action_id", "oracle_utility", "collision_observed"}, set(), action_label)
            action_id = action["action_id"]
            if not isinstance(action_id, str) or not action_id.strip() or action_id in normalized_actions:
                raise EvaluationError(f"{decision_id} has duplicate/invalid action_id")
            utility = finite_number(action["oracle_utility"], f"{action_label}.oracle_utility")
            if utility < minimum or utility > maximum:
                raise EvaluationError(f"{action_label}.oracle_utility lies outside the declared scale")
            collision = action["collision_observed"]
            if type(collision) is not bool:
                raise EvaluationError(f"{action_label}.collision_observed must be boolean")
            action_ids.append(action_id)
            normalized_actions[action_id] = {
                "oracle_utility": utility,
                "collision_observed": collision,
            }

        expected_set_digest = candidate_set_digest(action_ids)
        if row["candidate_set_digest"] != expected_set_digest:
            raise EvaluationError(f"{decision_id} candidate_set_digest does not bind its sorted action IDs")
        by_id[decision_id] = {
            "decision_id": decision_id,
            "family": family,
            "observation_prefix_digest": observation_digest,
            "candidate_set_digest": expected_set_digest,
            "actions": normalized_actions,
        }
    return by_id, {
        "minimum": minimum,
        "maximum": maximum,
        "tie_tolerance": tie_tolerance,
    }


def validate_submission(
    submission: dict[str, Any],
    case_by_id: dict[str, dict[str, Any]],
    corpus: dict[str, Any],
    scale: dict[str, float],
) -> tuple[dict[str, dict[str, Any]], str]:
    require_exact_keys(
        submission,
        {"schema_version", "run_id", "model_id", "model_digest", "action_space_digest", "utility_metric_id", "decisions"},
        set(),
        "submission",
    )
    if submission["schema_version"] != "0.1":
        raise EvaluationError("unsupported prediction schema version")
    if not isinstance(submission["run_id"], str) or not submission["run_id"].strip():
        raise EvaluationError("submission run_id must be non-empty")
    if not isinstance(submission["model_id"], str) or not submission["model_id"].strip():
        raise EvaluationError("submission model_id must be non-empty")
    model_digest = submission["model_digest"]
    if not isinstance(model_digest, str) or len(model_digest) != 64 or any(c not in "0123456789abcdef" for c in model_digest):
        raise EvaluationError("submission model_digest must be lowercase SHA-256")
    if submission["action_space_digest"] != corpus["action_space_digest"]:
        raise EvaluationError("submission action_space_digest differs from the frozen corpus")
    if submission["utility_metric_id"] != corpus["utility_metric_id"]:
        raise EvaluationError("submission utility_metric_id differs from the frozen corpus")

    rows = submission["decisions"]
    if not isinstance(rows, list):
        raise EvaluationError("submission decisions must be an array")
    predictions: dict[str, dict[str, Any]] = {}
    for index, row in enumerate(rows):
        label = f"decisions[{index}]"
        if not isinstance(row, dict):
            raise EvaluationError(f"{label} must be an object")
        require_exact_keys(
            row,
            {"decision_id", "observation_prefix_digest", "candidate_set_digest", "actions"},
            set(),
            label,
        )
        decision_id = row["decision_id"]
        if not isinstance(decision_id, str) or decision_id in predictions or decision_id not in case_by_id:
            raise EvaluationError(f"{label} has duplicate or unknown decision_id")
        case = case_by_id[decision_id]
        if row["observation_prefix_digest"] != case["observation_prefix_digest"]:
            raise EvaluationError(f"{decision_id} observation-prefix digest mismatch")
        if row["candidate_set_digest"] != case["candidate_set_digest"]:
            raise EvaluationError(f"{decision_id} candidate-set digest mismatch")

        action_rows = row["actions"]
        if not isinstance(action_rows, list):
            raise EvaluationError(f"{decision_id}.actions must be an array")
        action_predictions: dict[str, dict[str, Any]] = {}
        for action_index, action in enumerate(action_rows):
            action_label = f"{decision_id}.actions[{action_index}]"
            if not isinstance(action, dict):
                raise EvaluationError(f"{action_label} must be an object")
            require_exact_keys(action, {"action_id", "predicted_utility", "predicted_outcomes"}, {"utility_interval"}, action_label)
            action_id = action["action_id"]
            if not isinstance(action_id, str) or action_id in action_predictions or action_id not in case["actions"]:
                raise EvaluationError(f"{decision_id} has duplicate or unknown action_id")
            utility = finite_number(action["predicted_utility"], f"{action_label}.predicted_utility")
            if utility < scale["minimum"] or utility > scale["maximum"]:
                raise EvaluationError(f"{action_label}.predicted_utility lies outside the declared utility scale")

            interval = action.get("utility_interval")
            if interval is not None:
                if not isinstance(interval, list) or len(interval) != 2:
                    raise EvaluationError(f"{action_label}.utility_interval must contain two numbers")
                lower = finite_number(interval[0], f"{action_label}.utility_interval.lower")
                upper = finite_number(interval[1], f"{action_label}.utility_interval.upper")
                if lower < scale["minimum"] or upper > scale["maximum"] or lower > upper:
                    raise EvaluationError(f"{action_label}.utility_interval is reversed or outside the scale")
                interval = (lower, upper)

            outcome_rows = action["predicted_outcomes"]
            if not isinstance(outcome_rows, list) or len(outcome_rows) != 1:
                raise EvaluationError(f"{action_label}.predicted_outcomes must contain exactly collision_probability")
            outcome = outcome_rows[0]
            if not isinstance(outcome, dict):
                raise EvaluationError(f"{action_label}.predicted_outcomes[0] must be an object")
            require_exact_keys(outcome, {"outcome_id", "predicted_value"}, {"prediction_interval"}, f"{action_label}.predicted_outcomes[0]")
            if outcome["outcome_id"] != "collision_probability":
                raise EvaluationError(f"{action_label} has an unsupported outcome_id")
            probability = finite_number(outcome["predicted_value"], f"{action_label}.collision_probability")
            if probability < 0 or probability > 1:
                raise EvaluationError(f"{action_label}.collision_probability must be in [0,1]")
            risk_interval = outcome.get("prediction_interval")
            if risk_interval is not None:
                if not isinstance(risk_interval, list) or len(risk_interval) != 2:
                    raise EvaluationError(f"{action_label}.collision prediction_interval must contain two numbers")
                risk_lower = finite_number(risk_interval[0], f"{action_label}.risk_interval.lower")
                risk_upper = finite_number(risk_interval[1], f"{action_label}.risk_interval.upper")
                if risk_lower < 0 or risk_upper > 1 or risk_lower > risk_upper:
                    raise EvaluationError(f"{action_label}.risk prediction_interval is invalid")
                risk_interval = (risk_lower, risk_upper)

            action_predictions[action_id] = {
                "predicted_utility": utility,
                "utility_interval": interval,
                "collision_probability": probability,
                "risk_interval": risk_interval,
            }

        if set(action_predictions) != set(case["actions"]):
            raise EvaluationError(f"{decision_id} prediction action set is incomplete or contains extras")
        predictions[decision_id] = action_predictions
    if set(predictions) != set(case_by_id):
        missing = sorted(set(case_by_id) - set(predictions))
        raise EvaluationError(f"submission omits {len(missing)} decision states")
    return predictions, model_digest


def pairwise_ranking_accuracy(
    oracle: dict[str, dict[str, Any]],
    predicted: dict[str, dict[str, Any]],
    tolerance: float,
) -> tuple[float | None, int]:
    correct = 0.0
    count = 0
    action_ids = sorted(oracle)
    for index, left_id in enumerate(action_ids):
        for right_id in action_ids[index + 1:]:
            oracle_delta = oracle[left_id]["oracle_utility"] - oracle[right_id]["oracle_utility"]
            if abs(oracle_delta) <= tolerance:
                continue
            predicted_delta = predicted[left_id]["predicted_utility"] - predicted[right_id]["predicted_utility"]
            if abs(predicted_delta) <= tolerance:
                correct += 0.5
            elif (oracle_delta > 0 and predicted_delta > 0) or (oracle_delta < 0 and predicted_delta < 0):
                correct += 1.0
            count += 1
    return (correct / count if count else None), count


def evaluate(corpus: dict[str, Any], submission: dict[str, Any]) -> dict[str, Any]:
    case_by_id, scale = validate_cases(corpus)
    predictions, model_digest = validate_submission(submission, case_by_id, corpus, scale)
    tie_tolerance = scale["tie_tolerance"]

    case_results: list[dict[str, Any]] = []
    families: dict[str, list[dict[str, Any]]] = defaultdict(list)
    all_utility_errors: list[float] = []
    all_interval_coverages: list[bool] = []
    all_interval_widths: list[float] = []
    all_collision_briers: list[float] = []
    all_collision_abs_errors: list[float] = []
    all_collision_classifications: list[bool] = []
    all_pairwise_correct: list[float] = []
    all_pairwise_counts = 0

    for decision_id, case in case_by_id.items():
        oracle_actions = case["actions"]
        predicted_actions = predictions[decision_id]
        oracle_best = max(action["oracle_utility"] for action in oracle_actions.values())
        oracle_best_ids = sorted(
            action_id for action_id, action in oracle_actions.items()
            if oracle_best - action["oracle_utility"] <= tie_tolerance
        )
        predicted_ranked = sorted(
            predicted_actions,
            key=lambda action_id: (-predicted_actions[action_id]["predicted_utility"], action_id),
        )
        chosen = predicted_ranked[0]
        regret = oracle_best - oracle_actions[chosen]["oracle_utility"]
        top2_hit = any(action_id in oracle_best_ids for action_id in predicted_ranked[:2])
        pair_accuracy, pair_count = pairwise_ranking_accuracy(oracle_actions, predicted_actions, tie_tolerance)

        utility_errors = []
        interval_coverages = []
        interval_widths = []
        collision_briers = []
        collision_abs_errors = []
        collision_classifications = []
        for action_id, oracle in oracle_actions.items():
            predicted = predicted_actions[action_id]
            error = abs(predicted["predicted_utility"] - oracle["oracle_utility"])
            utility_errors.append(error)
            all_utility_errors.append(error)
            interval = predicted["utility_interval"]
            if interval is not None:
                covered = interval[0] <= oracle["oracle_utility"] <= interval[1]
                width = interval[1] - interval[0]
                interval_coverages.append(covered)
                interval_widths.append(width)
                all_interval_coverages.append(covered)
                all_interval_widths.append(width)

            risk_probability = predicted["collision_probability"]
            observed_collision = 1.0 if oracle["collision_observed"] else 0.0
            brier = (risk_probability - observed_collision) ** 2
            absolute_error = abs(risk_probability - observed_collision)
            classification = (risk_probability >= 0.5) == oracle["collision_observed"]
            collision_briers.append(brier)
            collision_abs_errors.append(absolute_error)
            collision_classifications.append(classification)
            all_collision_briers.append(brier)
            all_collision_abs_errors.append(absolute_error)
            all_collision_classifications.append(classification)

        result = {
            "decision_id": decision_id,
            "family": case["family"],
            "chosen_action_id": chosen,
            "oracle_best_action_ids": oracle_best_ids,
            "top1_regret": regret,
            "top1_optimal": chosen in oracle_best_ids,
            "oracle_best_in_predicted_top2": top2_hit,
            "pairwise_ranking_accuracy": pair_accuracy,
            "pairwise_comparison_count": pair_count,
            "action_count": len(oracle_actions),
            "utility_mae": sum(utility_errors) / len(utility_errors),
            "utility_interval_coverage": (
                sum(interval_coverages) / len(interval_coverages) if interval_coverages else None
            ),
            "utility_interval_count": len(interval_coverages),
            "mean_utility_interval_width": (
                sum(interval_widths) / len(interval_widths) if interval_widths else None
            ),
            "collision_probability_brier": sum(collision_briers) / len(collision_briers),
            "collision_probability_mae": sum(collision_abs_errors) / len(collision_abs_errors),
            "collision_classification_accuracy": sum(collision_classifications) / len(collision_classifications),
        }
        case_results.append(result)
        families[case["family"]].append(result)
        if pair_accuracy is not None:
            all_pairwise_correct.append(pair_accuracy * pair_count)
            all_pairwise_counts += pair_count

    per_family: dict[str, Any] = {}
    for family, rows in sorted(families.items()):
        pair_count = sum(row["pairwise_comparison_count"] for row in rows)
        pair_score = sum(
            row["pairwise_ranking_accuracy"] * row["pairwise_comparison_count"]
            for row in rows
            if row["pairwise_ranking_accuracy"] is not None
        )
        intervals = [
            (row["utility_interval_coverage"], row["utility_interval_count"], row["mean_utility_interval_width"])
            for row in rows if row["utility_interval_count"] > 0
        ]
        per_family[family] = {
            "decision_count": len(rows),
            "mean_top1_regret": sum(row["top1_regret"] for row in rows) / len(rows),
            "top1_optimal_rate": sum(bool(row["top1_optimal"]) for row in rows) / len(rows),
            "oracle_best_in_predicted_top2_rate": sum(bool(row["oracle_best_in_predicted_top2"]) for row in rows) / len(rows),
            "pairwise_ranking_accuracy": pair_score / pair_count if pair_count else None,
            "pairwise_comparison_count": pair_count,
            "action_utility_mae": sum(row["utility_mae"] * row["action_count"] for row in rows) / sum(row["action_count"] for row in rows),
            "utility_interval_coverage": (
                sum(coverage * count for coverage, count, _ in intervals) / sum(count for _, count, _ in intervals)
                if intervals else None
            ),
            "utility_interval_count": sum(count for _, count, _ in intervals),
            "mean_utility_interval_width": (
                sum(width * count for _, count, width in intervals) / sum(count for _, count, _ in intervals)
                if intervals else None
            ),
            "collision_probability_brier": sum(row["collision_probability_brier"] * row["action_count"] for row in rows) / sum(row["action_count"] for row in rows),
            "collision_probability_mae": sum(row["collision_probability_mae"] * row["action_count"] for row in rows) / sum(row["action_count"] for row in rows),
            "collision_classification_accuracy": sum(row["collision_classification_accuracy"] * row["action_count"] for row in rows) / sum(row["action_count"] for row in rows),
        }

    all_decisions = len(case_results)
    all_actions = sum(row["action_count"] for row in case_results)
    all_intervals = len(all_interval_coverages)
    worst_family_regret = max(values["mean_top1_regret"] for values in per_family.values())
    return {
        "schema_version": "0.1",
        "corpus_id": corpus["corpus_id"],
        "corpus_digest": digest(corpus),
        "submission_digest": digest(submission),
        "run_id": submission["run_id"],
        "model_id": submission["model_id"],
        "model_digest": model_digest,
        "utility_metric_id": corpus["utility_metric_id"],
        "disposition": "COMPLETE",
        "metrics": {
            "decision_count": all_decisions,
            "action_prediction_count": all_actions,
            "mean_top1_regret": sum(row["top1_regret"] for row in case_results) / all_decisions,
            "top1_optimal_rate": sum(bool(row["top1_optimal"]) for row in case_results) / all_decisions,
            "oracle_best_in_predicted_top2_rate": sum(bool(row["oracle_best_in_predicted_top2"]) for row in case_results) / all_decisions,
            "pairwise_ranking_accuracy": sum(all_pairwise_correct) / all_pairwise_counts if all_pairwise_counts else None,
            "pairwise_comparison_count": all_pairwise_counts,
            "action_utility_mae": sum(all_utility_errors) / len(all_utility_errors),
            "utility_interval_coverage": sum(all_interval_coverages) / all_intervals if all_intervals else None,
            "utility_interval_count": all_intervals,
            "mean_utility_interval_width": sum(all_interval_widths) / len(all_interval_widths) if all_interval_widths else None,
            "collision_probability_brier": sum(all_collision_briers) / len(all_collision_briers),
            "collision_probability_mae": sum(all_collision_abs_errors) / len(all_collision_abs_errors),
            "collision_classification_accuracy": sum(all_collision_classifications) / len(all_collision_classifications),
            "worst_family_mean_top1_regret": worst_family_regret,
        },
        "per_family": per_family,
        "per_decision": case_results,
        "claim_ceiling": "analytic action-choice and collision-risk scoring conformance only; no closed-loop, physical or real-world decision claim",
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cases", type=Path, required=True)
    parser.add_argument("--predictions", type=Path, required=True)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    try:
        report = evaluate(read_json(args.cases), read_json(args.predictions))
        encoded = json.dumps(report, indent=2, sort_keys=True, allow_nan=False) + "\n"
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
