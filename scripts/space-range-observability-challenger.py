# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Independent pure-Python challenger for the CFI-Space bearing-FIM fixtures."""

from __future__ import annotations

import argparse
import json
import math

import numpy as np
from pathlib import Path
from typing import Any

DIM = 6
MAX_JACOBI_SWEEPS = 512
JACOBI_RELATIVE_TOLERANCE = 1.0e-14
SCALE_GAUGE_MAX_RESIDUAL = 1.0e-8


def quantize(value: float, scale: float, label: str) -> int:
    if not math.isfinite(value):
        raise ValueError(f"{label} must be finite")
    scaled = abs(value) * scale
    rounded = math.floor(scaled + 0.5)
    return rounded if value >= 0.0 else -rounded


def dot(left: list[float], right: list[float]) -> float:
    total = 0.0
    for a, b in zip(left, right, strict=True):
        total += a * b
    return total


def norm3(vector: list[float]) -> float:
    return math.sqrt(dot(vector, vector))


def build_sensitivity(
    fixture: dict[str, Any], scenario: dict[str, Any]
) -> np.ndarray:
    rows: list[list[float]] = []
    length_scale = fixture["state_scale"]["reference_length_m"]
    time_scale = fixture["state_scale"]["reference_time_s"]
    inverse_sigma = 1.0 / scenario["angular_sigma_rad"]

    for time in scenario["observation_times_s"]:
        normalized_time = time / time_scale
        target_position = [
            scenario["initial_relative_position_m"][axis]
            + scenario["relative_velocity_mps"][axis] * time
            for axis in range(3)
        ]
        for observer in scenario["observer_positions_m"]:
            relative = [target_position[axis] - observer[axis] for axis in range(3)]
            distance = norm3(relative)
            if not math.isfinite(distance) or distance <= 0.0:
                raise ValueError(f"{scenario['scenario_id']}: invalid target range")
            unit = [value / distance for value in relative]
            projector = [
                [
                    (1.0 if row == column else 0.0) - unit[row] * unit[column]
                    for column in range(3)
                ]
                for row in range(3)
            ]
            coefficient = length_scale / distance * inverse_sigma
            for measurement_axis in range(3):
                row = [0.0] * DIM
                for axis in range(3):
                    row[axis] = coefficient * projector[measurement_axis][axis]
                    row[axis + 3] = (
                        coefficient * normalized_time * projector[measurement_axis][axis]
                    )
                rows.append(row)
    if not rows:
        raise ValueError(f"{scenario['scenario_id']}: sensitivity matrix is empty")
    matrix = np.asarray(rows, dtype=np.float64)
    if not np.isfinite(matrix).all():
        raise ValueError(f"{scenario['scenario_id']}: non-finite sensitivity matrix")
    return matrix


def build_fim(sensitivity: np.ndarray) -> np.ndarray:
    return sensitivity.T @ sensitivity


def gauge_residual(
    fixture: dict[str, Any],
    scenario: dict[str, Any],
    sensitivity: np.ndarray,
    maximum_singular_value: float,
) -> float:
    if (
        len(scenario["observer_positions_m"]) != 1
        or norm3(scenario["observer_positions_m"][0]) > 1.0e-12
        or maximum_singular_value <= 0.0
    ):
        return 0.0
    length_scale = fixture["state_scale"]["reference_length_m"]
    time_scale = fixture["state_scale"]["reference_time_s"]
    gauge = np.asarray([
        *[value / length_scale for value in scenario["initial_relative_position_m"]],
        *[
            value * time_scale / length_scale
            for value in scenario["relative_velocity_mps"]
        ],
    ], dtype=np.float64)
    return float(
        np.linalg.norm(sensitivity @ gauge)
        / (maximum_singular_value * np.linalg.norm(gauge))
    )


