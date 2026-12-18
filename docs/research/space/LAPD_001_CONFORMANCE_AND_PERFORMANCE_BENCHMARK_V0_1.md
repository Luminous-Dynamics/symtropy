# LAPD-001 — Conformance and Performance Benchmark Protocol v0.1

**Status:** proposed benchmark protocol; targets below are engineering objectives, not measured results or external industry averages.  
**Parent:** #8235 · **Evidence adapter:** #8238 · **Draft PR:** #8236  
**Claim ceiling:** synthetic conformance only until independent physical evidence exists.

## 1. Benchmark thesis

Do not benchmark an evidence system by the number of fields, dashboards, hashes, or digital-twin objects it stores. Benchmark whether it makes a correct, bounded engineering claim faster and with less evidence loss than the current workflow.

The unit of value is a **valid, accepted observation with known limitations**, not a raw sample, sensor-channel count, model output, or green status icon.

## 2. What is being compared

Run the same frozen case packages through:

1. **Baseline workflow:** the existing project process using its actual spreadsheets, reports, repositories, issue records and manual reviewer handoffs. Record time spent and evidence lost; do not caricature the baseline.
2. **LAPD evidence profile:** the proposed schema, existing AERO-WEFT timing owner, existing orbital-assurance invalidation owner, manufacturing record references, and independent replay.
3. **Commercial/standards interoperability:** exchange selected records with applicable PLM/QMS/MES/measurement systems and standards-oriented formats where supported. ISO 23247 is a digital-twin framework, not a directly comparable product benchmark.
4. **Flight-software ecosystem comparison:** NASA cFS, JPL F Prime and NOS3 are adjacent references for flight software, component frameworks and software/HIL simulation. They are not substitutes for payload metrology, calibration or evidence admission.

Record product/version, configuration, integration effort, data rights, export format, semantic mappings, reviewer skill and all excluded functions for every comparator.

## 3. Mandatory metric families

| Family | Metric | Definition | Initial target / gate |
|---|---|---|---|
| Admission correctness | Hard-negative false acceptance | Invalid/unauthorized/stale/incomplete fixtures admitted for a prohibited claim | **0** on all frozen critical negatives; expand to at least 3,000 independent hard-negative trials before any probabilistic claim |
| Positive correctness | Positive-control acceptance | Valid fixtures accepted at their declared claim ceiling | **100%** of frozen positive controls |
| Uncertainty discipline | Unknown-to-pass promotion | Any missing, unbounded, out-of-domain or unverified field silently promoted to PASS | **0** |
| Evidence completeness | Sample disposition coverage | Acquired samples either accepted or explicitly dispositioned | **100%** |
| Configuration identity | Exact-configuration mismatch detection | Wrong article/BOM/firmware/configuration cases correctly rejected or marked stale | **100%** on frozen controls |
| Calibration | Applicability and interval enforcement | Correct channel, measurand, unit, range and whole-acquisition validity | **100%** on frozen controls |
| Replay | Deterministic replay | Same frozen inputs and implementation version reproduce identical canonical outputs | **100% byte-identical canonical output** for deterministic fields |
| Change impact | Invalidation recall | Required dependent claims/tests invalidated after a changed upstream artifact | **100%**; no missed dependent claim |
| Change impact | Invalidation precision | Unaffected claims retained after a scoped change | Reported, optimized after recall gate; do not weaken recall |
| Model assurance | Held-out integrity | Prediction/input digest frozen before hold-out disclosure | **100%**; any post-hoc change invalidates the comparison |
| Independence | Blind reviewer agreement | Independent reviewer obtains same disposition and claim ceiling from the frozen evidence package | Target ≥ 95% exact agreement; all disagreements adjudicated and retained |
| Workflow efficiency | Evidence-closeout time | Wall-clock person-hours from test completion to independently replayable claim packet | Baseline first; target ≥ 30% reduction without lower correctness |
| Experiment economy | Cost per accepted observation | Total measurement, calibration, processing, storage and review cost divided by accepted observations | Report by mission/use case; optimize only after acceptance gates pass |

A zero-failure result is not proof of zero risk. With zero false acceptances in 3,000 independent representative hard-negative trials, the approximate one-sided 95% upper bound is 0.1% (rule-of-three approximation). State the corpus composition and independence assumptions.

## 4. Scale/performance characterization

Do not invent a latency target before choosing the sensor, data format, compute platform and operational cadence. Establish a measured baseline at 10³, 10⁵ and 10⁶ observations, then report:

- validation throughput (observations/s), p50/p95/p99 latency and peak resident memory;
- raw-byte hashing throughput separately from metadata validation;
- cold-start and warm-start replay;
- full replay versus incremental replay after a scoped source change;
- worst-case graph fan-out and dependency invalidation cost;
- storage overhead for immutable raw data, derived products, event history and signatures;
- resource use on the actual engineering unit and a documented reference workstation.

The performance gate is **no semantic degradation under load**: compare dispositions and canonical outputs against the small frozen corpus. Performance optimizations must not remove checks, truncate evidence, silently sample records, or weaken unknown-state handling.

## 5. Measurement and instrument benchmarks

After instrument down-select, preregister instrument-specific numerical requirements and reference methods for:

- bias, repeatability, reproducibility, linearity, hysteresis, resolution, noise and dynamic range;
- temperature sensitivity, warm-up, drift, aging and recalibration interval;
- calibration range, traceability chain and uncertainty budget;
- saturation, censoring, missingness, outliers and packet loss;
- time alignment and coordinate-frame registration;
- power, mass, volume, thermal load, data rate and duty cycle.

