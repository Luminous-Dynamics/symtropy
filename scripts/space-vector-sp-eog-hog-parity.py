# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Tolerance-based Rust / NumPy-LAPACK SP-EOG and HOG receipt parity."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np


def compare_array(
    label: str,
    rust_value: Any,
    python_value: Any,
    *,
    atol: float = 1.0e-10,
    rtol: float = 1.0e-8,
) -> None:
    left = np.asarray(rust_value, dtype=np.float64)
    right = np.asarray(python_value, dtype=np.float64)
    if left.shape != right.shape:
        raise AssertionError(f"{label}: shape mismatch {left.shape} != {right.shape}")
    if not np.allclose(left, right, atol=atol, rtol=rtol):
        delta = float(np.max(np.abs(left - right)))
        raise AssertionError(f"{label}: max absolute difference {delta:.6e}")


def close(label: str, rust_value: float, python_value: float, atol: float, rtol: float) -> None:
    if not math.isclose(rust_value, python_value, abs_tol=atol, rel_tol=rtol):
        raise AssertionError(
            f"{label}: Rust={rust_value:.16e}, Python={python_value:.16e}"
        )


def compare(rust: dict[str, Any], python: dict[str, Any]) -> None:
    for key in (
        "schema_version",
        "benchmark_id",
        "measurement_model",
        "state_dimension",
        "measurement_dimension",
        "claim_boundary",
    ):
        if rust[key] != python[key]:
            raise AssertionError(f"top-level {key} differs")
    if rust["passed"] is not True or python["passed"] is not True:
        raise AssertionError("one or both implementations failed their known-answer controls")

    compare_array(
        "sigma point weights",
        rust["sigma_point_parameters"]["mean_weights_micro"],
        python["sigma_point_parameters"]["mean_weights_micro"],
        atol=0.0,
        rtol=0.0,
    )
    compare_array(
        "sigma point covariance weights",
        rust["sigma_point_parameters"]["covariance_weights_micro"],
        python["sigma_point_parameters"]["covariance_weights_micro"],
        atol=0.0,
        rtol=0.0,
    )
    if rust["sigma_point_parameters"] != python["sigma_point_parameters"]:
        raise AssertionError("sigma-point parameter receipt differs")

    if len(rust["scenarios"]) != len(python["scenarios"]):
        raise AssertionError("scenario count differs")
    for rust_case, py_case in zip(rust["scenarios"], python["scenarios"], strict=True):
        scenario_id = rust_case["scenario_id"]
        if scenario_id != py_case["scenario_id"]:
            raise AssertionError("scenario order/identity differs")
        for key in ("numerical_rank", "expected_rank", "branch_disposition", "passed"):
            if rust_case[key] != py_case[key]:
                raise AssertionError(f"{scenario_id} {key} differs")
        if len(rust_case["sigma_points"]) != 13 or len(py_case["sigma_points"]) != 13:
            raise AssertionError(f"{scenario_id}: expected exactly 13 sigma points")

        for key in (
            "covariance",
            "covariance_cholesky",
            "measurement_covariance",
            "measurement_cholesky",
            "sigma_points",
            "measurement_cross_covariance",
            "exact_jacobian",
            "sp_eog_effective_jacobian",
            "whitened_sensitivity",
            "singular_values",
        ):
            compare_array(
                f"{scenario_id} {key}",
                rust_case[key],
                py_case[key],
                atol=2.0e-10,
                rtol=2.0e-8,
            )

        for key in (
            "covariance_condition_number",
            "measurement_covariance_condition_number",
            "covariance_cholesky_residual",
            "measurement_cholesky_residual",
            "sigma_point_covariance_residual",
            "effective_jacobian_relative_error",
        ):
            close(
                f"{scenario_id} {key}",
                float(rust_case[key]),
                float(py_case[key]),
                atol=1.0e-12,
                rtol=2.0e-7,
            )

        # SVD vector signs are arbitrary. Compare rank-one projectors, not
        # signed right singular vectors, to avoid treating v and -v as distinct.
        rust_vectors = np.asarray(rust_case["right_singular_vectors"], dtype=np.float64)
        python_vectors = np.asarray(py_case["right_singular_vectors"], dtype=np.float64)
        compare_array(
            f"{scenario_id} right singular vector orthogonality (Rust)",
            rust_vectors.T @ rust_vectors,
            np.eye(6),
            atol=2.0e-10,
            rtol=2.0e-10,
        )
        compare_array(
            f"{scenario_id} right singular vector orthogonality (Python)",
            python_vectors.T @ python_vectors,
            np.eye(6),
            atol=2.0e-10,
            rtol=2.0e-10,
        )
        for column in range(6):
            rust_projector = np.outer(rust_vectors[:, column], rust_vectors[:, column])
            python_projector = np.outer(python_vectors[:, column], python_vectors[:, column])
            compare_array(
                f"{scenario_id} singular-vector projector {column}",
                rust_projector,
                python_projector,
                atol=2.0e-6,
                rtol=2.0e-5,
            )

        if rust_case["alias_measurement_separation_sigma"] is None:
            if py_case["alias_measurement_separation_sigma"] is not None:
                raise AssertionError(f"{scenario_id} alias receipt differs")
        else:
            close(
                f"{scenario_id} alias measurement separation",
                float(rust_case["alias_measurement_separation_sigma"]),
                float(py_case["alias_measurement_separation_sigma"]),
                atol=1.0e-12,
                rtol=1.0e-8,
            )

        rust_hog = rust_case["hog_directions"]
        python_hog = py_case["hog_directions"]
        if len(rust_hog) != len(python_hog) or len(rust_hog) != 10:
            raise AssertionError(f"{scenario_id}: expected six SVD and four sphere directions")
        for rust_direction, python_direction in zip(rust_hog, python_hog, strict=True):
            if rust_direction["direction_id"] != python_direction["direction_id"]:
                raise AssertionError(f"{scenario_id}: HOG direction ordering differs")
            for key in (
                "first_order_response",
                "second_order_response",
                "covariance_extent",
            ):
                close(
                    f"{scenario_id} {rust_direction['direction_id']} {key}",
                    float(rust_direction[key]),
                    float(python_direction[key]),
                    atol=1.0e-9,
                    rtol=2.0e-7,
                )
            for key in (
                "epsilon_star_disposition",
                "curvature_exposure_disposition",
            ):
                if rust_direction[key] != python_direction[key]:
                    raise AssertionError(
                        f"{scenario_id} {rust_direction['direction_id']} {key} differs"
                    )
            for key in ("epsilon_star", "curvature_exposure"):
                a = rust_direction[key]
                b = python_direction[key]
                if a is None or b is None:
                    if a is not None or b is not None:
                        raise AssertionError(
                            f"{scenario_id} {rust_direction['direction_id']} {key} null mismatch"
                        )
                else:
                    close(
                        f"{scenario_id} {rust_direction['direction_id']} {key}",
                        float(a),
                        float(b),
                        atol=1.0e-9,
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
        "Vector SP-EOG/HOG parity passed: 13-point full-covariance reconstruction, "
        "Cholesky regression, direct-SVD spectra/subspaces, directional curvature, "
        "and branch-alias retention"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
