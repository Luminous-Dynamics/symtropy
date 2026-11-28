# EV Cargo Mission Benchmark

The crate provides a deterministic, fail-closed cargo mission evaluator and a bounded design-space screening tool. It distinguishes mission arithmetic from homologation, physical qualification and field performance.

## Single-configuration cargo mission evaluator

The original mission kernel accepts one exact vehicle/body/battery/software/tyre configuration and a declared route/payload mission. It evaluates the supplied battery energy window, six declared battery-terminal channels, static longitudinal two-axle mass reactions, segment payload tonne-kilometres, cohort service outcomes and cost-per-on-time-delivery arithmetic. It preserves evidence tiers, source references, canonical input and report digests, and explicit no-authority flags.

It does not predict energy from speed/grade/payload, validate individual wheel or tyre loads, evaluate dynamic load transfer, structure, braking, handling, crashworthiness, homologation or field performance.

## LC-02 design-space frontier v0.3

The design-space evaluator supports two different payload modes:

- **candidate_relative**: each candidate receives a normalized fraction of its own maximum feasible payload. This is a capacity-envelope study, not a matched competitor mission.
- **fixed_mission**: every candidate receives the same exact absolute payload mass in grams on each route segment. A candidate that cannot carry the same route states fails; it is not assigned an easier payload.

v0.3 additionally requires candidate-specific cargo-bay intervals and a loading distribution for every route segment. Each placement has an integer mass fraction, a longitudinal coordinate from that candidate's front axle, and evidence reference. Zero-payload segments require an explicit empty-state evidence record.

The evaluator allocates integer cargo grams using a deterministic largest-remainder method, checks that point loads sum exactly to the declared segment payload, evaluates static front/rear axle reactions at each segment state, and hashes each resolved cargo-placement report. v0.2 input remains supported with its historical single-centroid interpretation.

Candidate-specific six-channel battery energy upper bounds are supplied by the caller and must match the same mission/configuration. The evaluator does not infer energy demand from battery mass, payload, route speed or grade. Pareto output uses feasible payload, energy surplus and exact battery-terminal Wh/payload tonne-km; there is no weighted score.

### Run the synthetic design-space fixtures

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_synthetic_v0_3.json
cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_fixed_mission_synthetic_v0_3.json
```

Input schema: `schemas/ev-design-space-v0.3.schema.json`  
Engineering method and limitations: `docs/tech/EV_LC02_DESIGN_SPACE_FRONTIER_V0_3.md`

The v0.3 fixtures contain four synthetic package candidates in 3,150/3,500 kg GVM and 50/55/70 kWh study classes. They use invented mass, axle, cargo-bay, placement and energy values. No fixture is derived from CAD, teardown, OEM vehicle data or physical prototype. They do not demonstrate LC-02 feasibility or superiority.

### Legacy design-space input

The crate still accepts the v0.2 schema and fixtures. v0.2 has no segment loading maps and retains one candidate-level cargo centroid across route states. Use v0.3 for any new package or competitor study.

## Evidence and claim limits

Synthetic input only tests deterministic arithmetic and contract behavior. The output is not a road-use authorization, safety acceptance, wheel/tyre qualification, structural analysis, braking/handling validation, range claim, TCO result, homologation, NRCS Letter of Authority or field result. All physical limits and source values must be admitted against an exact configuration, and the separate engineering/regulatory evidence owners remain authoritative.
