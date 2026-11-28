> **Superseded:** v0.3 adds candidate-specific cargo-bay intervals, per-segment cargo placements, exact integer largest-remainder allocation and distribution digests, while retaining v0.2 legacy single-centroid input compatibility. See [EV_LC02_DESIGN_SPACE_FRONTIER_V0_3.md](EV_LC02_DESIGN_SPACE_FRONTIER_V0_3.md) and [ev-design-space-v0.3.schema.json](../../schemas/ev-design-space-v0.3.schema.json).

# LC-02 design-space frontier v0.2

**Status:** deterministic engineering research kernel; all included examples are synthetic  
**Tracking:** EV-CARGO-MISSION #7941 / implementation PR #7950; LC-02 package owner #7892; matched mission tournament #7986  
**Input schema:** schemas/ev-design-space-v0.2.schema.json  
**Implementation:** crates/apps/symtropy-ev-cargo-mission-bench/src/design_space.rs

## 1. Objective

Extend the single-configuration cargo mission evaluator with a bounded comparison of LC-02 package candidates. For each candidate, exhaustively sweep a declared payload grid against the existing static longitudinal two-axle mass/axle checks, then evaluate the candidate-supplied battery energy window and six battery-terminal energy upper bounds.

The evaluator now distinguishes two fundamentally different experiment modes. They must never be conflated:

- `candidate_relative`: each candidate carries a normalized fraction of its own maximum feasible payload. This is a **capacity-envelope study**, useful for understanding how much productive cargo work each package can carry under a common normalized loading pattern.
- `fixed_mission`: every candidate receives the same absolute payload mass in grams on every route segment. This is the **matched customer-mission comparison**. A candidate that cannot carry the same declared load sequence is infeasible for that mission; it is not allowed to receive a smaller load to make the comparison pass.

Do not describe a candidate-relative result as an apples-to-apples competitor mission.

## 2. Paradigm shift: capacity frontier versus matched service

The question "how much can this vehicle carry?" is different from "can this vehicle perform the same customer work as its competitor?"

In candidate-relative mode, route payload is a fraction of each candidate's own maximum feasible cargo payload. Energy upper bounds must correspond to that candidate-specific loading pattern. These results explore package capacity and reserve trade-offs, but payload tonne-km differs between candidates.

In fixed-mission mode, absolute route payloads are common across candidates. Every candidate is evaluated against precisely the same segment sequence, distances and integer gram payload states. The payload tonne-km numerator is therefore identical across candidates. Energy upper bounds remain candidate-specific, but must be supported for that exact fixed payload/route mission.

The evaluator does not infer energy demand from payload, battery mass, vehicle speed or grade. A model/measurement adapter must supply candidate-specific six-channel upper bounds that correspond to the selected payload mode and exact conditions. If those data are not available, a fixed-mission energy comparison is not yet admissible.

## 3. Why exhaustive payload sweeps

Do not assume static axle feasibility is monotonic in payload. A cargo centroid behind the rear axle can reduce the front reaction while increasing the rear reaction. Depending on the base axle loads and limits, a low-payload candidate can fail a front-axle upper limit, become feasible at an intermediate payload, and then fail the rear axle or GVM at a higher payload.

The kernel evaluates every integer-grid payload point and retains all feasible intervals. It does not use binary search or infer that every value below the maximum is feasible.

Grid bounds:
- at most 64 candidates;
- at most 10,001 payload points per candidate;
- at most 100,000 total evaluated points;
- at most 10,000 route-profile segments;
- at most 256 fixed point loads per candidate;
- maximum raw input 16 MiB; validated identifier/evidence text at most 512 UTF-8 bytes.

These are resource bounds, not engineering limits.

## 4. Input contract

The input contains:
- schema version `ev-design-space-v0.2`;
- a required `payload_basis` discriminator;
- a shared route profile;
- candidate-specific mass, axle, fixed-load, cargo-centroid and battery/energy configuration;
- bounded minimum/maximum/step payload grids.

For `candidate_relative`:
- each segment declares `payload_fraction_bps` only;
- the first segment must be 10,000 basis points;
- segment payload mass is derived from the candidate's maximum feasible payload;
- fractional grams are rounded upward for static mass/axle checks and the declared-profile work calculation.

For `fixed_mission`:
- each segment declares `payload_mass_g` only;
- each candidate receives the same exact integer gram mass for each segment;
- no candidate-relative rescaling or interpolation is performed;
- the route must contain positive payload work overall.

A segment must declare exactly one of the two payload fields and it must agree with `payload_basis`. Missing, both-present, or mismatched declarations fail closed.

Fixed candidate loads must explicitly account for pack, finished body/conversion, occupants, options, accessories and equipment. The base mass is only the mass not represented in `fixed_loads`. The evaluator checks internal axle arithmetic and geometry, but cannot infer whether the ledger is complete or whether its component evidence is true.

## 5. Mass, route and energy checks

For every candidate:
1. Exhaustively evaluate the payload search grid using the existing point-load static two-axle mass calculation.
2. Preserve every feasible grid interval and identify the maximum feasible grid payload.
3. Resolve the selected route profile according to its declared basis.
4. Recheck GVM and static front/rear axle reactions for **every route segment's derived/declared payload state**. A maximum-load state cannot make a mission pass if a lighter/empty segment violates an axle limit.
5. Evaluate the candidate-specific battery energy window and sum the six supplied channels:
   - traction;
   - cabin HVAC;
   - cargo thermal/refrigeration;
   - liftgate/PTO;
   - body auxiliary;
   - standby.
6. Calculate payload tonne-km from the exact resolved integer gram-metre values, with denominator 1,000,000,000.
7. Calculate exact battery-terminal Wh per payload tonne-km as a rational numerator/denominator.