Use independent reference instruments or artifacts. Publish raw readings, environment, fixture configuration, calibration certificates, transformations, uncertainty propagation, exclusions and residuals. A manufacturer datasheet is a prior claim, not a LAPD test result. Do not prescribe vibration, shock, thermal-vacuum, radiation or EMC levels until the mission and applicable test standard are selected.

For uncertainty, evaluate empirical coverage of predeclared intervals against the reference measurement, stratified by operating range and environment. Preserve covariance where dependencies exist. Do not treat repeated samples from one setup as independent replications.

## 6. Model-to-test benchmark

1. Freeze model, parameters, inputs, validity domain and prediction digest before revealing held-out observations.
2. Split by independent article/run/environment, not random adjacent samples from one run.
3. Report bias, residual distribution, normalized residuals, prediction-interval coverage, calibration drift and out-of-domain detection.
4. Compare model predictions with measured data and an independently defined reference.
5. Publish every exclusion and every failed regime. No post-hoc tuning on the blind set; later tuning creates a new model version and a new hold-out.

## 7. Paradigm shifts to test—not slogans

- **Proof-carrying observations:** every promoted observation includes machine-checkable links to article, configuration, calibration, units, frame, time, raw bytes, transformations, uncertainty and authority.
- **Uncertainty as a graph:** preserve shared reference, common-clock, calibration and model covariance; do not flatten correlated uncertainty into a single scalar.
- **Claim-scoped evidence:** a record can be valid for a modality-specific statement and invalid for a fusion, environmental or flight claim.
- **Composition, not duplication:** LAPD consumes the AERO-WEFT `TemporalAssessment` output, binds its policy digest and input-evidence references, and preserves its disposition/gaps. It does not deserialize a second clock policy or implement another temporal evaluator. `BoundedFusionTimeEligible`, `PerCycleAssociationOnly`, `ModalitySpecificOnly` and `Indeterminate` map to explicit LAPD claim ceilings.
- **Mutation-first assurance:** pair every hard negative with a positive control that differs in one meaningful condition; test both rejection and legitimate abstention.
- **Change-minimal requalification:** invalidate every dependent claim that must be retested, and retain unaffected evidence. Optimize retest cost only after zero missed dependencies.
- **Experiment value-of-information:** propose the next measurement by expected reduction in decision-relevant uncertainty per unit cost/time; an authorized human approves physical execution.
- **Service-level engineering:** optimize cost, energy and mass per accepted mission observation rather than nominal sensor specifications.

## 8. Industry and SOTA comparison

- NASA's 2026 Small Spacecraft State-of-the-Art survey is a current subsystem and integration landscape, but not an instrument-level performance leaderboard. Its public-literature cutoff is April 2026; its scope must be checked before claiming a gap or superiority.
- ECSS-E-ST-10-03C Rev.1 remains a substantive ground-test reference for space-segment elements/equipment, including small instruments when customer/supplier agree the applicability. LAPD must tailor and map requirements; this protocol does not establish ECSS compliance.
- ISO 23247-5:2026 and ISO 23247-6:2026 provide digital-thread and digital-twin-composition frameworks for manufacturing. LAPD should demonstrate semantic interoperability and federated ownership, not claim the framework is a rival implementation.
- AIA/EY's 3 June 2026 survey of 57 A&D leaders reports 75% implementing digital thread in some form, 56% still in pilot/limited deployment, and 14% enterprise-wide; 29% report enterprise data standardized, governed and accessible. This is adoption context, not a technical accuracy or performance benchmark.
- NASA cFS, JPL F Prime and NOS3 are strong adjacent ecosystems for flight software and simulation/HIL. Reuse or integrate where appropriate; do not claim to outperform them on unrelated capabilities.

The defensible opportunity is narrower and testable: a payload-observation assurance profile that joins metrology, raw-data accounting, configuration identity, uncertainty, temporal semantics, model validity and dependency-scoped retest while preserving federated authorities. No public evidence located in this pass establishes that an existing commercial platform provides this exact end-to-end contract; equally, the research does not establish that no such platform exists.

## 9. Exit gates

- **G0 — Corpus integrity:** schema-valid fixtures, explicit claim ceilings, independent review of expected dispositions.
- **G1 — Adapter correctness:** all positive controls accepted, all critical negatives denied the prohibited claim, malformed input fails closed.
- **G2 — Replay:** canonical deterministic replay, source artifacts retained, no unresolved digest discrepancy.
- **G3 — Change impact:** all affected evidence invalidated and unaffected evidence retained for controlled mutations.
- **G4 — Bench characterization:** measured load/performance and resource envelope, with no disposition drift.
- **G5 — Physical correlation:** reference-backed measurement study on a selected engineering unit; uncertainty budget and blind replay independently reviewed.
- **G6 — Environmental testing:** only mission-derived levels, applicable standard tailoring, pre/post calibration and anomaly closure.
- **G7 — Flight opportunity readiness:** separate mission, safety, regulatory, interface, launch-provider and customer acceptance reviews. Not in scope of the current synthetic corpus.

## 10. Current execution boundaries

The companion JSON corpus is synthetic and unexecuted. Digest strings are schema sentinels, not source-byte hashes. No sensor has been selected; no hardware, lab calibration, physical measurement, model-correlation test, performance test or qualification has been performed. No CI success is implied by a queued workflow. The protocol's targets are proposed acceptance criteria, not achieved results.
