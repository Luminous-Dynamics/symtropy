# Mission-bound EV energy evidence bundle v0.1

**Owner:** #8031  
**Composable evaluator:** #7950 / `symtropy-ev-cargo-mission-bench`  
**Status:** executable evidence-binding validator, synthetic fixture only  
**Date:** 18 December 2026

## 1. Why this layer exists

The cargo-mission evaluator in #7950 accepts six candidate-specific battery-terminal energy upper bounds. It can calculate an energy envelope, payload tonne-kilometres, static mass/axle checks, service outcomes and cost ratios, but an energy number alone cannot prove that it came from the exact same:

- vehicle, body, pack, BMS, software and tyre configuration;
- fixed mission, route/grade/time profile and payload chronology;
- per-segment loading map and auxiliary-system configuration;
- temperature and initial operating state;
- model version, dependency lock, runtime, solver settings and output artifact;
- clock domain and alignment uncertainty.

This module adds a typed, strict-JSON evidence envelope around producer outputs and an integrity-checked adapter into the existing #7950 cargo mission evaluator. It is **not** another vehicle simulator or fleet scheduler.

## 2. Design contract

A result becomes a candidate continuous-mission energy record only when the following identity chain closes:

`exact vehicle/body/pack/software/tyres + fixed mission + route profile + payload chronology + auxiliary/environment state + producer/toolchain + clock alignment + ordered segments + state transitions + raw output digests`

The Rust validator rejects unknown JSON fields, invalid/missing digests, incomplete producers, mismatched configuration or route identity, incorrect payload chronology, invalid energy channels and broken state handoffs.

The mission's `fixed_payload_chronology_sha256` is the SHA-256 of the canonical compact JSON array:

```json
[
  {"sequence_index":0,"payload_manifest_sha256":"<digest>","payload_mass_g":1000000},
  {"sequence_index":1,"payload_manifest_sha256":"<digest>","payload_mass_g":600000}
]
```

The schema and validator additionally compare each segment's route digest, payload-manifest digest and exact payload grams to the frozen mission arrays. This catches a leg from another mission even when a producer reports plausible kWh.

The producer vehicle-configuration digest must equal the mission identity digest, and the producer drive-cycle digest must equal the mission route-profile digest. The exact producer vehicle-model input file digest remains a separate field; it must not be conflated with the normalized vehicle configuration identity.

## 3. Producer lanes are distinct

The producer family is explicit:

1. `t3co_without_fast_sim`
2. `t3co_with_fast_sim2`
3. `fast_sim2_standalone`
4. `fast_sim3_standalone`
5. `other_model`
6. `instrumented_physical_measurement`

The energy boundary is also explicit: modelled battery-terminal results use `model_battery_terminal`; physical instrumentation uses `instrumented_battery_terminal`. A T3CO 2.1.2 environment must not be relabelled as FASTSim 3. T3CO without FASTSim, T3CO with its pinned FASTSim 2 extra, stand-alone FASTSim 3 and physical vehicle measurements remain distinct experimental lanes.

For model comparison, use an admitted common subset of the features both versions actually support. Preserve discrepancies; never average them away or select the lower-energy result. Unsupported features make the bundle `not_comparable` and suppress the continuous total.

## 4. State continuity is a hard admission boundary

Three modes are supported:

| Mode | Meaning | Allowed claim |
|---|---|---|
| `continuous_mission` | One producer run yields ordered route segments and state chronology | Continuous mission energy evidence, subject to all bindings |
| `validated_state_handoff_segments` | Separately executed legs explicitly carry forward declared boundary state | Continuous mission energy evidence only when every handoff reconciles |
| `independent_segment_sensitivity` | Legs were run independently without a validated state handoff | Per-leg sensitivities only; no continuous mission total |

For continuous/handoff modes, every segment has pre/post state digests, SOC, pack temperature, state evidence tier/reference, exact time interval and a complete set of six energy channels. Adjacent intervals must be contiguous. The post-state of one segment must match the next segment's pre-state, directly or through explicitly recorded stop transitions.

Transitions bind the before/after state digests, event time, new payload manifest/mass, SOC and pack temperature. Delivery, collection, charging, thermal conditioning and other events are distinct. A charge transition must cite a charge-session digest; this module does not recalculate the charger's energy ledger.

If state continuity is absent, segments may still be useful for sensitivity analysis, but the validator returns `VALID_SEGMENT_SENSITIVITY_ONLY` and sets the continuous mission total to null. Summing independent T3CO/FASTSim legs while silently resetting SOC or pack temperature is not allowed.

## 5. Time and payload event integrity

All segment timestamps share a declared `time_basis_id`, `time_alignment_id`, alignment method and calibration artifact digest. Both observed maximum relative clock error and the allowed error budget are recorded; the verifier rejects any observed error above that budget. The time uncertainty must already be applied to interval bounds before promotion. This prevents timestamp coincidence from being mistaken for event ordering.

A route can include driving and stationary dwell intervals. Driving intervals require positive distance; dwell intervals require zero distance but can still consume HVAC, refrigeration, standby and other battery energy. Payload mass may legitimately be zero after the final delivery; the empty state must still be represented in the payload manifest and route chronology.

## 6. Energy accounting and conservative regeneration

Each segment contains six mutually exclusive gross battery-discharge channels:
- traction;
- cabin HVAC;
- cargo thermal;
- liftgate/PTO;
- body auxiliary;
- standby.

