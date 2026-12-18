---
title: GRO Governed Objective Regime Contract
version: 0.1
status: governance-contract-proposal
owner: research/resilience/governance
evidence_class: proposed-contract-and-synthetic-test-vectors
related:
  - GLOBAL_RESILIENCE_OBSERVATORY_BENCHMARK_V0_1.md
  - GRO_OBJECTIVE_REGIME_VALIDATION_CASES_V0_1.json
  - GRO_MANIFEST_SEMANTIC_VALIDATION_V0_1.md
---

# GRO Governed Objective Regime Contract V0.1

**Purpose:** Make long-horizon changes in public priorities auditable without allowing an optimizer, institution or model to retrospectively redefine success.

**Status:** Proposed governance and semantic-validation contract. The nine test vectors are synthetic. This is not legal advice, a constitutional process, a digital-signature verifier or a deployed Mycelix governance module.

## 0. Structural schema and runnable example

- Structural contract: [GRO_OBJECTIVE_REGIME_SCHEMA_V0_1.json](GRO_OBJECTIVE_REGIME_SCHEMA_V0_1.json) (JSON Schema Draft 2020-12).
- Minimal synthetic input: [GRO_OBJECTIVE_REGIME_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json](GRO_OBJECTIVE_REGIME_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json).
- Semantic validator implementation: [objective_regime.rs](../../../crates/tools/gro-decision-evaluator/src/objective_regime.rs); CLI: [gro-objective-regime-validator.rs](../../../crates/tools/gro-decision-evaluator/src/bin/gro-objective-regime-validator.rs).

Structural schema validation and semantic validation are separate gates. The CLI currently performs only semantic validation and says so in its receipt; run a Draft 2020-12 validator separately.

## 1. The distinction

A long-lived institution may need to change what it prioritizes. For example, it may revise the sequence of capital investments, increase a noncritical service-quality target, reprioritize ecological co-benefits or alter the relative emphasis between development projects.

That is different from changing the conditions that must remain protected.

GRO separates:

### Protected invariants

Examples include:
- rights and non-discrimination commitments;
- minimum potable-water quality and access requirements;
- health-critical energy and service floors;
- safe shelter and minimum protection against preventable harm;
- legally protected ecological thresholds;
- non-negotiable authority, consent, due-process and appeal requirements.

They are not optimizer weights. A reduction in one cannot be compensated by better GDP, lower cost or higher average performance elsewhere.

A protected invariant can change only through a separate, explicitly identified and independently reviewed legal/governance amendment process. It must not be smuggled through an ordinary adaptation-policy update.

### Revisable objectives

Examples include:
- preferred investment sequence above essential floors;
- noncritical service-quality targets;
- the relative priority of non-protected co-benefits;
- research and development allocation;
- speed and sequencing of adaptation projects;
- optional service enhancements and development goals.

Revisable objectives may change through a prospective and authorized decision process. Their criteria and weights remain visible and versioned. Every revision must include a non-empty previous_protected_invariants snapshot so the validator can detect additions, removals, metric/boundary changes and threshold changes against the immediately preceding regime.

This operationalizes the distinction between *policy switching* (changing means) and *objective-regime switching* (changing ends) discussed in Nakashima et al. (2026). It is not a claim that changing objectives is a new concept. The GRO contribution is to bind objective-regime changes to time, authority, evidence, protected invariants and historical evaluation receipts.

## 2. Immutable regime history

An objective regime is an immutable versioned record. A revision creates a new record; it never overwrites the former regime. Timestamps must use canonical UTC form (YYYY-MM-DDTHH:MM:SSZ); the effective date cannot precede approval, and the review date must follow the effective date. A non-initial regime must carry the exact previous protected-invariant snapshot, not merely a pointer to an unverifiable claim that invariants were preserved.

Minimum fields:

| Field | Purpose |
|---|---|
| regime_id | Globally unique version identifier |
| regime_type | Initial, preference revision or protected-invariant amendment |
| previous_regime_id | Explicit link to the preceding regime |
| approved_at | When the governing decision was made |
| effective_from | Earliest time the regime may govern decisions |
| review_at | Mandatory review or expiry/reconsideration date |
| adoption actor | The authority class that adopted the regime |
| authority_ref | Governing body's mandate or authority record |
| decision_receipt_ref | Immutable governance decision reference |
| signature_receipt_ref | Signature/attestation reference |
| quorum_ref | Required quorum or procedure evidence |
| public_record_ref | Public notice, minutes or lawful confidentiality designation |
| protected_invariants | Typed invariant IDs, metrics, operators, thresholds and units |
| revisable_objectives | Typed objective IDs, targets, directions and priority ranks |
| amendment record | Separate evidence if protected invariants are changed |

A regime is not valid merely because its JSON parses or a signature string exists. Source identity, cryptographic signatures, legal mandate, quorum, consent, public participation and due process must be independently verified by their owning systems.

Mycelix may provide identity, governance, decision and signature receipts. Those receipts establish what the system recorded and who its credentials identify; they do not by themselves establish that an institution has lawful jurisdiction or that a political process is democratically legitimate.

## 3. Time and historical scoring

The effective date must not precede the authorization date.

A regime applies only to decisions and outcomes in its operative interval. Every evaluation receipt binds:
- the event time;
- the regime ID applied;
- the evaluation timestamp;
- the source and evaluator versions;
- the population and service boundaries;
- the applicable constraints and objective definitions.

Historical outcomes are scored under the regime that was actually in force at the time.

A later regime may be used for a clearly labelled counterfactual re-evaluation, but that is a separate result. It must not overwrite the historical score or transform an earlier failure into a success.

This prevents retrospective goalpost changes while permitting legitimate future policy change.

## 4. Protected-invariant change protocol

