# Health cold-chain service adapter T0 v0.1

This T0 slice is a synthetic-only composition pointer contract. It deliberately does not carry raw temperature samples, calibration content, appliance thermal models, product stock, thresholds or physical service outputs. Those records remain with their existing owners.

## Ownership firewall

- Symtropy #8298 owns the service-adapter boundary and cold-chain application challenge corpus.
- Mycelix #6034 / draft PR #6040 owns the building instrument passport: instrument identity, capability, calibration, installation and sample identity/lineage.
- Mycelix #7126 owns the proposed cold-chain-specific measurand/channel taxonomy. Passport v0.1's generic air_temperature channel is not silently reused as a vaccine storage-zone or product temperature.
- Mycelix #6054 owns stream identity, sequence, clock/boot epochs, ordering, gaps and replay.
- Mycelix #6065 owns actual sample-bound environmental/influence condition applicability.
- Mycelix #6048 owns uncertainty computation, correlations and purpose-fit.
- Mycelix #6042 / #6219 own dependency invalidation and targeted requalification.
- Symtropy #3418 owns electrical/critical-load evidence. #3894 owns service consequence propagation, not refrigeration physics.
- WHO IMD-PQS E003 and E006 remain external product/specification references. They do not establish an installed unit, commissioned map, current logger trace or actual product exposure.

No second sensor registry, sample store, timebase, uncertainty engine, invalidation graph, refrigerator model, power model or clinical authority is created.

## Why the measurand boundary matters

Three distinct quantities must not be collapsed:
1. Storage-zone air temperature: a sample at an explicitly mapped position in the vaccine-storage compartment.
2. Product-simulant temperature: a sample from an inert thermal surrogate with an exact specification and test configuration, suitable only for unoccupied testing.
3. Actual vaccine/product temperature: a different claim with clinical and programme implications that this adapter does not measure or adjudicate.

Appliance ambient temperature is a fourth quantity, not equivalent to room or outdoor temperature. A generic air-temperature channel does not become any of these by changing its label. The dedicated taxonomy request is Mycelix #7126.

## T0 claim behaviour

The base fixture must validate structurally and return NOT_ASSESSABLE_T0_SYNTHETIC_ONLY with NO_CREDIT_NOT_ASSESSABLE. It carries no owner receipts or contract revisions, no product listing or installed monitoring-device record, no commissioning or mapping, no thermal thresholds/holdover, no admitted cold-chain measurand, no sample stream/calibration/condition/uncertainty/invalidation receipt, and no physical/device/clinical/stock authority.

The output is not a statement that a real refrigerator has failed. It means the adapter has no admissible physical evidence with which to make a service claim.

## WHO PQS product and monitoring ecosystem

- WHO IMD-PQS E003 distinguishes compression, ice-lined, absorption and solar-direct-drive equipment and their differing operating/holdover envelopes. The category page warns against domestic refrigerators for vaccine storage and links product-specific standards and verification protocols. WHO's holdover definition is product-specific: time during which all points in the vaccine compartment remain between +2 °C and +8 °C at the maximum rated ambient after the energy source is disconnected. Do not turn this into a universal threshold or holdover constant. https://extranet.who.int/prequal/immunization-devices/e003-refrigerators-and-freezers
- WHO IMD-PQS E006 distinguishes indicators/loggers from equipment-monitoring systems. Level 1 is a logger with power/data connection to the M2M interface; Level 2 adds local communication; Level 3 adds remote communication. The category page states vaccine refrigeration appliances require Level 1 minimum functionality and references DL01, EM01 and DS01 data/verification specifications. Remote communication is an additional function, not a prerequisite for the base logger/data interface. https://extranet.who.int/prequal/immunization-devices/e006-temperature-monitoring-devices

### Current product-record comparators (20 December 2026)

- **E003-168, Vestfrost VLS 086A RF AC:** WHO record accepted 26 May 2026 and prequalified through 31 May 2027. It is a combined ice-lined refrigerator/water-pack freezer, AC compression, with Grade A freeze protection. Its catalogue holdover entry is 130 h 17 min and appliance testing is recorded at 43 °C. The listing says an EMS Level 2/3 option may be supplied; it does not establish that every delivered configuration includes it. This is specific to this product/configuration and test protocol, not a generic ice-lined refrigerator constant. https://extranet.who.int/prequal/immunization-devices/e003-168
- **E006-091, Nexleaf CTX:** WHO record accepted 14 April 2023 and prequalified through 31 May 2027. It specifies a minimum one-minute logging interval and ±0.50 °C accuracy. It is not proof that a site has this logger installed, that the sensor position is appropriate, that calibration is applicable or that the site record is complete. https://extranet.who.int/prequal/immunization-devices/e006-091

These records make a useful matched reference pair: appliance holdover/temperature-mapping conditions and logger interval/accuracy are separate claims that must be joined through exact installed configuration, placement, timebase, calibration, coverage and uncertainty. Neither catalogue listing alone establishes a facility's current cold-chain service.

