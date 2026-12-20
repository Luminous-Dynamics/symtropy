# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Independent SciPy/NumPy challenger for the cislunar CR3BP observability fixture."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

import numpy as np
from scipy.integrate import solve_ivp

STATE_DIM = 6
AUG_DIM = 42
RTOL = 1.0e-13
ATOL = 1.0e-14


def cr3bp_state_derivative(state: np.ndarray, mu: float) -> np.ndarray:
    x, y, z, xd, yd, zd = state
    x1 = x + mu
    x2 = x - 1.0 + mu
    r1_sq = x1 * x1 + y * y + z * z
    r2_sq = x2 * x2 + y * y + z * z
    inv_r1_3 = 1.0 / (r1_sq * math.sqrt(r1_sq))
    inv_r2_3 = 1.0 / (r2_sq * math.sqrt(r2_sq))
    ax = 2.0 * yd + x - (1.0 - mu) * x1 * inv_r1_3 - mu * x2 * inv_r2_3
    ay = -2.0 * xd + y - (1.0 - mu) * y * inv_r1_3 - mu * y * inv_r2_3
    az = -(1.0 - mu) * z * inv_r1_3 - mu * z * inv_r2_3
    return np.asarray([xd, yd, zd, ax, ay, az], dtype=np.float64)


def cr3bp_jacobian(state: np.ndarray, mu: float) -> np.ndarray:
    x, y, z = state[:3]
    x1 = x + mu
    x2 = x - 1.0 + mu
    r1_sq = x1 * x1 + y * y + z * z
    r2_sq = x2 * x2 + y * y + z * z
    inv_r1_3 = 1.0 / (r1_sq * math.sqrt(r1_sq))
    inv_r2_3 = 1.0 / (r2_sq * math.sqrt(r2_sq))
    inv_r1_5 = inv_r1_3 / r1_sq
    inv_r2_5 = inv_r2_3 / r2_sq
    c1 = 1.0 - mu
    c2 = mu

    u_xx = 1.0 - c1 * inv_r1_3 - c2 * inv_r2_3
    u_xx += 3.0 * c1 * x1 * x1 * inv_r1_5 + 3.0 * c2 * x2 * x2 * inv_r2_5
    u_xy = 3.0 * c1 * x1 * y * inv_r1_5 + 3.0 * c2 * x2 * y * inv_r2_5
    u_xz = 3.0 * c1 * x1 * z * inv_r1_5 + 3.0 * c2 * x2 * z * inv_r2_5
    u_yy = 1.0 - c1 * inv_r1_3 - c2 * inv_r2_3
    u_yy += 3.0 * c1 * y * y * inv_r1_5 + 3.0 * c2 * y * y * inv_r2_5
    u_yz = 3.0 * c1 * y * z * inv_r1_5 + 3.0 * c2 * y * z * inv_r2_5
    u_zz = -c1 * inv_r1_3 - c2 * inv_r2_3
    u_zz += 3.0 * c1 * z * z * inv_r1_5 + 3.0 * c2 * z * z * inv_r2_5

    matrix = np.zeros((STATE_DIM, STATE_DIM), dtype=np.float64)
    matrix[:3, 3:] = np.eye(3)
    matrix[3:, :3] = np.asarray([
        [u_xx, u_xy, u_xz],
        [u_xy, u_yy, u_yz],
        [u_xz, u_yz, u_zz],
    ])
    matrix[3, 4] = 2.0
    matrix[4, 3] = -2.0
    return matrix


def augmented_derivative(_time: float, augmented: np.ndarray, mu: float) -> np.ndarray:
    state = augmented[:STATE_DIM]
    phi = augmented[STATE_DIM:].reshape(STATE_DIM, STATE_DIM)
    state_dot = cr3bp_state_derivative(state, mu)
    phi_dot = cr3bp_jacobian(state, mu) @ phi
    return np.concatenate([state_dot, phi_dot.reshape(-1)])


def integrate_reference(
    initial_state: np.ndarray,
    period: float,
    intervals: int,
    substeps_per_interval: int,
    mu: float,
) -> np.ndarray:
    times = np.linspace(0.0, period, intervals + 1)
    solution = solve_ivp(
        lambda time, state: cr3bp_state_derivative(state, mu),
        (0.0, period),
        initial_state,
        method="DOP853",
        t_eval=times,
        rtol=RTOL,
        atol=ATOL,
        max_step=period / (intervals * substeps_per_interval),
    )
    if not solution.success or solution.y.shape[1] != intervals + 1:
        raise RuntimeError(f"DOP853 reference propagation failed: {solution.message}")
    return solution.y.T


