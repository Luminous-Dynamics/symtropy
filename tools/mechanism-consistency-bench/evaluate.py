#!/usr/bin/env python3
"""Score analytic action-to-outcome mechanism consistency, without a composite."""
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
            raise EvaluationError(f"duplicate JSON object key: {key!r}")
        result[key] = value
    return result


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


def finite_number(value: Any, label: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(float(value)):
        raise EvaluationError(f"{label} must be a finite number")
    return float(value)


def canonical_digest(value: Any) -> str:
    try:
        encoded = json.dumps(
            value, sort_keys=True, separators=(",", ":"), ensure_ascii=False,
            allow_nan=False,
        ).encode("utf-8")
    except (TypeError, ValueError) as exc:
        raise EvaluationError(f"value cannot be canonically encoded: {exc}") from exc
    return hashlib.sha256(encoded).hexdigest()


def direction(value: float, tolerance: float) -> int:
    if value > tolerance:
        return 1
    if value < -tolerance:
        return -1
    return 0


def evaluate(cases: dict[str, Any], submission: dict[str, Any]) -> dict[str, Any]:
    if cases.get("schema_version") != "0.1" or submission.get("schema_version") != "0.1":
        raise EvaluationError("unsupported cases or predictions schema version")
    if cases.get("corpus_id") != "MECHANISM-CONSISTENCY-ANALYTIC-001":
        raise EvaluationError("unexpected analytic mechanism corpus identity")
    if set(submission) != {"schema_version", "model_id", "predictions"}:
        raise EvaluationError("submission contains missing or unsupported top-level fields")
    model_id = submission.get("model_id")
    if not isinstance(model_id, str) or not model_id.strip():
        raise EvaluationError("model_id must be a non-empty string")

    case_rows = cases.get("cases")
    prediction_rows = submission.get("predictions")
    if not isinstance(case_rows, list) or not isinstance(prediction_rows, list):
        raise EvaluationError("cases and predictions must be arrays")
    case_by_id = {row.get("case_id"): row for row in case_rows if isinstance(row, dict)}
    if len(case_by_id) != len(case_rows) or any(not isinstance(key, str) for key in case_by_id):
        raise EvaluationError("case corpus has duplicate or invalid case ids")

    predictions: dict[str, dict[str, Any]] = {}
    for row in prediction_rows:
        if not isinstance(row, dict):
            raise EvaluationError("every prediction must be an object")
        if set(row) != {"case_id", "predicted_low", "predicted_high", "delta_interval"}:
            raise EvaluationError("prediction contains missing or unsupported fields")
        case_id = row.get("case_id")
        if not isinstance(case_id, str) or case_id in predictions:
            raise EvaluationError("prediction case_id is invalid or duplicated")
        if case_id not in case_by_id:
            raise EvaluationError(f"unknown prediction case_id: {case_id}")
        low = finite_number(row.get("predicted_low"), f"{case_id}.predicted_low")
        high = finite_number(row.get("predicted_high"), f"{case_id}.predicted_high")
        interval = row.get("delta_interval")
        if not isinstance(interval, list) or len(interval) != 2:
            raise EvaluationError(f"{case_id}.delta_interval must contain exactly two numbers")
        lower = finite_number(interval[0], f"{case_id}.delta_interval.lower")
        upper = finite_number(interval[1], f"{case_id}.delta_interval.upper")
        if lower > upper:
            raise EvaluationError(f"{case_id}.delta_interval lower bound exceeds upper bound")
        predictions[case_id] = {
            "predicted_low": low,
            "predicted_high": high,
            "lower": lower,
            "upper": upper,
        }

    missing = sorted(set(case_by_id) - set(predictions))
    if missing:
        raise EvaluationError(f"submission omits {len(missing)} cases: {', '.join(missing)}")

    direction_rows = []
    null_rows = []
    interval_coverages = []
    families: dict[str, list[dict[str, Any]]] = defaultdict(list)
    tolerance = finite_number(cases.get("prediction_tolerance", 1e-9), "prediction_tolerance")

    for case_id, case in case_by_id.items():
        pred = predictions[case_id]
        action_low = finite_number(case.get("action_low"), f"{case_id}.action_low")
        action_high = finite_number(case.get("action_high"), f"{case_id}.action_high")
        if action_low == action_high:
            raise EvaluationError(f"{case_id}: action_low and action_high must differ")
        if case.get("action_type") not in ("continuous", "mode", "event"):
            raise EvaluationError(f"{case_id}: unsupported action_type")

        oracle_low = finite_number(case.get("outcome_low"), f"{case_id}.outcome_low")
        oracle_high = finite_number(case.get("outcome_high"), f"{case_id}.outcome_high")
        true_delta = oracle_high - oracle_low
        declared_delta = finite_number(case.get("true_delta"), f"{case_id}.true_delta")
        if not math.isclose(declared_delta, true_delta, rel_tol=1e-12, abs_tol=tolerance):
            raise EvaluationError(f"{case_id}: declared true_delta disagrees with oracle outcomes")

        expected_sign = case.get("expected_sign")
        if type(expected_sign) is not int or expected_sign not in (-1, 0, 1):
            raise EvaluationError(f"{case_id}.expected_sign must be integer -1, 0 or 1")
        if expected_sign != direction(true_delta, tolerance):
            raise EvaluationError(f"{case_id}: expected_sign disagrees with oracle action contrast")

        predicted_delta = pred["predicted_high"] - pred["predicted_low"]
        predicted_sign = direction(predicted_delta, tolerance)
        null_tolerance = finite_number(case.get("null_tolerance", 0.0), f"{case_id}.null_tolerance")
        if null_tolerance < 0:
            raise EvaluationError(f"{case_id}.null_tolerance must be non-negative")
        non_null = expected_sign != 0

        direction_correct = predicted_sign == expected_sign if non_null else None
        false_assertion = abs(predicted_delta) > null_tolerance if not non_null else None
        effect_error = abs(predicted_delta - true_delta)
        interval_covers = pred["lower"] <= true_delta <= pred["upper"]
        interval_width = pred["upper"] - pred["lower"]

        row = {
            "case_id": case_id,
            "family": case.get("family", "unknown"),
            "expected_sign": expected_sign,
            "predicted_sign": predicted_sign,
            "predicted_delta": predicted_delta,
            "true_delta": true_delta,
            "direction_correct": direction_correct,
            "null_false_assertion": false_assertion,
            "absolute_effect_error": effect_error,
            "interval_covers_true_delta": interval_covers,
            "interval_width": interval_width,
        }
        families[row["family"]].append(row)
        interval_coverages.append(interval_covers)
        if non_null:
            direction_rows.append(direction_correct)
        else:
            null_rows.append(false_assertion)

    family_report = {}
    for family, rows in sorted(families.items()):
        non_null_rows = [row for row in rows if row["expected_sign"] != 0]
        null_case_rows = [row for row in rows if row["expected_sign"] == 0]
        family_report[family] = {
            "case_count": len(rows),
            "non_null_count": len(non_null_rows),
            "directional_accuracy": (
                sum(bool(row["direction_correct"]) for row in non_null_rows) / len(non_null_rows)
                if non_null_rows else None
            ),
            "null_count": len(null_case_rows),
            "null_false_assertion_rate": (
                sum(bool(row["null_false_assertion"]) for row in null_case_rows) / len(null_case_rows)
                if null_case_rows else None
            ),
            "effect_size_mae": sum(row["absolute_effect_error"] for row in rows) / len(rows),
            "contrast_interval_coverage": sum(row["interval_covers_true_delta"] for row in rows) / len(rows),
            "mean_contrast_interval_width": sum(row["interval_width"] for row in rows) / len(rows),
        }

    return {
        "schema_version": "0.1",
        "model_id": model_id,
        "corpus_id": cases.get("corpus_id"),
        "corpus_digest": canonical_digest(cases),
        "submission_digest": canonical_digest(submission),
        "disposition": "COMPLETE",
        "metrics": {
            "case_count": len(case_by_id),
            "non_null_count": len(direction_rows),
            "directional_accuracy": sum(bool(value) for value in direction_rows) / len(direction_rows) if direction_rows else None,
            "null_count": len(null_rows),
            "null_false_assertion_rate": sum(bool(value) for value in null_rows) / len(null_rows) if null_rows else None,
            "contrast_interval_coverage": sum(interval_coverages) / len(interval_coverages),
        },
        "per_family": family_report,
        "per_case": [
            row
            for family in family_report
            for row in families[family]
        ],
        "claim_ceiling": "analytic mechanism-response conformance only; no real-world causal or physical claim",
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
