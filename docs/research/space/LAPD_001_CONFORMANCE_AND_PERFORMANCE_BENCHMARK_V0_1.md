# LAPD-001 — Conformance and Performance Benchmark Protocol v0.1

**Status:** proposed benchmark protocol; targets below are engineering objectives, not measured results or external industry averages.  
**Parent:** #8235 · **Evidence adapter:** #8238 · **Draft PR:** #8236  
**Claim ceiling:** synthetic conformance only until independent physical evidence exists.

## 1. Benchmark thesis

Do not benchmark an evidence system by the number of fields, dashboards, hashes, or digital-twin objects it stores. Benchmark whether it makes a correct, bounded engineering claim faster and with less evidence loss than the current workflow.

The unit of value is a **valid, accepted observation with known limitations**, not a raw sample, sensor-channel count, model output, or green status icon.

## 2. What is being compared

Run the same predeclared frozen case packages through:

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

A zero-failure result is not proof of zero risk. With zero false acceptances in 3,000 independent, identically distributed trials sampled from a declared representative negative-case population, the approximate one-sided 95% upper bound is 0.1% (rule-of-three approximation). The fixed 38-case regression corpus, combinatorial mutations and fuzz-generated variants are not automatically independent or representative; do not use them to claim a probabilistic false-acceptance rate. Report both (a) exact deterministic coverage by failure mode and (b) statistical confidence only when the sampling design justifies it.

## 3.1 Adversarial and metamorphic expansion

The 38-case v0.1 corpus is a smoke/regression seed, not the final robustness benchmark. Expand in distinct layers:

- **Invariant coverage:** at least one positive and one negative per critical rule; add boundary cases for calibration start/end inclusivity, range edges, uncertainty singularity, revoked-at-cutoff ordering, and article/configuration revision drift.
- **Combinatorial challenge:** target at least 3,000 *distinct constructed scenarios* across article/configuration, calibration, timing, frames, units, data completeness, censoring, covariance, model validity, anomaly, authority and replay families. Record mutation-family labels and root-cause classes. Do not mislabel these as 3,000 independent statistical trials.
- **Property-based testing:** generate malformed, missing, duplicated, reordered and cross-bound fields; assert no invalid input produces a stronger claim than its valid parent. Persist every discovered counterexample as a named frozen regression case.
- **Metamorphic tests:** (1) JSON object-key order must not change canonical decisions; (2) replaying identical bytes and versions must reproduce identical canonical output; (3) changing a calibration or configuration dependency must invalidate all dependent claims; (4) unrelated artifact changes must not invalidate independent claims; (5) weakening timing evidence must never preserve a stronger fusion claim; (6) changing article revision without updating replay identity must produce STALE.
- **Blind holdout:** reserve mutation families and article/configuration combinations not used during adapter development. Freeze their expected dispositions with an independent reviewer before the implementation sees them.

Every test case must carry an expected admission, maximum claim ceiling, failure family, source mutation and rationale. A test harness must fail on an unknown disposition or missing expected result; it must not auto-generate its own expected answer from the implementation under test.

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

### 8.1 What already exists — and what not to reinvent

The state of the art is distributed across standards, engineering platforms, metrology systems, and flight-software/test ecosystems. LAPD must interoperate with them, not claim that a generic digital thread, digital twin, or simulator is new.