def integrate_local_window(
    initial_target: np.ndarray,
    window_length: int,
    interval_step: float,
    substeps: int,
    mu: float,
) -> np.ndarray:
    phi0 = np.eye(STATE_DIM, dtype=np.float64)
    augmented0 = np.concatenate([initial_target, phi0.reshape(-1)])
    local_times = np.arange(window_length, dtype=np.float64) * interval_step
    if window_length == 1:
        return augmented0.reshape(1, AUG_DIM)
    solution = solve_ivp(
        lambda time, state: augmented_derivative(time, state, mu),
        (0.0, (window_length - 1) * interval_step),
        augmented0,
        method="DOP853",
        t_eval=local_times,
        rtol=RTOL,
        atol=ATOL,
        max_step=interval_step / substeps,
    )
    if not solution.success or solution.y.shape[1] != window_length:
        raise RuntimeError(f"local DOP853/STM propagation failed: {solution.message}")
    return solution.y.T


def jacobi_constant(state: np.ndarray, mu: float) -> float:
    x, y, z, xd, yd, zd = state
    r1 = math.sqrt((x + mu) ** 2 + y * y + z * z)
    r2 = math.sqrt((x - 1.0 + mu) ** 2 + y * y + z * z)
    return (
        x * x + y * y + 2.0 * (1.0 - mu) / r1 + 2.0 * mu / r2
        - xd * xd - yd * yd - zd * zd
    )


def rtn_basis_from_observer(observer_state: np.ndarray, mu: float) -> np.ndarray:
    # Convert the Moon-to-observer state from the Earth-Moon rotating
    # barycentric frame to the instantaneous Moon-centred inertial RTN frame.
    moon_to_observer = np.asarray(
        [observer_state[0] - (1.0 - mu), observer_state[1], observer_state[2]],
        dtype=np.float64,
    )
    omega_cross_r = np.asarray(
        [-moon_to_observer[1], moon_to_observer[0], 0.0], dtype=np.float64
    )
    inertial_velocity = observer_state[3:6] + omega_cross_r
    radius = float(np.linalg.norm(moon_to_observer))
    if not math.isfinite(radius) or radius <= np.finfo(float).tiny:
        raise ValueError("observer coincides with the Moon; RTN radial axis undefined")
    radial = moon_to_observer / radius
    angular_momentum = np.cross(moon_to_observer, inertial_velocity)
    angular_momentum_norm = float(np.linalg.norm(angular_momentum))
    if not math.isfinite(angular_momentum_norm) or angular_momentum_norm <= np.finfo(float).tiny:
        raise ValueError("observer Moon-centred angular momentum is degenerate")
    normal = angular_momentum / angular_momentum_norm
    transverse = np.cross(normal, radial)
    transverse /= np.linalg.norm(transverse)
    basis = np.vstack([radial, transverse, normal])
    if not np.isfinite(basis).all():
        raise ValueError("non-finite observer RTN basis")
    return basis


def bearing_jacobian_rtn(relative_rtn: np.ndarray) -> np.ndarray:
    radial, transverse, normal = relative_rtn
    horizontal_sq = radial * radial + transverse * transverse
    range_sq = horizontal_sq + normal * normal
    horizontal = math.sqrt(horizontal_sq)
    if horizontal <= np.finfo(float).tiny or range_sq <= np.finfo(float).tiny:
        raise ValueError("RTN bearing Jacobian singular at line-of-sight singularity")
    matrix = np.zeros((2, 3), dtype=np.float64)
    matrix[0, 0] = -transverse / horizontal_sq
    matrix[0, 1] = radial / horizontal_sq
    matrix[1, 0] = -radial * normal / (range_sq * horizontal)
    matrix[1, 1] = -transverse * normal / (range_sq * horizontal)
    matrix[1, 2] = horizontal / range_sq
    return matrix


def window_sensitivity(
    target_reference: np.ndarray,
    observer_reference: np.ndarray,
    start: int,
    window_length: int,
    interval_step: float,
    substeps: int,
    mu: float,
    sigma: float,
    characteristic_rate: float,
) -> np.ndarray:
    # Sample the next W measurement epochs, j=1..W, after the
    # current reference epoch. The current measurement is already in the
    # current estimator state and is not counted again.
    local = integrate_local_window(
        target_reference[start], window_length + 1, interval_step, substeps, mu
    )
    scale = np.asarray(
        [1.0, 1.0, 1.0, characteristic_rate, characteristic_rate, characteristic_rate],
        dtype=np.float64,
    )
    rows: list[np.ndarray] = []
    for offset in range(window_length):
        state = local[offset + 1, :STATE_DIM]
        phi = local[offset + 1, STATE_DIM:].reshape(STATE_DIM, STATE_DIM)
        observer_state = observer_reference[start + offset + 1]
        rho_rotating = state[:3] - observer_state[:3]
        basis = rtn_basis_from_observer(observer_state, mu)
        rho_rtn = basis @ rho_rotating
        h_rtn = bearing_jacobian_rtn(rho_rtn)
        h_rotating = h_rtn @ basis
        h_state = np.zeros((2, STATE_DIM), dtype=np.float64)
        h_state[:, :3] = h_rotating
        block = h_state @ phi
        rows.extend((block * scale[None, :] / sigma).tolist())
    matrix = np.asarray(rows, dtype=np.float64)
    if not np.isfinite(matrix).all():
        raise ValueError("non-finite whitened sensitivity matrix")
    return matrix


