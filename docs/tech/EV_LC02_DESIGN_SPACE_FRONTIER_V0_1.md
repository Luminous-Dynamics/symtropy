> **Superseded:** This v0.1 candidate-relative-only contract is retained for history. The current evaluator and input contract are v0.2, which explicitly separates candidate-relative capacity screening from fixed absolute payload missions. See [EV_LC02_DESIGN_SPACE_FRONTIER_V0_2.md](EV_LC02_DESIGN_SPACE_FRONTIER_V0_2.md) and [ev-design-space-v0.2.schema.json](../../schemas/ev-design-space-v0.2.schema.json).

# LC-02 design-space frontier v0.1

**Status:** deterministic engineering research kernel; fixture is synthetic  
**Tracking:** EV-CARGO-MISSION #7941 / implementation PR #7950; LC-02 package owner #7892  
**Input schema:** schemas/ev-design-space-v0.1.schema.json  
**Implementation:** crates/apps/symtropy-ev-cargo-mission-bench/src/design_space.rs

## 1. Objective

Extend the single-configuration cargo mission evaluator with a bounded comparison of exact LC-02 package candidates. For each candidate, exhaustively sweep a caller-declared payload grid and report the payload intervals that satisfy the existing static longitudinal two-axle mass/axle checks, then evaluate a candidate-supplied battery energy window and six battery-terminal energy upper bounds.

The evaluator exposes a multi-objective frontier rather than choosing a single weighted-score winner:
- maximize feasible finished cargo payload;
- maximize available energy surplus above the declared mission upper bound;
- minimize battery-terminal Wh per payload tonne-kilometre.

Only candidates that pass the static mass checks, energy window and positive mission payload-work calculation are eligible for the Pareto set.

## 2. Why exhaustive payload sweeps

Do not assume static axle feasibility is monotonic in payload. A cargo centroid behind the rear axle can reduce the front reaction while increasing the rear reaction. Depending on the base axle loads and limits, a low-payload candidate can fail a front-axle upper limit, become feasible at an intermediate payload, and then fail the rear axle or GVM at a higher payload.

The kernel evaluates every integer-grid payload point and retains all feasible intervals. It does not use binary search or infer that every value below the maximum is feasible.

Grid bounds:
- at most 64 candidates;
- at most 10,001 payload points per candidate;
- at most 100,000 total evaluated points;
- at most 10,000 route-profile segments;
- at most 256 fixed point loads per candidate;
- maximum raw input 16 MiB and each validated identifier/evidence text field at most 512 UTF-8 bytes;
- search range must divide exactly by its positive step.

These are resource bounds, not engineering limits.

## 3. Input contract

The input contains a shared mission payload profile plus candidate-specific:
- configuration SHA-256;
- mass limits and wheelbase/overhang envelope;
- base mass and its front/rear axle split;
- fixed point loads;
- payload longitudinal centroid;
- battery nominal energy, usable factor and departure/reserve SOC window;
- six battery-terminal energy upper-bound channels;
- minimum, maximum and step for the payload sweep.

Fixed loads should explicitly account for the battery pack, finished body/conversion, occupants, options, accessories and equipment. The base mass is only the mass not represented in fixed_loads. The kernel checks internal axle arithmetic and geometry, but it cannot infer whether the mass ledger is complete or whether its component evidence is true.

The six energy channels remain:
- traction;
- cabin HVAC;
- cargo thermal/refrigeration;
- liftgate/PTO;
- body auxiliary;
- standby.

The caller must provide candidate-specific upper bounds from a declared model or admitted measurements. The kernel does not predict energy use from battery mass, payload, speed or route. Do not copy the same energy figure across pack variants and present the result as an independently predicted comparison.

The route profile represents each segment's payload as a basis-point fraction of the searched maximum payload. Segment 0 must start at 10,000 basis points. This lets a candidate's full-payload capacity be evaluated against the same declared loading/unloading pattern. It is a normalized analytical profile, not a physical telemetry record unless linked to a source-qualified mission.

## 4. Output and Pareto interpretation

Each candidate report includes:
- number of grid points evaluated and number of feasible points;
- every contiguous feasible payload interval;
- maximum feasible payload on the requested grid;
- the exact static axle/GVM report at that maximum;
- static mass/axle report for every route segment's derived payload state, with fractional grams rounded upward for the hard-constraint check;
- candidate-supplied battery energy result and surplus/shortfall;
- exact payload tonne-km rational;
- exact battery-terminal Wh per payload tonne-km rational;
- combined static mass/energy disposition and explicit claim ceiling.

