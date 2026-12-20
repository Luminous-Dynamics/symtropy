# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Independent NumPy reference for shared-prior fusion and finite-round consensus."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np

AGENTS = 4
N = 2
INFO_DIM = 5


def finite(value: float, label: str) -> None:
    if not math.isfinite(value):
        raise ValueError(f"{label} must be finite")


def information_matrix(value: dict[str, Any]) -> tuple[np.ndarray, np.ndarray]:
    return (
        np.asarray(value["precision"], dtype=np.float64),
        np.asarray(value["information_vector"], dtype=np.float64),
    )


def pack_information(precision: np.ndarray, vector: np.ndarray) -> np.ndarray:
    return np.asarray(
        [
            precision[0, 0],
            0.5 * (precision[0, 1] + precision[1, 0]),
            precision[1, 1],
            vector[0],
            vector[1],
        ],
        dtype=np.float64,
    )


def unpack_information(value: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    return (
        np.asarray([[value[0], value[1]], [value[1], value[2]]], dtype=np.float64),
        np.asarray([value[3], value[4]], dtype=np.float64),
    )


def posterior(precision: np.ndarray, information_vector: np.ndarray) -> dict[str, Any]:
    covariance = np.linalg.inv(precision)
    mean = covariance @ information_vector
    sign, logdet = np.linalg.slogdet(covariance)
    if sign <= 0:
        raise ValueError("posterior covariance is not positive definite")
    return {
        "information": {
            "precision": precision.tolist(),
            "information_vector": information_vector.tolist(),
        },
        "mean": mean.tolist(),
        "covariance": covariance.tolist(),
        "covariance_trace": float(np.trace(covariance)),
        "covariance_log_determinant": float(logdet),
    }


def prior_information(fixture: dict[str, Any]) -> tuple[np.ndarray, np.ndarray]:
    covariance = np.asarray(fixture["prior_covariance"], dtype=np.float64)
    mean = np.asarray(fixture["prior_mean"], dtype=np.float64)
    precision = np.linalg.inv(covariance)
    return precision, precision @ mean


def evidence_increment(agent: dict[str, Any]) -> tuple[np.ndarray, np.ndarray]:
    h = np.asarray(agent["measurement_row"], dtype=np.float64)
    variance = float(agent["measurement_variance"])
    value = float(agent["measurement"])
    finite(variance, "measurement variance")
    finite(value, "measurement")
    if variance <= 0:
        raise ValueError("measurement variance must be positive")
    return np.outer(h, h) / variance, h * value / variance


def independent_noise(matrix: Any) -> bool:
    value = np.asarray(matrix, dtype=np.float64)
    if value.shape != (AGENTS, AGENTS) or not np.isfinite(value).all():
        return False
    return bool(np.allclose(value, np.eye(AGENTS), rtol=0.0, atol=1.0e-12))


def corrected_information_sum(
    prior_precision: np.ndarray,
    prior_vector: np.ndarray,
    local_posteriors: list[tuple[np.ndarray, np.ndarray]],
    prior_ids: list[str],
    expected_prior_id: str,
) -> tuple[np.ndarray, np.ndarray]:
    if len(prior_ids) != len(local_posteriors) or any(
        value != expected_prior_id for value in prior_ids
    ):
        raise ValueError("PRIOR_MISMATCH: common prior identity is not established")
    precision = sum((row[0] for row in local_posteriors), np.zeros((N, N)))
    vector = sum((row[1] for row in local_posteriors), np.zeros(N))
    precision -= (len(local_posteriors) - 1) * prior_precision
    vector -= (len(local_posteriors) - 1) * prior_vector
    return precision, vector


def covariance_intersection(
    local_posteriors: list[tuple[np.ndarray, np.ndarray]], step: float
) -> tuple[list[float], np.ndarray, np.ndarray]:
    grid = round(1.0 / step)
    if grid <= 0 or abs(grid * step - 1.0) > 1.0e-10:
        raise ValueError("CI grid step must divide one")
    best_score = -math.inf
    best_weights: list[float] | None = None
    best_precision = None
    best_vector = None
    for first in range(grid + 1):
        for second in range(grid - first + 1):
            for third in range(grid - first - second + 1):
                fourth = grid - first - second - third
                weights = np.asarray(
                    [first, second, third, fourth], dtype=np.float64
                ) / grid
                precision = sum(
                    (weights[index] * local_posteriors[index][0] for index in range(AGENTS)),
                    np.zeros((N, N)),
                )
                vector = sum(
                    (weights[index] * local_posteriors[index][1] for index in range(AGENTS)),
                    np.zeros(N),
                )
                determinant = float(np.linalg.det(precision))
                if determinant > 0.0 and math.isfinite(determinant):
                    score = math.log(determinant)
                    if score > best_score + 1.0e-14:
                        best_score = score
                        best_weights = weights.tolist()
                        best_precision = precision
                        best_vector = vector
    if best_weights is None or best_precision is None or best_vector is None:
        raise ValueError("CI simplex search did not find positive-definite fusion")
    return best_weights, best_precision, best_vector


def graph_matrix(adjacency: Any) -> tuple[np.ndarray, int, bool]:
    a = np.asarray(adjacency, dtype=np.float64)
    if a.shape != (AGENTS, AGENTS) or not np.allclose(a, a.T, atol=1.0e-12):
        raise ValueError("adjacency must be a symmetric 4x4 matrix")
    if np.any(np.diag(a) != 0):
        raise ValueError("self loops are not permitted")
    degree = np.sum(a > 0.5, axis=1)
    weights = np.zeros((AGENTS, AGENTS), dtype=np.float64)
    edge_count = 0
    for i in range(AGENTS):
        for j in range(i + 1, AGENTS):
            if a[i, j] > 0.5:
                w = 1.0 / (1.0 + max(int(degree[i]), int(degree[j])))
                weights[i, j] = weights[j, i] = w
                edge_count += 1
    np.fill_diagonal(weights, 1.0 - weights.sum(axis=1))

    # Connectivity is checked by a basic traversal, independently of whether
    # an apparent small consensus residual has happened to occur.
    visited = {0}
    frontier = [0]
    while frontier:
        node = frontier.pop()
        for neighbor in range(AGENTS):
            if a[node, neighbor] > 0.5 and neighbor not in visited:
                visited.add(neighbor)
                frontier.append(neighbor)
    return weights, edge_count, len(visited) == AGENTS


def consensus_sweep(
    fixture: dict[str, Any],
    graph: dict[str, Any],
    increments: list[tuple[np.ndarray, np.ndarray]],
    global_precision_increment: np.ndarray,
    global_vector_increment: np.ndarray,
    prior_precision: np.ndarray,
    prior_vector: np.ndarray,
    central: dict[str, Any],
) -> dict[str, Any]:
    adjacency = graph["adjacency"]
    weights, edge_count, connected = graph_matrix(adjacency)
    states = np.asarray(
        [pack_information(precision, vector) for precision, vector in increments],
        dtype=np.float64,
    )
    rounds = fixture["consensus_rounds"]
    snapshots = []
    current_round = 0
    for requested_round in rounds:
        while current_round < requested_round:
            states = weights @ states
            current_round += 1
        maximum_evidence_error = 0.0
        maximum_estimate_error = 0.0
        maximum_covariance_error = 0.0
        for state in states:
            precision_increment, vector_increment = unpack_information(
                AGENTS * state
            )
            precision = prior_precision + precision_increment
            vector = prior_vector + vector_increment
            local = posterior(precision, vector)
            maximum_evidence_error = max(
                maximum_evidence_error,
                float(
                    np.linalg.norm(
                        AGENTS * state
                        - pack_information(
                            global_precision_increment, global_vector_increment
                        )
                    )
                ),
            )
            maximum_estimate_error = max(
                maximum_estimate_error,
                float(np.linalg.norm(np.asarray(local["mean"]) - np.asarray(central["mean"]))),
            )
            maximum_covariance_error = max(
                maximum_covariance_error,
                float(
                    np.linalg.norm(
                        np.asarray(local["covariance"])
                        - np.asarray(central["covariance"]),
                        ord="fro",
                    )
                ),
            )
        snapshots.append({
            "rounds": requested_round,
            "global_status": (
                "CONNECTED_CONSENSUS" if connected else "NO_GLOBAL_CONSENSUS"
            ),
            "maximum_evidence_error": maximum_evidence_error,
            "maximum_estimate_error": maximum_estimate_error,
            "maximum_covariance_error": maximum_covariance_error,
            "directed_message_count": 2 * edge_count * requested_round,
            "payload_bytes": (
                2
                * edge_count
                * requested_round
                * fixture["consensus_payload_scalars"]
                * fixture["bytes_per_scalar"]
            ),
        })
    return {
        "graph_id": graph["graph_id"],
        "connected": connected,
        "edge_count": edge_count,
        "consensus_rounds": snapshots,
        "passed": (
            snapshots[-1]["global_status"] == "CONNECTED_CONSENSUS"
            and snapshots[-1]["maximum_evidence_error"] <= 1.0e-8
            and snapshots[-1]["maximum_estimate_error"] <= 1.0e-8
            and snapshots[-1]["maximum_covariance_error"] <= 1.0e-8
            if connected
            else snapshots[-1]["global_status"] == "NO_GLOBAL_CONSENSUS"
            and snapshots[-1]["maximum_evidence_error"] > 1.0e-5
        ),
    }


def evaluate(fixture: dict[str, Any]) -> dict[str, Any]:
    if fixture["schema_version"] != 1 or fixture["state_dimension"] != N:
        raise ValueError("unsupported distributed-consensus fixture")
    if fixture["agent_count"] != AGENTS or len(fixture["agents"]) != AGENTS:
        raise ValueError("fixture must contain exactly four agents")
    if not independent_noise(fixture["measurement_noise_correlation_matrix"]):
        raise ValueError("measurement noise is not independent; additive increments invalid")
    prior_precision, prior_vector = prior_information(fixture)

    increments = [evidence_increment(agent) for agent in fixture["agents"]]
    local_information = [
        (prior_precision + dl, prior_vector + de) for dl, de in increments
    ]
    local_posteriors = [
        {
            "agent_id": agent["agent_id"],
            "evidence_increment": pack_information(*increment).tolist(),
            "posterior": posterior(*local),
        }
        for agent, increment, local in zip(
            fixture["agents"], increments, local_information, strict=True
        )
    ]

    global_precision_increment = sum(
        (increment[0] for increment in increments), np.zeros((N, N))
    )
    global_vector_increment = sum(
        (increment[1] for increment in increments), np.zeros(N)
    )
    central_precision = prior_precision + global_precision_increment
    central_vector = prior_vector + global_vector_increment
    central = posterior(central_precision, central_vector)

    naive_precision = sum((item[0] for item in local_information), np.zeros((N, N)))
    naive_vector = sum((item[1] for item in local_information), np.zeros(N))
    naive = posterior(naive_precision, naive_vector)

    prior_ids = [agent["prior_identity"] for agent in fixture["agents"]]
    corrected_precision, corrected_vector = corrected_information_sum(
        prior_precision,
        prior_vector,
        local_information,
        prior_ids,
        fixture["prior_identity"],
    )
    corrected = posterior(corrected_precision, corrected_vector)

    ci_weights, ci_precision, ci_vector = covariance_intersection(
        local_information, fixture["ci_weight_grid_step"]
    )
    ci = posterior(ci_precision, ci_vector)
    ci_gap = np.asarray(ci["covariance"]) - np.asarray(central["covariance"])
    ci_min_eigen = float(np.linalg.eigvalsh(ci_gap)[0])
    ci_dominates = ci_min_eigen >= -1.0e-10

    mismatch_rejected = False
    try:
        corrected_information_sum(
            prior_precision,
            prior_vector,
            local_information,
            fixture["prior_mismatch_control"]["agent_prior_identities"],
            fixture["prior_identity"],
        )
    except ValueError:
        mismatch_rejected = True

    correlated_noise_rejected = not independent_noise(
        fixture["correlated_noise_control"]["correlation_matrix"]
    )

    graph_receipts = [
        consensus_sweep(
            fixture,
            graph,
            increments,
            global_precision_increment,
            global_vector_increment,
            prior_precision,
            prior_vector,
            central,
        )
        for graph in fixture["graphs"]
    ]
    reversed_precision = sum(
        (increment[0] for increment in reversed(increments)), prior_precision.copy()
    )
    reversed_vector = sum(
        (increment[1] for increment in reversed(increments)), prior_vector.copy()
    )
    order_error = float(
        math.sqrt(
            np.linalg.norm(reversed_precision - central_precision, ord="fro") ** 2
            + np.linalg.norm(reversed_vector - central_vector) ** 2
        )
    )
    naive_trace_ratio = naive["covariance_trace"] / central["covariance_trace"]
    known_truth = np.asarray(fixture["known_truth"], dtype=np.float64)
    centralized_truth_error = float(np.linalg.norm(np.asarray(central["mean"]) - known_truth))
    naive_truth_error = float(np.linalg.norm(np.asarray(naive["mean"]) - known_truth))
    passed = (
        np.allclose(corrected_precision, central_precision, rtol=0.0, atol=1.0e-10)
        and np.allclose(corrected_vector, central_vector, rtol=0.0, atol=1.0e-10)
        and naive_trace_ratio < 1.0
        and ci_dominates
        and mismatch_rejected
        and correlated_noise_rejected
        and order_error <= 1.0e-10
        and all(row["passed"] for row in graph_receipts)
    )
    return {
        "schema_version": 1,
        "benchmark_id": fixture["benchmark_id"],
        "state_dimension": N,
        "agent_count": AGENTS,
        "known_truth": known_truth.tolist(),
        "centralized_truth_error": centralized_truth_error,
        "naive_truth_error": naive_truth_error,
        "prior_information": {
            "precision": prior_precision.tolist(),
            "information_vector": prior_vector.tolist(),
        },
        "centralized_oracle": central,
        "local_posteriors": local_posteriors,
        "naive_posterior_sum": naive,
        "prior_corrected_information_sum": corrected,
        "naive_covariance_trace_ratio": naive_trace_ratio,
        "covariance_intersection": {
            "weight_grid_step": fixture["ci_weight_grid_step"],
            "weights": ci_weights,
            "posterior": ci,
            "minimum_eigenvalue_ci_minus_central": ci_min_eigen,
            "covariance_dominates_central": ci_dominates,
            "conservatism_trace_ratio": (
                ci["covariance_trace"] / central["covariance_trace"]
            ),
        },
        "prior_mismatch_disposition": (
            "PRIOR_MISMATCH_REJECTED" if mismatch_rejected else "UNSAFE_PRIOR_SUBTRACTION"
        ),
        "correlated_noise_disposition": (
            "INDEPENDENCE_ASSUMPTION_REJECTED"
            if correlated_noise_rejected
            else "UNSAFE_INDEPENDENT_FUSION"
        ),
        "graph_sweeps": graph_receipts,
        "order_permutation_error": order_error,
        "passed": bool(passed),
        "claim_boundary": (
            "linear-Gaussian two-dimensional shared-prior information bookkeeping "
            "and finite-round average consensus only; not a nonlinear navigation "
            "filter, measured network latency, or flight-safety result"
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixture",
        default="research/spacecraft/distributed-consensus-known-answer-v0.1.json",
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
