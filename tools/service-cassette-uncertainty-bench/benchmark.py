#!/usr/bin/env python3
# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Synthetic comparison of unknown-correlation, declared-RSS and correlated models."""
from __future__ import annotations
import copy
import json
import math
import random
from pathlib import Path

from uncertainty_decision import evaluate_case, aggregate_standard_uncertainty


HERE = Path(__file__).resolve().parent
FIXTURE = HERE / "fixtures" / "uncertainty-decision-cases-v0.1.json"


def _cholesky_3x3(matrix):
    lower = [[0.0] * 3 for _ in range(3)]
    for i in range(3):
        for j in range(i + 1):
            value = matrix[i][j] - sum(lower[i][k] * lower[j][k] for k in range(j))
            if i == j:
                if value < -1e-12:
                    raise ValueError("MONTE_CARLO_MATRIX_NOT_PSD")
                lower[i][j] = math.sqrt(max(0.0, value))
            else:
                if lower[j][j] == 0.0:
                    if abs(value) > 1e-12:
                        raise ValueError("MONTE_CARLO_CHolesky_SINGULAR")
                    lower[i][j] = 0.0
                else:
                    lower[i][j] = value / lower[j][j]
    return lower


def monte_carlo_crosscheck(sigmas, matrix, *, draws=50000, seed=20261217):
    """Independent seeded Gaussian sampler for the linear covariance formula."""
    lower = _cholesky_3x3(matrix)
    rng = random.Random(seed)
    total = 0.0
    total_sq = 0.0
    for _ in range(draws):
        z = [rng.gauss(0.0, 1.0) for _ in range(3)]
        correlated = [
            sum(lower[i][j] * z[j] for j in range(i + 1))
            for i in range(3)
        ]
        value = sum(sigmas[i] * correlated[i] for i in range(3))
        total += value
        total_sq += value * value
    mean = total / draws
    variance = max(0.0, total_sq / draws - mean * mean)
    return math.sqrt(variance)


def run() -> dict:
    source = json.loads(FIXTURE.read_text(encoding="utf-8"))
    rows = []
    for case in source["cases"]:
        result = evaluate_case(case).to_dict()
        x = result["axis_decisions"][0] if result["axis_decisions"] else {}
        rows.append({
            "case_id": case["case_id"],
            "overall_decision": result["overall_decision"],
            "x_standard_uncertainty_m": x.get("standard_uncertainty"),
            "x_expanded_uncertainty_m": x.get("expanded_uncertainty"),
            "x_interval": [
                x.get("absolute_interval_lower"),
                x.get("absolute_interval_upper"),
            ] if x else None,
            "aggregation": x.get("aggregation"),
        })
    unsupported = copy.deepcopy(source["cases"][1])
    for axis in unsupported["axes"]:
        axis["correlation_model"].pop("evidence_ref", None)
    unsupported_result = evaluate_case(unsupported).to_dict()
    aggregates = {
        "unknown_correlation_upper_bound_m": aggregate_standard_uncertainty(
            [0.0001, 0.0002, 0.0003],
            {"policy": "UNKNOWN_USE_CAUCHY_UPPER_BOUND"},
        )["standard_uncertainty"],
        "independent_declared_rss_m": aggregate_standard_uncertainty(
            [0.0001, 0.0002, 0.0003],
            source["cases"][1]["axes"][0]["correlation_model"],
        )["standard_uncertainty"],
        "perfect_positive_correlation_m": aggregate_standard_uncertainty(
            [0.0001, 0.0002, 0.0003],
            source["cases"][2]["axes"][0]["correlation_model"],
        )["standard_uncertainty"],
    }
    return {
        "benchmark_id": source["benchmark_id"],
        "classification": "synthetic_reference_only",
        "aggregates": aggregates,
        "cases": rows,
        "unsupported_unreferenced_rss_model": {
            "decision": unsupported_result["overall_decision"],
            "reasons": unsupported_result["reasons"],
        },
        "monte_carlo_crosscheck": {
            "draws_per_model": 50000,
            "seed": 20261217,
            "models": [
                {
                    "model": "INDEPENDENT_GAUSSIAN",
                    "analytic_standard_uncertainty_m": aggregates["independent_declared_rss_m"],
                    "sample_standard_deviation_m": monte_carlo_crosscheck(
                        [0.0001, 0.0002, 0.0003], [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]
                    ),
                },
                {
                    "model": "PARTIALLY_CORRELATED_GAUSSIAN",
                    "analytic_standard_uncertainty_m": 0.0004,
                    "sample_standard_deviation_m": monte_carlo_crosscheck(
                        [0.0001, 0.0002, 0.0003], [[1.0,0.5,0.0],[0.5,1.0,0.0],[0.0,0.0,1.0]]
                    ),
                },
            ],
        },
        "claim_ceiling": (
            "No instrument calibration, covariance validation, coverage probability, "
            "physical conformity, certification or commercial superiority is established."
        ),
    }


if __name__ == "__main__":
    report = run()
    print(json.dumps(report, indent=2, sort_keys=True, allow_nan=False))
    expected = [
        "INDETERMINATE",
        "CONFIRMED_CONFORMING",
        "INDETERMINATE",
        "CONFIRMED_NONCONFORMING",
    ]
    actual = [row["overall_decision"] for row in report["cases"]]
    if actual != expected:
        raise SystemExit("UNCERTAINTY_DECISION_BENCHMARK_KNOWN_ANSWER_MISMATCH")
    if report["unsupported_unreferenced_rss_model"]["decision"] != "INVALID":
        raise SystemExit("UNREFERENCED_CORRELATION_MODEL_FALSE_ACCEPT")
    for model in report["monte_carlo_crosscheck"]["models"]:
        analytic = model["analytic_standard_uncertainty_m"]
        sampled = model["sample_standard_deviation_m"]
        if abs(sampled - analytic) > 0.02 * analytic:
            raise SystemExit("MONTE_CARLO_COVARIANCE_CROSSCHECK_FAILED")