Charger input and site import are separate accounting boundaries and are not included in the six battery-terminal channels.

## 6. Pareto frontier

The candidate frontier has three simultaneous objectives:
- maximize feasible payload;
- maximize battery energy surplus above the declared mission upper bound;
- minimize exact battery-terminal Wh per declared-profile payload tonne-km.

No weighted score is used. A larger pack must not automatically win because it has more energy; the mass/payload loss and energy intensity remain visible.

For `fixed_mission`, all candidates use the same work numerator and tonne-km denominator. Thus intensity differences are due to candidate-specific supplied energy upper bounds, not different payload amounts. For `candidate_relative`, candidate work differs by design and should be interpreted as capacity-frontier analysis, not matched competitor service.

The Pareto set only includes candidates that pass:
- at least one static feasible payload grid point;
- all route-segment static mass/axle checks;
- the candidate battery energy window;
- positive declared-profile payload work.

A Pareto result is a mathematical non-dominated set for the supplied data, not a product recommendation, real vehicle design or measured advantage.

## 7. Synthetic LC-02 fixture

The included fixture remains in `candidate_relative` mode and contains four invented candidates:
- 3,150 kg GVM / 55 kWh;
- 3,500 kg GVM / 50 kWh;
- 3,500 kg GVM / 55 kWh;
- 3,500 kg GVM / 70 kWh.

It uses synthetic base mass/axle loads, pack mass, finished-body mass, occupant allowance, cargo location, six energy-channel demands and a three-segment 100% / 50% / 0% relative payload pattern over 8 km / 12 km / 10 km.

Known-answer expectations:
- 3,150 kg / 55 kWh: 900 kg maximum payload on the 10 kg grid;
- 3,500 kg / 50 kWh: 1,290 kg static payload but energy-infeasible for the 37.4 kWh synthetic mission demand;
- 3,500 kg / 55 kWh: 1,250 kg static payload and 550 Wh energy surplus;
- 3,500 kg / 70 kWh: 1,170 kg static payload and 10,900 Wh energy surplus;
- synthetic Pareto set: 3,500 kg / 55 kWh and 3,500 kg / 70 kWh.

These are synthetic arithmetic tests only. They are not derived from CAD, teardown, OEM vehicle or prototype measurements, and the candidate-relative fixture is not a matched competitor mission.

A fixed-mission test constructs a route with 1,100 kg, 550 kg and 0 kg payload states. All candidates receive those exact masses, and the common payload work is 15.4 tonne-km. The 3,150 kg candidate fails the fixed 1,100 kg route leg even though its independently calculated maximum payload is 900 kg. A second test makes the capacity-search interval infeasible while declaring a much smaller fixed mission; the route mission remains feasible and the separate capacity frontier remains unavailable. These synthetic controls demonstrate that capacity screening and customer-mission qualification are distinct outcomes.

## 8. Execution

From the repository root:

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_synthetic_v0_2.json
```

The original single-configuration mission CLI remains available separately.

## 9. Frozen test families

- known-answer candidate-relative capacity frontier;
- fixed-mission test with identical absolute payload sequence and work numerator across candidates;
- fixed-mission feasibility independent of capacity-search bounds, with unavailable capacity frontier kept separate;
- rejection of basis/field mismatches and all-zero fixed-mission work;
- 100 candidate/load/channel/route order permutations;
- non-monotonic rear-overhang payload interval;
- maximum-payload feasible / lower-segment axle-infeasible negative control;
- missing/duplicate energy channel and unknown-field rejection;
- payload-grid divisibility and resource caps;
- input byte and text resource bounds;
- exact ratio comparison without u128 cross-product multiplication overflow.

## 10. Deliberate limitations

This is a static package-screening and declared-profile evaluator. It does not calculate:
- individual wheel loads or tyre load indices;
- lateral or vertical CG;
- dynamic braking, cornering, pitch, roll or load transfer;
- suspension, wheel, brake or handling limits;
- chassis, body mount, battery enclosure or fatigue stress;
- crashworthiness, rollover or battery protection;
- actual range, battery degradation, charging curves or payload-dependent energy prediction;
- thermal/refrigeration simulation, PCM state or product temperature;
- supplier cost, manufacturing yield, finance or TCO;
- homologation, LOA or field-test outcomes.

The mass model uses caller-supplied fixed point loads and one cargo longitudinal centroid per candidate. It does not model segment-specific cargo-centroid changes, cargo lateral/vertical distribution or dynamic transitions between stops. The six energy upper bounds are candidate-supplied; they must be independently supported for the exact mission and are not generated by this kernel.

A later engineering gate must combine measured mass/CG data, individual wheel scales, structural and suspension analysis, braking/handling qualification, body-interface validation and the applicable South African approval pathway. A feasible result is not a safe, road-legal, physically feasible or production-ready design.

## 11. Reuse and ownership

- #7892 remains the LC-02 engineering/package owner.
- #7950 owns executable mission arithmetic and nominal package screening.
- #7986 owns the separation of capacity-relative and fixed absolute mission comparisons.
- #7941 owns the mission benchmark contract.
- #7970/#7971 own South African field-duty-cycle data admission.
- #7240 owns forecast calibration and deployment shift.
- #2164 owns general benchmark comparison and evidence policy.
- #7955 owns refrigerated-body thermal architecture.

This is not a second CAD system, vehicle dynamics solver, TCO engine, fleet optimizer or telemetry-ingestion system.

## 12. Claim ceiling

All included data are synthetic. No LC-02 design, range, payload, energy, cost, competitor superiority, robustness, physical safety, homologation or field performance is claimed. The fixed-mission mode provides an apples-to-apples **input contract**, not a validated result until candidate-specific energy bounds and exact vehicle configurations are admitted and independently supported.
