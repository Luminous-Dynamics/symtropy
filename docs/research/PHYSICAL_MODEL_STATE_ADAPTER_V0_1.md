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

1. Model family, name and version; source provenance as either an open Git commit or a vendor release; and the exact executable artifact and configuration digests.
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
- missing or invalid source provenance, artifact/configuration/input/receipt digests (including a Git source record without a commit or a vendor release without publisher/release identifier);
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


## Baseline availability and correct first adapter

See `docs/research/SPACE_PHYSICAL_MODEL_BASELINE_AUDIT_V0_1.md` for the dated source/availability audit. The practical ordering is:

1. **MOCAT-SSEM** is the first public aggregate-model adapter candidate: MIT-licensed source, pinned audit snapshot `1c3babc63dfc580b1f132ce969f5c07ea5fd6f5f`, MATLAB workbooks, species/shell aggregate state. It does not retain individual-object state and is unsuitable for conjunction/Pc claims. No MATLAB or Octave runtime is installed in this environment, and its `.mlx`/toolbox dependencies have not been established.
2. **OPUS** is the essential coupled economics/physical baseline. The 2026 PMD paper publishes code and data at Zenodo DOI `10.5281/zenodo.20506352`. Its representative-operator model solves launch choices for multiple satellite species and its authors explicitly identify unmodelled firm risk preferences, finance, insurance/underwriting, licensing and stochastic disposal failures. The substitution elasticity is explored as a range because it is not published. The archive has not yet been retrieved or executed here.
3. **Kessler@home v2** is a strong dated physical validation reference, but its forum said on 2026-11-06 that source and full raw results were closed/unavailable during the paper programme. Use its published checks only until a later public source/data release and license are verified. Its v2 validation explicitly states that operators do not adapt launches, disposal reliability or collision avoidance to changing environment conditions.
4. **ORDEM 3.2** is an engineering flux/impact-directionality reference, not a long-horizon aggregate evolutionary model. **LEGEND** is a long-horizon 3D evolutionary comparison. Compare only compatible output semantics and domains.

This ordering narrows the novelty claim: BENCH-SPACE-017 is not the first economic/physical coupling. It targets empirically defensible heterogeneous operator financing, risk, information and policy response, propagated through matched, independently qualified physical model families.


## Source identity is not artifact identity

A physical-model receipt must represent both where the implementation came from and exactly what executable was run. Open-source software binds a repository URL and immutable commit. Restricted or closed-source software binds a publisher and release identifier. In either case, the actual executable artifact/package/container digest and configuration digest are mandatory. A closed-source release can therefore be recorded honestly without inventing a source commit; it still cannot establish model fidelity or physical truth. The schema conformance suite includes a closed vendor-release shape fixture and negative controls for missing release identity or artifact digest.
