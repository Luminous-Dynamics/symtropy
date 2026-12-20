# Worker Qualification Decision-Cut Admissibility v0.1

**Owner:** Symtropy issue [#8326](https://github.com/Luminous-Dynamics/symtropy/issues/8326)  
**Composition:** #7191 event-time projection and #8324 schedule replay  
**Evidence class:** synthetic, offline  
**Claim ceiling:** synthetic qualification-to-assignment eligibility only; no real credential or physical operating-authority claim.

## Why this layer exists

A worker record saying that a person has a skill is not proof that the person is currently qualified for a particular operation, product revision, process and site. Qualification evidence has its own identity, source owner, effective interval and receipt/observation time. A correction may arrive after its effective date; it can change future decisions but cannot rewrite a past decision's information set.

This evaluator is a bounded adapter contract. It does not create a qualification authority or event ledger. In a production composition it should consume #7191's owner-projected, decision-cut-visible receipts and preserve Mycelix/Symthaea source ownership.

## Model and decision rule

Every receipt binds worker, skill, capability revision, product family/revision, process, operation scope and site, plus an effective tick interval and separately observed epoch. A request binds the same scope, a proposed operation interval and its decision-cut epoch.

A receipt is visible only when observed at or before the request cutoff. Only ADMITTED receipts can support assignment. UNKNOWN, CONFLICTED and REVOKED receipts remain explicit blockers. An admitted correction can supersede a previous receipt only after the correction is visible and only within exactly the same scope.

An eligible result requires at least one active ADMITTED receipt whose validity interval covers the entire requested operation interval. The verifier derives active and supporting receipt IDs; it does not accept an optimizer-supplied boolean.

## Frozen cases

Twelve requests and nine receipts cover:
- same qualification before, at and after late correction arrival;
- a visible conflicting scope;
- a valid current qualification;
- qualification expiring during an operation;
- wrong-worker and wrong-product-revision negative controls;
- qualification before receipt of a revocation, after its receipt but before its effective time, while an operation overlaps its effective time, and after it becomes effective.

Golden answers are independently frozen. Unknown, conflict, expiry, wrong identity/scope and revocation remain negative outcomes.

## Adversarial invariants

- Duplicate receipt and request IDs fail closed.
- Supersession must target an existing receipt in the same scope and cannot be applied before the target was observed.
- A correction cannot retroactively qualify a prior cutoff.
- A mutation to a receipt observed after the decision cutoff cannot change the earlier eligibility result.
- Unknown, Conflicted and Revoked evidence never support assignment.
- Supersession/revocation is owner-bound; a different source owner cannot silently revoke or correct the qualification.
- Repeated receipts with identical SHA-256 evidence content remain visible for audit, but the supporting-evidence list deduplicates them by digest so duplicate copies cannot masquerade as independent corroboration.
- Operation end must fall within the evidence's effective-until boundary.
- Serialization order does not change results.
- No real employee identity, HR data or actual credential is present in fixtures.

## Composition sequence

1. #7191 projects source-native receipts to the exact visible/admissible state at a decision cutoff.
2. This adapter checks worker/skill/product/process/site scope and effective interval.
3. #8324 schedule replay binds the admitted qualification receipt references to the selected worker operation.
4. #8322/#7189 policy benchmarks may choose among eligible modes; hidden future qualification and quality receipts remain evaluator-only.

## Validation

The Rust tool checks strict Draft 2020-12 schemas, exact frozen answers, temporal visibility, scope, validity windows, supersession and adversarial controls. A passing synthetic workflow does not authenticate source evidence or certify any real worker.
