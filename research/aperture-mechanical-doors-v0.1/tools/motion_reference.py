"""Independent first-order reference equations for Aperture door research.

This module is an analytical screening aid, not a bearing, anchorage, wind-load,
structural, safety, or certification model. All dimensions use SI units.
"""
from __future__ import annotations

from dataclasses import dataclass
import math
from typing import Iterable


@dataclass(frozen=True)
class PointMass:
    """Payload represented by a point mass, coordinates from leaf edges (m)."""
    mass_kg: float
    x_from_left_m: float
    y_from_front_m: float


def _positive(name: str, value: float) -> None:
    if not math.isfinite(value) or value <= 0:
        raise ValueError(f"{name} must be finite and > 0")


def rectangular_leaf_inertia_kg_m2(
    mass_kg: float,
    width_m: float,
    thickness_m: float,
    pivot_x_from_left_m: float,
    pivot_y_from_front_m: float | None = None,
) -> float:
    """Polar mass moment about a vertical pivot axis through a uniform leaf.

    The leaf is a uniform rectangular solid. The pivot axis is vertical and
    parallel to the leaf height. The calculation uses the parallel-axis theorem.
    """
    _positive("mass_kg", mass_kg)
    _positive("width_m", width_m)
    _positive("thickness_m", thickness_m)
    if not math.isfinite(pivot_x_from_left_m) or not 0 <= pivot_x_from_left_m <= width_m:
        raise ValueError("pivot_x_from_left_m must be within [0, width_m]")
    if pivot_y_from_front_m is None:
        pivot_y_from_front_m = thickness_m / 2
    if not math.isfinite(pivot_y_from_front_m) or not 0 <= pivot_y_from_front_m <= thickness_m:
        raise ValueError("pivot_y_from_front_m must be within [0, thickness_m]")

    cg_x = width_m / 2
    cg_y = thickness_m / 2
    centroidal_j = mass_kg * (width_m**2 + thickness_m**2) / 12
    offset_sq = (cg_x - pivot_x_from_left_m) ** 2 + (cg_y - pivot_y_from_front_m) ** 2
    return centroidal_j + mass_kg * offset_sq


def payload_inertia_kg_m2(
    payloads: Iterable[PointMass],
    pivot_x_from_left_m: float,
    pivot_y_from_front_m: float,
    width_m: float,
    thickness_m: float,
) -> float:
    """Sum point-mass inertia for payload located on/in the leaf."""
    if not math.isfinite(pivot_x_from_left_m) or not 0 <= pivot_x_from_left_m <= width_m:
        raise ValueError("pivot_x_from_left_m must be within [0, width_m]")
    if not math.isfinite(pivot_y_from_front_m) or not 0 <= pivot_y_from_front_m <= thickness_m:
        raise ValueError("pivot_y_from_front_m must be within [0, thickness_m]")

    total = 0.0
    for index, payload in enumerate(payloads):
        _positive(f"payload[{index}].mass_kg", payload.mass_kg)
        if not math.isfinite(payload.x_from_left_m) or not 0 <= payload.x_from_left_m <= width_m:
            raise ValueError(f"payload[{index}].x_from_left_m outside leaf")
        if not math.isfinite(payload.y_from_front_m) or not 0 <= payload.y_from_front_m <= thickness_m:
            raise ValueError(f"payload[{index}].y_from_front_m outside leaf")
        r_sq = (payload.x_from_left_m - pivot_x_from_left_m) ** 2 + (
            payload.y_from_front_m - pivot_y_from_front_m
        ) ** 2
        total += payload.mass_kg * r_sq
    return total


def uniform_pressure_torque_nm(
    pressure_difference_pa: float,
    width_m: float,
    height_m: float,
    pivot_x_from_left_m: float,
) -> float:
    """Signed yaw torque from uniform pressure over a rectangular leaf.

    Assumes uniform pressure over the full leaf and a vertical pivot axis.
    Does not model gusts, flow, edge leakage, dynamic coupling, or local loads.
    """
    if not math.isfinite(pressure_difference_pa):
        raise ValueError("pressure_difference_pa must be finite")
    _positive("width_m", width_m)
    _positive("height_m", height_m)
    if not math.isfinite(pivot_x_from_left_m) or not 0 <= pivot_x_from_left_m <= width_m:
        raise ValueError("pivot_x_from_left_m must be within [0, width_m]")
    lever = width_m / 2 - pivot_x_from_left_m
    return pressure_difference_pa * width_m * height_m * lever


def equivalent_handle_force_n(torque_nm: float, handle_radius_m: float) -> float:
    """Equivalent tangential force at a declared handle radius."""
    if not math.isfinite(torque_nm):
        raise ValueError("torque_nm must be finite")
    _positive("handle_radius_m", handle_radius_m)
    return abs(torque_nm) / handle_radius_m
