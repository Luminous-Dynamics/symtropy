#!/usr/bin/env python3
"""Ideal hover actuator-disk reference for rotor-load conservation checks.

This is a one-dimensional, inviscid momentum-theory reference. It is not a
rotor CFD solver, a ground-effect model, an outwash predictor, or a substitute
for measured blade loading. Its purpose is to provide a small analytic oracle
for checking units, gross momentum/power accounting, and reduced-order inputs.
"""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any


class ReferenceInputError(ValueError):
    """Raised when the analytic reference inputs are invalid."""


def _positive_finite(value: Any, label: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise ReferenceInputError(f"{label} must be a positive finite number")
    result = float(value)
    if not math.isfinite(result) or result <= 0.0:
        raise ReferenceInputError(f"{label} must be a positive finite number")
    return result


def ideal_hover_actuator_disk(
    thrust_n: float,
    density_kg_m3: float,
    rotor_radius_m: float,
) -> dict[str, float | str]:
    """Return ideal hover momentum-theory quantities in SI units.

    For an ideal, isolated actuator disk in still air:
      T = 2 rho A v_i^2
      V_far_wake = 2 v_i
      A_far_wake = A / 2
      m_dot = rho A v_i
      P_i = T v_i = 0.5 m_dot V_far_wake^2

    Ground plane, obstacles, swirl, blade profile losses, compressibility,
    transient start-up, rotor/rotor interaction and turbulence are excluded.
    """
    thrust = _positive_finite(thrust_n, "thrust_n")
    density = _positive_finite(density_kg_m3, "density_kg_m3")
    radius = _positive_finite(rotor_radius_m, "rotor_radius_m")

    area = math.pi * radius * radius
    induced_velocity = math.sqrt(thrust / (2.0 * density * area))
    far_wake_velocity = 2.0 * induced_velocity
    far_wake_area = 0.5 * area
    mass_flow = density * area * induced_velocity
    momentum_thrust = mass_flow * far_wake_velocity
    ideal_induced_power = thrust * induced_velocity
    far_wake_kinetic_power = 0.5 * mass_flow * far_wake_velocity**2

    return {
        "model": "ideal_isolated_hover_actuator_disk_1d",
        "thrust_n": thrust,
        "density_kg_m3": density,
        "rotor_radius_m": radius,
        "disk_area_m2": area,
        "disk_loading_n_m2": thrust / area,
        "induced_velocity_at_disk_m_s": induced_velocity,
        "far_wake_velocity_m_s": far_wake_velocity,
        "far_wake_area_m2": far_wake_area,
        "far_wake_to_disk_area_ratio": far_wake_area / area,
        "mass_flow_kg_s": mass_flow,
        "momentum_recovered_thrust_n": momentum_thrust,
        "ideal_induced_power_w": ideal_induced_power,
        "far_wake_kinetic_power_w": far_wake_kinetic_power,
        "momentum_balance_relative_error": abs(momentum_thrust - thrust) / thrust,
        "power_balance_relative_error": abs(far_wake_kinetic_power - ideal_induced_power)
        / ideal_induced_power,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("thrust_n", type=float)
    parser.add_argument("density_kg_m3", type=float)
    parser.add_argument("rotor_radius_m", type=float)
    args = parser.parse_args(argv)
    try:
        result = ideal_hover_actuator_disk(args.thrust_n, args.density_kg_m3, args.rotor_radius_m)
    except ReferenceInputError as exc:
        parser.error(str(exc))
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
