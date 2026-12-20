# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Independent NumPy/LAPACK challenger for vector SP-EOG/HOG known answers."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np

N = 6
M = 6
SIGMA_POINT_COUNT = 2 * N + 1
NUMERIC_TOLERANCE = 1.0e-11


def finite_array(value: Any, label: str) -> np.ndarray:
    result = np.asarray(value, dtype=np.float64)
    if not np.isfinite(result).all():
        raise ValueError(f"{label} contains non-finite values")
    return result


def quantize(value: float, scale: float, label: str) -> int:
    if not math.isfinite(value):
        raise ValueError(f"{label} must be finite")
    result = math.floor(abs(value) * scale + 0.5)
    return result if value >= 0.0 else -result


def cholesky(matrix: np.ndarray, label: str) -> np.ndarray:
    if matrix.shape[0] != matrix.shape[1]:
        raise ValueError(f"{label} must be square")
    if not np.allclose(matrix, matrix.T, rtol=0.0, atol=1.0e-12):
        raise ValueError(f"{label} must be symmetric")
    try:
        lower = np.linalg.cholesky(matrix)
    except np.linalg.LinAlgError as exc:
        raise ValueError(f"{label} must be positive definite") from exc
    return lower


def cholesky_residual(matrix: np.ndarray, lower: np.ndarray) -> float:
    denominator = max(float(np.linalg.norm(matrix, ord="fro")), np.finfo(float).tiny)
    return float(np.linalg.norm(lower @ lower.T - matrix, ord="fro") / denominator)


def sigma_weights(parameters: dict[str, float]) -> tuple[float, np.ndarray, np.ndarray, float]:
    alpha = float(parameters["alpha"])
    beta = float(parameters["beta"])
    kappa = float(parameters["kappa"])
    if not all(math.isfinite(value) for value in (alpha, beta, kappa)) or alpha <= 0.0:
        raise ValueError("invalid sigma-point parameters")
    lam = alpha * alpha * (N + kappa) - N
    denominator = N + lam
    if not math.isfinite(denominator) or denominator <= 0.0:
        raise ValueError("sigma-point n + lambda must be positive")
    mean_weights = np.full(SIGMA_POINT_COUNT, 1.0 / (2.0 * denominator))
    covariance_weights = mean_weights.copy()
    mean_weights[0] = lam / denominator
    covariance_weights[0] = mean_weights[0] + 1.0 - alpha * alpha + beta
    return lam, mean_weights, covariance_weights, math.sqrt(denominator)


def make_sigma_points(mean: np.ndarray, lower: np.ndarray, spread: float) -> np.ndarray:
    points = [mean.copy()]
    for column in range(N):
        displacement = spread * lower[:, column]
        points.append(mean + displacement)
        points.append(mean - displacement)
    result = np.asarray(points, dtype=np.float64)
    if result.shape != (SIGMA_POINT_COUNT, N):
        raise AssertionError(f"expected 13 six-dimensional sigma points, got {result.shape}")
    return result


def observation(scenario: dict[str, Any], state: np.ndarray) -> np.ndarray:
    linear = finite_array(scenario["linear_map"], "linear map")
    tensors = finite_array(scenario["quadratic_tensors"], "quadratic tensors")
    result = linear @ state
    for output in range(M):
        result[output] += 0.5 * float(state @ tensors[output] @ state)
    return result


def exact_jacobian(scenario: dict[str, Any], mean: np.ndarray) -> np.ndarray:
    linear = finite_array(scenario["linear_map"], "linear map")
    tensors = finite_array(scenario["quadratic_tensors"], "quadratic tensors")
    return np.stack([linear[index] + tensors[index] @ mean for index in range(M)])


def sp_eog_regression(
    scenario: dict[str, Any],
    mean: np.ndarray,
    points: np.ndarray,
    wm: np.ndarray,
    wc: np.ndarray,
    covariance_lower: np.ndarray,
) -> tuple[np.ndarray, np.ndarray]:
    outputs = np.asarray([observation(scenario, point) for point in points])
    if not np.isfinite(outputs).all():
        raise ValueError("non-finite sigma-point output")
    output_mean = np.einsum("i,ij->j", wm, outputs)
    dx = points - mean[None, :]
    dz = outputs - output_mean[None, :]
    cross_covariance = np.einsum("i,ij,ik->jk", wc, dx, dz)
    # Solve P X = P_xz through two triangular solves; never form P^-1.
    forward = np.linalg.solve(covariance_lower, cross_covariance)
    solved = np.linalg.solve(covariance_lower.T, forward)
    return solved.T, cross_covariance


def whiten_jacobian(jacobian: np.ndarray, measurement_lower: np.ndarray) -> np.ndarray:
    return np.linalg.solve(measurement_lower, jacobian)


