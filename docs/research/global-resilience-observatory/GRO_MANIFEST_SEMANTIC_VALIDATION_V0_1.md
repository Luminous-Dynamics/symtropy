---
title: GRO Site Evidence Manifest Semantic Validation Contract
version: 0.1
status: semantic-validation-proposal
owner: research/resilience/evidence
evidence_class: contract_and_synthetic_test_vectors
related:
  - SITE_EVIDENCE_MANIFEST_SCHEMA_V0_1.json
  - GRO_MANIFEST_SEMANTIC_VALIDATION_CASES_V0_1.json
---

# GRO Site Evidence Manifest Semantic Validation Contract V0.1

**Purpose:** Define cross-field rules that JSON Schema alone cannot establish. A schema-valid document is only structurally well formed; it does not prove that evidence is authoritative, observations exist, calibration occurred, model weights are justified, or an intervention worked.

**Status:** Proposed contract with synthetic test vectors. This document is not a field-validation standard or a completed implementation.

## 1. Validation layers

A manifest must pass distinct gates:

1. **Syntax:** valid UTF-8 JSON.
2. **Structural schema:** JSON Schema Draft 2020-12 validation against the pinned schema digest.
3. **Semantic validation:** cross-field consistency, reference integrity, claim/status ceilings and probability-basis checks in this contract.
4. **Source qualification:** independent check of publisher authority, licensing, product/version, calibration, coverage and limitations.
5. **Scientific qualification:** model adequacy, validation split integrity, physical accounting and uncertainty review.
6. **Decision qualification:** constraint satisfaction, distributional review, authority and appeal.
7. **Outcome qualification:** independent measurement and counterfactual/attribution evidence.

Passing any earlier layer does not imply a later one. The validator must emit the layer and rule IDs for every result.

## 2. Claim-ceiling monotonicity

The manifest status sets an upper bound on claim ceiling:

| Status | Maximum claim ceiling |
|---|---|
| draft | schema_only |
| synthetic_fixture | synthetic_contract_consistency |
| retrospective | retrospective_evaluation |
| prospective | prospective_evaluation |
| field_validated | field_validated |

outcome_demonstrated requires a separately defined outcome-evaluation profile and must not be inferred from field_validated alone.

A higher claim ceiling than the status allows is a hard semantic failure. Claim levels are ordered, but they are not interchangeable evidence types: a prospective run does not prove a historical hindcast and a synthetic test does not prove field performance.

## 3. Geometry and spatial evidence

If site.geometry_status equals verified, require:
- geometry_ref;
- a 64-hex SHA-256 geometry_digest;
- a declared CRS;
- coordinate precision in metres greater than zero;
- a boundary derivation or survey method;
- a source reference for elevation when elevation is used in a claim.

A verified geometry digest establishes identity of the referenced bytes only. It does not establish survey accuracy, datum correctness, legal parcel boundaries or hazard suitability.

Approximate geometry can support regional screening only. It must not be used to make parcel-scale engineering or property-safety claims.

## 4. Evidence identity and reference integrity

- evidence_id, model_set_id, model_id, hazard_id, service_id and decision_id must be unique within their respective namespaces.
- Every hazard, service, model and decision evidence reference must resolve to an existing evidence_id.
- Every model-set reference must resolve to a declared model set.
- A reference to a missing or withheld item cannot be silently substituted by another source.
- An unresolved or inaccessible source is unknown, withheld or incomplete, never safe/zero.

### Checksum rules

- sha256 requires exactly 64 hexadecimal characters.
- sha512 requires exactly 128 hexadecimal characters.
- none forbids a checksum field.
- A checksum without a declared algorithm is invalid.
- A checksum validates content identity only after the bytes are available and the digest is recomputed. A string that looks like a digest is not a provenance proof.

## 5. Evidence-class compatibility

Service claims must be compatible with their evidence:

| Service evidence status | Minimum compatible evidence class |
|---|---|
| observed | observed_field or observed_remote |
| modelled | modelled |
| synthetic | synthetic |
| partial | Explicitly mixed or incomplete evidence; claim ceiling limited accordingly |
| unknown / not_assessed | No performance claim permitted |

