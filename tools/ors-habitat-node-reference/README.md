# ORS Habitat Node Reference v0.1

A bounded, dependency-free reference for the local kinematic and static payload-load interface of a hypothetical Earth-fixed, actively supported orbital-ring habitat node.

## Model contract

Model ID: SPHERICAL_POINT_MASS_WGS84_EQ_RADIUS_EARTH_ROTATION_V0_1

Uses a spherical point-mass Earth, rigid Earth rotation, WGS-84 equatorial radius as the spherical reference radius (6,378,137 m), Earth's gravitational parameter (3.986004418e14 m^3/s^2), sidereal rotation rate (7.2921150e-5 rad/s), geocentric latitude and local geocentric ENU axes. J2, geoid, polar motion, precession/nutation and local mass anomalies are excluded.

For geocentric latitude phi and radius r = R + h:

gravity_ENU = (0, 0, -mu/r^2)

centrifugal_ENU = (0, -Omega^2 r sin(phi) cos(phi), Omega^2 r cos(phi)^2)

apparent_ENU = gravity_ENU + centrifugal_ENU

F_support_on_payload = -m * apparent_ENU

F_payload_on_node = +m * apparent_ENU

v_node_inertial_ENU = (Omega r cos(phi), 0, 0)

For static point payloads, force and moment are aggregated in stable payload-ID order:

F_node = sum_i(m_i * apparent_ENU)

M_node_origin = sum_i(d_i cross (m_i * apparent_ENU))

This is a small-node, constant-acceleration approximation. It is not flexible structural analysis, orbital-ring dynamics, electromagnetic support, or the advective angular-momentum balance in #5877.

Relative velocity requires object and node velocities in the same inertial frame, local ENU basis and epoch. Spherical line-of-sight geometry is only a visibility envelope.

## Debris-environment boundary

NASA ORDEM 3.2 spacecraft-mode outputs are tied to a declared spacecraft orbit and report spacecraft-frame directional/velocity products. They must not be relabeled as flux on an Earth-fixed node. The exact direction/velocity/size/material linkage and flux normalization must be audited before any transformation. See [FIXED-NODE-DEBRIS-ENVIRONMENT-001 #8300](https://github.com/Luminous-Dynamics/symtropy/issues/8300). If source products do not supply sufficient joint population/state information, impact rate and flux transformation must remain NOT_COMPUTABLE_FROM_SOURCE_PRODUCT.

## Existing owners composed

- #3202 architecture taxonomy and comparison
- #5387 moving-stream support transients
- #5872 linear momentum; #5877 angular momentum; #5884 mechanical kinetic-energy flux
- #5441 controller/actuator semantics; #5496 physical model discrimination
- #3247 terminal geometry
- #5280/#5289/#5295 artificial-gravity structures, movement and industry comparison
- #2161 orbital foundry lifecycle
- #8188 AURORA habitat/service integration
- #8295 Earth-fixed habitat node boundary
- #8300 fixed-node debris environment input qualification

## Reproduction

From this directory:

cargo fmt -- --check

cargo test

cargo clippy --all-targets -- -D warnings

python3 -m unittest discover -s python -v

## Claim ceiling

A software pass qualifies only the declared spherical point-mass / rigid-rotation kinematic boundary and static point-payload aggregation. It does not establish a physically realizable Earth-fixed platform, orbital-ring feasibility, a safe or habitable node, debris survival, human suitability, structural integrity or economic viability.


## Typed relative-velocity identity

Node and object velocity records carry an integer TAI epoch (nanoseconds) and a stable caller-defined local geocentric ENU basis ID. Relative-velocity subtraction rejects epoch or basis mismatches. The caller is still responsible for transforming object inertial velocity into that declared local ENU basis using an independently qualified Earth-orientation/coordinate transform; this reference does not perform that transformation.