def direct_svd(whitened: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    _left, singular_descending, right_transpose = np.linalg.svd(
        whitened, full_matrices=False
    )
    order = np.arange(len(singular_descending) - 1, -1, -1)
    return singular_descending[order], right_transpose.T[:, order]


def epsilon_star(first_order: float, second_order: float) -> tuple[str, float | None]:
    if second_order <= NUMERIC_TOLERANCE:
        if first_order <= NUMERIC_TOLERANCE:
            return "UNDEFINED", None
        return "UNBOUNDED", None
    if first_order <= NUMERIC_TOLERANCE:
        return "ZERO", 0.0
    return "FINITE", 2.0 * first_order / second_order


def curvature_exposure(
    covariance_extent: float, disposition: str, epsilon: float | None
) -> tuple[float | None, str]:
    if disposition == "FINITE" and epsilon is not None and epsilon > NUMERIC_TOLERANCE:
        return 3.0 * covariance_extent / epsilon, "FINITE"
    if disposition == "ZERO":
        return None, "UNBOUNDED"
    if disposition == "UNBOUNDED":
        return 0.0, "ZERO"
    return None, "UNDEFINED"


def directional_receipt(
    scenario: dict[str, Any],
    direction_id: str,
    direction: np.ndarray,
    mean: np.ndarray,
    covariance: np.ndarray,
    jacobian: np.ndarray,
    measurement_lower: np.ndarray,
) -> dict[str, Any]:
    vector = np.asarray(direction, dtype=np.float64)
    vector_norm = float(np.linalg.norm(vector))
    if vector_norm <= np.finfo(float).tiny or not math.isfinite(vector_norm):
        raise ValueError("HOG direction must be finite and nonzero")
    vector = vector / vector_norm
    whitened_first = np.linalg.solve(measurement_lower, jacobian @ vector)
    first_order = float(np.linalg.norm(whitened_first))
    tensors = finite_array(scenario["quadratic_tensors"], "quadratic tensors")
    curvature = np.asarray(
        [float(vector @ tensors[index] @ vector) for index in range(M)],
        dtype=np.float64,
    )
    whitened_second = np.linalg.solve(measurement_lower, curvature)
    second_order = float(np.linalg.norm(whitened_second))
    disposition, epsilon = epsilon_star(first_order, second_order)
    covariance_extent = math.sqrt(max(float(vector @ covariance @ vector), 0.0))
    exposure, exposure_disposition = curvature_exposure(
        covariance_extent, disposition, epsilon
    )
    return {
        "direction_id": direction_id,
        "direction": vector.tolist(),
        "first_order_response": first_order,
        "second_order_response": second_order,
        "epsilon_star": epsilon,
        "epsilon_star_disposition": disposition,
        "covariance_extent": covariance_extent,
        "curvature_exposure": exposure,
        "curvature_exposure_disposition": exposure_disposition,
    }


def alias_check(
    scenario: dict[str, Any], measurement_lower: np.ndarray
) -> tuple[float | None, str]:
    if not scenario["alias_pair"]:
        return None, "NO_ALIAS_CONTROL"
    amplitude = float(scenario["alias_probe_amplitude"])
    plus = np.zeros(N, dtype=np.float64)
    minus = np.zeros(N, dtype=np.float64)
    plus[5] = amplitude
    minus[5] = -amplitude
    difference = observation(scenario, plus) - observation(scenario, minus)
    whitened = np.linalg.solve(measurement_lower, difference)
    separation = float(np.linalg.norm(whitened))
    if separation <= 1.0e-10:
        return separation, "RETAIN_BOTH"
    return separation, "NOT_PROVEN_ALIAS"


def evaluate_scenario(
    scenario: dict[str, Any],
    weights: tuple[float, np.ndarray, np.ndarray, float],
    sphere_probes: list[list[float]],
    rank_tolerance: float,
) -> dict[str, Any]:
    mean = finite_array(scenario["mean"], "belief mean")
    covariance = finite_array(scenario["covariance"], "state covariance")
    measurement_covariance = finite_array(
        scenario["measurement_covariance"], "measurement covariance"
    )
    covariance_lower = cholesky(covariance, "state covariance")
    measurement_lower = cholesky(measurement_covariance, "measurement covariance")
    lam, wm, wc, spread = weights
    points = make_sigma_points(mean, covariance_lower, spread)

    deltas = points - mean[None, :]
    reconstructed_covariance = np.einsum("i,ij,ik->jk", wc, deltas, deltas)
    covariance_residual = float(
        np.linalg.norm(reconstructed_covariance - covariance, ord="fro")
        / max(np.linalg.norm(covariance, ord="fro"), np.finfo(float).tiny)
    )

    effective_jacobian, cross_covariance = sp_eog_regression(
        scenario, mean, points, wm, wc, covariance_lower
    )
    jacobian = exact_jacobian(scenario, mean)
    jacobian_error = float(
        np.linalg.norm(effective_jacobian - jacobian, ord="fro")
        / max(np.linalg.norm(jacobian, ord="fro"), np.finfo(float).tiny)
    )
    whitened = whiten_jacobian(jacobian, measurement_lower)
    singular_values, right_vectors = direct_svd(whitened)
    threshold = (
        rank_tolerance * max(M, N) * np.finfo(float).eps * singular_values[-1]
    )
    rank = int(np.count_nonzero(singular_values > threshold))

    directions: list[tuple[str, np.ndarray]] = [
        (f"right-singular-vector-{index}", right_vectors[:, index])
        for index in range(N)
    ]
    for index, direction in enumerate(sphere_probes):
        directions.append((f"sphere-probe-{index}", np.asarray(direction, dtype=np.float64)))
    hog = [
        directional_receipt(
            scenario,
            direction_id,
            direction,
            mean,
            covariance,
            jacobian,
            measurement_lower,
        )
        for direction_id, direction in directions
    ]

    alias_separation, branch_disposition = alias_check(
        scenario, measurement_lower
    )
    expected_branch = (
        branch_disposition == "RETAIN_BOTH"
        if scenario["alias_pair"]
        else branch_disposition == "NO_ALIAS_CONTROL"
    )
    passed = (
        rank == int(scenario["expected_rank"])
        and covariance_residual <= 1.0e-12
        and jacobian_error <= 1.0e-10
        and expected_branch
    )
    return {
        "scenario_id": scenario["scenario_id"],
        "numerical_rank": rank,
        "expected_rank": int(scenario["expected_rank"]),
        "covariance_condition_number": float(np.linalg.cond(covariance, 2)),
        "measurement_covariance_condition_number": float(
            np.linalg.cond(measurement_covariance, 2)
        ),
        "covariance_cholesky_residual": cholesky_residual(
            covariance, covariance_lower
        ),
        "measurement_cholesky_residual": cholesky_residual(
            measurement_covariance, measurement_lower
        ),
        "sigma_point_covariance_residual": covariance_residual,
        "effective_jacobian_relative_error": jacobian_error,
        "covariance": covariance.tolist(),
        "covariance_cholesky": covariance_lower.tolist(),
        "measurement_covariance": measurement_covariance.tolist(),
        "measurement_cholesky": measurement_lower.tolist(),
        "sigma_points": points.tolist(),
        "sigma_point_mean_weights": wm.tolist(),
        "sigma_point_covariance_weights": wc.tolist(),
        "measurement_cross_covariance": cross_covariance.tolist(),
        "exact_jacobian": jacobian.tolist(),
        "sp_eog_effective_jacobian": effective_jacobian.tolist(),
        "whitened_sensitivity": whitened.tolist(),
        "singular_values": singular_values.tolist(),
        "right_singular_vectors": right_vectors.tolist(),
        "hog_directions": hog,
        "alias_measurement_separation_sigma": alias_separation,
        "branch_disposition": branch_disposition,
        "passed": passed,
    }


def evaluate(fixture: dict[str, Any]) -> dict[str, Any]:
    if fixture["schema_version"] != 1 or fixture["state_dimension"] != N:
        raise ValueError("unsupported vector SP-EOG/HOG schema")
    if fixture["measurement_dimension"] != M or not fixture["scenarios"]:
        raise ValueError("unsupported measurement dimension or empty scenarios")
    rank_tolerance = float(fixture["rank_relative_tolerance"])
    if not math.isfinite(rank_tolerance) or rank_tolerance <= 0.0:
        raise ValueError("rank tolerance must be finite and positive")
    weights = sigma_weights(fixture["sigma_point_parameters"])
    scenarios = [
        evaluate_scenario(
            scenario, weights, fixture["sphere_probe_directions"], rank_tolerance
        )
        for scenario in fixture["scenarios"]
    ]
    lam, wm, wc, _spread = weights
    return {
        "schema_version": 1,
        "benchmark_id": fixture["benchmark_id"],
        "measurement_model": fixture["measurement_model"],
        "state_dimension": N,
        "measurement_dimension": M,
        "sigma_point_parameters": {
            "lambda_micro": quantize(lam, 1.0e6, "sigma lambda"),
            "mean_weights_micro": [
                quantize(float(value), 1.0e6, "sigma mean weight") for value in wm
            ],
            "covariance_weights_micro": [
                quantize(float(value), 1.0e6, "sigma covariance weight")
                for value in wc
            ],
        },
        "scenarios": scenarios,
        "passed": all(row["passed"] for row in scenarios),
        "claim_boundary": (
            "analytic six-state quadratic vector measurement contract only; not a "
            "CR3BP estimator, global identifiability proof, calibrated posterior, "
            "or navigation safety result"
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixture",
        default="research/spacecraft/vector-sp-eog-hog-known-answer-v0.1.json",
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
