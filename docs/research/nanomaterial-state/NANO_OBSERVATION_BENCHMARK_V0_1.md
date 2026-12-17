# Nanomaterial Observation and State Benchmark v0.1

**Status:** research contract; synthetic conformance only.  
**Scope:** sample lineage, preparation-aware observations, measurand semantics, evidence dependencies, and leakage-resistant evaluation.

## 1. Research objective

A nanomaterial result is not simply (material, property, number). It is an observation of a particular physical population, at a particular state and time, after a preparation sequence, through a method-specific observation operator, with calibration, uncertainty, and source lineage.

This is a narrow Symtropy adapter for ORSE-17 (#8055), ORSE-Bench (#8040), and the blind-evaluator/evidence patterns in QMA (#8045). It does not create a second general provenance ledger, physics solver, material foundation model, or autonomous-science benchmark.

## 2. Paradigm shifts

1. **Composition → sample-state identity.** Track formulation, physical batch, aliquot ancestry, coating/surface state, medium, pH, ionic strength, concentration, temperature, and measurement time.
2. **Instrument output → explicit measurand.** DLS hydrodynamic diameter, TEM primary-particle diameter, SAXS-derived size, crystallite size, and elemental concentration are distinct quantities.
3. **Preparation → state-changing process.** Dilution, sonication, filtration, centrifugation, washing, drying, embedding, staining, and fractionation become explicit parent/child events.
4. **Many rows → dependency-aware evidence.** Different instruments, labs, or files do not automatically imply independent witnesses. Track sample ancestry, calibration, upstream data, preprocessing, model, and study lineage.
5. **Random split → source/batch/sample holdout.** Random-row splits are diagnostics only, not primary generalization evidence.
6. **One score → non-compensatory evaluation.** Measurand correctness, evidence completeness, calibration, generalization, abstention, material balance, and decision value stay separate.

## 3. Measurand and observation contract

Each observation identifies a stable quantity ID and controlled quantity kind; unit; statistic/weighting basis; population scope; sampling frame; versioned observation operator; method; instrument; calibration; protocol; acquisition time; and uncertainty.

Direct comparison requires compatible quantity, unit, statistic, population scope, and sampling frame. A different instrument may measure the same measurand, but that is a method-comparison problem—not permission to pool readings. TEM primary-particle diameter and DLS hydrodynamic diameter are not contradictory estimates of one diameter. A bridge requires an explicit physical/statistical mapping, calibration, and applicability domain.

## 4. Sample preparation and evidence lineage

Preparation events form a directed acyclic graph with input/output sample IDs, procedure/version, operator or instrument, time, lineage roots, change class, and evidence locator. The validator rejects off-path events, impossible chronology, multiple producers for one child identity, lineage-root changes, and cycles.

Evidence classes are MEASURED, DERIVED, SIMULATED, and SYNTHETIC_FIXTURE. Measured and derived observations require source references and appropriate lineage. A SHA-256 field and byte length are only declarations until exact source bytes are acquired and checked. Provider MD5 metadata is recorded separately from locally computed SHA-256.

Pairwise dependency states are SHARED_DEPENDENCY, UNKNOWN_DEPENDENCY, or DECLARED_DISTINCT_DEPENDENCY. Declared-distinct roots are not proof of statistical independence.

## 5. Benchmark tracks

- **A — Measurand semantics:** hydrodynamic diameter, primary diameter, crystallite size, zeta potential, dissolved fraction, total element, and particle-number concentration.
- **B — Preparation reconstruction:** aliquot split, dilution, sonication, filtration, centrifugation, washing, drying, embedding, and fractionation.
- **C — Evidence dependence:** shared-source/common-mode controls and dependency-aware aggregation.
- **D — Generalization:** source-DOI, material-batch, sample-lineage, lab, medium, instrument, and preprocessing holdouts.
- **E — Observation-model transfer:** connect physical-state predictions to TEM images, DLS autocorrelation/intensity outputs, SAXS curves, AF4 fractionation signals, and ICP measurements.
- **F — Dissolution:** keep apparent solubility, dissolved concentration trajectory, dissolution rate, particulate fraction, and elemental inventory as separate targets.
- **G — Spatial uptake:** use METRINO tissue/cell imaging outputs as a separate track; do not pool with aqueous dissolution or particle-size results.

## 6. Standards and external comparators (snapshot: 17 December 2026)

- ISO/TS 18196:2026 is listed by the official ISO/TC 229 catalogue at stage 60.60; the 2016 predecessor is withdrawn. The individual product page still displays a stale “under publication” banner. It is a technique-selection matrix, not validation of every listed method: https://www.iso.org/committee/381983/x/catalogue/ and https://www.iso.org/standard/84618.html
- ISO 21362:2026 replaces withdrawn ISO/TS 21362:2018 and covers AF4/centrifugal FFF principles, development, validation, and minimum reporting in aqueous media: https://www.iso.org/standard/78427.html
- ISO/TS 23302:2021 addresses identification of measurands for nano-objects/materials containing them; the ISO/TC 229 catalogue lists it at 90.92 (to be revised): https://www.iso.org/committee/381983/x/catalogue/
- OECD TG 125 (2023) covers AFM, CLS/AUC, DLS, DMAS, PTA/NTA, SAXS, SEM, and TEM. Its guidance calls out preparation-induced fractionation, breakage, filter loss, dissolution, and sedimentation: https://doi.org/10.1787/af5f9bda-en
- OECD TG 322 (2 July 2026) provides a 24-hour apparent-solubility test and time-resolved 72-hour dissolution protocol at pH 5, 7, and 8: https://www.oecd.org/en/publications/oecd-guidelines-for-the-testing-of-chemicals-section-3_2074577x.html
- METRINO provides candidate SAXS, preparation/biotransformation, fractionation, and tissue/cell interlaboratory resources. Its register preserves license and source metadata separately from file intake.
- Autonomous Science Bench 0.1 evaluates full model+agent+tool+harness configurations on six tasks, three trials each. The pilot leaderboard's top two configurations report 72.2% and 66.7% overall resolution; the authors warn that three trials per task are insufficient to interpret small gaps as meaningful: https://asb.open-ssi.org/leaderboard

## 7. What would count as beating SOTA

Only matched comparisons count. First reproduce a native METRINO workflow from verified original files and pinned scripts. Then compare method-aware semantics with naive numeric pooling; grouped holdouts with random-row diagnostics; and experiment selection against random/Sobol, GP Bayesian optimization, and current LLM/BO methods under the same initial design, budgets, stopping rules, hardware, and repeated seeds. Full-cycle agent evaluations must preserve ASB/ORSE task/backend parity.

Proposed first-release targets (not achieved): zero false measurand equivalences on frozen negatives; at least 95% valid-positive acceptance; zero declared-group leakage; correct UNKNOWN/DEFER on insufficient evidence; and exact-byte verification for every ingested artifact.

## 8. Claim boundary

This is a data/evidence contract, not a synthesis recipe, lab SOP, instrument certification, toxicological assessment, or authorization to perform experiments. No live-lab work is implied. No physical experiment, dataset binary ingestion, external lab partnership, SOTA win, or Rust implementation is claimed by v0.1.