def summarize_windows(
    target_reference: np.ndarray,
    observer_reference: np.ndarray,
    scenario: dict[str, Any],
    numerical: dict[str, Any],
    mu: float,
    characteristic_rate: float,
    window_length: int,
) -> dict[str, Any]:
    intervals = numerical["measurement_intervals_per_orbit"]
    stride = numerical["window_stride_measurements"]
    interval_step = scenario["period_tu"] / intervals
    multiplier = numerical["rank_relative_tolerance_multiplier"]
    windows = []
    rank_deficient = 0
    sigma_min_min = float("inf")
    sigma_min_max = 0.0
    sigma_max_min = float("inf")
    sigma_max_max = 0.0
    max_condition = 0.0

    for start in range(0, intervals, stride):
        if start + window_length > intervals:
            continue
        matrix = window_sensitivity(
            target_reference,
            observer_reference,
            start,
            window_length,
            interval_step,
            numerical["integration_substeps_per_measurement_interval"],
            mu,
            numerical["measurement_sigma_rad"],
            characteristic_rate,
        )
        singular = np.linalg.svd(matrix, compute_uv=False)[::-1]
        sigma_min = float(singular[0])
        sigma_max = float(singular[-1])
        # Standard SVD numerical-rank threshold: max(m,n) * eps * sigma_max.
        tolerance = multiplier * max(matrix.shape) * np.finfo(float).eps * sigma_max
        rank = int(np.count_nonzero(singular > tolerance))
        if rank < STATE_DIM:
            rank_deficient += 1
        sigma_min_min = min(sigma_min_min, sigma_min)
        sigma_min_max = max(sigma_min_max, sigma_min)
        sigma_max_min = min(sigma_max_min, sigma_max)
        sigma_max_max = max(sigma_max_max, sigma_max)
        condition = sigma_max / sigma_min if sigma_min > 0.0 else float("1e300")
        max_condition = max(max_condition, condition)
        windows.append({
            "reference_epoch_index": start,
            "first_measurement_index": start + 1,
            "last_measurement_index": start + window_length,
            "rank": rank,
            "singular_values": singular.tolist(),
            "condition_number": condition,
        })

    return {
        "window_length": window_length,
        "rank_deficient_windows": rank_deficient,
        "window_count": len(windows),
        "sigma_min_min": sigma_min_min,
        "sigma_min_max": sigma_min_max,
        "sigma_max_min": sigma_max_min,
        "sigma_max_max": sigma_max_max,
        "max_condition_number": max_condition,
        "windows": windows,
    }


