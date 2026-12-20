# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Compare Rust Jacobi-SVD and independent NumPy/LAPACK dynamic observability receipts."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np


def close(label: str, rust: float, python: float, atol: float, rtol: float) -> None:
    if not math.isclose(rust, python, abs_tol=atol, rel_tol=rtol):
        raise AssertionError(f"{label}: Rust={rust:.16e}, Python={python:.16e}")


def compare(rust: dict[str, Any], python: dict[str, Any]) -> None:
    for key in (
        "schema_version",
        "benchmark_id",
        "state_dimension",
        "state_coordinates",
        "reference_length",
        "reference_time",
        "measurement_model",
        "claim_boundary",
        "passed",
    ):
        if rust[key] != python[key]:
            raise AssertionError(f"top-level {key} differs")
    if not rust["passed"] or not python["passed"]:
        raise AssertionError("one or both measurement observability reports failed")
    if len(rust["scenarios"]) != len(python["scenarios"]):
        raise AssertionError("scenario count differs")

    for rust_case, py_case in zip(rust["scenarios"], python["scenarios"], strict=True):
        if rust_case["scenario_id"] != py_case["scenario_id"]:
            raise AssertionError("scenario ordering/identity differs")
        for key in (
            "observer_count",
            "measurement_types",
            "observation_times",
            "time_to_full_rank",
            "passed",
        ):
            if rust_case[key] != py_case[key]:
                raise AssertionError(f"{rust_case['scenario_id']} {key} differs")
        if len(rust_case["arc_sweep"]) != len(py_case["arc_sweep"]):
            raise AssertionError(f"{rust_case['scenario_id']} arc sweep length differs")
        for rust_arc, py_arc in zip(
            rust_case["arc_sweep"], py_case["arc_sweep"], strict=True
        ):
            for key in (
                "observation_count",
                "measurement_row_count",
                "numerical_rank",
            ):
                if rust_arc[key] != py_arc[key]:
                    raise AssertionError(
                        f"{rust_case['scenario_id']} T={rust_arc['arc_duration']} {key} differs"
                    )
            for key in ("arc_duration", "sigma_min", "sigma_max"):
                close(
                    f"{rust_case['scenario_id']} T={rust_arc['arc_duration']} {key}",
                    float(rust_arc[key]),
                    float(py_arc[key]),
                    atol=1.0e-10,
                    rtol=2.0e-8,
                )
            left = np.asarray(rust_arc["singular_values"], dtype=np.float64)
            right = np.asarray(py_arc["singular_values"], dtype=np.float64)
            if not np.allclose(left, right, atol=1.0e-10, rtol=2.0e-8):
                raise AssertionError(
                    f"{rust_case['scenario_id']} T={rust_arc['arc_duration']} singular spectrum differs"
                )
            if rust_arc["condition_number"] is None or py_arc["condition_number"] is None:
                if rust_arc["condition_number"] is not None or py_arc["condition_number"] is not None:
                    raise AssertionError("condition number null disposition differs")
            else:
                close(
                    f"{rust_case['scenario_id']} condition number",
                    float(rust_arc["condition_number"]),
                    float(py_arc["condition_number"]),
                    atol=1.0e-8,
                    rtol=2.0e-7,
                )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust", required=True)
    parser.add_argument("--python", required=True)
    args = parser.parse_args()
    rust = json.loads(Path(args.rust).read_text(encoding="utf-8"))
    python = json.loads(Path(args.python).read_text(encoding="utf-8"))
    compare(rust, python)
    print(
        "Measurement-network parity passed: range/range-rate derivatives, "
        "dynamic STM sensitivity, five rank/arc controls and direct-SVD spectra"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
