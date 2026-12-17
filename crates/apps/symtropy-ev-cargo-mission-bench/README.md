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



## Event-indexed 3D cargo spatial load-state v0.1

The cargo-layout evaluator adds a geometry and manifest-replay layer for one exact candidate/body configuration. It binds the vehicle datum and cargo geometry digest, models a clear cargo-bay cuboid, fixed obstructions, rear/side aperture cross-sections, cargo item identity/mass/dimensions/CoM offsets, route-indexed load/unload events and candidate-specific 3D placements.

It rejects unknown/duplicate items, impossible event transitions, placement/manifest mismatch, out-of-bay boxes, item/item collisions, item/obstruction collisions, loading-aperture cross-section failures, invalid CoM offsets and missing restraint declaration records. It calculates exact segment mass, occupied/usable cargo volume, volume utilization, payload tonne-kilometres and rational x/y/z cargo CoM first moments. It emits per-item mass points with exact half-millimetre coordinates plus floor/ceiling integer x bounds. Each segment report also preserves its ordered load/unload events, full restraint declarations and each placed item's box origin/dimensions for downstream review.

Restraint declarations and anchor/capacity source references are recorded and checked for referential integrity. Their adequacy is not assessed. The module does not check swept loading paths, rotations, stack/support mechanics, restraint forces, friction, load cases, wheel loads, dynamics, body structure or safety.

