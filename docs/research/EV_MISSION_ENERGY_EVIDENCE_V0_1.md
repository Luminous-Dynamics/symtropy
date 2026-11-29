# EV Mission Energy Evidence Bundle v0.1

**Status:** Research / engineering contract and synthetic fixture. The verifier, FASTSim runs, T3CO runs and physical tests are not yet implemented/executed by this change.  
**Date:** 2026-11-29  
**Tracks:** [#8031](https://github.com/Luminous-Dynamics/symtropy/issues/8031)  
**Composes with:** #7950, #7983, #7984, #7941, #7986, #7987, #7970, #7971, #7955, #7240.

## 1. Why this contract exists

The Rust mission kernel accepts six candidate-specific battery-terminal energy upper bounds: traction, cabin HVAC, cargo thermal, liftgate/PTO, body auxiliary and standby. This is a useful deterministic screening input, but it does not by itself prove that the values were generated for the same fixed-load mission, exact route/grade trace, vehicle/body/pack configuration, auxiliary setup, ambient profile or model/dependency environment.

[#7986](https://github.com/Luminous-Dynamics/symtropy/issues/7986) already requires candidate energy bounds to correspond to the exact absolute load sequence. This contract makes that requirement machine-auditable.

The unit of energy evidence is therefore:

`Exact vehicle configuration × fixed mission × segment payload chronology × route/environment × auxiliary configuration × model or meter boundary × execution provenance`

A numeric energy value without those joins may remain a screening assumption, but it cannot become a mission-qualified result.

## 2. FASTSim 2 and FASTSim 3 are separate baselines

Current NLR documentation identifies FASTSim 3 as the newest version. It uses a nested, SI-labelled vehicle structure, a Vehicle/Cycle/SimDrive workflow, time-series outputs, and thermal-model support. The documented vehicle model has a single total mass and a base auxiliary load constant over the drive cycle. Sources:

- [FASTSim 3 getting started](https://natlabrockies.github.io/fastsim/getting-started/)
- [FASTSim 2-to-3 migration guide](https://natlabrockies.github.io/fastsim/migration-guide/)
- [FASTSim 3 vehicle model](https://natlabrockies.github.io/fastsim/vehicle/)
- [NLR FASTSim](https://www.nlr.gov/transportation/fastsim)

The source/lock investigation in #7984 pins T3CO 2.1.2 and identifies FASTSim 2.1.2 as an optional dependency with a Python <3.11 compatibility marker. Do not substitute FASTSim 3 into that pinned environment or silently combine outputs.

Maintain four distinct lanes:

1. T3CO 2.1.2 without FASTSim.
2. T3CO 2.1.2 with its pinned/compatible FASTSim 2.1.2 extra.
3. Standalone FASTSim 3, with its own exact package, source, model and cycle identities.
4. Instrumented physical mission records.

FASTSim 2 versus FASTSim 3 is a separate cross-version comparison. Run an admitted common feature subset, preserve each output, document every input transformation and unsupported feature, and report the discrepancy. Do not average away disagreement or select the lower energy estimate.

## 3. Multi-drop state continuity is a hard promotion gate

The route payload changes after each stop. A single vehicle mass and fixed auxiliary value over a full drive cycle cannot automatically represent that changing physical state.

The bundle therefore records one of three run modes:

- `continuous_mission`: a single solver run represents the full mission and its event/state transitions.
- `validated_state_handoff_segments`: multiple leg calculations are joined only where all state needed by the downstream segment is carried forward and independently checked.
- `independent_segment_sensitivity`: each leg is an independent diagnostic calculation; the legs must **not** be summed or presented as a continuous mission.

At minimum, a promoted state handoff must preserve SOC and pack temperature when those variables materially affect the next segment. Other required battery, thermal and auxiliary state must be explicitly represented or declared unknown. If a solver cannot preserve a required state, retain the leg outputs as sensitivity-only and use a different admitted model or physical data for continuous-mission claims.

A delivery event changes the next segment's payload state; it does not rewrite the preceding segment. Missing, stale or unobservable state is INDETERMINATE, not zero.

## 4. Data contract

The JSON Schema is in `schemas/ev-mission-energy-evidence-bundle-v0.1.schema.json`. The synthetic two-leg reference is in `fixtures/ev-mission-energy-evidence-multidrop-synthetic-v0.1.json`.

The bundle binds:

### Identity and model provenance
- exact vehicle configuration and mission-contract digest;
- common fixed cargo manifest and absolute payload-sequence digest;
- route/time/grade and environment profile;
- candidate-specific loading map per segment;
- auxiliary configuration (HVAC, refrigeration, PTO, body loads);
- producer family, exact version/source revision, dependency lock and runtime environment;
- vehicle/cycle input and raw/normalized output digests;
- warnings and unsupported features.

### Segment chronology
Every segment records order, elapsed-time window, distance, absolute payload grams, loading-map digest, events, state-in/state-out digests, SOC and pack-temperature fields where available, battery-terminal result and named energy channels.

The independent verifier must check contiguous segment indexes, stable IDs, non-overlapping time windows, event order, exact common manifest/payload binding, and state-chain continuity. A hash only proves identity of the declared bytes; it does not prove a model captured every physical state variable.

### Energy planes and accounting
Use integer milliwatt-hours (mWh) in the v0.1 normalized contract. Preserve:
- gross energy leaving the battery at the battery-terminal DC plane;
- gross energy entering the battery (regeneration and/or charge);
- net battery-terminal discharge;
- subsystem channel energies and their exact measurement plane;
- EVSE output and site/PCC input as separate records, never relabelled as battery-terminal energy.

For each segment:

`net_discharge_mWh = gross_discharge_mWh − gross_charge_mWh`

Channels may be summed into a gross bucket only when they are explicitly measured/estimated at the same battery-terminal plane and declared as part of that aggregate. Channel data measured at an inverter bus, auxiliary bus, EVSE output or PCC is not added to battery-terminal energy without a declared, independently supported conversion/loss model.

Regenerative energy is reported separately; it must not be silently subtracted from traction energy or counted twice. Refrigeration/HVAC is not permitted to appear both as a subsystem total and again inside an aggregate channel.

The schema captures the normalized shape. The independent Rust verifier in #8031 must implement cross-field rules that JSON Schema alone cannot express, including unique channel identities, flow/bucket consistency, exact arithmetic, chronology and continuity.

## 5. Synthetic known-answer fixture

The fixture contains two synthetic route legs:

| Field | Leg 1 | Leg 2 after delivery |
|---|---:|---:|
| Payload | 1,000,000 g | 500,000 g |
| Distance | 5,000 m | 3,500 m |
| Gross battery discharge | 8,500,000 mWh | 4,000,000 mWh |
| Gross battery charge / regen | 500,000 mWh | 200,000 mWh |
| Net discharge | 8,000,000 mWh | 3,800,000 mWh |
| SOC at start/end | 9000 / 8200 bps | 8200 / 7800 bps |

Known-answer checks:
- Leg 1 channel draw totals = 8,500,000 mWh; regen = 500,000 mWh.
- Leg 2 channel draw totals = 4,000,000 mWh; regen = 200,000 mWh.
- Gross discharge − gross charge = net discharge for both legs.
- Leg 2 state-in digest, SOC and pack temperature equal leg 1 state-out.
- The delivery event changes exact payload mass from 1,000,000 g to 500,000 g.
- All input and output values are explicitly synthetic. They are not FASTSim/T3CO output, measured energy or a vehicle claim.

## 6. Independent verifier contract

The Rust verifier is separate from the solver and does not execute or trust the producer. It should reject:
- route, manifest, load-map, auxiliary or vehicle identity mismatch;
- missing or duplicate segments/events/channels;
- changed absolute payload sequence;
- a missing/unknown channel coerced to zero;
- invalid unit/sign conventions or mixed meter planes;
- energy arithmetic disagreement;
- model version or dependency-lock mislabelling;
- state discontinuity between segments;
- independent leg sensitivities promoted to continuous mission results;
- hidden warnings or unsupported model features.

Dispositions:
- `VALID_CONTINUOUS_MISSION_ENERGY`
- `VALID_SEGMENT_SENSITIVITY_ONLY`
- `INDETERMINATE`
- `INVALID_EVIDENCE`
- `NOT_COMPARABLE`

Passing the evidence verifier does not establish prediction accuracy. Prediction qualification requires held-out, source-bound measurements and calibration through #7240, with whole vehicle-days/routes/sites held out. It also does not establish physical truth, battery safety, road legality or homologation.

## 7. Benchmark ladder

### E0 — Schema / semantic integrity
- strict schema parsing;
- unknown-field rejection;
- unique and contiguous segment chronology;
- exact payload and configuration joins;
- gross/net energy arithmetic;
- deterministic canonicalization.

### E1 — Adversarial evidence controls
- wrong configuration / mission / route / payload digest;
- omitted or duplicated energy channels;
- regen double counting;
- mixed battery / EVSE / PCC boundaries;
- missing or reordered cargo-unload event;
- state reset between legs;
- model version / lock / environment mislabelling;
- unsupported feature hidden in model output.

### E2 — Versioned model reproduction
- reproduce the pinned T3CO 2.1.2 no-FASTSim lane;
- reproduce T3CO 2.1.2 + its exact FASTSim 2.1.2 extra;
- reproduce standalone FASTSim 3 using its own environment and new vehicle schema;
- create a common supported-subset map and version discrepancy report;
- retain full time series and unmodified raw artifacts.

### E3 — Held-out model calibration
- use authorized instrumented vehicle-day records;
- match battery-terminal metering plane and exact mission input;
- report MAE, RMSE, signed bias, P95/P99 absolute error and tail error by mission strata;
- report interval coverage only where prediction intervals are calibrated;
- hold out entire vehicles/configurations, routes, depots and seasons;
- preserve failures and missing evidence.

### E4 — Physical comparison
- exact identified vehicle and as-built configuration;
- calibrated battery terminal, auxiliary, charger and PCC meters;
- matched fixed load and route/grade/time trace;
- measured per-stop cargo and thermal states;
- repeated, counterbalanced trials and uncertainty budget.

Do not predeclare a universal prediction-accuracy or energy-saving target before the admitted baseline and holdout population exist. No 10% efficiency advantage is claimed by this contract.

## 8. Test-procedure applicability note

SAE J1634_202604 was revised in April 2026 and describes a battery-electric light-duty-vehicle energy/range test procedure. Do not assume it automatically applies to all N1 commercial van tests: https://saemobilus.sae.org/standards/j1634_202604-battery-electric-vehicle-energy-consumption-range-test-procedure.

UN Regulation No. 154, as reproduced in EU Regulation 2026/1130, includes an N1 scope up to 3,500 kg in its stated WLTP type-approval context. That is a useful reference for test-method mapping, but it is not automatically a South African legal requirement; local applicability and approval route must be confirmed separately: https://eur-lex.europa.eu/eli/reg/2026/1130/oj.

SAE J2951_202504 covers drive-quality evaluation for chassis-dynamometer and on-road tests using standard fuel-economy/energy-consumption schedules. It is a useful drive-trace fidelity reference, with its own stated scope: https://saemobilus.sae.org/standards/j2951_202504-drive-quality-evaluation-chassis-dynamometer-road-testing.

## 9. Status and claim ceiling

This PR adds a schema, synthetic known-answer fixture and implementation protocol only. No FASTSim 2, FASTSim 3 or T3CO run is claimed; no energy predictor or independent Rust verifier is implemented by this documentation/schema change; no physical test, calibrated model or vehicle efficiency advantage is asserted. Exact-head CI and independent review remain required.
