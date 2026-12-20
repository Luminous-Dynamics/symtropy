"""3D mass-property screening for furniture-integrated door assemblies."""
from dataclasses import dataclass
import math
from typing import Iterable


@dataclass(frozen=True)
class PointMass3D:
    mass_kg: float
    x_m: float
    y_m: float
    z_m: float


@dataclass(frozen=True)
class MassProperties3D:
    mass_kg: float
    cg_x_m: float
    cg_y_m: float
    cg_z_m: float
    yaw_inertia_kg_m2: float


def _finite(name: str, value: float) -> None:
    if not math.isfinite(value):
        raise ValueError(f"{name} must be finite")


def _positive(name: str, value: float) -> None:
    _finite(name, value)
    if value <= 0:
        raise ValueError(f"{name} must be > 0")


def point_payload_properties(payloads: Iterable[PointMass3D], pivot_x_m: float, pivot_y_m: float) -> MassProperties3D:
    """Compute 3D CG and vertical-axis yaw inertia; payload may extend outboard."""
    _finite("pivot_x_m", pivot_x_m)
    _finite("pivot_y_m", pivot_y_m)
    items = tuple(payloads)
    if not items:
        raise ValueError("at least one payload mass is required")
    for i, p in enumerate(items):
        _positive(f"payload[{i}].mass_kg", p.mass_kg)
        for name, value in (("x_m", p.x_m), ("y_m", p.y_m), ("z_m", p.z_m)):
            _finite(f"payload[{i}].{name}", value)
    total = sum(p.mass_kg for p in items)
    cx = sum(p.mass_kg*p.x_m for p in items)/total
    cy = sum(p.mass_kg*p.y_m for p in items)/total
    cz = sum(p.mass_kg*p.z_m for p in items)/total
    jz = sum(p.mass_kg*((p.x_m-pivot_x_m)**2+(p.y_m-pivot_y_m)**2) for p in items)
    return MassProperties3D(total, cx, cy, cz, jz)


def gravity_overturning_moment_nm(mass_kg: float, cg_x_m: float, cg_y_m: float,
                                   support_x_m: float, support_y_m: float,
                                   gravity_m_s2: float = 9.80665) -> tuple[float, float]:
    """Return Mx, My about a support datum; these are not bearing reactions."""
    _positive("mass_kg", mass_kg)
    _positive("gravity_m_s2", gravity_m_s2)
    for name, value in (("cg_x_m",cg_x_m),("cg_y_m",cg_y_m),
                        ("support_x_m",support_x_m),("support_y_m",support_y_m)):
        _finite(name, value)
    return (-mass_kg*gravity_m_s2*(cg_y_m-support_y_m),
            mass_kg*gravity_m_s2*(cg_x_m-support_x_m))


def yaw_acceleration_torque_nm(yaw_inertia_kg_m2: float, angular_acceleration_rad_s2: float) -> float:
    _positive("yaw_inertia_kg_m2", yaw_inertia_kg_m2)
    _finite("angular_acceleration_rad_s2", angular_acceleration_rad_s2)
    return yaw_inertia_kg_m2*angular_acceleration_rad_s2
