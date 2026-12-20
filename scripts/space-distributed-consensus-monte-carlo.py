# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Seeded truth Monte Carlo for prior double-counting and conservative CI coverage."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np

N = 2
AGENTS = 4
CHI2_2_95 = 5.991464547
TRIALS_DEFAULT = 20_000
SEED_DEFAULT = 20_261_220


def posterior(precision: np.ndarray, information_vector: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    covariance = np.linalg.inv(precision)
    mean = covariance @ information_vector
    return mean, covariance


def evidence_increment(
    row: np.ndarray, variance: float, measurement: np.ndarray
) -> tuple[np.ndarray, np.ndarray]:
    return np.outer(row, row) / variance, row[:, None] * measurement[:, None] / variance


def covariance_intersection_weights(
    local_precisions: list[np.ndarray], step: float
) -> np.ndarray:
    grid = round(1.0 / step)
    best_score = -math.inf
    best_weights = None
    for first in range(grid + 1):
        for second in range(grid - first + 1):
            for third in range(grid - first - second + 1):
                fourth = grid - first - second - third
                weights = np.asarray([first, second, third, fourth], dtype=np.float64) / grid
                precision = sum(
                    (weights[index] * local_precisions[index] for index in range(AGENTS)),
                    np.zeros((N, N)),
                )
                determinant = float(np.linalg.det(precision))
                if determinant > 0.0:
                    score = math.log(determinant)
                    if score > best_score + 1.0e-14:
                        best_score = score
                        best_weights = weights
    if best_weights is None:
        raise ValueError("CI grid search did not find positive-definite fusion")
    return best_weights


def wilson_interval(successes: int, trials: int, z: float = 1.959963984540054) -> list[float]:
    proportion = successes / trials
    denominator = 1.0 + z * z / trials
    center = (proportion + z * z / (2.0 * trials)) / denominator
    margin = (
        z
        * math.sqrt(
            proportion * (1.0 - proportion) / trials
            + z * z / (4.0 * trials * trials)
        )
        / denominator
    )
    return [center - margin, center + margin]


def score_estimator(
    label: str,
    estimates: np.ndarray,
    covariance: np.ndarray,
    truth: np.ndarray,
) -> dict[str, Any]:
    errors = estimates - truth
    covariance_inverse = np.linalg.inv(covariance)
    nees = np.einsum("ti,ij,tj->t", errors, covariance_inverse, errors)
    squared_error = np.sum(errors * errors, axis=1)
    mse = float(np.mean(squared_error))
    coverage_successes = int(np.count_nonzero(nees <= CHI2_2_95))
    trials = len(truth)
    coverage = coverage_successes / trials
    return {
        "estimator": label,
        "rmse": math.sqrt(mse),
        "mean_squared_error": mse,
        "mean_squared_error_over_covariance_trace": mse / float(np.trace(covariance)),
        "mean_nees": float(np.mean(nees)),
        "p95_nees": float(np.quantile(nees, 0.95)),
        "coverage_95": coverage,
        "coverage_95_wilson_interval": wilson_interval(coverage_successes, trials),
    }


def evaluate(fixture: dict[str, Any], trials: int, seed: int) -> dict[str, Any]:
    if trials < 1:
        raise ValueError("trial count must be positive")
    prior_mean = np.asarray(fixture["prior_mean"], dtype=np.float64)
    prior_covariance = np.asarray(fixture["prior_covariance"], dtype=np.float64)
    prior_precision = np.linalg.inv(prior_covariance)
    prior_information_vector = prior_precision @ prior_mean
    rows = [np.asarray(agent["measurement_row"], dtype=np.float64) for agent in fixture["agents"]]
    variances = np.asarray(
        [float(agent["measurement_variance"]) for agent in fixture["agents"]],
        dtype=np.float64,
    )
    truth_reference = np.asarray(fixture["known_truth"], dtype=np.float64)
    noise_model = fixture["measurement_noise_correlation_matrix"]
    if not np.allclose(noise_model, np.eye(AGENTS), rtol=0.0, atol=1.0e-12):
        raise ValueError("this Monte Carlo requires the fixture's independent sensor noise model")

    increments_precision = [
        np.outer(row, row) / variance for row, variance in zip(rows, variances, strict=True)
    ]
    local_precisions = [
        prior_precision + increment for increment in increments_precision
    ]
    local_covariances = [np.linalg.inv(precision) for precision in local_precisions]
    central_precision = prior_precision + sum(increments_precision, np.zeros((N, N)))
    central_covariance = np.linalg.inv(central_precision)

    ci_weights = covariance_intersection_weights(
        local_precisions, float(fixture["ci_weight_grid_step"])
    )
    ci_precision = sum(
        (ci_weights[index] * local_precisions[index] for index in range(AGENTS)),
        np.zeros((N, N)),
    )
    ci_covariance = np.linalg.inv(ci_precision)

    # One seeded draw for the common latent truth and four conditionally
    # independent measurements. This directly tests the shared-prior semantics.
    rng = np.random.default_rng(seed)
    truth = rng.multivariate_normal(prior_mean, prior_covariance, size=trials)
    measurements = np.column_stack([
        truth @ row + rng.normal(0.0, math.sqrt(variance), size=trials)
        for row, variance in zip(rows, variances, strict=True)
    ])

    local_information_vectors = [
        prior_information_vector[None, :]
        + measurements[:, index, None] * (rows[index] / variances[index])[None, :]
        for index in range(AGENTS)
    ]
    local_information_vectors_array = np.stack(local_information_vectors, axis=1)
    local_estimates = [
        local_information_vectors_array[:, index, :] @ local_covariances[index].T
        for index in range(AGENTS)
    ]

    central_information_vectors = prior_information_vector[None, :] + sum(
        (
            measurements[:, index, None]
            * (rows[index] / variances[index])[None, :]
            for index in range(AGENTS)
        ),
        np.zeros((trials, N)),
    )
    central_estimates = central_information_vectors @ central_covariance.T

    # The uncorrected posterior sum repeats the same prior information once
    # per sensor. The corrected formula is identical to the centralized batch.
    naive_precision = sum(local_precisions, np.zeros((N, N)))
    naive_covariance = np.linalg.inv(naive_precision)
    naive_information_vectors = local_information_vectors_array.sum(axis=1)
    naive_estimates = naive_information_vectors @ naive_covariance.T

    corrected_precision = naive_precision - (AGENTS - 1) * prior_precision
    corrected_covariance = np.linalg.inv(corrected_precision)
    corrected_information_vectors = (
        naive_information_vectors - (AGENTS - 1) * prior_information_vector[None, :]
    )
    corrected_estimates = corrected_information_vectors @ corrected_covariance.T

    ci_information_vectors = np.einsum(
        "i,tij->tj", ci_weights, local_information_vectors_array
    )
    ci_estimates = ci_information_vectors @ ci_covariance.T

    metrics = [
        score_estimator("centralized-batch", central_estimates, central_covariance, truth),
        score_estimator("prior-corrected-information-sum", corrected_estimates, corrected_covariance, truth),
        score_estimator("naive-posterior-information-sum", naive_estimates, naive_covariance, truth),
        score_estimator("covariance-intersection", ci_estimates, ci_covariance, truth),
    ]
    for index in range(AGENTS):
        metrics.append(
            score_estimator(
                f"independent-local-{index}",
                local_estimates[index],
                local_covariances[index],
                truth,
            )
        )

    central = metrics[0]
    corrected = metrics[1]
    naive = metrics[2]
    ci = metrics[3]
    corrected_error = float(
        np.max(np.abs(corrected_estimates - central_estimates))
    )
    passed = (
        corrected_error <= 1.0e-10
        and 1.85 <= central["mean_nees"] <= 2.15
        and 0.94 <= central["coverage_95"] <= 0.96
        and naive["mean_nees"] >= 2.5
        and naive["coverage_95"] <= 0.90
        and ci["coverage_95"] >= 0.98
        and ci["mean_nees"] <= 1.35
        and np.linalg.eigvalsh(ci_covariance - central_covariance)[0] >= -1.0e-10
    )
    return {
        "schema_version": 1,
        "benchmark_id": fixture["benchmark_id"],
        "seed": seed,
        "trials": trials,
        "known_truth_reference": truth_reference.tolist(),
        "ci_weights": ci_weights.tolist(),
        "centralized_vs_corrected_max_estimate_difference": corrected_error,
        "ci_minus_central_minimum_covariance_eigenvalue": float(
            np.linalg.eigvalsh(ci_covariance - central_covariance)[0]
        ),
        "scores": metrics,
        "passed": bool(passed),
        "claim_boundary": (
            "seeded two-dimensional linear-Gaussian shared-prior calibration Monte Carlo; "
            "not a cislunar filter, real network latency test, or flight-safety result"
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixture",
        default="research/spacecraft/distributed-consensus-known-answer-v0.1.json",
    )
    parser.add_argument("--trials", type=int, default=TRIALS_DEFAULT)
    parser.add_argument("--seed", type=int, default=SEED_DEFAULT)
    parser.add_argument("--output")
    args = parser.parse_args()
    fixture = json.loads(Path(args.fixture).read_text(encoding="utf-8"))
    report = evaluate(fixture, args.trials, args.seed)
    output = json.dumps(report, indent=2) + "\n"
    if args.output:
        Path(args.output).write_text(output, encoding="utf-8")
    else:
        print(output, end="")
    return 0 if report["passed"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