| Domain | Mature reference / prior art | Existing capability | LAPD comparison objective |
|---|---|---|---|
| Digital thread and manufacturing interoperability | NIST GCR 24-050; STEP AP242, QIF, MTConnect; ISO 23247-5/-6:2026 | Standards-based links across design, planning, execution and quality, including spatial/temporal alignment; digital-twin composition frameworks | Preserve semantic meaning across systems and show that article/configuration/calibration/uncertainty/claim identity survives export, import and replay. Do not score "has a digital thread" as innovation. |
| Systems engineering and acquisition | NASA-HDBK-1004A (26 Oct 2026) | Acquisition guidance for data, models, interoperability, access and contractual considerations | Turn tailored acquisition/data requirements into machine-checkable payload-evidence contracts and explicit claim ceilings. The handbook is guidance, not a mandatory NASA standard by itself. |
| Payload test and verification | NASA-STD-7002B with Change 1 (active; not itself a NASA mandatory standard); ECSS-E-ST-10-03C Rev.1 | NASA-STD-7002 defines payload flight-hardware test programmes, environmental exposures, functional demonstrations, levels, factors, margins and durations. ECSS covers ground verification, retesting, qualification/acceptance/protoflight programmes and measurement uncertainty; it can be tailored, and a small instrument may be treated as space-segment equipment by customer/supplier agreement. | Map every LAPD physical test to an applicable and contractually imposed/tailored requirement, test condition, calibrated measurement chain, anomaly disposition and retained result. Neither document is a generic sensor-accuracy specification, and this protocol does not establish compliance. |
| Small-spacecraft technology baseline | NASA 2026 State-of-the-Art of Small Spacecraft Technology | Broad subsystem, bus, avionics, power, propulsion, communications, integration and hosted-service landscape; it explicitly excludes instrumentation and science-payload advances and uses mission-context TRL assessment | Use it for bus, interfaces, services and integration comparisons—not as an instrument/payload performance leaderboard. Instrument-level SOTA requires a separate literature/vendor/mission survey after measurand and mission selection. |
| Flight software and simulation | NASA cFS, JPL F Prime, NASA NOS3 | Modular command/telemetry, software architectures, simulated hardware, software/HIL verification and test workflows | Reuse or interoperate for command/telemetry and software/HIL. LAPD's distinct responsibility is traceable measurement, calibration, uncertainty, physical article and claim admission—not replacing flight software. |
| Calibration and metrology | ISO/IEC 17025-accredited laboratories and national metrology institutes | Scope-specific competence, reference methods, calibration certificates and uncertainty statements | Verify the actual accreditation scope/range/uncertainty; bind each certificate to instrument serial, channel, measurand, unit and acquisition interval. A lab's accreditation does not make every service it offers accredited. |

NIST's April 2024 GCR 24-050 is a particularly important prior-art anchor: it demonstrates a standards-based thread across as-designed, as-planned, as-executed and as-inspected stages using STEP AP242, NC data, MTConnect and QIF, with spatial and temporal feature association. ISO 23247-5:2026 and ISO 23247-6:2026 are now published: Part 5 addresses manufacturing digital-thread lifecycle connections; Part 6 explicitly recognizes integrated, unified and federated digital-twin composition. Accordingly, LAPD's research contribution cannot be "we linked engineering files." The harder problem is to compose those records with time-bounded calibration, measured uncertainty/covariance, byte-verified observation records, claim-scoped evidence and dependency-aware retest.

### 8.2 Industry adoption versus technical performance

AIA/EY's 3 June 2026 survey of 57 aerospace and defence leaders reports broad digital-thread adoption, but many deployments remain pilots or limited implementations and relatively few report enterprise-wide governed/standardized data. Treat that as evidence of an integration/adoption problem, not evidence that existing systems are technically inaccurate. The AIA/EY press release reports 75% implementing digital thread in some capacity, 56% still in pilot/limited deployment, 14% fully applied enterprise-wide and 29% reporting standardized, governed and accessible enterprise data.

A fair comparison must run the same frozen tasks through:
1. the real baseline manual workflow (not a deliberately weak strawman);
2. the organization's current PLM/QMS/MES/calibration/test-data tools;
3. standards-native exchange (AP242/QIF/MTConnect as applicable);
4. the LAPD evidence profile;
5. blind independent reviewer replay.

Record tool version, schemas, configuration, integration effort, data rights, export/import semantics, manual repair, reviewer person-hours, missing/ambiguous evidence, and total lifecycle cost. Vendors' datasheet claims are not measured baselines. A feature checklist is not a performance benchmark.

### 8.3 The next standards frontier: commissioning and VVUQ

Two new work items are directly relevant to LAPD's research direction, but are **not yet published standards**. ISO/AWI 23247-7 addresses commissioning digital twins, including connecting digital twins to digital threads and verifying frequency, latency, fidelity and operational readiness. ISO/AWI 23247-8 addresses verification, validation and uncertainty quantification (VVUQ) across the digital-twin lifecycle; it was approved and registered in October 2026 and remains under development. LAPD should monitor both, map its profile to their emerging vocabulary, and avoid claiming conformance to drafts. A distinctive research opportunity is to make every model-backed payload claim carry an explicit validity domain, calibration/validation evidence, uncertainty budget, drift history and change-triggered revalidation record.