def evaluate_scenario(scenario: dict[str, Any], fixture: dict[str, Any]) -> dict[str, Any]:
    mu = fixture["units"]["mass_parameter"]
    numerical = fixture["numerical"]
    intervals = numerical["measurement_intervals_per_orbit"]
    substeps = numerical["integration_substeps_per_measurement_interval"]
    period = scenario["period_tu"]
    observer0 = np.asarray(scenario["observer_initial_state"], dtype=np.float64)
    relative0 = np.asarray(scenario["relative_initial_state"], dtype=np.float64)
    target0 = observer0 + relative0

    observer_reference = integrate_reference(observer0, period, intervals, substeps, mu)
    target_reference = integrate_reference(target0, period, intervals, substeps, mu)
    observer_c0 = jacobi_constant(observer0, mu)
    target_c0 = jacobi_constant(target0, mu)
    observer_jacobi = np.asarray([jacobi_constant(state, mu) for state in observer_reference])
    target_jacobi = np.asarray([jacobi_constant(state, mu) for state in target_reference])
    observer_drift = float(np.max(np.abs(observer_jacobi - observer_c0)))
    target_drift = float(np.max(np.abs(target_jacobi - target_c0)))

    relative = target_reference - observer_reference
    relative_range = np.linalg.norm(relative[:, :3], axis=1)
    relative_speed = np.linalg.norm(relative[:, 3:], axis=1)
    characteristic_rate = float(np.mean(relative_speed / relative_range))

    checkpoints = []
    for index in [0, intervals // 4, intervals // 2, 3 * intervals // 4, intervals]:
        checkpoints.append({
            "measurement_index": index,
            "target_state": target_reference[index].tolist(),
            "observer_state": observer_reference[index].tolist(),
            "relative_state": relative[index].tolist(),
        })

    summaries = [
        summarize_windows(
            target_reference,
            observer_reference,
            scenario,
            numerical,
            mu,
            characteristic_rate,
            window_length,
        )
        for window_length in numerical["window_lengths"]
    ]
    expected = scenario["expected_rank_deficient_windows"]
    expected_ok = all(
        summary["rank_deficient_windows"] == expected[str(summary["window_length"])]
        for summary in summaries
    )
    observer_closure = float(np.linalg.norm(observer_reference[-1] - observer_reference[0]))
    target_closure = float(np.linalg.norm(target_reference[-1] - target_reference[0]))
    passed = (
        abs(observer_c0 - scenario["expected_jacobi_constant"]) <= 1.0e-9
        and abs(target_c0 - scenario["expected_jacobi_constant"]) <= 1.0e-9
        and observer_drift <= 1.0e-9
        and target_drift <= 1.0e-9
        and observer_closure <= 1.0e-5
        and target_closure <= 1.0e-5
        and expected_ok
    )
    return {
        "scenario_id": scenario["scenario_id"],
        "period_tu": period,
        "jacobi_observer_initial": observer_c0,
        "jacobi_target_initial": target_c0,
        "jacobi_observer_final": float(observer_jacobi[-1]),
        "jacobi_target_final": float(target_jacobi[-1]),
        "jacobi_observer_max_drift": observer_drift,
        "jacobi_target_max_drift": target_drift,
        "observer_period_closure_norm": observer_closure,
        "target_period_closure_norm": target_closure,
        "characteristic_relative_rate": characteristic_rate,
        "relative_range_min_lu": float(np.min(relative_range)),
        "relative_range_max_lu": float(np.max(relative_range)),
        "checkpoints": checkpoints,
        "window_summaries": summaries,
        "passed": passed,
    }


def evaluate(fixture: dict[str, Any]) -> dict[str, Any]:
    if fixture["schema_version"] != 1 or len(fixture["scenarios"]) != 2:
        raise ValueError("unsupported fixture schema or scenario count")
    mu = fixture["units"]["mass_parameter"]
    if not (0.0 < mu < 0.5):
        raise ValueError("invalid CR3BP mass parameter")
    expected_frame = "instantaneous observer Moon-centred inertial RTN"
    if fixture["numerical"]["measurement_frame"] != expected_frame:
        raise ValueError("unsupported measurement frame; expected observer Moon-centred inertial RTN")
    scenarios = [evaluate_scenario(row, fixture) for row in fixture["scenarios"]]
    return {
        "schema_version": 1,
        "benchmark_id": fixture["benchmark_id"],
        "source_title": fixture["source"]["title"],
        "source_url": fixture["source"]["url"],
        "reconstruction_kind": fixture["source"]["reconstruction_kind"],
        "mass_parameter": mu,
        "length_unit_km": fixture["units"]["length_unit_km"],
        "time_unit_s": fixture["units"]["time_unit_s"],
        "measurement_sigma_rad": fixture["numerical"]["measurement_sigma_rad"],
        "measurement_frame": fixture["numerical"]["measurement_frame"],
        "measurement_intervals_per_orbit": fixture["numerical"]["measurement_intervals_per_orbit"],
        "integration_substeps_per_measurement_interval": fixture["numerical"]["integration_substeps_per_measurement_interval"],
        "window_stride_measurements": fixture["numerical"]["window_stride_measurements"],
        "window_lengths": fixture["numerical"]["window_lengths"],
        "rank_relative_tolerance_multiplier": fixture["numerical"]["rank_relative_tolerance_multiplier"],
        "state_transition_method": "independently integrated CR3BP variational equations with DOP853; identity STM reset at each window reference epoch",
        "spectrum_method": "NumPy/LAPACK SVD of independently integrated, noise-whitened local-window sensitivity; no Gramian eigendecomposition",
        "scenarios": scenarios,
        "passed": all(row["passed"] for row in scenarios),
        "claim_boundary": "paper-parameter Earth-Moon CR3BP reconstruction from published initial conditions; not exact replay of source orbit database or author code, not a flight orbit, operational estimator, or safety proof",
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixture",
        default="research/spacecraft/cislunar-cr3bp-observability-known-answer-v0.1.json",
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
