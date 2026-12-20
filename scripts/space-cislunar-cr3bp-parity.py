# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Tolerance-based independent Rust versus SciPy CR3BP receipt comparison."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any


def close(actual: float, reference: float, abs_tol: float, rel_tol: float) -> bool:
    return abs(actual - reference) <= abs_tol + rel_tol * max(abs(actual), abs(reference))


def compare(rust: dict[str, Any], python: dict[str, Any]) -> None:
    assert rust["benchmark_id"] == python["benchmark_id"]
    assert rust["mass_parameter"] == python["mass_parameter"]
    assert rust["measurement_frame"] == python["measurement_frame"]
    assert rust["measurement_intervals_per_orbit"] == python["measurement_intervals_per_orbit"]
    assert rust["window_stride_measurements"] == python["window_stride_measurements"]
    assert rust["window_lengths"] == python["window_lengths"]
    assert rust["rank_relative_tolerance_multiplier"] == python["rank_relative_tolerance_multiplier"]
    assert rust["state_transition_method"].startswith("analytic CR3BP variational")
    assert python["state_transition_method"].startswith("independently integrated CR3BP")
    assert len(rust["scenarios"]) == len(python["scenarios"]) == 2

    for rust_case, py_case in zip(rust["scenarios"], python["scenarios"], strict=True):
        assert rust_case["scenario_id"] == py_case["scenario_id"]
        for key in (
            "jacobi_observer_initial",
            "jacobi_target_initial",
            "jacobi_observer_final",
            "jacobi_target_final",
            "jacobi_observer_max_drift",
            "jacobi_target_max_drift",
            "observer_period_closure_norm",
            "target_period_closure_norm",
            "characteristic_relative_rate",
            "relative_range_min_lu",
            "relative_range_max_lu",
        ):
            if not close(rust_case[key], py_case[key], 2.0e-9, 3.0e-5):
                raise AssertionError(
                    f"{rust_case['scenario_id']} {key}: Rust={rust_case[key]:.16e} "
                    f"Python={py_case[key]:.16e}"
                )

        assert len(rust_case["checkpoints"]) == len(py_case["checkpoints"])
        for rust_cp, py_cp in zip(
            rust_case["checkpoints"], py_case["checkpoints"], strict=True
        ):
            assert rust_cp["measurement_index"] == py_cp["measurement_index"]
            for key in ("target_state", "observer_state", "relative_state"):
                for axis, (a, b) in enumerate(
                    zip(rust_cp[key], py_cp[key], strict=True)
                ):
                    if not close(a, b, 3.0e-8, 3.0e-6):
                        raise AssertionError(
                            f"{rust_case['scenario_id']} checkpoint "
                            f"{rust_cp['measurement_index']} {key}[{axis}]: "
                            f"Rust={a:.16e} Python={b:.16e}"
                        )

        assert len(rust_case["window_summaries"]) == len(py_case["window_summaries"])
        for rust_summary, py_summary in zip(
            rust_case["window_summaries"],
            py_case["window_summaries"],
            strict=True,
        ):
            assert rust_summary["window_length"] == py_summary["window_length"]
            assert rust_summary["window_count"] == py_summary["window_count"] == 100
            assert (
                rust_summary["rank_deficient_windows"]
                == py_summary["rank_deficient_windows"]
            )
            for key in (
                "sigma_min_min",
                "sigma_min_max",
                "sigma_max_min",
                "sigma_max_max",
                "max_condition_number",
            ):
                if not close(rust_summary[key], py_summary[key], 1.0e-10, 5.0e-2):
                    raise AssertionError(
                        f"{rust_case['scenario_id']} W={rust_summary['window_length']} "
                        f"{key}: Rust={rust_summary[key]:.16e} Python={py_summary[key]:.16e}"
                    )

            assert len(rust_summary["windows"]) == len(py_summary["windows"])
            for rust_window, py_window in zip(
                rust_summary["windows"], py_summary["windows"], strict=True
            ):
                assert rust_window["reference_epoch_index"] == py_window["reference_epoch_index"]
                assert rust_window["first_measurement_index"] == py_window["first_measurement_index"]
                assert rust_window["last_measurement_index"] == py_window["last_measurement_index"]
                assert rust_window["first_measurement_index"] == rust_window["reference_epoch_index"] + 1
                assert rust_window["last_measurement_index"] == rust_window["reference_epoch_index"] + rust_summary["window_length"]
                assert rust_window["rank"] == py_window["rank"]
                for index, (a, b) in enumerate(
                    zip(
                        rust_window["singular_values"],
                        py_window["singular_values"],
                        strict=True,
                    )
                ):
                    if rust_case["scenario_id"] == "distant-retrograde-orbit"                             and rust_summary["window_length"] == 3 and index == 0:
                        # This is the intentionally rank-deficient near-planar mode.
                        # Compare its order of magnitude, while requiring exact
                        # rank classification across two different integrators.
                        log_delta = abs(
                            math.log10(max(a, 1.0e-300))
                            - math.log10(max(b, 1.0e-300))
                        )
                        if log_delta > 0.7:
                            raise AssertionError(
                                f"DRO W=3 weak singular value differs by >5x: "
                                f"Rust={a:.16e} Python={b:.16e}"
                            )
                    elif not close(a, b, 1.0e-8, 5.0e-2):
                        raise AssertionError(
                            f"{rust_case['scenario_id']} W={rust_summary['window_length']} "
                            f"window={rust_window['start_measurement_index']} "
                            f"sigma[{index}]: Rust={a:.16e} Python={b:.16e}"
                        )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust", required=True)
    parser.add_argument("--python", required=True)
    args = parser.parse_args()
    rust = json.loads(Path(args.rust).read_text(encoding="utf-8"))
    python = json.loads(Path(args.python).read_text(encoding="utf-8"))
    if not rust["passed"] or not python["passed"]:
        raise AssertionError("one or both benchmark reports did not pass their known answers")
    compare(rust, python)
    print(
        "CR3BP independent parity passed: initial conditions, Jacobi invariants, "
        "period closure, state checkpoints, 600 window ranks and direct-SVD spectra"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