### 8.4 Digital metrology and calibration certificates

The PTB Digital Calibration Certificate (DCC) ecosystem is a practical metrology interoperability target. Its XML/XSD provides structured administrative data and measurement results; optional sections can carry comments, human-readable documents and digital signatures/seals. PTB's DKD guidance stresses that domain-specific conventions are required: too much schema flexibility can weaken machine interpretability. LAPD should therefore map only agreed measurement-community vocabularies and preserve unknown refTypes rather than silently coercing them.

**Version status checked 18 December 2026:** PTB's tag list shows DCC v3.3.0 as the latest stable release and v3.4.0-rc.3 (tagged 23 September 2026) as the latest pre-release. DKD-E 6-1 (June 2026) used v3.4.0-rc.2 when prepared and recommends checking the continuously updated schema. LAPD should initially pin the stable v3.3.0 XSD and run v3.4.0-rc.3 only in an explicitly experimental lane; historical replay must use the originally pinned schema and mapping profile.

There is substantive metrology evidence for digital certificates:
- NIST's July 27, 2026 publication reports a blind international comparison across three tabletop Kibble balances. Data exchange used DCCs, and automated evaluation enabled reproducible comparison with conventional calibration results.
- A 29 October 2026 gauge-block study demonstrates DCC plus Digital Metrological Expert evaluation of an inter-laboratory comparison using simulated/artificial results. It is proof of principle, not field validation of aerospace payload sensor calibration.

LAPD must separate five decisions: (1) XML/XSD conformance, (2) immutable byte identity, (3) cryptographic signature and issuer trust, (4) accreditation-body schedule scope and validity, and (5) applicability to the exact article, serial, channel, measurand, unit, range and acquisition interval. None implies the next. In particular, a DCC can be schema-valid without a signature; a valid signature does not prove the signer or lab is accredited for that measurand/range; and accreditation does not prove applicability to a specific sensor channel.

The new DCC reference profile in `LAPD_001_DCC_CERTIFICATE_REFERENCE_SCHEMA_V0_1.json` defines a metadata contract only. No LAPD DCC XML parser, XSD validation, XMLDSig verifier or SANAS-scope verifier has been implemented or run yet. Work package #8256 tracks those tasks.

### 8.5 How LAPD can outperform without pretending to replace incumbents

The defensible competitive target is **stronger end-to-end assurance at lower evidence-closeout and requalification cost**, while preserving interoperability:

- **No false promotion:** hard negatives, unknowns, queued/skipped/simulated tests and out-of-domain models never become PASS or a stronger claim.
- **Better semantics:** preserve article/configuration revision, units, coordinate frames, timing evidence class, calibration applicability, censoring and covariance ordering through round trips.
- **Evidence closure:** every accepted observation can be traced to exact raw bytes, calibration, procedure, article, environment and transformation versions.
- **Precise change impact:** 100% recall for dependencies that must be invalidated, then optimize precision and retest cost without weakening recall.
- **Blind reproducibility:** an independent reviewer reproduces the disposition and identifies the evidence/claim boundary without relying on the implementation author's interpretation.
- **Engineering economics:** improve cost, time, energy and mass per accepted observation; target ≥30% evidence-closeout time reduction only after correctness gates pass.

Do not report a single weighted score that hides a hard-gate failure. Report assurance correctness, metrology performance, software performance, interoperability and lifecycle economics as separate scorecards.

### 8.6 Primary references