Run the synthetic fixture:

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench --bin cargo_layout < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/cargo_layout_3d_synthetic_v0_1.json
```

Input schema: `schemas/ev-cargo-spatial-loadstate-v0.1.schema.json`  
Engineering method and limitations: `docs/tech/EV_CARGO_SPATIAL_LOADSTATE_V0_1.md`

The fixture is wholly synthetic. It proves only deterministic software arithmetic and contract behaviour; it does not represent CAD, an actual pallet, a real restraint system, a homologated vehicle or physical test data.

## 2026 truck-loading SOTA reproduction track
The local-only audit utility is also included. It accepts user-supplied light/ and heavy/ directories plus the pinned upstream Git commit, verifies 150+150 numeric instance filenames, section/record counts, numeric tokens, per-section row-width consistency and computes raw-file SHA-256 receipts. It does not map undocumented fields, access the network or embed source CSVs. A clean structural audit is not a semantic parser or reproduced optimization result.

```sh
cargo run -p symtropy-ev-cargo-mission-bench --bin truck_loading_source_audit -- /local/path/real_truck_loading_instances/light /local/path/real_truck_loading_instances/heavy a90cae3e04b1d136d7e64bb0dc8b59c4923205c6
```


The 2026 integrated pallet-selection / truck-loading ILP and its 300-instance external dataset are now specified separately in docs/tech/EV_CARGO_LOADING_SOTA_REPRO_V0_1.md and child issue #8201. The benchmark preserves the paper's own objective, constraint semantics, solver environment and time budgets before introducing EV/multi-drop extensions. Its external dataset repository reports no declared licence; no raw benchmark files are vendored or redistributed. The EV geometry validator/tournament here is not an ILP or branch-and-price replacement.

## External 2026 truck-loading source audit

A local-only audit utility is available for a user-supplied copy of the external 2026 truck-loading dataset. It checks the 150+150 filename inventory, section markers and declared row counts, numeric token syntax, row-width histograms and exact local-file SHA-256 values. It deliberately does not map undocumented trailing fields or fetch/upload the external files. v0.1 is pinned to upstream commit a90cae3e04b1d136d7e64bb0dc8b59c4923205c6; the commit string is caller-declared, not verified against local Git metadata or remote blob bytes.

```sh
cargo run -p symtropy-ev-cargo-mission-bench --bin truck_loading_source_audit -- /local/path/real_truck_loading_instances/light /local/path/real_truck_loading_instances/heavy a90cae3e04b1d136d7e64bb0dc8b59c4923205c6
```

The upstream repository has no declared licence. Do not vendor or redistribute its CSVs without permission.

## Conservative 3D cargo-to-axle projection v0.1

The spatial cargo report can now be projected into the existing longitudinal static two-axle mass model. The adapter requires a non-cargo base vehicle mass ledger whose configuration digest matches the cargo geometry identity. It rejects a base ledger that already contains cargo, adds the exact per-item cargo masses at the item's longitudinal CoM, and evaluates two endpoint mass models: all x-centres rounded down for worst front-axle reaction and all x-centres rounded up for worst rear-axle reaction.

The report retains both full endpoint mass reports, the source cargo-layout input/report digests, the base mass model digest and a scoped static two-axle disposition. It checks both endpoints for front/rear upper overload and negative static axle reactions. It does not infer individual wheel loads, suspension/tyre capacity, lateral effects, restraint adequacy, structural capacity, dynamic load transfer, braking/handling, road approval or homologation.

Run the synthetic endpoint fixture:

```sh
cargo run -p symtropy-ev-cargo-mission-bench --bin cargo_layout_axle_projection < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/cargo_layout_axle_projection_synthetic_v0_1.json
```

Input schema: `schemas/ev-cargo-spatial-axle-projection-v0.1.schema.json`.

The fixture's conservative axle results are 1,563,334 g front and 1,536,734 g rear (3,100,000 g total including the 2,600,000 g synthetic base vehicle). These are exact arithmetic fixture values, not real LC-02 measurements.

## Fixed-manifest 3D cargo layout tournament v0.1

A tournament wrapper compares two to 32 candidate vehicle/body layouts against one identical customer cargo item manifest and one ordered route/load-unload event sequence. Candidate geometry, datum, apertures, obstructions, placements, anchors and restraint declarations may differ.

The wrapper hashes the shared item manifest and route-state signature in addition to the declared route-manifest digest. Aperture choices are candidate-specific; item identity, mass, dimensions, route segment IDs/distances and load/unload event identity/order are invariant. A candidate with invalid geometry/state is retained as Rejected with a reason rather than silently dropped. GeometryValid means only that this axis-aligned v0.1 screen passed.

Run the synthetic two-candidate fixture:

```sh
cargo run -p symtropy-ev-cargo-mission-bench --bin cargo_layout_tournament < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/cargo_layout_tournament_3d_synthetic_v0_1.json
```

Input schema: schemas/ev-cargo-spatial-tournament-v0.1.schema.json.

The fixture preserves 6.5 payload tonne-kilometres across two different candidate datums/placements and distinct loading-aperture choices. It is synthetic only. The evaluator is not a packing optimizer, route optimizer, axle/tyre/suspension/structure solver, restraint-force evaluator or vehicle-safety qualifier.

## Cargo restraint and occupant protection qualification

A separate qualification contract is tracked by #8202 and documented in docs/tech/EV_CARGO_SECUREMENT_QUALIFICATION_V0_1.md. It distinguishes delivery-van equipment requirements from heavy-vehicle lashing-force calculations. ISO 27956:2009 is the primary delivery-van reference to assess for N1/N2 cargo partitions and lashing points; EN 12195-1:2010 explicitly excludes vehicles with total weight at or below 3,500 kg, so it must not be applied blindly to LC-02. South African NRTA Regulations 246 and 330A–C require safe containment/secure fastening and load/payload/mass record duties; exact legal applicability still needs qualified review.

The current 3D cargo module records restraint declarations, anchor IDs, capacity sources and installation evidence only. It does not calculate securement forces, prove lashing-point or partition strength, protect occupant zones, or grant compliance. No proof-load values are inferred in software. Those require current controlled standards, a physical test plan and independent technical-service review.

## Evidence and claim limits

Synthetic input only tests deterministic arithmetic and contract behavior. The output is not a road-use authorization, safety acceptance, wheel/tyre qualification, structural analysis, braking/handling validation, range claim, TCO result, homologation, NRCS Letter of Authority or field result. All physical limits and source values must be admitted against an exact configuration, and the separate engineering/regulatory evidence owners remain authoritative.


## Multi-drop serviceability research contract v0.1

The current spatial evaluator checks door-aperture cross-section fit but does not yet prove a collision-free swept extraction path or quantify rehandling and unload time. The research contract and SOTA baseline plan are documented at [EV_CARGO_MULTIDROP_SERVICEABILITY_BENCHMARK_V0_1.md](../../../docs/tech/EV_CARGO_MULTIDROP_SERVICEABILITY_BENCHMARK_V0_1.md), tracked by [#8203](https://github.com/Luminous-Dynamics/symtropy/issues/8203). This is a future extension, not an implemented capability.


## Mission-bound energy evidence v0.1

The `energy_evidence` module and CLI bind each energy run to exact vehicle/body/pack/software/tyre identity, the frozen route and payload chronology, time-alignment evidence, auxiliary/environment digests, producer/toolchain identity, per-segment energy channels and state transitions.

It supports:
- one continuous producer run;
- separately executed segments with validated state handoff;
- independent segment sensitivities that are explicitly **not** summed into a continuous mission.

The validator requires six non-overlapping gross battery-discharge channels per segment and credits regeneration only as a substantiated lower bound. It checks exact payload manifest/mass chronology, route-segment bindings, SOC/temperature state continuity and time alignment. Unsupported model features return `not_comparable`.

Schema: `schemas/ev-mission-energy-evidence-v0.1.schema.json`  
Synthetic fixture: `fixtures/ev_mission_energy_evidence_synthetic_v0_1.json`  
Method and claim ceiling: `docs/tech/EV_MISSION_ENERGY_EVIDENCE_EXECUTABLE_V0_1.md`

Run the evidence validator:

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench --bin energy_evidence < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/ev_mission_energy_evidence_synthetic_v0_1.json
```

The expected 1,700 Wh is synthetic arithmetic only. This validator checks declared evidence bindings and arithmetic, not producer-model accuracy, physical truth, charger-meter reconciliation, road legality, safety or homologation.
