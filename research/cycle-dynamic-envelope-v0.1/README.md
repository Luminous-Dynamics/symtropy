# Cycle Dynamic Envelope v0.1 + finite scenario stress screen

A dependency-free Rust analytic reference for cargo-cycle payload headroom, longitudinal axle loads, axle-specific braking feasibility, stopping-distance screens, descent-energy allocation, mission-normalized energy and deterministic finite-scenario stress aggregation.

**Status:** analytical screening only. No physical vehicle, tire, brake, frame or battery has been tested or qualified by this crate.

## Existing Symtropy owners

- EV-CARGO-MISSION-001 (#7941): task-level payload-carrying service, energy and economics.
- EV-LOAD-DISTRIBUTION-001 (#7987): EV truck static point-load/axle-distribution contract.
- EV-BENCH-001 (#2164): general industry comparison and evidence classes.
- POWER-FABRIC-TRANSPORT-PRIMITIVES-001 (#5832): energy-transfer mechanism and source-to-useful-load boundary.
- BATTERY-SERVICE-NETWORK-001 (#6674): qualified pack inventory, charging, swapping and service.

The cycle-specific analytical model fills a different boundary: a two-contact-patch longitudinal braking/load-transfer screen for single-track cargo cycles.

## Run

~~~sh
cargo test --manifest-path research/cycle-dynamic-envelope-v0.1/Cargo.toml --locked
cargo clippy --manifest-path research/cycle-dynamic-envelope-v0.1/Cargo.toml --all-targets --locked -- -D warnings
python3 research/cycle-dynamic-envelope-v0.1/tools/verify_known_cases.py
~~~

The crate is intentionally not a root workspace member. The repository's main CI explicitly tests this manifest.

## Claim ceiling

Not a multibody bicycle simulator, tire model, brake thermal/fade model, fatigue qualification, steering/handling model, crash qualification, certification or roadworthiness opinion. Finite scenario aggregation does not prove a continuous parameter envelope or probability of failure. Synthetic fixtures remain synthetic permanently.


## Route-segment load-state rule

For multi-stop missions, create a fresh mass-point layout for every materially different segment after a delivery or pickup. Feed that exact layout to `braking_screen_from_mass_points`; do not reuse one mission-average CG across all stops. The finite scenario aggregator can then retain the segment identity in each scenario ID and report the binding loaded-braking state. This remains an analytic screen, not a dynamic handling or physical braking result.


## Industry comparison

See Cargo-Cycle Industry Baseline and Superiority Protocol (docs/industry-baseline-2026-12-20.md) for current public-source competitor baselines, fixed-mission versus capacity-frontier separation, benchmark outputs and superiority claim rules.


## Next research owner

CYCLE-RIDER-DYNAMICS-001 (#8284) covers rider-in-the-loop multi-axis cargo-cycle handling, Whipple-model reproduction, load-position effects and physical validation planning. The v0.1 crate remains a longitudinal analytic screen only.