- NASA Digital Engineering Acquisition Framework Handbook, NASA-HDBK-1004A, document date 26 Oct 2026: https://standards.nasa.gov/standard/nasa/nasa-hdbk-1004
- NASA State-of-the-Art of Small Spacecraft Technology (2026), public literature current as of 1 April 2026; excludes instruments and science payloads: https://www.nasa.gov/smallsat-institute/sst-soa/
- ISO 23247-5:2026, manufacturing digital thread: https://www.iso.org/standard/87425.html
- ISO 23247-6:2026, integrated/unified/federated digital-twin composition: https://www.iso.org/standard/87426.html
- ISO/AWI 23247-7, digital-twin commissioning (under development): https://www.iso.org/standard/94859.html
- ISO/AWI 23247-8, digital-twin VVUQ (under development): https://www.iso.org/standard/94858.html
- NASA Payload Test Requirements, NASA-STD-7002B with Change 1: https://standards.nasa.gov/standard/NASA/NASA-STD-7002
- NIST GCR 24-050, *Spatial and Temporal Data Alignment from Disparate Sources for Feature Association* (2024): https://nvlpubs.nist.gov/nistpubs/gcr/2024/NIST.GCR.24-050.pdf
- PTB DCC XSD tags, including v3.3.0 stable and v3.4.0-rc.3 pre-release: https://gitlab.com/ptb/dcc/xsd-dcc/-/tags
- PTB DKD-E 4-3, DCC implementation guidance and measurand-specific vocabulary (2024/2025): https://oar.ptb.de/resources/show/10.7795/550.20250428
- NIST, first international comparison of three tabletop Kibble balances using DCC exchange (27 July 2026): https://www.nist.gov/publications/first-international-comparison-three-different-tabletop-kibble-balances-1-mg-10-g
- JPL F Prime overview: https://fprime.jpl.nasa.gov/overview/
- NASA cFS / NOS3 tools and context: https://www.nasa.gov/smallsat-institute/space-mission-design-tools/ and https://github.com/nasa/nos3/wiki/

The defensible opportunity is narrower and testable: a payload-observation assurance profile that joins metrology, raw-data accounting, configuration identity, uncertainty, temporal semantics, model validity and dependency-scoped retest while preserving federated authorities. No public evidence located in this pass establishes that an existing commercial platform provides this exact end-to-end contract; equally, the research does not establish that no such platform exists.

## 9. Exit gates

- **G0 — Corpus integrity:** schema-valid fixtures, explicit claim ceilings, independent review of expected dispositions.
- **G1 — Adapter correctness:** all 7 positive controls accepted, all 31 negative controls denied the prohibited claim, malformed input fails closed; expected dispositions independently reviewed by metrology/domain reviewers.
- **G1a — Owner composition:** AERO-WEFT API and orbital-assurance runtime graph API compiled and their direct LAPD integration cases replayed; no serialized timing summary or duplicate invalidation algorithm accepted as a substitute.
- **G1b — Calibration authenticity:** DCC XML/XSD conformance, original-byte identity, XMLDSig signer trust, accreditation schedule scope and LAPD measurement applicability each have independent receipts.
- **G2 — Replay:** canonical deterministic replay, source artifacts retained, no unresolved digest discrepancy.
- **G3 — Change impact:** all affected evidence invalidated and unaffected evidence retained for controlled mutations.
- **G4 — Bench characterization:** measured load/performance and resource envelope, with no disposition drift.
- **G5 — Physical correlation:** reference-backed measurement study on a selected engineering unit; uncertainty budget and blind replay independently reviewed.
- **G6 — Environmental testing:** only mission-derived levels, applicable standard tailoring, pre/post calibration and anomaly closure.
- **G7 — Flight opportunity readiness:** separate mission, safety, regulatory, interface, launch-provider and customer acceptance reviews. Not in scope of the current synthetic corpus.

## 10. Current execution boundaries

The companion JSON corpus and all instrument records are synthetic. The raw and processed JSON fixture files have explicit byte counts and SHA-256 values; the Rust runner and independent Python validator contain code to hash the actual bytes, parse structured sample records, bind records to evidence projections, and verify processed-to-raw lineage under a path-confined artifact root. LAPD now constructs and calls the AERO-WEFT temporal evaluator from explicit sensor-capture/policy inputs and invokes the existing orbital-assurance runtime graph evaluator against an observation-specific dependency graph. This is first-slice source composition: the Rust crates have not been compiled or executed locally, and the broader dependency inventory is not complete. Calibration-certificate, configuration, model, temporal-policy and pipeline digests remain synthetic sentinels. The DCC profile is a separate schema/design contract; no DCC XML/XSD parser, XMLDSig verifier or SANAS-scope verifier is implemented. No local Rust compilation, Python schema-validator execution or benchmark replay is claimed. No sensor has been selected; no hardware, lab calibration, physical measurement, model-correlation test, performance test or qualification has been performed. No CI success is implied by a queued or absent workflow. The protocol's targets are proposed acceptance criteria, not achieved results.
