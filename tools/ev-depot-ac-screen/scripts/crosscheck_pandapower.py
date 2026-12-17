#!/usr/bin/env python3
"""Compare the Rust balanced radial reference against pandapower 3.5.6.

The external solver is independent of the Rust implementation. This is a
balanced constant-PQ three-phase network only; the fixture has no transformer
branch, shunts, regulators or phase imbalance. Do not extrapolate to IEEE
unbalanced feeders or utility approval.
"""
from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path

try:
    import pandapower as pp
except ImportError as exc:
    raise SystemExit("pandapower is required; this is NOT_RUN, not a pass") from exc


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust-result", required=True, type=Path)
    parser.add_argument("--voltage-tolerance-pu", type=float, default=5e-4)
    parser.add_argument("--current-relative-tolerance", type=float, default=5e-3)
    args = parser.parse_args()

    rust = json.loads(args.rust_result.read_text())
    net = pp.create_empty_network(sn_mva=1.0, f_hz=50.0)
    source = pp.create_bus(net, vn_kv=11.0, name="source")
    depot = pp.create_bus(net, vn_kv=11.0, name="depot")
    remote = pp.create_bus(net, vn_kv=11.0, name="remote")
    pp.create_ext_grid(net, source, vm_pu=1.0, va_degree=0.0, name="slack")
    line_1 = pp.create_line_from_parameters(
        net, source, depot, length_km=1.0,
        r_ohm_per_km=0.2, x_ohm_per_km=0.1, c_nf_per_km=0.0,
        max_i_ka=0.080, name="source-depot",
    )
    line_2 = pp.create_line_from_parameters(
        net, depot, remote, length_km=1.0,
        r_ohm_per_km=0.2, x_ohm_per_km=0.1, c_nf_per_km=0.0,
        max_i_ka=0.060, name="depot-remote",
    )
    pp.create_load(net, depot, p_mw=0.2, q_mvar=0.1, name="depot-load")
    pp.create_load(net, remote, p_mw=0.2, q_mvar=0.1, name="remote-load")
    pp.runpp(
        net, algorithm="nr", calculate_voltage_angles=True,
        init="flat", tolerance_mva=1e-10, max_iteration=100, numba=False,
    )
    if not bool(net.converged):
        print(json.dumps({"status": "INDETERMINATE_PANDAPOWER_NONCONVERGENCE"}, indent=2))
        return 2
    if not rust.get("converged") or not rust.get("feasible"):
        print(json.dumps({"status": "FAIL_RUST_REFERENCE_NOT_FEASIBLE"}, indent=2))
        return 2

    bus_map = {"source": source, "depot": depot, "remote": remote}
    voltage_delta = {
        name: float(net.res_bus.vm_pu.at[idx]) - float(rust["bus_voltage_pu"][name])
        for name, idx in bus_map.items()
    }
    current_map = {
        "depot": float(net.res_line.i_from_ka.at[line_1]) * 1000.0,
        "remote": float(net.res_line.i_from_ka.at[line_2]) * 1000.0,
    }
    current_delta = {
        name: current_map[name] - float(rust["branch_current_a"][name])
        for name in current_map
    }
    current_relative = {
        name: abs(current_delta[name]) / max(abs(float(rust["branch_current_a"][name])), 1e-12)
        for name in current_map
    }
    source_p = float(net.res_ext_grid.p_mw.sum())
    source_q = float(net.res_ext_grid.q_mvar.sum())
    losses = float(net.res_line.pl_mw.sum())
    metrics = {
        "pandapower_version": pp.__version__,
        "max_abs_voltage_delta_pu": max(abs(v) for v in voltage_delta.values()),
        "max_relative_branch_current_delta": max(current_relative.values()),
        "source_p_delta_mw": source_p - float(rust["source_p_mw"]),
        "source_q_delta_mvar": source_q - float(rust["source_q_mvar"]),
        "loss_delta_mw": losses - float(rust["network_losses_mw"]),
        "voltage_delta_pu_by_bus": voltage_delta,
        "branch_current_delta_a": current_delta,
        "rust_source_p_mw": float(rust["source_p_mw"]),
        "pandapower_source_p_mw": source_p,
        "rust_losses_mw": float(rust["network_losses_mw"]),
        "pandapower_losses_mw": losses,
    }
    passed = (
        metrics["max_abs_voltage_delta_pu"] <= args.voltage_tolerance_pu
        and metrics["max_relative_branch_current_delta"] <= args.current_relative_tolerance
        and abs(metrics["source_p_delta_mw"]) <= 1e-5
        and abs(metrics["source_q_delta_mvar"]) <= 1e-5
        and abs(metrics["loss_delta_mw"]) <= 1e-5
    )
    result = {
        "status": "PASS_BALANCED_EXTERNAL_ENGINE_PARITY" if passed else "FAIL_BALANCED_EXTERNAL_ENGINE_PARITY",
        "evidence_class": "SYNTHETIC_CROSS_ENGINE_COMPARISON",
        "scope": "BALANCED_POSITIVE_SEQUENCE_CONSTANT_PQ_ONLY",
        "tolerances": {
            "voltage_abs_pu": args.voltage_tolerance_pu,
            "branch_current_relative": args.current_relative_tolerance,
            "source_power_and_losses_abs_mw": 1e-5,
        },
        **metrics,
        "limitations": [
            "No phase imbalance, neutral or mutual phase coupling.",
            "No transformer branch, regulators, shunts or inverter controls.",
            "Matching this fixture does not validate IEEE unbalanced feeders or a real depot.",
        ],
    }
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
