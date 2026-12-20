"""Independent Python reference for an Earth-fixed habitat-node boundary."""

from dataclasses import dataclass
import math
from typing import Sequence

EARTH_EQUATORIAL_RADIUS_M = 6_378_137.0
EARTH_MU_M3_S2 = 3.986004418e14
EARTH_ROTATION_RAD_S = 7.2921150e-5
STANDARD_GRAVITY_M_S2 = 9.80665
MODEL_ID = "SPHERICAL_POINT_MASS_WGS84_EQ_RADIUS_EARTH_ROTATION_V0_1"


@dataclass(frozen=True)
class NodeInput:
    altitude_m: float
    geocentric_latitude_deg: float
    payload_mass_kg: float
    minimum_elevation_deg: float
    epoch_tai_ns: int
    local_basis_id: str


@dataclass(frozen=True)
class NodeResult:
    radius_m: float
    gravitational_acceleration_m_s2: float
    centrifugal_enu_m_s2: tuple[float, float, float]
    apparent_acceleration_enu_m_s2: tuple[float, float, float]
    apparent_gravity_m_s2: float
    apparent_gravity_g: float
    support_force_on_payload_enu_n: tuple[float, float, float]
    payload_reaction_on_node_enu_n: tuple[float, float, float]
    earth_fixed_velocity_enu_m_s: tuple[float, float, float]
    circular_orbit_speed_m_s: float
    horizon_central_angle_rad: float
    ground_arc_distance_m: float
    slant_range_m: float
    epoch_tai_ns: int
    local_basis_id: str


@dataclass(frozen=True)
class VelocityInput:
    epoch_tai_ns: int
    local_basis_id: str
    velocity_enu_m_s: tuple[float, float, float]


@dataclass(frozen=True)
class PayloadItem:
    payload_id: str
    mass_kg: float
    offset_from_node_enu_m: tuple[float, float, float]


@dataclass(frozen=True)
class AggregateLoad:
    total_mass_kg: float
    payload_count: int
    reaction_force_on_node_enu_n: tuple[float, float, float]
    moment_about_node_origin_enu_nm: tuple[float, float, float]


def finite(name: str, value: float) -> None:
    if not math.isfinite(value):
        raise ValueError(f"{name} must be finite")


def norm3(v: Sequence[float]) -> float:
    if len(v) != 3:
        raise ValueError("vector must contain three components")
    values = tuple(float(x) for x in v)
    for i, value in enumerate(values):
        finite(f"vector[{i}]", value)
    return math.hypot(*values)


def evaluate_node(x: NodeInput) -> NodeResult:
    for name, value in (
        ("altitude_m", x.altitude_m),
        ("geocentric_latitude_deg", x.geocentric_latitude_deg),
        ("payload_mass_kg", x.payload_mass_kg),
        ("minimum_elevation_deg", x.minimum_elevation_deg),
    ):
        finite(name, value)
    if not isinstance(x.epoch_tai_ns, int) or isinstance(x.epoch_tai_ns, bool):
        raise ValueError("epoch_tai_ns must be an integer TAI nanosecond epoch")
    if not isinstance(x.local_basis_id, str) or not x.local_basis_id or x.local_basis_id.strip() != x.local_basis_id:
        raise ValueError("local_basis_id must be non-empty and trimmed")
    if x.altitude_m < 0:
        raise ValueError("altitude_m must be >= 0")
    if not -90 <= x.geocentric_latitude_deg <= 90:
        raise ValueError("latitude must be in [-90, 90]")
    if x.payload_mass_kg < 0:
        raise ValueError("payload mass must be >= 0")
    if not 0 <= x.minimum_elevation_deg <= 90:
        raise ValueError("minimum elevation must be in [0, 90]")

    r = EARTH_EQUATORIAL_RADIUS_M + x.altitude_m
    phi = math.radians(x.geocentric_latitude_deg)
    elev = math.radians(x.minimum_elevation_deg)
    s, c = math.sin(phi), math.cos(phi)
    gravity = EARTH_MU_M3_S2 / (r * r)
    omega2_r = EARTH_ROTATION_RAD_S**2 * r
    centrifugal = (0.0, -omega2_r * s * c, omega2_r * c * c)
    apparent = (0.0, centrifugal[1], -gravity + centrifugal[2])
    apparent_g = math.hypot(*apparent)
    m = x.payload_mass_kg
    support = tuple(-m * value for value in apparent)
    reaction = tuple(m * value for value in apparent)
    platform_east = EARTH_ROTATION_RAD_S * r * c
    circular_speed = math.sqrt(EARTH_MU_M3_S2 / r)

    cos_arg = (EARTH_EQUATORIAL_RADIUS_M / r) * math.cos(elev)
    angle = math.acos(cos_arg) - elev
    ground_arc = EARTH_EQUATORIAL_RADIUS_M * angle
    slant_sq = (
        r * r + EARTH_EQUATORIAL_RADIUS_M**2
        - 2 * r * EARTH_EQUATORIAL_RADIUS_M * math.cos(angle)
    )
    finite("slant_range_squared", slant_sq)
    slant = math.sqrt(max(0.0, slant_sq))
    outputs = (
        r, gravity, *centrifugal, *apparent, apparent_g, *support, *reaction,
        platform_east, circular_speed, cos_arg, angle, ground_arc, slant,
    )
    for i, value in enumerate(outputs):
        finite(f"derived[{i}]", value)

    return NodeResult(
        r, gravity, centrifugal, apparent, apparent_g,
        apparent_g / STANDARD_GRAVITY_M_S2, support, reaction,
        (platform_east, 0.0, 0.0), circular_speed, angle, ground_arc, slant,
        x.epoch_tai_ns, x.local_basis_id,
    )


