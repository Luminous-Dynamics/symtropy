# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Independent NumPy/LAPACK challenger for dynamic range/range-rate observability."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np

N = 4


def finite(value: float, label: str) -> None:
    if not math.isfinite(value):
        raise ValueError(f"{label} must be finite")


def range_jacobian(position: np.ndarray, observer: np.ndarray) -> np.ndarray:
    relative = position - observer
    distance = float(np.linalg.norm(relative))
    if not math.isfinite(distance) or distance <= np.finfo(float).tiny:
        raise ValueError("range measurement is undefined at zero separation")
    unit = relative / distance
    return np.asarray([unit[0], unit[1], 0.0, 0.0], dtype=np.float64)


def range_rate_jacobian(
    position: np.ndarray, velocity: np.ndarray, observer: np.ndarray
) -> np.ndarray:
    relative = position - observer
    distance = float(np.linalg.norm(relative))
    if not math.isfinite(distance) or distance <= np.finfo(float).tiny:
        raise ValueError("range-rate measurement is undefined at zero separation")
    unit = relative / distance
    radial_speed = float(unit @ velocity)
    position_gradient = (velocity - unit * radial_speed) / distance
    return np.asarray(
        [position_gradient[0], position_gradient[1], unit[0], unit[1]],
        dtype=np.float64,
    )


def build_sensitivity(
    fixture: dict[str, Any], scenario: dict[str, Any], observation_prefix: int
) -> np.ndarray:
    length_scale = float(fixture["reference_length"])
    time_scale = float(fixture["reference_time"])
    range_sigma = float(fixture["measurement_noise_standard_deviation"]["range"])
    rate_sigma = float(
        fixture["measurement_noise_standard_deviation"]["range_rate"]
    )
    velocity_scale = length_scale / time_scale
    rows: list[np.ndarray] = []
    r0 = np.asarray(scenario["initial_relative_position"], dtype=np.float64)
    v0 = np.asarray(scenario["initial_relative_velocity"], dtype=np.float64)
    observers = np.asarray(scenario["observer_positions"], dtype=np.float64)

    for time in scenario["observation_times"][:observation_prefix]:
        finite(float(time), "observation time")
        position = r0 + v0 * float(time)
        for observer in observers:
            for measurement_type in scenario["measurement_types"]:
                if measurement_type == "range":
                    instantaneous = range_jacobian(position, observer)
                    sigma = range_sigma
                elif measurement_type == "range_rate":
                    instantaneous = range_rate_jacobian(position, v0, observer)
                    sigma = rate_sigma
                else:
                    raise ValueError(f"unsupported measurement type {measurement_type}")
                row = np.asarray(
                    [
                        instantaneous[0] * length_scale / sigma,
                        instantaneous[1] * length_scale / sigma,
                        (float(time) * instantaneous[0] + instantaneous[2])
                        * velocity_scale
                        / sigma,
                        (float(time) * instantaneous[1] + instantaneous[3])
                        * velocity_scale
                        / sigma,
                    ],
                    dtype=np.float64,
                )
                if not np.isfinite(row).all():
                    raise ValueError("non-finite whitened dynamic sensitivity row")
                rows.append(row)
    if not rows:
        raise ValueError("sensitivity matrix has no measurements")
    return np.asarray(rows, dtype=np.float64)


def arc_receipt(
    fixture: dict[str, Any], scenario: dict[str, Any], prefix: int
) -> dict[str, Any]:
    matrix = build_sensitivity(fixture, scenario, prefix)
    singular_descending = np.linalg.svd(matrix, compute_uv=False)
    singular_values = np.zeros(N, dtype=np.float64)
    singular_values[-len(singular_descending) :] = singular_descending[::-1]
    sigma_max = float(singular_values[-1])
    sigma_min = float(singular_values[0])
    tolerance = (
        float(fixture["rank_relative_tolerance_multiplier"])
        * max(matrix.shape[0], N)
        * np.finfo(float).eps
        * sigma_max
    )
    rank = int(np.count_nonzero(singular_values > tolerance))
    condition = sigma_max / sigma_min if rank == N and sigma_min > 0.0 else None
    return {
        "arc_duration": float(scenario["observation_times"][prefix - 1]),
        "observation_count": prefix,
        "measurement_row_count": int(matrix.shape[0]),
        "numerical_rank": rank,
        "singular_values": singular_values.tolist(),
        "sigma_min": sigma_min,
        "sigma_max": sigma_max,
        "condition_number": condition,
    }


def evaluate_scenario(
    fixture: dict[str, Any], scenario: dict[str, Any]
) -> dict[str, Any]:
    arc_sweep = [
        arc_receipt(fixture, scenario, prefix)
        for prefix in range(1, len(scenario["observation_times"]) + 1)
    ]
    full_rank_times = [
        row["arc_duration"] for row in arc_sweep if row["numerical_rank"] == N
    ]
    time_to_full_rank = full_rank_times[0] if full_rank_times else None
    passed = all(
        row["numerical_rank"] == expected
        for row, expected in zip(
            arc_sweep, scenario["expected_rank_by_prefix"], strict=True
        )
    )
    expected_time = scenario["expected_time_to_full_rank"]
    if time_to_full_rank is None or expected_time is None:
        passed = passed and time_to_full_rank is None and expected_time is None
    else:
        passed = passed and abs(time_to_full_rank - float(expected_time)) <= 1.0e-12
    return {
        "scenario_id": scenario["scenario_id"],
        "observer_count": len(scenario["observer_positions"]),
        "measurement_types": scenario["measurement_types"],
        "observation_times": scenario["observation_times"],
        "arc_sweep": arc_sweep,
        "time_to_full_rank": time_to_full_rank,
        "passed": passed,
    }


def evaluate(fixture: dict[str, Any]) -> dict[str, Any]:
    if fixture["schema_version"] != 1 or fixture["state_dimension"] != N:
        raise ValueError("unsupported measurement-network benchmark schema")
    if not fixture["scenarios"]:
        raise ValueError("fixture must contain scenarios")
    for key in ("reference_length", "reference_time", "rank_relative_tolerance_multiplier"):
        finite(float(fixture[key]), key)
        if float(fixture[key]) <= 0.0:
            raise ValueError(f"{key} must be positive")
    for key, value in fixture["measurement_noise_standard_deviation"].items():
        finite(float(value), f"{key} noise")
        if float(value) <= 0.0:
            raise ValueError(f"{key} noise must be positive")
    scenarios = [evaluate_scenario(fixture, scenario) for scenario in fixture["scenarios"]]
    return {
        "schema_version": 1,
        "benchmark_id": fixture["benchmark_id"],
        "state_dimension": N,
        "state_coordinates": fixture["state_coordinates"],
        "reference_length": fixture["reference_length"],
        "reference_time": fixture["reference_time"],
        "measurement_model": fixture["measurement_model"],
        "spectrum_method": "NumPy/LAPACK SVD of dynamically propagated, noise-whitened measurement sensitivity",
        "scenarios": scenarios,
        "passed": all(scenario["passed"] for scenario in scenarios),
        "claim_boundary": (
            "planar known-observer constant-velocity measurement-type contract only; "
            "not CR3BP dynamics, an operational navigation filter, global identifiability, "
            "or flight safety"
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixture",
        default="research/spacecraft/measurement-network-observability-known-answer-v0.1.json",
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
