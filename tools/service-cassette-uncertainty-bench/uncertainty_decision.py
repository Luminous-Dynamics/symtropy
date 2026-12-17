# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Correlation-aware standard-uncertainty aggregation and conformity decisions.

This is a mathematical reference implementation. It does not authenticate
correlation evidence, calibrate instruments, validate probability coverage,
establish physical truth, or grant approval / action authority.
"""
from __future__ import annotations

from dataclasses import dataclass
import math
from typing import Any

SCHEMA_VERSION = "symtropy.measurement-uncertainty-decision/0.1"
STAGE_ORDER = ("HOST_AS_BUILT", "MODULE_FACTORY", "INSTALLATION")
AXIS_ORDER = ("X", "Y", "Z")


@dataclass(frozen=True)
class DecisionResult:
    case_id: str
    overall_decision: str
    axis_decisions: tuple[dict[str, Any], ...]
    reasons: tuple[str, ...]
    decision_support_only: bool = True
    action_authorized: bool = False

    def to_dict(self) -> dict[str, Any]:
        return {
            "schema_version": SCHEMA_VERSION,
            "case_id": self.case_id,
            "overall_decision": self.overall_decision,
            "axis_decisions": list(self.axis_decisions),
            "reasons": list(self.reasons),
            "decision_support_only": True,
            "action_authorized": False,
            "physical_conformity_established": False,
        }


def _finite(value: Any) -> bool:
    if not isinstance(value, (int, float)) or isinstance(value, bool):
        return False
    try:
        return math.isfinite(float(value))
    except (OverflowError, TypeError, ValueError):
        return False


def validate_correlation_matrix(
    matrix: Any, *, tolerance: float = 1e-10
) -> tuple[tuple[float, ...], ...]:
    """Validate a 3x3 correlation matrix using exact principal-minor tests."""
    if not isinstance(matrix, list) or len(matrix) != 3:
        raise ValueError("CORRELATION_MATRIX_SHAPE_INVALID")
    if any(not isinstance(row, list) or len(row) != 3 for row in matrix):
        raise ValueError("CORRELATION_MATRIX_SHAPE_INVALID")
    if not all(_finite(value) for row in matrix for value in row):
        raise ValueError("CORRELATION_MATRIX_NONFINITE")
    m = [[float(value) for value in row] for row in matrix]
    for i in range(3):
        for j in range(3):
            if abs(m[i][j] - m[j][i]) > tolerance:
                raise ValueError("CORRELATION_MATRIX_NOT_SYMMETRIC")
        if abs(m[i][i] - 1.0) > tolerance:
            raise ValueError("CORRELATION_MATRIX_DIAGONAL_NOT_ONE")
    a, b, c = m[0][1], m[0][2], m[1][2]
    if any(abs(value) > 1.0 + tolerance for value in (a, b, c)):
        raise ValueError("CORRELATION_OUT_OF_RANGE")
    # All 1x1 and 2x2 principal minors must be nonnegative.
    if any(1.0 - value * value < -tolerance for value in (a, b, c)):
        raise ValueError("CORRELATION_MATRIX_NOT_PSD")
    # Determinant is the remaining 3x3 principal minor.
    determinant = 1.0 + 2.0 * a * b * c - a * a - b * b - c * c
    if determinant < -tolerance:
        raise ValueError("CORRELATION_MATRIX_NOT_PSD")
    return tuple(tuple(row) for row in m)


def aggregate_standard_uncertainty(
    standard_uncertainties: Any,
    correlation_model: dict[str, Any],
) -> dict[str, Any]:
    """Aggregate three stage standard uncertainties for one scalar axis.

    Unknown correlation uses sum(u_i), a Cauchy-Schwarz upper bound on the
    standard deviation of the sum. It is not a deterministic error bound.

    A declared correlation matrix uses sqrt(u.T @ R @ u). The matrix's
    provenance is only referenced, not authenticated or technically verified.
    """
    if (
        not isinstance(standard_uncertainties, list)
        or len(standard_uncertainties) != 3
        or not all(_finite(value) and float(value) >= 0.0 for value in standard_uncertainties)
    ):
        raise ValueError("STAGE_STANDARD_UNCERTAINTY_INVALID")
    u = [float(value) for value in standard_uncertainties]
    if not isinstance(correlation_model, dict):
        raise ValueError("CORRELATION_MODEL_INVALID")
    policy = correlation_model.get("policy")
    if policy == "UNKNOWN_USE_CAUCHY_UPPER_BOUND":
        if any(
            key in correlation_model
            for key in ("matrix", "evidence_ref", "model_revision")
        ):
            raise ValueError("UNKNOWN_CORRELATION_MODEL_HAS_DECLARED_FIELDS")
        total = sum(u)
        if not math.isfinite(total):
            raise ValueError("AGGREGATED_UNCERTAINTY_NONFINITE")
        return {
            "standard_uncertainty": total,
            "aggregation": "CAUCHY_SCHWARZ_UPPER_BOUND",
            "correlation_policy": policy,
            "correlation_evidence_ref": None,
        }
    if policy == "DECLARED_CORRELATION_MATRIX":
        evidence_ref = correlation_model.get("evidence_ref")
        revision = correlation_model.get("model_revision")
        if not isinstance(evidence_ref, str) or not evidence_ref.strip():
            raise ValueError("CORRELATION_EVIDENCE_REF_MISSING")
        if not isinstance(revision, str) or not revision.strip():
            raise ValueError("CORRELATION_MODEL_REVISION_MISSING")
        matrix = validate_correlation_matrix(correlation_model.get("matrix"))
        variance = sum(
            u[i] * matrix[i][j] * u[j]
            for i in range(3)
            for j in range(3)
        )
        if not math.isfinite(variance) or variance < -1e-12:
            raise ValueError("AGGREGATED_VARIANCE_INVALID")
        return {
            "standard_uncertainty": math.sqrt(max(0.0, variance)),
            "aggregation": "DECLARED_CORRELATION_COVARIANCE",
            "correlation_policy": policy,
            "correlation_evidence_ref": evidence_ref,
            "correlation_model_revision": revision,
        }
    raise ValueError("CORRELATION_POLICY_UNSUPPORTED")


def conformity_interval_decision(
    deviation: Any,
    tolerance: Any,
    expanded_uncertainty: Any,
) -> dict[str, Any]:
    """Two-sided interval guard-band decision for a scalar absolute deviation."""
    if not _finite(deviation):
        raise ValueError("MEASURED_DEVIATION_INVALID")
    if not _finite(tolerance) or float(tolerance) <= 0.0:
        raise ValueError("TOLERANCE_INVALID")
    if not _finite(expanded_uncertainty) or float(expanded_uncertainty) < 0.0:
        raise ValueError("EXPANDED_UNCERTAINTY_INVALID")
    absolute = abs(float(deviation))
    tol = float(tolerance)
    uncertainty = float(expanded_uncertainty)
    lower = max(0.0, absolute - uncertainty)
    upper = absolute + uncertainty
    if not math.isfinite(lower) or not math.isfinite(upper):
        raise ValueError("DECISION_INTERVAL_NONFINITE")
    if upper <= tol:
        decision = "CONFIRMED_CONFORMING"
    elif lower > tol:
        decision = "CONFIRMED_NONCONFORMING"
    else:
        decision = "INDETERMINATE"
    return {
        "decision": decision,
        "absolute_deviation": absolute,
        "tolerance": tol,
        "expanded_uncertainty": uncertainty,
        "absolute_interval_lower": lower,
        "absolute_interval_upper": upper,
    }


def evaluate_case(case: dict[str, Any]) -> DecisionResult:
    """Evaluate a 3-axis, 3-stage reference conformity-decision case."""
    if not isinstance(case, dict):
        return DecisionResult("", "INVALID", (), ("CASE_NOT_OBJECT",))
    case_id = case.get("case_id", "")
    if not isinstance(case_id, str) or not case_id.strip():
        return DecisionResult("", "INVALID", (), ("CASE_ID_INVALID",))
    if case.get("schema_version") != SCHEMA_VERSION:
        return DecisionResult(case_id, "INVALID", (), ("SCHEMA_VERSION_INVALID",))
    profile = case.get("decision_profile")
    if not isinstance(profile, dict):
        return DecisionResult(case_id, "INVALID", (), ("DECISION_PROFILE_INVALID",))
    if profile.get("rule") != "SYMMETRIC_INTERVAL_GUARDBAND_V0_1":
        return DecisionResult(case_id, "INVALID", (), ("DECISION_RULE_UNSUPPORTED",))
    factor = profile.get("expansion_factor")
    if not _finite(factor) or float(factor) <= 0.0:
        return DecisionResult(case_id, "INVALID", (), ("EXPANSION_FACTOR_INVALID",))
    basis = profile.get("basis")
    if basis == "REFERENCE_MULTIPLIER_NOT_COVERAGE":
        if "coverage_probability" in profile:
            return DecisionResult(case_id, "INVALID", (), ("REFERENCE_BASIS_MUST_NOT_CLAIM_PROBABILITY",))
    elif basis == "OWNER_DECLARED_COVERAGE":
        probability = profile.get("coverage_probability")
        if not _finite(probability) or not 0.0 < float(probability) < 1.0:
            return DecisionResult(case_id, "INVALID", (), ("COVERAGE_PROBABILITY_INVALID",))
        if not isinstance(profile.get("uncertainty_model_ref"), str) or not profile["uncertainty_model_ref"].strip():
            return DecisionResult(case_id, "INVALID", (), ("UNCERTAINTY_MODEL_REF_MISSING",))
        if not isinstance(profile.get("coverage_evidence_ref"), str) or not profile["coverage_evidence_ref"].strip():
            return DecisionResult(case_id, "INVALID", (), ("COVERAGE_EVIDENCE_REF_MISSING",))
    else:
        return DecisionResult(case_id, "INVALID", (), ("UNCERTAINTY_BASIS_UNSUPPORTED",))
    axes = case.get("axes")
    if not isinstance(axes, list) or len(axes) != 3:
        return DecisionResult(case_id, "INVALID", (), ("AXIS_SET_INVALID",))
    results: list[dict[str, Any]] = []
    errors: list[str] = []
    for index, (axis, expected_axis) in enumerate(zip(axes, AXIS_ORDER)):
        if not isinstance(axis, dict) or axis.get("axis") != expected_axis:
            errors.append(f"AXIS_ORDER_INVALID_{expected_axis}")
            continue
        stages = axis.get("stages")
        if not isinstance(stages, list) or len(stages) != 3:
            errors.append(f"STAGE_SET_INVALID_{expected_axis}")
            continue
        if tuple(stage.get("stage") for stage in stages if isinstance(stage, dict)) != STAGE_ORDER:
            errors.append(f"STAGE_ORDER_INVALID_{expected_axis}")
            continue
        try:
            deviations = [stage["deviation"] for stage in stages]
            sigmas = [stage["standard_uncertainty"] for stage in stages]
            if not all(_finite(value) for value in deviations):
                raise ValueError("STAGE_DEVIATION_INVALID")
            aggregation = aggregate_standard_uncertainty(
                sigmas, axis.get("correlation_model")
            )
            expanded = float(factor) * aggregation["standard_uncertainty"]
            measured_deviation = sum(float(value) for value in deviations)
            if not math.isfinite(expanded) or not math.isfinite(measured_deviation):
                raise ValueError("MEASUREMENT_MODEL_OUTPUT_NONFINITE")
            decision = conformity_interval_decision(
                measured_deviation, axis.get("tolerance"), expanded
            )
            results.append({
                "axis": expected_axis,
                **decision,
                "stage_deviation_sum": measured_deviation,
                **aggregation,
                "expansion_factor": float(factor),
                "decision_basis": basis,
                "declared_coverage_probability": profile.get("coverage_probability"),
                "uncertainty_model_ref": profile.get("uncertainty_model_ref"),
                "coverage_evidence_ref": profile.get("coverage_evidence_ref"),
                "decision_support_only": True,
            })
        except (KeyError, TypeError, ValueError, OverflowError) as exc:
            errors.append(f"{expected_axis}:{str(exc)}")
    if errors:
        return DecisionResult(case_id, "INVALID", tuple(results), tuple(sorted(errors)))
    decisions = {item["decision"] for item in results}
    if "CONFIRMED_NONCONFORMING" in decisions:
        overall = "CONFIRMED_NONCONFORMING"
    elif "INDETERMINATE" in decisions:
        overall = "INDETERMINATE"
    else:
        overall = "CONFIRMED_CONFORMING"
    return DecisionResult(case_id, overall, tuple(results), ())


def _stage(stage: str, deviation: float, sigma: float) -> dict[str, Any]:
    return {
        "stage": stage,
        "deviation": deviation,
        "standard_uncertainty": sigma,
    }


def make_synthetic_case(
    case_id: str,
    *,
    deviation_x: float,
    tolerance: float,
    correlation_model: dict[str, Any],
    sigmas: tuple[float, float, float] = (0.0001, 0.0002, 0.0003),
    expansion_factor: float = 2.0,
) -> dict[str, Any]:
    """Create deterministic X/Y/Z fixtures; Y and Z remain within broad limits."""
    def axis(axis_name: str, deviation: float) -> dict[str, Any]:
        return {
            "axis": axis_name,
            "tolerance": tolerance,
            "stages": [
                _stage(STAGE_ORDER[i], deviation if i == 0 else 0.0, sigmas[i])
                for i in range(3)
            ],
            "correlation_model": correlation_model,
        }
    return {
        "schema_version": SCHEMA_VERSION,
        "case_id": case_id,
        "decision_profile": {
            "rule": "SYMMETRIC_INTERVAL_GUARDBAND_V0_1",
            "expansion_factor": expansion_factor,
            "basis": "REFERENCE_MULTIPLIER_NOT_COVERAGE",
        },
        "axes": [
            axis("X", deviation_x),
            axis("Y", 0.0),
            axis("Z", 0.0),
        ],
    }