Each channel has a non-negative draw upper bound, source digest, evidence tier and evidence reference. Gross channel energy is summed with checked integer arithmetic.

Regeneration is separate and is credited only as `regeneration_credit_lower_bound_wh`. This is deliberate: subtracting an optimistic regeneration estimate from an upper bound on energy demand would make feasibility falsely optimistic. If no defensible lower bound exists, use zero credit. The net upper-bound arithmetic is:

[
E_{net}^{upper}=sum_{c in channels} E_{draw,c}^{upper}-E_{regen}^{lower}
]

The result can be negative for a net charging segment, but this is only a bound from the declared inputs; it does not prove energy can be banked without SOC/thermal/power constraints.

### 6.1 Safe export to the cargo mission evaluator

For a valid continuous/handoff report, `gross_candidate_energy_channels()` exports the six aggregated **gross** battery-terminal channels in the exact `EnergyChannel` type accepted by #7950's `DesignCandidate`. It first recomputes the report digest, checks the six canonical channel identities and source-manifest digests, and binds references to the validated input SHA-256. The report separately exposes mission-wide gross draw, total regeneration lower-bound credit and net upper-bound energy, and the adapter verifies that the channel sum and `gross - regeneration = net` reconcile before export. The bundle-level evidence tier is the least-trusted tier among the producer, segment state, segment energy, regeneration and transition evidence.

The adapter intentionally does not net regeneration. Therefore the parent's energy budget is conservative by ignoring any regeneration credit while the report separately retains its substantiated lower bound and net-energy arithmetic. This avoids silently treating a model-estimated regeneration value as a guaranteed energy reduction. A future parent-contract revision may add an explicit, evidence-bearing regeneration input and reconcile SOC/pack-energy limits before such credit is consumed.

Independent-segment sensitivities and `not_comparable` reports cannot export candidate mission channels.

The module does not treat EVSE output or grid import as battery-terminal energy. A charging transition references a separate metered session. Wall-side, EVSE-side and pack-side energy must remain separately reconciled in the charging evidence owners.

## 7. Reserve status and dispositions

The report carries the declared required reserve SOC and reports whether all continuous/handoff segment SOC observations remain above it. A reserve breach does not make the evidence record malformed; it makes the declared mission reserve condition false. The report is not a vehicle mission authorization.

- `valid_continuous_mission_energy`: exact declared bindings and state continuity passed.
- `valid_segment_sensitivity_only`: valid per-leg inputs but no continuous state proof.
- `not_comparable`: the producer declared unsupported features.

Invalid input, invalid digest, missing channel, state mismatch or broken chronology returns a hard error. Every report carries normalized input and report SHA-256 digests and a fixed claim ceiling. No actuation authority is emitted.

## 8. Executable interface

Schema: `schemas/ev-mission-energy-evidence-v0.1.schema.json`

Synthetic fixture: `crates/apps/symtropy-ev-cargo-mission-bench/fixtures/ev_mission_energy_evidence_synthetic_v0_1.json`

Run:

```sh
cargo test -p symtropy-ev-cargo-mission-bench
cargo run -p symtropy-ev-cargo-mission-bench --bin energy_evidence < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/ev_mission_energy_evidence_synthetic_v0_1.json
```

The fixture contains two synthetic legs with a payload unload transition, six modelled channels per leg and a lower-bound regeneration credit. The expected continuous energy upper-bound arithmetic is 1,700 Wh. This is a deterministic synthetic test value, not a measured consumption claim.

## 9. Acceptance targets

Software/evidence acceptance, not a vehicle performance claim:

- 100% detection of altered vehicle-configuration, route, payload-manifest, payload-mass, toolchain and clock-alignment bindings in authored negative controls.
- Zero false continuous-energy admissions in state-chain, timestamp, chronology and independent-segment adversarial tests.
- 100/100 input-order permutations produce identical canonical input/report digests.
- Zero unknown fields or missing required channels accepted.
- All arithmetic uses checked integer bounds; overflow rejects the bundle.
- No continuous total for independent segment sensitivity or unsupported producer features.
- Explicit reserve status in the report; no inferred mission reliability probability.
- Any FASTSim 2/3 comparison must declare the common feature subset and report model/version discrepancies.

Prediction accuracy targets such as MAE, tail error and reserve-coverage rate belong to #7240 after admitted, held-out vehicle-day and route traces exist. This evidence validator does not claim prediction accuracy.

## 10. Limitations and next integration gates

The validator checks declared digests and reference continuity; it does not fetch or independently hash the referenced raw files, re-run FASTSim/T3CO, verify that a state digest encodes every physically material state variable, reconcile charging-session meter values, validate BMS accuracy, prove energy-model calibration, or certify a vehicle. A signed/digested state is proof of declared bytes and linkage, not proof of physical truth.

Next:
1. integrate model-run adapters for the distinct T3CO / FASTSim 2 / FASTSim 3 lanes;
2. implement an independent artifact resolver/verifier for referenced input and output bytes;
3. add complete charging-session energy reconciliation and SOC delta checks through the charging evidence owners;
4. validate time alignment and event chronology against admitted South African fleet telemetry (#7970/#7971);
5. calibrate forecasts with held-out routes and deployment-shift tests (#7240);
6. compare matched physical runs with competitors only after identical configuration, route, payload, temperature and measurement boundaries are established.

Simulation is not measurement; a valid evidence bundle is not model accuracy; model accuracy is not vehicle safety or homologation.