def relative_velocity_enu_m_s(
    object_velocity: VelocityInput, node: NodeResult
) -> tuple[float, float, float]:
    if not isinstance(object_velocity.epoch_tai_ns, int) or isinstance(object_velocity.epoch_tai_ns, bool):
        raise ValueError("object epoch_tai_ns must be an integer")
    if not isinstance(object_velocity.local_basis_id, str) or not object_velocity.local_basis_id or object_velocity.local_basis_id.strip() != object_velocity.local_basis_id:
        raise ValueError("object local_basis_id must be non-empty and trimmed")
    if object_velocity.epoch_tai_ns != node.epoch_tai_ns:
        raise ValueError("object/node epoch mismatch")
    if object_velocity.local_basis_id != node.local_basis_id:
        raise ValueError("object/node local ENU basis mismatch")
    if len(object_velocity.velocity_enu_m_s) != 3:
        raise ValueError("object velocity must contain three ENU components")
    if len(node.earth_fixed_velocity_enu_m_s) != 3:
        raise ValueError("node velocity must contain three ENU components")
    obj = tuple(float(x) for x in object_velocity.velocity_enu_m_s)
    for i, value in enumerate(obj):
        finite(f"object_velocity[{i}]", value)
    for i, value in enumerate(node.earth_fixed_velocity_enu_m_s):
        finite(f"node_velocity[{i}]", value)
    rel = tuple(obj[i] - node.earth_fixed_velocity_enu_m_s[i] for i in range(3))
    for i, value in enumerate(rel):
        finite(f"relative_velocity[{i}]", value)
    return rel


def aggregate_payload_loads(items: Sequence[PayloadItem], node: NodeResult) -> AggregateLoad:
    if any(not isinstance(item.payload_id, str) for item in items):
        raise ValueError("payload_id must be a string")
    for i, value in enumerate(node.apparent_acceleration_enu_m_s2):
        finite(f"node_apparent_acceleration[{i}]", value)

    ordered = sorted(items, key=lambda item: item.payload_id)
    seen: set[str] = set()
    total_mass = 0.0
    force = [0.0, 0.0, 0.0]
    moment = [0.0, 0.0, 0.0]
    for item in ordered:
        if not item.payload_id or item.payload_id.strip() != item.payload_id:
            raise ValueError("payload_id must be non-empty and trimmed")
        if item.payload_id in seen:
            raise ValueError(f"duplicate payload_id: {item.payload_id}")
        seen.add(item.payload_id)
        finite(f"payload[{item.payload_id}].mass_kg", item.mass_kg)
        if item.mass_kg < 0:
            raise ValueError("payload mass must be >= 0")
        if len(item.offset_from_node_enu_m) != 3:
            raise ValueError("payload offset must have three ENU components")
        offset = tuple(float(x) for x in item.offset_from_node_enu_m)
        for i, value in enumerate(offset):
            finite(f"payload[{item.payload_id}].offset[{i}]", value)
        reaction = tuple(item.mass_kg * a for a in node.apparent_acceleration_enu_m_s2)
        torque = (
            offset[1] * reaction[2] - offset[2] * reaction[1],
            offset[2] * reaction[0] - offset[0] * reaction[2],
            offset[0] * reaction[1] - offset[1] * reaction[0],
        )
        total_mass += item.mass_kg
        for i in range(3):
            force[i] += reaction[i]
            moment[i] += torque[i]

    values = (total_mass, *force, *moment)
    for i, value in enumerate(values):
        finite(f"aggregate[{i}]", value)
    return AggregateLoad(total_mass, len(ordered), tuple(force), tuple(moment))


def equatorial_circular_traffic_reference(altitude_m: float) -> dict[str, float]:
    """Synthetic relative-velocity challenge cases, not debris flux."""
    node = evaluate_node(NodeInput(altitude_m, 0.0, 0.0, 10.0, 1_798_000_000_000_000_000, "traffic-enu"))
    vc = node.circular_orbit_speed_m_s
    vp = node.earth_fixed_velocity_enu_m_s[0]
    velocities = {
        "coplanar_prograde": (vc, 0.0, 0.0),
        "polar_crossing": (0.0, vc, 0.0),
        "coplanar_retrograde": (-vc, 0.0, 0.0),
    }
    result = {
        name: norm3(relative_velocity_enu_m_s(
            VelocityInput(node.epoch_tai_ns, node.local_basis_id, v), node
        ))
        for name, v in velocities.items()
    }
    result["platform_speed"] = vp
    result["circular_orbit_speed"] = vc
    return result