def evaluate(fixture: dict[str, Any]) -> dict[str, Any]:
    if fixture["schema_version"] != 1:
        raise ValueError("unsupported fixture schema version")
    if not fixture["scenarios"]:
        raise ValueError("fixture contains no scenarios")
    tolerance = fixture["rank_relative_tolerance"]
    quantization = fixture["spectrum_quantization_per_unit"]
    if tolerance <= 0.0 or quantization <= 0.0:
        raise ValueError("rank tolerance and quantization must be positive")

    receipts = []
    all_passed = True
    for scenario in fixture["scenarios"]:
        sensitivity = build_sensitivity(fixture, scenario)
        fim = build_fim(sensitivity)
        # NumPy/LAPACK SVD is deliberately independent of the Rust one-sided
        # Jacobi method and avoids forming A^T A for the spectral calculation.
        singular_values = np.linalg.svd(sensitivity, compute_uv=False)[::-1]
        if not np.isfinite(singular_values).all():
            raise ValueError(f"{scenario['scenario_id']}: non-finite singular values")
        maximum = float(singular_values[-1])
        rank_threshold = maximum * math.sqrt(tolerance)
        observed_rank = int(np.count_nonzero(singular_values > rank_threshold))
        observed_nullity = DIM - observed_rank
        residual = gauge_residual(fixture, scenario, sensitivity, maximum)
        gauge_passed = (
            not scenario["expect_scale_gauge"]
            or residual <= SCALE_GAUGE_MAX_RESIDUAL
        )
        passed = (
            observed_rank == scenario["expected_rank"]
            and observed_nullity == scenario["expected_nullity"]
            and gauge_passed
        )
        all_passed = all_passed and passed
        upper_triangle = [
            quantize(float(fim[row, column]), quantization, "FIM entry")
            for row in range(DIM)
            for column in range(row, DIM)
        ]
        receipts.append({
            "scenario_id": scenario["scenario_id"],
            "observation_count": len(scenario["observation_times_s"]),
            "observer_count": len(scenario["observer_positions_m"]),
            "observed_rank": observed_rank,
            "observed_nullity": observed_nullity,
            "expected_rank": scenario["expected_rank"],
            "expected_nullity": scenario["expected_nullity"],
            "singular_values_milli": [
                quantize(float(value), quantization, "singular value")
                for value in singular_values
            ],
            "fim_upper_triangle_milli": upper_triangle,
            "scale_gauge_residual_ppb": max(
                0, quantize(residual, 1.0e9, "scale gauge residual")
            ),
            "expect_scale_gauge": scenario["expect_scale_gauge"],
            "passed": passed,
        })

    return {
        "schema_version": 1,
        "benchmark_id": fixture["benchmark_id"],
        "measurement_model": fixture["measurement_model"],
        "dynamics_model": fixture["dynamics_model"],
        "state_coordinates": "z=[r0/L, v0*T/L], dimensionless",
        "spectrum_method": "NumPy/LAPACK SVD of whitened sensitivity A; FIM A^T A retained only as a receipt",
        "rank_relative_tolerance_ppb": max(
            0, quantize(tolerance, 1.0e9, "rank tolerance")
        ),
        "spectrum_quantization_per_unit": max(
            0, quantize(quantization, 1.0, "spectrum quantization")
        ),
        "scenarios": receipts,
        "passed": all_passed,
        "claim_boundary": (
            "synthetic local constant-velocity bearing sensitivity check only; not "
            "orbital dynamics, global identifiability, calibrated uncertainty, physical "
            "sensor validation, or maneuver safety"
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixture",
        default="research/spacecraft/range-observability-known-answer-v0.1.json",
    )
    parser.add_argument("--output")
    args = parser.parse_args()

    fixture = json.loads(Path(args.fixture).read_text(encoding="utf-8"))
    report = evaluate(fixture)
    output = json.dumps(report, indent=2) + "\n"
    if args.output:
        Path(args.output).write_text(output, encoding="utf-8")
    else:
        print(output, end="")
    return 0 if report["passed"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
