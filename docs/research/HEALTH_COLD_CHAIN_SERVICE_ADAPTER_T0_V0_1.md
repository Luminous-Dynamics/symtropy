# HEALTH-COLD-CHAIN-SERVICE-ADAPTER-001 — T0 v0.1

Parent facility integration: Symtropy #8134 / PR #8140
Tracked child issue: Symtropy #8298
Cold-chain measurement taxonomy: Mycelix #7126 (proposed, not admitted)
Branch: research/health-cold-chain-service-adapter-t0-v0-1

## Objective

Implement a synthetic-only adapter contract that makes cold-chain evidence dependencies explicit while refusing to claim a physical outcome. It consumes existing instrument, timebase, condition, uncertainty, invalidation, power and service-cascade owners rather than cloning them.

## Non-goals

No refrigeration solver, thermal predictor, temperature logger, instrument registry, calibration engine, timebase service, uncertainty engine, evidence store, vaccine stock-disposition authority or appliance control. No real sample, clinical stock, patient record or facility location is present in the T0 fixture.

## Key decisions

1. Mycelix passport v0.1 has a general air_temperature channel, but that is not automatically a vaccine storage-zone, product-simulant or actual product temperature. A separate exact measurand is being proposed in Mycelix #7126.
2. Mycelix #6034 owns instrument/calibration/installation/sample identity. #6054 owns stream/timebase. #6065 owns sample condition applicability. #6048 owns uncertainty. #6042/#6219 own invalidation.
3. Symtropy #3418 owns electrical service evidence. #3894 owns service consequence propagation, not refrigeration physics.
4. WHO E003/E006 references remain reference-only. Product catalogue values are not as-installed proof.
5. A power event is not an immediate thermal-failure conclusion.
6. T0 remains structurally valid but NOT_ASSESSABLE, with zero service credit and no clinical, stock, physical or device authority.

## Deliverables

- Strict JSON Schema and one generalized synthetic clinic fixture.
- Eight explicit owner bindings, all reference-only.
- Thirty-four frozen adversarial claim-promotion / owner-misbinding cases.
- Duplicate-key and non-finite-number rejection in JSON loading.
- A dedicated exact-head workflow that emits a deterministic T0 receipt.
- Twenty-one unit-test methods are authored; one method executes all 34 frozen mutation cases.
- Industry baseline and T0/T1/T2 benchmark ladder in the tool README.

## Verification boundary

Passing T0 establishes only schema and owner-reference conformance for this synthetic profile. It does not establish a qualified refrigerator, logger, temperature mapping, power trace, vaccine exposure, cold-chain service or SOTA improvement.

## Matched benchmark protocol and superiority criteria

### Baselines

- **B0 — Static asset inventory:** installed appliance and nameplate only. No current thermal evidence.
- **B1 — Power-only heuristic:** grid/backup power state used as a proxy for refrigeration service. This is a deliberately weak negative baseline; a power interruption alone must not determine thermal failure.
- **B2 — Product-catalogue baseline:** exact WHO E003 product record and its declared test evidence, with no installed-unit commissioning/logger record.
- **B3 — Approved manual local process:** current local programme procedures, manual reading/checks and accountable human review; include real human time and incomplete-record handling.
- **B4 — WHO PQS monitoring path:** installed, exact E006 logger/EMS plus local instrument passport, commissioning, sample/timebase, calibration, condition and uncertainty evidence.
- **B5 — Evidence-bound composition:** B4 plus exact appliance/use profile, power trace, dependency/buffer semantics, owner-specific currentness/invalidation, and non-compensatory service disposition.

All physical arms must receive identical initial thermal state, appliance configuration, load, ambient profile and exogenous disturbance trace. The evaluator retains independent reference instruments and hidden ground truth. Information availability is the treatment, not the underlying physical event.

### Software and evidence-interoperability metrics (T1)

- Exact schema/DTO and digest preservation across Mycelix passport, condition, stream/timebase, uncertainty and invalidation owner boundaries.
- Observation-stream completeness: expected versus received samples, longest gap, duplicate/conflicting sequence, clock/boot epoch changes, event/acquisition/receipt-time separation, and timebase uncertainty.
- Claim-state confusion matrix by evidence dimension: correct admit, reject, unknown and targeted requalification; report false-positive qualified-service claims as a hard failure, not just an averaged F1 score.
- Invalidation recall for seeded calibration, firmware, installation, channel-profile, timebase, condition, method, rights and owner-receipt changes; unrelated-branch invalidation rate separately.
- Exact service-state reconstruction after correction, revocation, delayed upload, replay, clock rollback and network partition.
- Time from local observation to a locally usable record; time to synchronization/reconciliation after reconnection; stale-state exposure and no-remote-dependency operation.
- Human review/commissioning effort, number of unresolved records, exception handling and recovery effort per 1,000 monitored appliance-hours.

### Physical thermal-service metrics (T2)

- Time from disturbance to first crossing of the exact programme/appliance-defined upper, lower or freeze predicate.
- Separate above-envelope and below-envelope duration/integral metrics; never combine heat and freeze excursions into one opaque score.
- Maximum deviation, cumulative degree-time outside envelope, spatial worst point and time to stable thermal recovery.
- Appliance-specific holdover prediction error against independent reference instrumentation, including median, P95, worst-case and uncertainty coverage.
- Temperature-map spatial representativeness, logger sample coverage, response-time suitability, calibration applicability and uncertainty at the decision boundary.
- Alarm/event-level recall, missed critical excursions, onset detection delay, false alerts per 100 monitored appliance-days, and alert persistence/recovery behavior.
- Common-cause analysis: shared power, integrated logger, sensor, gateway, local network, cloud/remote path, time source and maintenance actor. Two records are not independent merely because they have different product IDs.
- Whole-life monitoring burden: device and infrastructure cost, installation, battery/energy, communications, local storage, maintenance, calibration, data retrieval, technician hours and downtime.

### Trial design

- T1 starts with synthetic known-answer and held-out owner-misbinding records. Keep development and blind holdout cases separated by mutation family.
- T2 uses a safe unoccupied test arrangement and inert thermal surrogate loads. Do not use vaccines or patient products as test loads.
- Use blocked/randomized repeated runs across declared appliance models, loading configurations, ambient conditions and disturbance sequences. Reset to a verified initial thermal state between paired trials.
- Freeze the appliance/use profile, temperature mapping, sensor placement, logger firmware, event traces, model versions, calibration and uncertainty methods before scoring.
- Keep evaluation/reference instruments independent of the candidate logger and record their own calibration, location, timebase and uncertainty.
- Report paired differences and confidence intervals, with clustering by physical unit/lot/test chamber where appropriate. Pre-register primary endpoints and preserve all incomplete, invalid, abstained and failed trials.
- A finite zero-failure corpus does not prove universal safety. Report denominators and suitable exact confidence bounds; never present a synthetic 100% as field reliability.

### Superiority gate

CRF can claim added value only if B5 improves a pre-registered, decision-relevant endpoint against the strongest applicable comparator—such as fewer false-positive qualified-service claims, higher exact evidence reconstructability, faster targeted requalification, improved offline continuity or lower review burden—without worsening hard safety/evidence/governance constraints. Keep incumbents' wins and ties. It is not a claim to outperform WHO device specifications, refrigeration physics, temperature-monitoring devices or competent local clinical programme procedures.