Reanalysis and climate projection are not field observations. Reanalysis is a model-assimilated reconstruction; projections are conditional model outputs. Neither can be silently recoded as a local measurement.

A hazard marked assessed must resolve at least one evidence source and identify its model set where a model-derived number is reported. not_assessed, withheld and not_applicable cannot carry a numeric value as though it were an assessed result.

## 6. Model weighting and probability semantics

- unweighted means model-wise results only. It is not an implicit equal-probability ensemble.
- fixed_preregistered, interval_bounded and posterior require a weights_ref and documented construction, calibration domain, freeze time and sensitivity policy.
- expected_loss must not be emitted unless a declared, qualified probability distribution covers all uncertainties being averaged. If only within-model aleatory probabilities are known, report conditional expected losses per structure; do not imply cross-structure expected loss.
- CVaR requires a declared probability measure, tail confidence level, sample-generation method and uncertainty/finite-sample report. CVaR over an unweighted list of structural hypotheses is invalid.
- Minimax and minimax regret may be calculated over a declared bounded model set without assigning model probabilities. The set, omissions and loss bounds must be published.
- Model agreement is not evidence of truth. Model weights and calibration must not be selected using held-out test outcomes.

The v0.1 schema has a single weighting_policy and weights_ref, which is insufficient to represent all joint probability assumptions. In v0.1, expected_loss is accepted only when exactly one posterior-weighted model set with a weights_ref is present; fixed point weights alone are not treated as a probability distribution. CVaR is rejected entirely in v0.1 because the schema has no typed within-model stochastic distribution, tail confidence level, sample-generation method or finite-sample uncertainty record. A later schema version should distinguish structure_weighting, within_model_stochastic_measure, scenario_measure, tail_confidence_level, probability_source_ref, weight_freeze_timestamp and a decision-specific probability_basis_ref.

## 7. Decision and service semantics

- admissible_all_qualified_models requires every registered, qualified model to be present in the evaluation matrix and all hard constraints to pass under each one.
- Missing models, failed runs, unavailable resources and unobserved population groups remain explicit.
- A model or run missing from the matrix cannot be dropped from the denominator.
- Service floors must be declared by service, population slice, location and time window.
- Do not reduce required-service denominators after displacement, exclusion or demand suppression.
- unknown, withheld, not_measured and missing values must not be converted to zero or one.
- Normalized service deficit and absolute unmet service in physical units must be reported separately.
- An aggregate score cannot compensate for a hard water-quality, health, rights or ecological constraint violation.

## 8. Field-validation and outcome-demonstration gates

claim_ceiling equal to field_validated requires:
- at least one appropriately bound observed_field evidence record;
- field_validation_status equal to passed;
- independent_review_status equal to passed;
- verified measurement boundary and field method;
- instrument identity, calibration/maintenance status, units, sampling interval and uncertainty;
- independent confirmation that the recorded intervention or asset is the one evaluated.

claim_ceiling equal to outcome_demonstrated additionally requires:
- a registered intervention and its causal mechanism;
- pre-intervention baseline and post-intervention observation windows;
- a credible counterfactual or explicit observational-attribution limitation;
- spillover and distributional effects;
- ecological outcomes and adverse-event reporting;
- follow-up duration and independent verification.

The v0.1 schema does not yet provide typed fields for all these details. Do not smuggle them into unstructured text and claim the schema enforces them. Add typed fields in v0.2 before qualifying field or outcome claims.

## 9. Required semantic error codes

