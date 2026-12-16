# BENCH-SPACE-017 — Physical Model State Adapter v0.1

**Status:** draft research contract, docs/schema only  
**Parent:** Symtropy #1759 — BENCH-SPACE-005  
**Child:** Symtropy #8116 — BENCH-SPACE-017  
**Target home:** existing `tools/space-economy-bench`; no new repository  
**Execution status:** not implemented in Rust; no external physical model executed

## Purpose

Define the boundary between an independently executed orbital/debris/environment model and an operator-response/policy model. The adapter must not allow a citation, model description, unexecuted configuration, synthetic fixture, or stale run to masquerade as an executed physical state.

This is an evidence-admission contract, not a debris model, orbit propagator, collision-probability calculator, certification, or operational command path.

## Why this is needed

The existing literature and tools occupy different roles:

- **OPUS** already couples endogenous profit-oriented launch decisions to MOCAT-4S. It is a behavioral/physical comparator, not a capability we claim to invent.
- **Kessler@home v2** is a large physical Monte Carlo model with published validation against MASTER-8, ORDEM, historical catalogs and agency-model comparisons. Its published validation also exposes residual mismatches, including fragment persistence and 200-year population growth. Those limits must travel with each result.
- **NASA LEGEND, MOCAT-SSEM, MOCAT-MC and ORDEM** are not interchangeable. A result must declare its purpose, domain, units, size/species coverage and excluded populations before entering a comparison.

Relevant public references:

- OPUS: https://doi.org/10.1016/j.jeem.2026.103396
- Kessler@home V2 validation: https://www.kesslerathome.org/validation_v2.php
- Kessler@home science and scenario assumptions: https://www.kesslerathome.org/science.php
- Space-economy benchmark parent: https://github.com/Luminous-Dynamics/symtropy/pull/1736
- Externality calibration owner: https://github.com/Luminous-Dynamics/symtropy/issues/1759

## Admission rule

Only a completed, digest-bound model execution receipt can be considered as an input to a physical-to-behavior adapter. Even then, the receipt is not physical truth and does not prove that the model is complete or calibrated.

The JSON Schema deliberately defines only `space_physical_model_run_receipt`. A documentation-only model profile, paper-reported number or unexecuted run cannot validate as this record type. A genuinely executed run on synthetic inputs may validate its execution shape, but the conditional schema rule requires `admission_class=test_only`; it cannot be admitted as an empirical physical-state input. Runs based on public catalogues or assimilated measurements may be marked `candidate_for_physical_comparison`, but that status is only a candidate for independent calibration and review—not a claim of physical truth or decision readiness.

The schema-only conformance suite is `scripts/validate_physical_model_state_schema.py`, run by `.github/workflows/physical-model-state-schema.yml`. It is intentionally a documentation-contract test, not the future production Rust admission validator.

## Required provenance

Every receipt binds an explicit `admission_class`: `test_only` for synthetic input origins, or `candidate_for_physical_comparison` for public-catalogue/measurement-assimilated origins. There is no operational-use admission class.

Every receipt binds:

1. Model family, name, version, source commit, build digest and configuration digest.
2. Run ID, completion state, start/end timestamps, toolchain, seed protocol and receipt digest.
3. Input dataset ID/version, exact content digest, license, origin and data-as-of time.
4. Time interval, reference frame, time scale, altitude and object-size coverage.
5. Included object classes/species, explicitly excluded populations and population-closure status.
6. Output metric semantics and units. `expected_count`, `probability`, `flux`, `rate`, `density` and arbitrary `index` are distinct.
7. Separate aleatory, parameter, model-form and input-data uncertainty descriptions.
8. Calibration status and an explicit claim ceiling.

## Fail-closed controls

The eventual Rust validator must reject:

- documentation-only profiles or paper-only result summaries passed as run receipts;
- status other than completed;
- malformed or absent source/build/config/input/receipt digests;
- unknown or missing units, frame, time scale or coverage;
- a claimed complete population with undisclosed exclusions;
- output values without units or metric semantics;
- probabilities represented as expected counts, or vice versa;
- uncertainty sources silently omitted;
- a physical-truth or operational-authorization claim;
- stale data or unsupported extrapolation outside declared time, altitude, size or object-class scope;
- synthetic input origins marked candidate for physical comparison.

The validator cannot decide from schema alone whether a physical model is empirically good. That requires external calibration receipts and held-out observations.

## Next implementation slice

1. Add the schema and its schema-only test harness to the existing space-economy benchmark branch after PR #1736 is synchronized with `main`.
2. Add a `ModelRunReceipt` Rust type with strict unknown-field rejection and digest validation.
3. Add positive synthetic-shape fixtures explicitly marked test-only in a separate test harness; add negative fixtures for paper-only, docs-only, stale, incomplete and semantically incompatible records.
4. Add an admission evaluator that returns `REJECTED`, `TEST_ONLY`, `CANDIDATE_FOR_COMPARISON`, or `INDETERMINATE`; it must never issue `PASS_FOR_OPERATIONAL_USE`.
5. Implement one actual external model adapter only after its source, license, execution environment and reference output are reproducible. Prefer OPUS or Kessler@home V2 according to accessible runnable artifacts; do not simulate these models under the guise of reproduction.
6. Join behavior to physical results using common scenario/seed identity and pathwise-coupling semantics already owned by #7525/#7727, rather than independent Monte Carlo rows or additive singleton effects.

## Prospective benchmark gates

- 100% rejection of documentation-only, paper-reported and non-executed records in the frozen negative corpus.
- 100% rejection of stale, incomplete, scope-mismatched and digest-mismatched records.
- Exact replay of deterministic model receipts in pinned environments where the model declares determinism.
- Explicit `NOT_ASSESSED` for model families not actually run.
- Held-out calibration and coverage stratified by orbit regime, object size/class and time window before policy use.
- No policy ranking presented as robust if a compatible physical-model family reverses feasibility or ordering.

These are challenge targets, not existing results.

## Non-goals

No new repository, no duplicate orbital physics, no universal composite environmental score, no launch or maneuver authority, and no claim that a synthetic or model-agreement result is physical truth.
