#!/usr/bin/env python3
"""Independent exact-grid scorer for AeroWeft flow-field validation fixtures.

This is a scoring/contract oracle, not a CFD solver or site-safety calculator.
Only exact sample IDs, times and coordinates are compared. Missing predictions
remain unassessed; no spatial or temporal interpolation is performed.
"""
from __future__ import annotations

import hashlib
import json
import math
import sys
from pathlib import Path
from typing import Any

CONTEXT_KEYS = (
    "case_id",
    "aircraft_config_sha256",
    "site_geometry_sha256",
    "environment_sha256",
    "measurement_profile_sha256",
    "model_sha256",
    "coordinate_frame",
    "vertical_datum",
    "time_basis",
    "velocity_unit",
)
SHA256_LEN = 64


class ContractError(ValueError):
    """Raised when the case cannot be meaningfully scored."""


def _finite_number(value: Any, label: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise ContractError(f"{label} must be a finite number")
    result = float(value)
    if not math.isfinite(result):
        raise ContractError(f"{label} must be finite")
    return result


def _validate_digest(value: Any, label: str) -> str:
    if not isinstance(value, str) or len(value) != SHA256_LEN:
        raise ContractError(f"{label} must be a 64-character SHA-256 hex digest")
    try:
        int(value, 16)
    except ValueError as exc:
        raise ContractError(f"{label} must be hexadecimal") from exc
    return value.lower()


def context_digest(context: dict[str, Any]) -> str:
    """Hash the exact model/site/measurement context using canonical JSON."""
    canonical = json.dumps(context, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(canonical.encode("utf-8")).hexdigest()


def _speed(vector: list[float]) -> float:
    return math.sqrt(sum(component * component for component in vector))


def _vector(row: dict[str, Any], label: str) -> list[float]:
    value = row.get("velocity_mps")
    if not isinstance(value, list) or len(value) != 3:
        raise ContractError(f"{label}.velocity_mps must contain exactly three components")
    return [_finite_number(v, f"{label}.velocity_mps[{i}]") for i, v in enumerate(value)]


def _validate_context(case: dict[str, Any]) -> tuple[dict[str, Any], str]:
    context = case.get("context")
    if not isinstance(context, dict):
        raise ContractError("context must be an object")
    missing = [key for key in CONTEXT_KEYS if key not in context]
    if missing:
        raise ContractError(f"context missing required fields: {', '.join(missing)}")
    if context["velocity_unit"] != "m/s":
        raise ContractError("velocity_unit must be canonical SI 'm/s'")
    if not isinstance(context["coordinate_frame"], str) or not context["coordinate_frame"].strip():
        raise ContractError("coordinate_frame must be named")
    if not isinstance(context["vertical_datum"], str) or not context["vertical_datum"].strip():
        raise ContractError("vertical_datum must be named")
    if not isinstance(context["time_basis"], str) or not context["time_basis"].strip():
        raise ContractError("time_basis must be named")
    for key in ("aircraft_config_sha256", "site_geometry_sha256", "environment_sha256",
                "measurement_profile_sha256", "model_sha256"):
        _validate_digest(context[key], f"context.{key}")
    return context, context_digest(context)


def _index_rows(rows: Any, kind: str, expected_context_digest: str) -> dict[str, dict[str, Any]]:
    if not isinstance(rows, list):
        raise ContractError(f"{kind} must be an array")
    indexed: dict[str, dict[str, Any]] = {}
    for i, row in enumerate(rows):
        label = f"{kind}[{i}]"
        if not isinstance(row, dict):
            raise ContractError(f"{label} must be an object")
        sample_id = row.get("sample_id")
        if not isinstance(sample_id, str) or not sample_id:
            raise ContractError(f"{label}.sample_id must be non-empty")
        if sample_id in indexed:
            raise ContractError(f"duplicate {kind} sample_id: {sample_id}")
        if row.get("context_digest") != expected_context_digest:
            raise ContractError(f"{label} context_digest mismatch")
        _vector(row, label)
        for axis in ("x_m", "y_m", "z_m", "time_s"):
            _finite_number(row.get(axis), f"{label}.{axis}")
        uncertainty = _finite_number(row.get("uncertainty_mps"), f"{label}.uncertainty_mps")
        if uncertainty < 0:
            raise ContractError(f"{label}.uncertainty_mps cannot be negative")
        indexed[sample_id] = row
    return indexed


def score_case(case: dict[str, Any]) -> dict[str, Any]:
    """Compare predictions with measurements on identical sample identities.

    A definite measured exceedance is one whose lower bound (speed minus
    measurement uncertainty) is above the named criterion. A prediction is
    definitely below only when its upper bound (speed plus prediction
    uncertainty) is below that criterion. Missing/overlapping intervals are
    never converted into a safe classification.
    """
    context, digest = _validate_context(case)
    measurements = _index_rows(case.get("measurements"), "measurements", digest)
    predictions = _index_rows(case.get("predictions"), "predictions", digest)
    extra_predictions = sorted(set(predictions) - set(measurements))
    if extra_predictions:
        raise ContractError(f"orphan predictions without measurement samples: {extra_predictions}")

    threshold = case.get("criterion")
    threshold_value: float | None = None
    threshold_name: str | None = None
    threshold_source: str | None = None
    if threshold is not None:
        if not isinstance(threshold, dict):
            raise ContractError("criterion must be an object or null")
        threshold_name = threshold.get("name")
        threshold_source = threshold.get("source")
        if not isinstance(threshold_name, str) or not threshold_name:
            raise ContractError("criterion.name must be named")
        if not isinstance(threshold_source, str) or not threshold_source:
            raise ContractError("criterion.source must be named")
        threshold_value = _finite_number(threshold.get("threshold_mps"), "criterion.threshold_mps")
        if threshold_value <= 0:
            raise ContractError("criterion.threshold_mps must be positive")

    common_ids = sorted(set(measurements) & set(predictions))
    missing_ids = sorted(set(measurements) - set(predictions))
    vector_sq_errors: list[float] = []
    speed_abs_errors: list[float] = []
    angles_deg: list[float] = []
    underprediction: list[float] = []
    false_safe = 0
    observed_definite_exceedances = 0
    unassessed_exceedances = 0
    measurement_ambiguous_count = 0
    prediction_ambiguous_count = 0

    for sample_id in common_ids:
        measured = measurements[sample_id]
        predicted = predictions[sample_id]
        for axis in ("x_m", "y_m", "z_m", "time_s"):
            if _finite_number(measured[axis], f"measurement[{sample_id}].{axis}") != _finite_number(
                predicted[axis], f"prediction[{sample_id}].{axis}"
            ):
                raise ContractError(f"sample {sample_id} has mismatched {axis}; interpolation is not allowed")

        mv = _vector(measured, f"measurement[{sample_id}]")
        pv = _vector(predicted, f"prediction[{sample_id}]")
        ms = _speed(mv)
        ps = _speed(pv)
        vector_sq_errors.extend((a - b) ** 2 for a, b in zip(mv, pv))
        speed_abs_errors.append(abs(ms - ps))
        underprediction.append(ms - ps)
        if ms > 0 and ps > 0:
            cosine = sum(a * b for a, b in zip(mv, pv)) / (ms * ps)
            cosine = min(1.0, max(-1.0, cosine))
            angles_deg.append(math.degrees(math.acos(cosine)))

        if threshold_value is not None:
            mu = float(measured["uncertainty_mps"])
            pu = float(predicted["uncertainty_mps"])
            observed_lower = max(0.0, ms - mu)
            observed_upper = ms + mu
            predicted_upper = ps + pu
            predicted_lower = max(0.0, ps - pu)
            if observed_lower >= threshold_value:
                observed_definite_exceedances += 1
                if predicted_upper < threshold_value:
                    false_safe += 1
            elif observed_upper >= threshold_value:
                measurement_ambiguous_count += 1

            if predicted_lower < threshold_value <= predicted_upper:
                prediction_ambiguous_count += 1

    if threshold_value is not None:
        for sample_id in missing_ids:
            measured = measurements[sample_id]
            measured_speed = _speed(_vector(measured, f"measurement[{sample_id}]"))
            measurement_uncertainty = float(measured["uncertainty_mps"])
            observed_lower = max(0.0, measured_speed - measurement_uncertainty)
            observed_upper = measured_speed + measurement_uncertainty
            if observed_lower >= threshold_value:
                observed_definite_exceedances += 1
                unassessed_exceedances += 1
            elif observed_upper >= threshold_value:
                measurement_ambiguous_count += 1

    component_count = len(vector_sq_errors)
    rmse_vector_component = math.sqrt(sum(vector_sq_errors) / component_count) if component_count else None
    result = {
        "case_id": context["case_id"],
        "context_digest": digest,
        "measurement_count": len(measurements),
        "prediction_count": len(predictions),
        "matched_count": len(common_ids),
        "missing_prediction_count": len(missing_ids),
        "prediction_coverage": (len(common_ids) / len(measurements)) if measurements else None,
        "vector_component_rmse_mps": rmse_vector_component,
        "speed_mae_mps": (sum(speed_abs_errors) / len(speed_abs_errors)) if speed_abs_errors else None,
        "max_speed_underprediction_mps": max([0.0, *underprediction]) if underprediction else None,
        "mean_vector_direction_error_deg": (sum(angles_deg) / len(angles_deg)) if angles_deg else None,
        "criterion": None if threshold_value is None else {
            "name": threshold_name,
            "threshold_mps": threshold_value,
            "source": threshold_source,
            "observed_definite_exceedances": observed_definite_exceedances,
            "false_safe_count": false_safe,
            "measurement_ambiguous_count": measurement_ambiguous_count,
            "prediction_ambiguous_count": prediction_ambiguous_count,
            "unassessed_observed_exceedance_count": unassessed_exceedances,
        },
        "hard_gate_pass": (
            len(measurements) > 0
            and len(common_ids) == len(measurements)
            and (threshold_value is None or (
                false_safe == 0
                and unassessed_exceedances == 0
                and measurement_ambiguous_count == 0
                and prediction_ambiguous_count == 0
            ))
        ),
        "claim_ceiling": "exact-grid model/measurement comparison only; no CFD, site-safety, injury, approval, or operational claim",
    }
    return result


def score_file(path: str | Path) -> dict[str, Any]:
    with Path(path).open("r", encoding="utf-8") as handle:
        return score_case(json.load(handle))


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(f"usage: {Path(argv[0]).name} CASE.json", file=sys.stderr)
        return 2
    try:
        result = score_file(argv[1])
    except (OSError, json.JSONDecodeError, ContractError) as exc:
        print(json.dumps({"status": "NOT_ASSESSABLE", "error": str(exc)}, indent=2))
        return 2
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