| Code | Meaning |
|---|---|
| GRO-SEM-CLAIM-STATUS | Claim ceiling exceeds status |
| GRO-SEM-GEOMETRY-PROVENANCE | Verified geometry lacks provenance |
| GRO-SEM-CHECKSUM-LENGTH | Digest length or format invalid |
| GRO-SEM-CHECKSUM-DECLARATION | Digest and algorithm declaration conflict |
| GRO-SEM-DANGLING-EVIDENCE-REF | Evidence reference does not resolve |
| GRO-SEM-DUPLICATE-EVIDENCE-ID | Duplicate evidence identifier |
| GRO-SEM-SERVICE-EVIDENCE-CLASS | Service status conflicts with evidence class |
| GRO-SEM-WEIGHTS-REFERENCE | Weighted policy lacks its frozen weighting record |
| GRO-SEM-EXPECTED-LOSS-WEIGHTS | Expected loss lacks qualified probabilities |
| GRO-SEM-CVAR-DISTRIBUTION | CVaR lacks a declared probability measure |
| GRO-SEM-FIELD-EVIDENCE | Field claim lacks independent field evidence and review |
| GRO-SEM-DANGLING-MODEL-SET-REF | Hazard refers to an undeclared model set |
| GRO-SEM-DUPLICATE-ENTITY-ID | Duplicate model-set, model, hazard, service or decision identifier |

The validator returns all detected errors, not only the first. A manifest with any hard semantic error is not decision-eligible.

## 10. Synthetic qualification cases

GRO_MANIFEST_SEMANTIC_VALIDATION_CASES_V0_1.json contains 17 test cases:
- one valid minimal synthetic manifest;
- sixteen hard-negative cases covering claim/status escalation, missing geometry provenance, checksum contradictions, dangling evidence and model-set references, observed-service claims backed only by synthetic evidence, expected loss with unweighted or ambiguous weights, missing weight references, duplicate evidence and model identifiers, unsupported field validation, and CVaR without its required typed tail-distribution record.

A standalone valid example is available at GRO_MANIFEST_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json.

The reference check performed for this artifact evaluated all 17 cases with an independent JavaScript semantic-rule prototype. The expected and actual rule-code sets matched for all 17 cases. The same 17 cases are now included in the Rust manifest-validator unit-test module; those Rust tests are authored but have not yet been compiled or run.

This verifies the fixture expectations against the stated semantic rules. It is not a full JSON Schema Draft 2020-12 validation, completed CI result, source-authenticity check or scientific validation.

## 11. Recommended v0.2 schema additions

Add typed fields rather than weakening additionalProperties:false:

- evidence.instrument_id, calibration_status, calibrated_at, measurement_method, sampling_interval, measurement_boundary, uncertainty, generator_id, generator_version, random_seed, model_run_id, scenario_id, processing_chain_ref;
- model-set structure_weighting, within_model_probability_ref, scenario_probability_ref, weights_frozen_at, weight_construction_method;
- decisions probability_basis_ref, cvar_alpha, cvar_sample_count, feasibility_matrix_ref, per_model_loss_ref, regret_reference_policy_ref;
- verification independent_reviewer_ref, field_protocol_ref, counterfactual_design_ref, baseline_window, followup_window, spillover_assessment_ref, adverse_event_register_ref.

Do not make every field mandatory for every evidence class. Use conditional schema branches keyed to evidence_class and semantic rules for cross-record checks.

## 11a. Rust semantic validator implementation

The GRO evaluator crate contains a cross-field manifest semantic validator and a CLI that emits an exact-input SHA-256-bound receipt. Its disposition is explicitly semantic-only: it records that structural JSON Schema validation and source-authenticity validation were not performed.

The Rust unit-test module loads all 17 frozen semantic cases and compares the returned error-code set to the expected set. The CLI requires an explicit manifest path; it does not default to a schema document. A semantic rejection exits non-zero while still returning a machine-readable receipt when an output path is supplied.

The implementation is authored in crates/tools/gro-decision-evaluator/src/manifest.rs. It has not yet been compiled or run by the Rust toolchain in this environment.

## 12. Acceptance

The semantic validator is acceptable for a first production prototype only when:
- JSON Schema validation and semantic validation are both executed;
- all fixtures have expected outcomes;
- every validator version is pinned;
- errors are deterministic and machine-readable;
- incomplete evidence cannot produce a higher claim ceiling;
- property and field claims require the appropriate evidence classes;
- the evaluator preserves all failed and missing cases in the receipt.

**Final rule:** the manifest records what is known, how it is known, what remains unknown and what claims are therefore allowed. It must never turn missing evidence into confidence.
