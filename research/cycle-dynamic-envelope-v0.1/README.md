# Cycle Dynamic Envelope v0.1

A dependency-free Rust analytic reference for cargo-cycle payload headroom, longitudinal axle loads, axle-specific braking feasibility, stopping-distance screens, descent-energy allocation and mission-normalized energy.

**Status:** research/analytical screening only. No physical vehicle, tire, brake, frame or battery has been tested or qualified by this crate.

## Why this exists

Symtropy already has:
- EV-CARGO-MISSION-001 (#7941) for payload-carrying service, energy and lifecycle comparison;
- EV-LOAD-DISTRIBUTION-001 (#7987) for segment-specific cargo placement and static truck axle reactions;
- EV-BENCH-001 (#2164) for matched industry and evidence-class comparison;
- POWER-FABRIC-TRANSPORT-PRIMITIVES-001 (#5832) for carrier-neutral energy transfer;
- BATTERY-SERVICE-NETWORK-001 (#6674) for qualified pack inventory, charging, swapping and service.

Those systems are not cargo-cycle dynamic braking qualification. Issue #7987 explicitly excludes dynamic load transfer, braking, handling, fatigue and field performance. This crate fills a deliberately narrow gap: an auditable two-contact-patch longitudinal screening model for single-track cargo cycles.

## Included analytical primitives

1. Integer gram/millimetre mass points and order-invariant centroid aggregation.
2. Payload headroom with MGVW and local carrier/component limits reported separately.
3. Front/rear normal-load estimates under road grade and longitudinal deceleration.
4. Front/rear brake-force split and separate axle friction-capacity checks.
5. Reaction and ideal kinematic braking-distance calculation.
6. Downhill gravitational potential-energy allocation with explicit assumptions for non-braking loss and regenerative capture.
7. Battery-terminal energy per successful task, retaining failed/uncompleted attempts in the energy numerator.

## Model conventions

- Positive grade angle is downhill.
- Negative grade angle is uphill.
- CG longitudinal coordinate is measured forward from the rear contact patch.
- CG height is measured normal to the road plane.
- Net deceleration is a positive magnitude along the road plane.
- The ready-to-ride vehicle mass includes its installed battery.
- MGVW includes the bicycle, battery, rider(s), accessories, cargo and any other mass included by the applicable product rating. Do not mix manufacturer rating conventions.
- A negative axle normal load is retained as a wheel-contact-loss warning; it is never silently clamped in the report.
- The stopping-distance result is kinematic for the requested deceleration. It is not achievable when the friction check fails.
- Mission energy per successful task uses the total energy over every attempt. If no tasks complete, the per-successful-task metric is None, not zero.

## Run

From the repository root:

~~~sh
cargo test --manifest-path research/cycle-dynamic-envelope-v0.1/Cargo.toml --locked
cargo clippy --manifest-path research/cycle-dynamic-envelope-v0.1/Cargo.toml --all-targets --locked -- -D warnings
python3 research/cycle-dynamic-envelope-v0.1/tools/verify_known_cases.py
~~~

No root workspace membership is added in v0.1. The crate remains independently runnable and does not add dependencies to the Symtropy workspace.

## Benchmark fixtures

- fixtures/braking-known-cases.csv contains synthetic analytic reference cases.
- tools/verify_known_cases.py recomputes the frozen CSV vectors independently in Python.
- The Rust unit tests cover the same formula families, edge conditions and negative controls.

Synthetic known-answer agreement only verifies arithmetic and code semantics. It does not validate the simplified model against physical cargo-cycle behaviour.

## Claim ceiling

This crate is not:
- a multibody bicycle dynamics or steering model;
- a tire model or measured friction determination;
- a hydraulic/mechanical brake thermal model;
- a fatigue, frame, fork, wheel, rack, fastener or body-mount qualification;
- a rollover/lean/handlebar stability model;
- a passenger-protection or child-restraint qualification;
- a battery safety or charger/charging-station qualification;
- a certification, homologation, roadworthiness or legal classification opinion;
- evidence that a Luminous vehicle outperforms Tern, Urban Arrow, Riese & Müller or any other product.

A superiority claim requires matched physical vehicles, calibrated instrumentation, pre-registered test conditions, repeated trials, uncertainty analysis, and no regression in any hard safety requirement.

## Ownership and extension

- Symtropy owns the physics engine and future higher-fidelity simulation.
- #7987 remains authoritative for its EV truck static load-distribution contract.
- #7941/#2164 own broader service/energy/economic benchmark semantics.
- #5832 and its WPT modality owners own energy-transfer mechanisms and source-to-useful-load boundaries.
- #6674 owns shared qualified battery-service network semantics.
- Mycelix owns asset identity, custody, lineage and battery passport projections.
- This package owns only this standalone cargo-cycle analytical reference and its frozen test vectors.
