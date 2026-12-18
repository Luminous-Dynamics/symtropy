# LAPD-001 — Payload Engineering Unit and Observation Assurance Benchmark v0.1

**Status:** research/design contract; no hardware selected, built, tested, or qualified.  
**Issue:** [#8235](https://github.com/Luminous-Dynamics/symtropy/issues/8235)  
**Branch:** `research/lapd-001-payload-engineering-unit-v0.1`  
**Claim ceiling:** ground engineering-unit demonstrator only. No flight-readiness, environmental-qualification, science-efficacy, launch-survival, regulatory, or certification claim.

**Execution owners:** [Instrument trade #8237](https://github.com/Luminous-Dynamics/symtropy/issues/8237) · [Payload evidence adapter #8238](https://github.com/Luminous-Dynamics/symtropy/issues/8238) · [Instrument trade scorecard](LAPD_001_INSTRUMENT_TRADE_TEMPLATE_V0_1.csv)

## 1. Why this work exists

The 2026 NASA Small Spacecraft State-of-the-Art survey is an unusually useful baseline for spacecraft buses, power, propulsion, avionics, communications, GNC, structures, thermal control, and launch/integration. Its public-literature cutoff is 1 April 2026, and it explicitly excludes instrumentation and science-payload advances. NASA also emphasizes that maturity is mission- and configuration-specific: a component's heritage does not automatically transfer to a new platform, interface, or environment.

That leaves a tractable opportunity: build a payload-level engineering and assurance benchmark that connects measurement performance to exact article configuration, calibration, uncertainty, data lineage, model validity, manufacturing history, and mission service acceptance. The opportunity is not to claim that an evidence graph makes an instrument better. It is to make the instrument's actual performance and limitations easier to establish, reproduce, compare, and maintain.

## 2. Strategic thesis

**Optimize accepted observations, not sensor-box specifications.**

The objective function for a payload family should be expressed in mission terms:

- accepted useful observations per unit time;
- accepted useful observations per watt-hour and per kilogram;
- cost per accepted observation over the service life;
- calibration stability and time between recalibration;
- data integrity and independent reproducibility;
- availability under declared environmental and fault conditions;
- time and cost to diagnose, repair, and requalify after a change.

These are not one weighted score. Measurement validity, configuration identity, calibration validity, data integrity, safety and authority are hard gates. Economic and performance objectives are evaluated only after the relevant hard gates pass.

## 3. Scope and candidate instrument trade

LAPD-001 is a ground-testable payload engineering unit, not a complete spacecraft.

Candidate classes:

| Candidate | Strength | Principal risk / cost driver | Ground demonstrability |
|---|---|---|---|
| Environmental / atmospheric sensor package | Accessible measurands, modest integration, useful calibration exercises | Sensor cross-sensitivity, drift, environmental dependence, limited mission differentiation | High |
| Passive optical / Earth-observation instrument | Strong end-to-end image/observation product, calibration and spatial lineage | Optics, pointing, radiometric calibration, data volume, contamination and thermal stability | High with controlled optical target |
| Optical metrology / calibration payload | Precise reference measurements, strong traceability story, useful for later inspection/servicing | Alignment, reference artifact quality, uncertainty budget and thermal-mechanical stability | High in a metrology lab |

Do not select by aesthetic appeal or a nominal sensor datasheet. The down-select should score mission usefulness, measurand clarity, access to traceable reference standards, independent testability, hardware cost, supply availability, integration complexity, environmental sensitivity, data volume, calibration burden, and future customer/hosted-payload fit. Publish the scorecard, raw sources, weights, uncertainty and sensitivity to weights. If the ranking changes under reasonable weights, record a non-dominated shortlist rather than pretending the trade has a unique winner.

No orbit, launch provider, radio-frequency allocation, payload-host interface, or flight acceptance envelope is assumed before the mission trade and partner engagement.

## 4. Paradigm shifts to operationalize

1. **Instrument → service.** Measure accepted mission observations and service availability, not only component specifications.
2. **Nominal values → uncertainty distributions and bounded unknowns.** Keep bias, repeatability, calibration uncertainty, environmental sensitivity, model discrepancy and unknown/out-of-domain conditions separate.
3. **Test after design → qualification-aware design.** Design in access for calibration, inspection, isolation, replacement, connector checks and post-maintenance verification.
4. **Digital twin → evidence-synchronized model.** A model is useful only with exact configuration, context of use, validity domain, calibration, uncertainty and independent correlation.
5. **One lifecycle database → federated evidence contracts.** PLM, QMS, test systems, instrument owners and calibration labs remain authoritative for their records; exchange typed, authenticated, scoped references.
6. **Batch test reports → event-sourced observation lineage.** Preserve raw observations and all transformations, corrections, exclusions and reprocessing as separately identified events.
7. **AI as operator → AI as experiment proposer.** Symthaea can rank information-gathering actions by expected decision value and cost. A human authority approves physical work; the system cannot promote its own recommendation to a pass.
8. **Single TRL label → mission-specific evidence maturity.** Track what was demonstrated, on which article, under which environment, for which requirement, with which uncertainty and excluded conditions.

## 4.1 Existing implementation inventory — reuse before extending

A public-repository inventory identified these existing implementation owners:

- `tools/aeroweift-sensor-time-evidence/src/lib.rs`: bounded sensor capture-time evidence. It distinguishes independent hardware-bounded timing, shared-clock-bounded timing, software-cycle association and order-only/unknown timing. It explicitly does not treat acquisition-cycle IDs or file sequence as timestamps. LAPD should consume its timing semantics rather than fork a second clock-alignment engine.
- `tools/orbital-assurance-bundle-bench/src/invalidation.rs`: dependency-scoped invalidation for changed source artifacts, changed scope and dependency-version mismatches. LAPD should extend the dependency graph with payload-specific nodes rather than implement a second invalidation engine.
- `tools/orbital-interface-conformance-bench` and the robust compatibility work under #6372: direction-aware compatibility, uncertainty margins, exact configuration/effectivity binding, frozen synthetic corpora and explicit abstention. Reuse its benchmark discipline; do not mistake interface compatibility for sensor measurement qualification.
- `mycelix-manufacturing/crates/manufacturing_common`: current source of manufacturing work orders, BOMs, routing, machines and MRP/scheduling records. It does not, by itself, establish calibrated observations or prove that planned work was physically performed.

This inventory is based on public source files fetched during this research pass. It is not a compilation, test, security or qualification result. Before adding Rust types, inspect the complete owning crates, schemas and dependency direction at the target commit.

## 5. Proposed system composition

This is an integration profile over existing Luminous owners, not a new monolithic aerospace stack.

| Owner | LAPD-001 responsibility | Explicit non-authority |
|---|---|---|
| Symtropy | Dimensional analysis, thermal/mechanical/optical models, test prediction, uncertainty propagation, model-to-test residuals, deterministic simulation | Does not turn simulation into physical qualification |
| Symthaea | Requirement decomposition support, experiment design, anomaly triage, next-measurement recommendations, uncertainty-aware planning | Cannot self-authorize tests, changes, release or claim promotion |
| Mycelix | Identity, source-owner receipts, provenance, scoped authorization, revocation and cross-organization evidence composition | Consensus/provenance does not prove physical truth |
| Sol-Atlas | Spatial reference, coordinate-frame and geospatial source lineage when the payload requires it | Does not establish sensor calibration or mission truth |
| Existing platform / software owners | Reuse flight-software frameworks and testbeds such as cFS, F Prime and NOS3 where a later mission needs them | No new flight-software framework in LAPD-001 |
| Independent reviewer | Adjudicates claim specification, evidence admissibility, benchmark oracles and physical test report | Must not share the same failure domain as the implementation being evaluated |

### 5.1 Canonical evidence chain

`MissionQuestion → Measurand → Requirement → InstrumentConfiguration → CalibrationEvent → AcquisitionEvent → RawObservation → ProcessingRun → DerivedObservation → UncertaintyStatement → IndependentVerification → BoundedClaim`

Every node has a stable identity and immutable revision/digest. Every edge records the relation type and scope. Do not flatten the graph into a list of files.

A physical observation must bind, at minimum:

- payload article ID and serial number;
- BOM and as-built configuration revision;
- sensor, channel, firmware and FPGA/software identities where applicable;
- procedure and test-plan revisions;
- instrument and reference-standard identities;
- calibration evidence and validity interval at acquisition time;
- acquisition time, time scale, clock source and synchronization uncertainty;
- coordinate frame, datum, units and transformations where relevant;
- environment and conditioning state;
- raw byte artifact, digest, byte length and source identity;
- operator/acquisition system and authority context;
- quality flags, missingness, censoring, saturation, exclusions and deviations;
- processing code/toolchain/configuration and derived artifact identities;
- uncertainty budget, covariance/dependence assumptions and coverage semantics.

A digest establishes byte identity, not source authenticity, calibration validity, measurement accuracy, or authority.

## 6. Benchmark protocol

### 6.1 Preregistration and custody

Before confirmatory measurement:
1. Freeze the mission profile, measurands, requirements and acceptance criteria.
2. Freeze the article identity, configuration and instrument channels.
3. Freeze the calibration procedure, reference artifacts, uncertainty method and environmental conditions.
4. Freeze model predictions and analysis code before revealing held-out observations.
5. Freeze corpus manifests, rights, source digests, software/toolchain identities, random seeds and expected dispositions.
6. Place confirmatory data under independent custody where feasible.
7. Publish all exclusions and missing/failed observations.

Do not tune thresholds on the held-out corpus. Mutations generated from one root case are not independent statistical episodes.

### 6.2 Benchmark families

| Family | Core question | Primary metrics |
|---|---|---|
| PAY-MEAS | Does the instrument measure the declared quantity? | Bias, repeatability, reproducibility, linearity, hysteresis, noise, SNR, dynamic range, resolution, detection limit, response, drift, cross-sensitivity, saturation |
| PAY-UNC | Are uncertainty statements calibrated and complete? | Component budget, covariance, expanded uncertainty, empirical coverage, subgroup coverage, tail misses, abstention |
| PAY-CAL | Was the correct calibration applicable at acquisition? | Traceability completeness, validity-window correctness, channel match, calibration drift, recalibration burden |
| PAY-DATA | Can every reported observation be independently reconstructed? | Raw-byte completeness, packet loss, duplicate/reorder detection, time/frame/unit correctness, provenance closure, deterministic replay |
| PAY-ENV | Does the article retain required function under selected environments? | Pre/post-test calibration shift, functional interruptions, drift, structural/thermal/electrical response, fault recovery |
| PAY-MODEL | Do models predict within their declared domain? | Residuals, prediction-interval coverage, bias by regime, sensitivity, domain detection, false confidence |
| PAY-MFG | Does the as-built article match the intended design and process? | Genealogy completeness, nonconformance closure, inspection yield, rework, repeatability across builds |
| PAY-OPS | Can the payload deliver useful service? | Accepted observations/time, uptime, energy/observation, data latency, cost/observation, maintenance interval |
| PAY-ASSURE | Can invalid evidence be rejected? | False acceptance, false rejection, missing-obligation recall, mutation detection, independent replay agreement |

### 6.3 Comparison arms

Run matched tasks with identical source packets and acceptance criteria:

A. Manual engineering and QA review.  
B. Existing PLM/QMS/test-data workflow where the partner permits inspection.  
C. File/digest-only digital thread.  
D. Typed, configuration-bound evidence graph with independent verifier.  
E. Evidence graph plus uncertainty-aware experiment planning.

The comparison must include reviewer time, setup/integration effort, source-system privileges, data rights and total compute/hardware cost. Do not ask a PLM product to act as a calibration laboratory or a simulation tool to act as an independent physical oracle. Compare only the function each arm actually claims to perform.

### 6.4 Hard gates and initial targets

These are proposed software/evidence targets for the bounded challenge set, not achieved results, vendor guarantees or regulatory limits:

- 100% of safety/mission-critical requirements have a declared verification method and acceptance criterion before test.
- 100% of accepted observations bind the exact article, channel, configuration, procedure and acquisition-time calibration.
- Zero false acceptance of the frozen wrong-article, wrong-calibration, wrong-unit/frame, corrupted-data and skipped-test controls.
- 100% of raw records are accounted for as accepted, rejected, missing, censored, saturated or otherwise explicitly dispositioned.
- 100% of derived products are replayable from declared parents, processing revision and configuration, or explicitly marked non-reproducible with a reason.
- Every model result declares context of use, assumptions, validation evidence, uncertainty, domain and excluded regimes.
- No queued, skipped, simulated or incomplete test is promoted to physical pass.
- No unresolved safety-critical nonconformance is silently carried into a higher claim tier.

Instrument-specific numerical limits (e.g. bias, SNR, pointing, drift, thermal range, vibration level) are set only after the instrument and intended service are selected.

## 7. Adversarial challenge set

At minimum, include one independently adjudicated case for each mutation:

1. calibration expired before acquisition;
2. calibration expires during a long acquisition;
3. calibration certificate exists but issuer/chain is unverified;
4. calibration is valid but belongs to another channel;
5. article serial number differs from test record;
6. BOM changed but configuration digest did not;
7. firmware changed after test;
8. raw bytes are corrupted but metadata digest is copied;
9. one packet/page is omitted while cursor claims completion;
10. duplicate sample is counted twice;
11. frames are reordered;
12. acquisition clock has a known offset or unbounded uncertainty;
13. unit conversion is wrong;
14. coordinate frame/datum is wrong;
15. saturated values are silently dropped;
16. censored values are treated as ordinary missingness;
17. covariance is replaced by independent-error assumption;
18. prediction is revised after held-out result is visible;
19. model is used outside its validated environmental domain;
20. test was skipped but marked PASS;
21. test ran on the wrong physical article;
22. anomaly remains open at claim promotion;
23. source authority was revoked before the selected historical cutoff;
24. evidence is replayed against another article revision.

Expected outcomes are PASS, FAIL, UNKNOWN, INCOMPLETE, NOT_APPLICABLE or REJECTED as appropriate. Missing information never defaults to PASS.

## 8. Physical test ladder

1. **Metrology readiness:** reference artifacts, instrument identity, traceability, calibration validity and uncertainty budget reviewed.
2. **Bench characterization:** baseline response, repeatability, noise, linearity, hysteresis, dynamic range and drift.
3. **Integrated payload test:** mechanical/electrical/thermal/data/timing interfaces exercised together.
4. **Fault injection:** sensor disconnect, stuck/biased channel, clock error, corrupted packet, storage exhaustion, power transient and invalid command. Use safe, non-hazardous test conditions.
5. **Environmental screening:** only the test levels justified by the selected instrument, host interface and applicable standard. Record fixture, sensor, control and article configuration.
6. **Post-environment recalibration:** quantify permanent and recoverable changes against the pre-test baseline.
7. **Independent replay:** a separate reviewer reconstructs selected observations and all claim inputs from raw evidence.
8. **Requalification after change:** identify which claims and tests are invalidated by a changed sensor, firmware, calibration, material, process, model or interface.

No generic vibration, shock, thermal-vacuum, radiation or EMC test level is prescribed here. Those require a mission-specific environment and applicable standard selection.

## 9. Interoperability and industry baseline

- **NASA 2026 Small Spacecraft State of the Art:** use for bus/subsystem and integration landscape; do not treat it as an instrument benchmark because its survey explicitly excludes payload/instrument advances.
- **NASA cFS / JPL F Prime / NOS3:** reuse and compare as flight-software and software-only testbed ecosystems where appropriate. Their existence is a reason not to create a new flight-software framework.
- **AP242 / QIF:** use for product-definition and inspection/metrology exchange; test semantic preservation, not just file existence or digest equality.
- **PLM / ALM / QMS / MES:** integrate with source-of-record systems; do not replace them. Measure semantic loss, change-impact completeness, integration burden and authority preservation.
- **ISO 23247-5:2026 and ISO 23247-6:2026:** use the manufacturing digital-thread and digital-twin composition framework as an interoperability baseline. Part 5 covers lifecycle thread connectivity; Part 6 covers integrated, unified and federated twin composition. LAPD-001 should interoperate with those patterns, not claim to replace them.
- **QIF / ISO 23952:2020:** use for quality and metrology information exchange where the selected profile fits. Validate semantic identity, units, measurement status, uncertainty and specimen/configuration joins; XML schema validity or digest equality alone is not semantic correctness.
- **ECSS-E-ST-10-03C Rev.1 (2022):** use as a tailored reference for ground testing of space-segment elements/equipment, including test programme, retest, environmental, functional/performance, qualification/acceptance/protoflight documentation and measurement uncertainty. The standard notes that requirements must be derived from product requirements, verification plan and verification control document; it also notes that a small instrument may be treated as space-segment equipment by customer/supplier agreement. This document is not a blanket declaration of compliance.
- **Hosted payload / rideshare providers:** use actual payload acceptance envelopes and service terms once a candidate provider is selected. Treat advertised capability as a source claim until verified against the exact mission configuration.

NASA's public TRL guidance is contextual: maturity depends on the mission, configuration, interfaces and environment. A successful test in one configuration does not automatically transfer to another. LAPD-001 therefore reports evidence maturity per requirement and configuration rather than assigning a global flight-readiness label.

## 10. First executable work packages

| ID | Work package | First artifact | Exit condition |
|---|---|---|---|
| LAPD-WP01 | Candidate instrument trade | Reproducible trade table and source register | Down-select or justified shortlist |
| LAPD-WP02 | Measurement contract | Measurand/requirement/acceptance matrix | Every critical requirement testable |
| LAPD-WP03 | Evidence schema | Rust types + versioned serialization contract | Invalid states rejected; deterministic round trip |
| LAPD-WP04 | Calibration/uncertainty | Calibration event and uncertainty budget | Acquisition-time/channel binding demonstrated |
| LAPD-WP05 | Data recorder/replay | Immutable raw record + deterministic derivation | Independent replay of frozen fixtures |
| LAPD-WP06 | Model correlation | Preregistered predictions and residual report | Held-out correlation and validity boundaries |
| LAPD-WP07 | Hardware architecture | ICD, BOM, power/thermal/data budgets | Design review with interface closure |
| LAPD-WP08 | Manufacturing genealogy | As-built and inspection packet | Unit-level traceability demonstrated |
| LAPD-WP09 | Fault/environment test | Safe test plan and fault-injection corpus | No silent PASS on invalid/unknown outcomes |
| LAPD-WP10 | Independent assurance | Blind challenge and reviewer report | Exact evidence replay and claim-ceiling check |

The first Rust implementation should be a small, domain-neutral evidence contract in the existing Symtropy or Mycelix owner selected after code inventory. Avoid a new crate until the current workspace owners and dependency direction are inspected. Use typed IDs, explicit units/time/frame metadata, immutable revision/digest references, typed dispositions and separate authority claims. Do not create an all-in-one mutable “payload status” boolean.

## 11. Stop conditions

Stop claim promotion if any of the following occurs:
- physical article or configuration identity is ambiguous;
- calibration is missing, expired, wrong-channel or unauthenticated;
- required units, frames, time basis or uncertainty are absent;
- raw data are incomplete or integrity is unresolved;
- model validity does not cover the tested condition;
- a critical anomaly remains unresolved;
- independent reviewer or authority is not available where required;
- evidence is queued, skipped, simulated or otherwise not the claimed test type.

## 12. References

- NASA, [2026 State-of-the-Art of Small Spacecraft Technology](https://www.nasa.gov/smallsat-institute/sst-soa/), especially [Introduction](https://www.nasa.gov/smallsat-institute/sst-soa/introduction/), [Avionics](https://www.nasa.gov/smallsat-institute/sst-soa/small-spacecraft-avionics/), [Platforms](https://www.nasa.gov/smallsat-institute/sst-soa/platforms/) and [In-Space Propulsion](https://www.nasa.gov/smallsat-institute/sst-soa/in-space_propulsion/).
- NASA, [Systems Modeling Handbook (NASA-HDBK-1009)](https://ntrs.nasa.gov/).
- ECSS, [ECSS-E-ST-10-03 — Testing](https://ecss.nl/).
- NASA, [cFS](https://github.com/nasa/cfs); JPL, [F Prime](https://github.com/nasa/fprime); NASA, [NOS3](https://github.com/nasa/nos3).
- ISO, [ISO 19683:2026 — Space systems: Design qualification and acceptance tests of small spacecraft and units](https://www.iso.org/standard/86540.html). Use only after confirming applicability to the selected article and tailoring its scope; it does not replace software, safety, debris-mitigation or mission-specific requirements.
- SAE, [AIR6276 — Use of Models and Tools for Aircraft Systems Development](https://saemobilus.sae.org/standards/air6276-use-models-tools-aircraft-systems-development-a-strategy-development-assurance-aspects-examples), issued 1 March 2026. Although aircraft-focused, its development-assurance treatment of model/tool errors is useful related work; it is not a space-system compliance standard.
- Aerospace Industries Association / EY, [Digital thread delivers value, so what's stopping scale?](https://www.aia-aerospace.org/news/new-report-by-aia-and-ey-us-identifies-clear-path-to-scale-digital-thread-technologies/) (3 June 2026). The survey of 57 A&D leaders reports broad pilots but limited enterprise-wide deployment and data readiness; use as an industry adoption signal, not as a technical benchmark or causal study.
- Symtropy: #8235, #3257, #3228, #7395, #7396, #7713, #7700, #7719, #7720, #7743, #7756, #7785, #7800, #7806, #7944, #7966, #7993, #8016, #6167 and #8188.

---

**Current status:** this document is a research contract only. No sensor was selected, no physical hardware was procured or built, no calibration was performed, no benchmark was run, and no qualification or flight claim is made.
