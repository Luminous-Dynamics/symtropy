# EV Cargo Mission Benchmark kernel v0.1

This standalone workspace member provides a deterministic Rust kernel for the EV-CARGO-MISSION-001 benchmark (#7941).

## What it evaluates

- A declared battery energy window using integer basis points.
- Six independently accounted battery-side energy channels: traction, cabin HVAC, cargo thermal, liftgate/PTO, body auxiliary and standby.
- Finished-configuration mass, GVM-only residual payload ceiling and static front/rear axle reactions.
- Exact segment-weighted payload tonne-kilometres from distance and payload mass carried on each route segment; it does not multiply initial payload by total route distance. Segments have unique, contiguous sequence indices, and the first segment payload must reconcile with the initial mass-model cargo load. The report retains each segment's sequence, identifier, mass, distance, work numerator, evidence tier and evidence reference.
- The mission identity records battery pack, software revision and tyre configuration. Battery, route-segment, service-outcome and cost inputs retain evidence class and source reference.
- A scoped resource-envelope status that includes static mass/axle, energy-window and segment GVM-payload checks, but does not certify delivery performance or population reliability.
- Committed mission outcomes with an explicit denominator.
- Cost per completed-on-time mission as an exact cents/count ratio with a declared currency and cost-scope label.
- Canonical input and report SHA-256 digests.

## Run

From the repository root:

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench -- < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_panel_van_synthetic.json
```

## Input scope

A v0.1 input represents one exact vehicle/body/battery/software/tyre configuration and one route/load archetype, plus aggregate outcomes and cost for a homogeneous cohort executing that same declared mission contract. The mass and energy result applies to the supplied reference route and load states; the on-time counts and costs are cohort-level aggregates. Do not mix different vehicles, bodies, routes, payload archetypes or tariffs into one input. Heterogeneous fleet comparison requires separate inputs and a paired cohort-level evaluator (compose with #7240 and #7410); v0.1 does not join every individual mission outcome to a distinct per-mission telemetry trace.

## Important v0.1 boundaries

- The included LC-02 fixture is fully synthetic and proves arithmetic only.
- It is not a CAD solver, structural analysis, braking analysis, homologation tool, range predictor, battery safety evaluator or dispatch controller.
- Static axle calculations support static signed front/rear axle reactions for point loads within caller-declared front/rear overhang envelopes. The reported remaining cargo capacity is GVM-derived only; axle, tyre, wheel, suspension, brake and CG constraints can be tighter.
- Payload tonne-kilometres use caller-supplied route segments with payload mass per segment and exact integer gram-metre accumulation. Route-segment payload is checked against the GVM-derived ceiling only, not dynamically re-qualified against axle or handling limits. Segment-level identity, load position and independent route evidence are needed for full mission validation. Dynamic load transfer, lateral wheel loads, structural response and suspension/braking analysis remain outside v0.1; those require independent oracles and physical validation before a conversion can be qualified.
- Energy feasibility uses caller-supplied conservative upper-bound Wh for every channel. It does not infer missing channels, calibrate a predictor or claim a statistical confidence level.
- Energy is evaluated at the vehicle battery boundary. Charger-input energy and site-meter energy are separate accounting boundaries and must not be mixed into these channels.
- The outcome rate is descriptive for the supplied cohort, not a population reliability probability.
- Cost ratios retain exact numerator and denominator. The scope label is caller-declared and is not automatically certified as lifecycle TCO.
- The tool grants no actuation, road-use, homologation or field-validation authority.

## Evidence promotion

Synthetic -> modelled -> laboratory -> instrumented prototype -> fleet operational / certified-test evidence must be recorded per component. Evidence classes are not interchangeable and must not be silently upgraded. Production claims require fresh, independent evidence for the exact vehicle/body/configuration and operating envelope.


## LC-02 design-space frontier v0.2

The crate adds a bounded deterministic candidate sweep with two explicitly different payload modes:

- `candidate_relative`: a capacity-frontier study where each candidate receives the same route distances and normalized fractions of its own maximum feasible payload. This is not a matched competitor mission.
- `fixed_mission`: an apples-to-apples mission where all candidates receive exactly the same absolute integer payload mass on every segment. A candidate that cannot carry the same route-state loads is infeasible; its payload is never scaled down to fit.

Both modes exhaustively scan the declared payload grid, retain all feasible static two-axle/GVM intervals, recheck each route-segment payload state and report a non-dominated frontier across feasible payload, battery energy surplus and exact battery-terminal Wh per declared-profile payload tonne-km. No weighted score is used.

The candidate-specific six-channel battery energy upper bounds are caller-supplied and must correspond to the selected payload mode. The evaluator does not predict energy from battery mass, payload, speed or grade. Candidate-relative and fixed-mission results must never be mixed in one leaderboard.

Run:

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_synthetic_v0_2.json
cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_fixed_mission_synthetic_v0_2.json
```

Input schema: `schemas/ev-design-space-v0.2.schema.json`  
Method and limitations: `docs/tech/EV_LC02_DESIGN_SPACE_FRONTIER_V0_2.md`

The two included four-candidate examples are synthetic arithmetic fixtures only. Their 3,150/3,500 kg and 50/55/70 kWh package parameters are not a vehicle design, market test or performance claim. The fixed-mission example uses 1,100 kg, 550 kg and 0 kg route states for every candidate, so its tonne-kilometre numerator is identical across candidates. No real vehicle energy, CAD mass, axle rating, range or TCO data is embedded.

The evaluator is not CAD, wheel-load, CG, structural, suspension, braking, handling, crash, range, battery-life, thermal, TCO, homologation or physical qualification. Static axle feasibility is a longitudinal two-axle point-load screen using one fixed cargo centroid per candidate, not segment-specific cargo placement or dynamic load transfer. The output is only an engineering screening artifact pending exact configuration data and independent physical evidence.