The Pareto set uses three simultaneous objectives. Candidate A dominates B only if A is no worse on payload, energy surplus and energy intensity, and strictly better on at least one. No arbitrary weighted score allows a larger battery or higher payload to hide another trade-off.

Energy surplus is a reserve-margin metric only for the caller-declared mission demand. It is not a guarantee of route reserve or probability of mission completion. Energy intensity uses the sum of all six battery-terminal upper-bound channels and normalized route payload profile. Charger input and site import remain separate accounting boundaries.

## 5. Synthetic LC-02 illustration

The fixture contains four invented package candidates:
- 3,150 kg GVM / 55 kWh;
- 3,500 kg GVM / 50 kWh;
- 3,500 kg GVM / 55 kWh;
- 3,500 kg GVM / 70 kWh.

It uses synthetic base mass/axle loads, pack mass, finished-body mass, occupant allowance, cargo location, energy demand and a three-segment loading profile. These figures are intentionally synthetic. They are designed to exercise the arithmetic and expose a payload/energy trade-off; they are not derived from a CAD model, teardown, OEM vehicle or mass-accounted prototype.

Known-answer expectations:
- 3,150 kg / 55 kWh: 900 kg maximum payload on the 10 kg grid;
- 3,500 kg / 50 kWh: 1,290 kg static payload but energy-infeasible for the 37.4 kWh synthetic mission demand;
- 3,500 kg / 55 kWh: 1,250 kg static payload and 550 Wh energy surplus;
- 3,500 kg / 70 kWh: 1,170 kg static payload and 10,900 Wh energy surplus;
- synthetic Pareto set: 3,500 kg / 55 kWh and 3,500 kg / 70 kWh.

The Pareto result is only an arithmetic known-answer test. It is not an LC-02 recommendation or evidence of competitor superiority.

## 6. Execution

From the repository root:

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_synthetic.json
```

The original single-configuration mission CLI remains available separately.

## 7. Frozen test families

- known-answer synthetic candidate frontier;
- exact 100 candidate/load/channel/route order permutations;
- bounded feasible interval with a rear-overhang payload centroid (guards against monotonic-search assumptions);
- segment-state negative control where maximum payload passes but a lower/empty route leg fails an axle limit;
- missing/duplicate energy channels;
- unknown-field rejection;
- payload grid divisibility and resource caps;
- exact ratio comparisons without u128 cross-product multiplication overflow;
- zero-feasible-payload candidate handling through explicit absence of a max-payload report.

## 8. Deliberate limitations

This version does not compute:
- individual wheel loads or tyre load indices;
- lateral CG or vertical CG;
- dynamic braking, cornering, pitch, roll or load transfer;
- suspension, wheel, brake or handling limits;
- chassis, body mount, battery enclosure or fatigue stress;
- crashworthiness, rollover or battery protection;
- actual range, battery degradation or charging curves;
- payload-dependent traction-energy changes;
- thermal/refrigeration simulation;
- supplier cost, TCO or manufacturing feasibility;
- homologation, LOA or field-test outcomes.

Static mass checks use the existing longitudinal point-load model only. Candidate fixed loads and their longitudinal positions are caller-supplied. The model does not prove the candidate's mass ledger is complete. The route profile uses maximum-payload fractions and rechecks static longitudinal two-axle mass/axle feasibility at each segment's derived payload mass using one caller-supplied cargo centroid. It does not model segment-specific cargo centroid changes, cargo lateral/vertical distribution, individual wheel/tyre loads or dynamic transitions. A maximum payload point may be feasible while a lighter segment state is not; the mission-level combined disposition therefore fails when any route payload state fails.

A later engineering gate must combine instrumented mass/CG data, individual wheel scales, structural and suspension analysis, braking/handling qualification, body-interface validation and the applicable South African approval pathway. Do not interpret a feasible result as a safe, road-legal, physically feasible or production-ready design.

## 9. Reuse and ownership

- #7892 remains the LC-02 engineering/package owner.
- #7950 owns the executable mission and design-space arithmetic.
- #7941 owns the mission benchmark.
- #7970/#7971 own South African field-duty-cycle data admission.
- #7240 owns forecast calibration and deployment shift.
- #2164 owns general benchmark comparison and evidence policy.
- #7955 owns refrigerated-body thermal architecture.

This is a deterministic engineering study kernel, not a second CAD system, vehicle dynamics solver, TCO engine, fleet optimizer or telemetry ingestion system.
