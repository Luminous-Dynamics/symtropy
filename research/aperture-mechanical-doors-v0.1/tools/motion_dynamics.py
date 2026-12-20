"""First-order door motion and support-load equations for Aperture research.

This is an analytical screening aid, not a structural design, wind-load,
bearing-selection, control, safety, or certification model. SI units only.
"""
from __future__ import annotations

from dataclasses import dataclass
import math

G0_M_S2 = 9.80665


def _finite(name: str, value: float) -> None:
    if not math.isfinite(value):
        raise ValueError(f"{name} must be finite")


def _nonnegative(name: str, value: float) -> None:
    _finite(name, value)
    if value < 0:
        raise ValueError(f"{name} must be >= 0")


def _positive(name: str, value: float) -> None:
    _finite(name, value)
    if value <= 0:
        raise ValueError(f"{name} must be > 0")


@dataclass(frozen=True)
class DoorMotionParameters:
    """Lumped rotational parameters about the specified vertical pivot axis.

    pressure_torque_nm and assist_torque_nm are external torques applied to
    the door in the positive angular coordinate direction. Coulomb, seal,
    and latch torques are non-negative resisting magnitudes.
    """
    inertia_kg_m2: float
    viscous_damping_nms: float = 0.0
    coulomb_friction_nm: float = 0.0
    seal_resistance_nm: float = 0.0
    latch_resistance_nm: float = 0.0
    pressure_torque_nm: float = 0.0
    assist_torque_nm: float = 0.0

    def validate(self) -> None:
        _nonnegative("inertia_kg_m2", self.inertia_kg_m2)
        _nonnegative("viscous_damping_nms", self.viscous_damping_nms)
        _nonnegative("coulomb_friction_nm", self.coulomb_friction_nm)
        _nonnegative("seal_resistance_nm", self.seal_resistance_nm)
        _nonnegative("latch_resistance_nm", self.latch_resistance_nm)
        _finite("pressure_torque_nm", self.pressure_torque_nm)
        _finite("assist_torque_nm", self.assist_torque_nm)


def required_user_torque_nm(
    parameters: DoorMotionParameters,
    angular_velocity_rad_s: float,
    angular_acceleration_rad_s2: float,
) -> float:
    """Signed user torque for a moving door under a simple lumped model.

    tau_user = J*alpha + c*omega + tau_resist*sign(omega)
               - tau_pressure - tau_assist

    At zero velocity, acceleration selects the resistance sign. At zero
    velocity and zero acceleration, no breakaway torque is predicted;
    use breakaway_user_torque_nm instead.
    """
    parameters.validate()
    _finite("angular_velocity_rad_s", angular_velocity_rad_s)
    _finite("angular_acceleration_rad_s2", angular_acceleration_rad_s2)

    if angular_velocity_rad_s > 0:
        direction = 1.0
    elif angular_velocity_rad_s < 0:
        direction = -1.0
    elif angular_acceleration_rad_s2 > 0:
        direction = 1.0
    elif angular_acceleration_rad_s2 < 0:
        direction = -1.0
    else:
        direction = 0.0

    resistive = (
        parameters.coulomb_friction_nm
        + parameters.seal_resistance_nm
        + parameters.latch_resistance_nm
    )
    return (
        parameters.inertia_kg_m2 * angular_acceleration_rad_s2
        + parameters.viscous_damping_nms * angular_velocity_rad_s
        + resistive * direction
        - parameters.pressure_torque_nm
        - parameters.assist_torque_nm
    )


def breakaway_user_torque_nm(
    parameters: DoorMotionParameters,
    intended_direction: int,
) -> float:
    """Signed torque required to initiate movement in direction -1 or +1.

    Static breakaway is represented by declared Coulomb/seal/latch magnitudes.
    Real breakaway is angle-, temperature-, wear- and dwell-dependent and must
    be measured on the physical assembly.
    """
    parameters.validate()
    if intended_direction not in (-1, 1):
        raise ValueError("intended_direction must be -1 or +1")
    resistance = (
        parameters.coulomb_friction_nm
        + parameters.seal_resistance_nm
        + parameters.latch_resistance_nm
    )
    return (
        intended_direction * resistance
        - parameters.pressure_torque_nm
        - parameters.assist_torque_nm
    )


def eccentric_gravity_support_couple_n(
    mass_kg: float,
    cg_x_m: float,
    cg_y_m: float,
    pivot_x_m: float,
    pivot_y_m: float,
    bearing_vertical_separation_m: float,
    gravity_m_s2: float = G0_M_S2,
) -> float:
    """Magnitude of an idealized lateral bearing-force couple from gravity.

    Estimates |m*g*e|/H, where e is the horizontal distance from the vertical
    pivot axis to the centre of gravity and H is the upper/lower reaction
    separation. It omits vertical reactions, local contact stress, anchors,
    frame flexibility, impact, bearing stiffness and load factors.
    """
    _positive("mass_kg", mass_kg)
    _finite("cg_x_m", cg_x_m)
    _finite("cg_y_m", cg_y_m)
    _finite("pivot_x_m", pivot_x_m)
    _finite("pivot_y_m", pivot_y_m)
    _positive("bearing_vertical_separation_m", bearing_vertical_separation_m)
    _positive("gravity_m_s2", gravity_m_s2)
    eccentricity_m = math.hypot(cg_x_m - pivot_x_m, cg_y_m - pivot_y_m)
    moment_nm = mass_kg * gravity_m_s2 * eccentricity_m
    return moment_nm / bearing_vertical_separation_m
