# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Compare Rust information bookkeeping and NumPy distributed consensus receipts."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np


def array_close(label: str, left: Any, right: Any, atol: float = 1.0e-10, rtol: float = 1.0e-9) -> None:
    a = np.asarray(left, dtype=np.float64)
    b = np.asarray(right, dtype=np.float64)
    if a.shape != b.shape or not np.allclose(a, b, atol=atol, rtol=rtol):
        delta = float(np.max(np.abs(a - b))) if a.shape == b.shape else math.inf
        raise AssertionError(f"{label}: shape/delta mismatch, max_abs={delta:.6e}")


def scalar_close(label: str, left: float, right: float, atol: float = 1.0e-10, rtol: float = 1.0e-9) -> None:
    if not math.isclose(float(left), float(right), abs_tol=atol, rel_tol=rtol):
        raise AssertionError(f"{label}: Rust={left:.16e}, Python={right:.16e}")


def compare_posterior(label: str, rust: dict[str, Any], python: dict[str, Any]) -> None:
    for key in ("mean", "covariance"):
        array_close(f"{label} {key}", rust[key], python[key])
    scalar_close(f"{label} trace", rust["covariance_trace"], python["covariance_trace"])
    scalar_close(
        f"{label} logdet",
        rust["covariance_log_determinant"],
        python["covariance_log_determinant"],
    )
    array_close(
        f"{label} precision",
        rust["information"]["precision"],
        python["information"]["precision"],
    )
    array_close(
        f"{label} information vector",
        rust["information"]["information_vector"],
        python["information"]["information_vector"],
    )


def compare(rust: dict[str, Any], python: dict[str, Any]) -> None:
    for key in ("schema_version", "benchmark_id", "state_dimension", "agent_count", "passed", "claim_boundary"):
        if rust[key] != python[key]:
            raise AssertionError(f"top-level {key} differs")
    array_close("known truth", rust["known_truth"], python["known_truth"])
    scalar_close("centralized truth error", rust["centralized_truth_error"], python["centralized_truth_error"])
    scalar_close("naive truth error", rust["naive_truth_error"], python["naive_truth_error"])
    if not rust["passed"] or not python["passed"]:
        raise AssertionError("one or both distributed-fusion reports failed")

    compare_posterior("centralized oracle", rust["centralized_oracle"], python["centralized_oracle"])
    compare_posterior("naive posterior sum", rust["naive_posterior_sum"], python["naive_posterior_sum"])
    compare_posterior(
        "prior-corrected fusion",
        rust["prior_corrected_information_sum"],
        python["prior_corrected_information_sum"],
    )
    scalar_close(
        "naive covariance trace ratio",
        rust["naive_covariance_trace_ratio"],
        python["naive_covariance_trace_ratio"],
    )
    if rust["prior_mismatch_disposition"] != python["prior_mismatch_disposition"]:
        raise AssertionError("prior mismatch disposition differs")
    if rust["correlated_noise_disposition"] != python["correlated_noise_disposition"]:
        raise AssertionError("correlated noise disposition differs")

    rust_ci = rust["covariance_intersection"]
    python_ci = python["covariance_intersection"]
    array_close("CI weights", rust_ci["weights"], python_ci["weights"], atol=0.0, rtol=0.0)
    if rust_ci["covariance_dominates_central"] != python_ci["covariance_dominates_central"]:
        raise AssertionError("CI PSD conservatism disposition differs")
    compare_posterior("CI posterior", rust_ci["posterior"], python_ci["posterior"])
    for key in (
        "minimum_eigenvalue_ci_minus_central",
        "conservatism_trace_ratio",
    ):
        scalar_close(f"CI {key}", rust_ci[key], python_ci[key])

    if len(rust["local_posteriors"]) != 4 or len(python["local_posteriors"]) != 4:
        raise AssertionError("expected exactly four local posteriors")
    for rust_local, python_local in zip(
        rust["local_posteriors"], python["local_posteriors"], strict=True
    ):
        if rust_local["agent_id"] != python_local["agent_id"]:
            raise AssertionError("agent order / identity differs")
        array_close(
            f"{rust_local['agent_id']} evidence increment",
            rust_local["evidence_increment"],
            python_local["evidence_increment"],
        )
        compare_posterior(
            f"{rust_local['agent_id']} local posterior",
            rust_local["posterior"],
            python_local["posterior"],
        )

    scalar_close(
        "order permutation error",
        rust["order_permutation_error"],
        python["order_permutation_error"],
    )
    if len(rust["graph_sweeps"]) != len(python["graph_sweeps"]):
        raise AssertionError("graph count differs")
    for rust_graph, python_graph in zip(
        rust["graph_sweeps"], python["graph_sweeps"], strict=True
    ):
        if rust_graph["graph_id"] != python_graph["graph_id"]:
            raise AssertionError("graph order / identity differs")
        for key in ("connected", "edge_count", "passed"):
            if rust_graph[key] != python_graph[key]:
                raise AssertionError(f"{rust_graph['graph_id']} {key} differs")
        if len(rust_graph["consensus_rounds"]) != len(python_graph["consensus_rounds"]):
            raise AssertionError(f"{rust_graph['graph_id']} round sweep length differs")
        for rust_round, python_round in zip(
            rust_graph["consensus_rounds"],
            python_graph["consensus_rounds"],
            strict=True,
        ):
            for key in ("rounds", "global_status", "directed_message_count", "payload_bytes"):
                if rust_round[key] != python_round[key]:
                    raise AssertionError(f"{rust_graph['graph_id']} {key} differs")
            for key in (
                "maximum_evidence_error",
                "maximum_estimate_error",
                "maximum_covariance_error",
            ):
                scalar_close(
                    f"{rust_graph['graph_id']} rounds={rust_round['rounds']} {key}",
                    rust_round[key],
                    python_round[key],
                    atol=2.0e-10,
                    rtol=1.0e-8,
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
        "Distributed consensus parity passed: centralized and corrected priors, "
        "naive overconfidence control, CI, four graph topologies, disconnected control, "
        "finite-round errors and communication payloads"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