## Matched baseline ladder

| Arm | Input | Legitimate claim | Limitation |
|---|---|---|---|
| B0 | Static asset inventory/nameplate | Declared equipment presence | No commissioning, logger coverage or delivered thermal service |
| B1 | Generic power heuristic | Electrical event state | Cannot infer thermal state or holdover |
| B2 | Exact WHO product record | Product-specific specification/prequalification context | Not an installed-unit record or current exposure |
| B3 | Approved manual local process | Programme-defined evidence review | Human time, gaps and reproducibility need measuring |
| B4 | Instrumented local monitoring plus Mycelix records | Time-bounded observation for a declared location/purpose | Coverage, calibration, conditions, timebase and uncertainty still matter |
| B5 | Evidence-bound CRF composition | Reproducible, scoped, change-aware service disposition | T0 has no positive physical claim; must earn value in matched testing |

The differentiator to test is not a better refrigerator or a new remote-monitoring product. It is whether composition preserves exact appliance/use context, catches incomplete or stale evidence, avoids false status promotion, and invalidates only claims affected by change.

## Proposed qualification gates (targets, not achieved)

- T0: 100% schema/known-answer agreement; zero positive service claims from a synthetic-only profile; zero generic air-temperature substitution; zero generic temperature/holdover assumptions; zero stock, physical or device authority.
- T1: 100% preservation of exact instrument/channel/calibration/installation/sample IDs and digests; correct timebase/sequence, condition, uncertainty and invalidation owner references; zero positive claims while the cold-chain measurand remains PROPOSED_NOT_ADMITTED.
- T2: under separate qualified approvals, use an unoccupied test arrangement with inert thermal surrogate loads; compare the appliance-specific thermal trajectory to independent reference measurements under identical initial conditions and event traces. Report mapping gradients, logger coverage/gaps, timebase behaviour, holdover/thermal-recovery error and uncertainty, excursions, freeze exposure, alarm performance, repeated unit/ambient variability, repair/requalification time and energy/monitoring burden.

T2 does not use real vaccines or patient products as experimental loads. Operational T3/T4 requires separate immunization-programme, clinical, statutory, privacy and site governance.

## Claim ceiling

Passing T0 proves only schema/owner-reference/claim-ceiling behaviour for synthetic fixtures. It does not prove cold-chain safety, actual holdover, appliance compliance, installed logger accuracy, vaccine viability, clinical suitability, field performance or SOTA superiority.

## Statistical comparison rules

- Freeze exact appliance/use profile, configuration, loading arrangement, commissioning/map revision, logger/sensor firmware, event-trace digest, ambient condition, initial thermal state and reference-instrument bundle before comparing arms.
- Use randomized/blocked paired trials; compare the same physical disturbance and initial state, not independent convenience samples.
- Hold out entire appliance units/lots, ambient bands, load configurations, logger revisions and disturbance sequences; do not split adjacent readings from the same thermal episode across train/test.
- Keep hidden independent temperature reference records out of candidate inputs. Separate measured ground truth from modelled trajectories and catalogue claims.
- Report false-positive qualified-service claims as a hard failure; also report missed/late detection, abstention and false alarms separately.
- Report both record-level and event-level measures. Sample-level precision/recall can hide missed event onset, prolonged excursions or repeated alarms.
- Include common-cause and network-partition controls: appliance power, integrated logger, external logger, sensor, gateway, local network, remote cloud, clock source and maintenance actor.
- Report paired effect size and confidence interval, with unit/lot/chamber clustering where relevant. Pre-register primary endpoints and retain incomplete, invalid, abstained and failed episodes.
- A finite zero-failure test set does not prove universal safety or field reliability; publish denominator and an appropriate confidence bound.

## T1/T2 primary metric shortlist

| Layer | Primary endpoint | Required companion measures |
|---|---|---|
| Evidence semantics | False-positive qualified-service claims | True/false reject, abstention, evidence-state confusion matrix |
| Metrology stream | Exact sample/sequence coverage | Longest gap, clock/boot reset, duplicate/conflicting packet, timebase uncertainty |
| Thermal service | Time-to-first exact envelope breach | Above/below/freeze duration, maximum deviation, worst mapped point, stable recovery |
| Prediction | Appliance-specific holdover/thermal trajectory error | Median/P95/worst error, uncertainty coverage, ambient/load validity |
| Monitoring | Event-level critical excursion detection | Onset delay, missed event, false alarm per 100 appliance-days, alarm persistence |
| Change management | Affected descendant invalidation recall | Unrelated-branch invalidation, requalification time, exact replay |
| Local resilience | Time to usable local record with remote path absent | Stale-state exposure, local data retention, post-partition sync/reconciliation |
| Whole-life burden | Cost and staff time per 1,000 monitored appliance-hours | Installation, calibration, battery, communications, maintenance, downtime |

Physical acceptance thresholds and temperature envelopes are supplied by the exact competent programme/product owner and qualified method; this adapter does not choose a universal threshold.