A preference revision must preserve the preceding protected-invariant set and its thresholds.

If a protected invariant is removed, weakened, redefined, or assigned a different boundary, the record must reference a separate amendment record that contains at least:
- an explicit amendment authority and legal basis;
- a decision receipt from the competent governing body;
- signatures and quorum evidence;
- affected-population and distributional impact assessment;
- public participation, consultation or a documented lawful exception;
- independent review;
- effective date and transition rules;
- a record of dissent, appeals and unresolved objections.

An emergency authority may not silently rewrite a protected invariant. Emergency delegation must be scoped, time-limited, reviewable, appealable and expire as declared.

Even a structurally complete amendment record is not a certification that the amendment is lawful, ethical, scientifically justified or legitimate. Those judgments require independent human and institutional review.

## 5. Objective weights are not probabilities

A priority rank or preference weight expresses a normative ordering. It is not a probability that a future will occur.

- Do not interpret preference weights as model probabilities.
- Do not calculate expected loss or CVaR from objective weights.
- Publish results under alternative authorized objective regimes when preferences are contested.
- Prefer Pareto-frontier reporting when no defensible common scalar utility exists.
- Show which recommendations reverse when objective priorities change.

The regime record must separate objective preferences from model-set weighting and within-model stochastic probability records.

## 6. Decision and evidence boundaries

An AI planner or optimizer may propose:
- a preference revision;
- candidate threshold alternatives for a revisable metric;
- impact analyses under candidate regimes;
- value-of-information requests;
- a comparison of pathways under multiple authorized regimes.

It cannot:
- authorize a new regime;
- change its own authority;
- lower a protected service floor;
- rewrite the historical regime used for a completed evaluation;
- certify its own policy as legitimate;
- treat an unsigned, expired or unverified decision receipt as valid.

The regime owner and authorization layer remain separate from Symthaea's proposal and discovery functions.

## 7. Required semantic rules

The synthetic cases file exercises these cross-field checks:

| Error code | Meaning |
|---|---|
| GRO-OBJ-REGIME-STATUS | Regime has an invalid type or is not approved |
| GRO-OBJ-RETROACTIVE-EFFECTIVE-DATE | Effective time precedes approval |
| GRO-OBJ-REVIEW-DATE | Review date is missing or not after effective time |
| GRO-OBJ-UNAUTHORIZED-ACTOR | Adopting actor is not an authorized governing-body class |
| GRO-OBJ-AUTHORITY-RECEIPT | Required authority, decision, signature, quorum or public-record reference is missing |
| GRO-OBJ-PREVIOUS-REGIME | Revision lacks its preceding regime reference or reuses its own regime ID |
| GRO-OBJ-PREVIOUS-INVARIANT-REGISTRY | Revision omits the prior protected-invariant snapshot |
| GRO-OBJ-REVISABLE-OBJECTIVES | Revisable objectives are empty, duplicated or malformed |
| GRO-OBJ-PROTECTED-INVARIANT-AMENDMENT | Protected invariant changed without a separate complete amendment record |
| GRO-OBJ-RETROSPECTIVE-SCORING | Outcome is scored under a regime not yet effective at event time |
| GRO-OBJ-EVALUATION-RECEIPT | Outcome/time/regime binding is incomplete |

The validator returns all detected errors. A semantic pass means only that the declared fields are internally consistent with these rules. It does not authenticate references or verify the legitimacy of the authority.

## 8. Synthetic adversarial cases

GRO_OBJECTIVE_REGIME_VALIDATION_CASES_V0_1.json contains fourteen cases:
1. valid initial regime;
2. attempted AI-authorized objective mutation;
3. retroactive effective date;
4. valid prospective preference revision;
5. protected service-floor reduction without amendment;
6. protected-invariant change with a separate amendment record;
7. scoring a pre-effective-date outcome under the new regime;
8. missing authority decision receipt;
9. review date preceding the effective date;
10. preference revision without the preceding invariant snapshot;
11. re-use of the current regime ID as its own predecessor;
12. a protected-floor change hidden inside a preference revision with only a partial amendment record;
13. evaluation timestamp preceding the outcome event;
14. non-canonical UTC timestamp.

A JavaScript reference checker was run against these frozen cases; all fourteen expected error-code sets matched. A Rust semantic validator and CLI are now included in gro-decision-evaluator and use the same frozen cases as compile-time test vectors. The Rust tests are authored but have not been executed in this pass. Neither the JavaScript nor Rust semantic pass authenticates signatures, proves source authority, performs JSON Schema validation, or establishes legal/democratic legitimacy.

## 9. Recommended next implementation

1. Add JSON Schema Draft 2020-12 validation while keeping semantic validation as a separate gate.
2. Add a typed Mycelix authority receipt adapter for mandate, decision, signers, quorum, effective date, appeals and revocation.
3. Add a protected-invariant registry with stable IDs, version history, units, boundaries, and the governing source of each floor.
4. Bind every evaluation report to the regime active at the event time.
5. Add a sealed historical scorer that refuses a regime change after the outcome is opened.
6. Add multi-regime robust decision reports and Pareto comparisons.
7. Have independent legal, community, scientific and rights reviewers qualify real amendment processes before field use.

**Final rule:** objectives can evolve, but history cannot be rewritten. A system may recommend a different future; it cannot secretly change the standard by which its past is judged.

## 10. Executable semantic validator

The Rust module is available at `crates/tools/gro-decision-evaluator/src/objective_regime.rs`, with CLI `gro-objective-regime-validator`. It emits an input-SHA-256-bound receipt that explicitly marks structural JSON Schema validation, signature authentication and legal-authority review as not performed. Its unit tests consume the fourteen cases in the checked-in fixture. This is an executable implementation and authored test contract; compilation and test execution remain unverified until a local toolchain or CI result is available.
