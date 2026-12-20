# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Independent pure-Python challenger for the CFI-Space bearing-FIM fixtures."""

from __future__ import annotations

import argparse
import json
import math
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


def build_fim(fixture: dict[str, Any], scenario: dict[str, Any]) -> list[list[float]]:
    fim = [[0.0 for _ in range(DIM)] for _ in range(DIM)]
    length_scale = fixture["state_scale"]["reference_length_m"]
    time_scale = fixture["state_scale"]["reference_time_s"]
    inverse_variance = 1.0 / (scenario["angular_sigma_rad"] ** 2)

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
            coefficient = length_scale / distance
            jacobian = [[0.0 for _ in range(DIM)] for _ in range(3)]
            for row in range(3):
                for axis in range(3):
                    jacobian[row][axis] = coefficient * projector[row][axis]
                    jacobian[row][axis + 3] = (
                        coefficient * normalized_time * projector[row][axis]
                    )

            for row in range(DIM):
                for column in range(DIM):
                    contribution = 0.0
                    for measurement_axis in range(3):
                        contribution += (
                            jacobian[measurement_axis][row]
                            * jacobian[measurement_axis][column]
                        )
                    fim[row][column] += contribution * inverse_variance
    return fim


def jacobi_eigenvalues(matrix: list[list[float]]) -> list[float]:
    values = [row[:] for row in matrix]
    for _ in range(MAX_JACOBI_SWEEPS):
        p, q = 0, 1
        largest_off_diagonal = 0.0
        largest_diagonal = 1.0
        for row in range(DIM):
            largest_diagonal = max(largest_diagonal, abs(values[row][row]))
            for column in range(row + 1, DIM):
                magnitude = abs(values[row][column])
                if magnitude > largest_off_diagonal:
                    largest_off_diagonal = magnitude
                    p, q = row, column
        if largest_off_diagonal <= JACOBI_RELATIVE_TOLERANCE * largest_diagonal:
            eigenvalues = [values[index][index] for index in range(DIM)]
            if not all(math.isfinite(value) for value in eigenvalues):
                raise ValueError("non-finite FIM eigenvalue")
            return sorted(eigenvalues)

        app = values[p][p]
        aqq = values[q][q]
        apq = values[p][q]
        if apq == 0.0:
            continue
        tau = (aqq - app) / (2.0 * apq)
        if tau >= 0.0:
            tangent = 1.0 / (tau + math.sqrt(1.0 + tau * tau))
        else:
            tangent = -1.0 / (-tau + math.sqrt(1.0 + tau * tau))
        cosine = 1.0 / math.sqrt(1.0 + tangent * tangent)
        sine = tangent * cosine

        for index in range(DIM):
            if index != p and index != q:
                aip = values[index][p]
                aiq = values[index][q]
                new_ip = cosine * aip - sine * aiq
                new_iq = sine * aip + cosine * aiq
                values[index][p] = new_ip
                values[p][index] = new_ip
                values[index][q] = new_iq
                values[q][index] = new_iq

        values[p][p] = app - tangent * apq
        values[q][q] = aqq + tangent * apq
        values[p][q] = 0.0
        values[q][p] = 0.0

    raise ValueError("Python Jacobi eigensolver did not converge")


def gauge_residual(
    fixture: dict[str, Any],
    scenario: dict[str, Any],
    fim: list[list[float]],
    maximum_eigenvalue: float,
) -> float:
    if (
        len(scenario["observer_positions_m"]) != 1
        or norm3(scenario["observer_positions_m"][0]) > 1.0e-12
        or maximum_eigenvalue <= 0.0
    ):
        return 0.0
    length_scale = fixture["state_scale"]["reference_length_m"]
    time_scale = fixture["state_scale"]["reference_time_s"]
    gauge = [
        *[value / length_scale for value in scenario["initial_relative_position_m"]],
        *[
            value * time_scale / length_scale
            for value in scenario["relative_velocity_mps"]
        ],
    ]
    gauge_norm = math.sqrt(dot(gauge, gauge))
    product = [dot(row, gauge) for row in fim]
    product_norm = math.sqrt(dot(product, product))
    return product_norm / (maximum_eigenvalue * max(gauge_norm, float.fromhex("0x1.0p-1022")))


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
        fim = build_fim(fixture, scenario)
        eigenvalues = jacobi_eigenvalues(fim)
        maximum = max(eigenvalues[-1], 0.0)
        negative_tolerance = maximum * tolerance
        if any(value < -negative_tolerance for value in eigenvalues):
            raise ValueError(
                f"{scenario['scenario_id']}: FIM is materially non-PSD"
            )
        rank_threshold = maximum * tolerance
        observed_rank = sum(value > rank_threshold for value in eigenvalues)
        observed_nullity = DIM - observed_rank
        residual = gauge_residual(fixture, scenario, fim, maximum)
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
            quantize(fim[row][column], quantization, "FIM entry")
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
            "eigenvalues_milli": [
                quantize(max(value, 0.0), quantization, "eigenvalue")
                for value in eigenvalues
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
        "rank_relative_tolerance_ppb": max(
            0, quantize(tolerance, 1.0e9, "rank tolerance")
        ),
        "spectrum_quantization_per_unit": max(
            0, quantize(quantization, 1.0, "spectrum quantization")
        ),
        "scenarios": receipts,
        "passed": all_passed,
        "claim_boundary": (
            "synthetic local constant-velocity bearing-FIM check only; not orbital "
            "dynamics, global identifiability, calibrated uncertainty, physical "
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
