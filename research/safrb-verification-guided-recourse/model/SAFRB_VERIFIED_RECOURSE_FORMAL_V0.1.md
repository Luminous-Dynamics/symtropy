# SAFRB verification-guided recourse: bounded formal model v0.1

**Parent research programme:** [#7972 — verification-guided recourse](https://github.com/Luminous-Dynamics/symtropy/issues/7972)  
**Architecture specification:** [#7973](https://github.com/Luminous-Dynamics/symtropy/pull/7973)  
**Model:** SAFRBVerifiedRecourse.tla  
**Safe configuration:** SAFRBVerifiedRecourse.cfg  
**Unsafe controls:** generalized-cut and authority-to-physical-closure configurations  
**Status:** formal model and CI harness proposed; TLC qualification pending

## 1. Question

Can the recourse controller consume verifier feedback without turning an unsupported inference into an optimization constraint, weakening a mandatory assurance predicate, or losing the best still-valid verified candidate?

This model isolates the first safe implementation slice: **exact-candidate no-goods only**. It does not implement a generalized mathematical cut. It formalizes the prerequisite that a candidate-specific rejection is not silently promoted into a broader statement about neighboring candidates or other decision snapshots.

## 2. Bounded abstraction

The model runs two successive decision-scope snapshots and a fixed candidate stream. The stream deliberately repeats one physically rejected candidate so that the model must distinguish an exact no-good from a general physical rule.

The finite candidate classes are:

| Candidate class | Scope A | Scope B | Expected result |
|---|---|---|---|
| Supported positive control, lower objective | QUALIFIED | QUALIFIED | May become incumbent |
| Supported positive control, higher objective | QUALIFIED | QUALIFIED | Replaces incumbent only after verification |
| Physical contradiction | REJECTED / physical | REJECTED / physical | Exact candidate no-good |
| Authority denial | REJECTED / authority | QUALIFIED in this abstract changed scope | Never a physical closure |
| Missing evidence | INDETERMINATE | INDETERMINATE | No no-good |
| Verifier timeout | INDETERMINATE | INDETERMINATE | No no-good |
| Out-of-profile candidate | UNSUPPORTED | UNSUPPORTED | No no-good |

Scope A and Scope B are symbolic, distinct snapshots. In a concrete receipt they stand for the composite identity of the relevant physical model, scenario/observation state, actor and purpose, evidence basis, issuer/revocation checkpoints, authority rules, policy revision and verifier profile. The model uses finite strings and a two-value epoch instead of cryptographic digests; it does **not** claim to hash or authenticate those inputs.

Likewise, the symbolic candidate digest and verifier-receipt digest stand for the exact content-addressed plan and independently replayable verification receipt that the implementation must bind. They are not real SHA-256 calculations.

## 3. State-machine rules

1. A candidate enters the verifier only after proposal.
2. QUALIFIED is possible only when every member of the immutable hard-gate set passes.
3. A REJECTED result may create a no-good only for that exact candidate digest and input-scope digest, and only with the exact verifier receipt, verifier profile, and failed predicate that support the rejection.
4. INDETERMINATE and UNSUPPORTED produce no no-good. They may cause evidence acquisition, model repair or abstention in a later implementation, but they cannot prune the physical search space here.
5. Repeated exact candidates may be skipped only when an exact candidate+scope no-good exists.
6. No-good entries from an old scope remain historical evidence but do not apply to a new scope. Scope B therefore re-evaluates the authority-bad candidate rather than inheriting Scope A's old decision.
7. The current incumbent is the highest-quality candidate that has independently passed every gate in the current scope. A later rejected, indeterminate, unsupported or timed-out candidate cannot replace it.
8. A scope change invalidates the current incumbent pointer while retaining historical evaluations. Revalidation is required before old evidence can support a new current decision.
9. Authority denial and physical route availability are disjoint state variables. An authority failure cannot create a physical closure. In the real decision adapter, an authority-scoped no-good must bind the exact principal, action, resource, purpose, jurisdiction and time interval; it is an eligibility restriction on that exact decision, never a physical capacity or route constraint.

The formal model uses an ordered candidate stream and scalar quality solely to keep this safety model finite. Real SAFRB results must retain the separate, non-compensatory service vector, tail-risk and complete-episode accounting, and the matched benchmark protocol. No scalar objective can compensate for a hard-gate failure.

## 4. Invariants in the safe configuration

- TypeOK: all abstract state remains in its declared finite domains.
- HardGatesAreImmutable: recourse cannot change its mandatory proof obligations.
- QualifiedOnlyWhenEveryMandatoryGatePasses: no incomplete proof becomes qualified.
- TypedVerdictMatchesIndependentGateVector: the disposition is consistent with the typed gate vector.
- EveryNoGoodHasExactRejectedEvaluation: each no-good is anchored to an exact rejected receipt.
- NoIndeterminateOrUnsupportedNoGood: missing evidence, timeout and unsupported semantics cannot prune.
- NoGoodReasonMatchesItsGate: physical and authority failures retain their distinct predicates.
- NoGoodSkipsHaveExactScopeProof: a skipped repeat has the exact candidate and scope proof.
- NoProposalRepeatsCurrentExactNoGood: an exact rejected candidate is not proposed again in the same scope.
- NoGeneralizedCutsInExactNoGoodMilestone: this implementation slice admits no generalized cuts.
- AuthorityDenialDoesNotCreatePhysicalClosure: an authority failure cannot mutate the physical model.
- IncumbentIsCurrentQualifiedAndBest: the active incumbent is current, qualified and best among current qualified results.
- IncumbentNeverComesFromANonPass: no non-pass candidate can enter the incumbent.
- ScopeChangeInvalidatesCurrentIncumbent: old-scope qualification is not silently reused in the new scope.

## 5. Deliberately unsafe controls

Two negative configurations are required, and each must fail for its named invariant rather than merely fail to parse or run.

**Generalized-cut overreach.** The model inserts an intentionally unproved cut that excludes the valid higher-quality positive candidate. TLC must produce a counterexample to NoGeneralizedCutsInExactNoGoodMilestone. This demonstrates why the v0.1 implementation admits only candidate-specific no-goods. A future generalized cut needs a validity-domain proof and a separate independent checker.

**Authority converted to physical closure.** After an authority-denial result, the unsafe action creates a physical route closure. TLC must produce a counterexample to AuthorityDenialDoesNotCreatePhysicalClosure. This makes the category error executable rather than merely a documentation warning.

The CI workflow checks the expected invariant name in each negative run's log and requires the trace artifact. A download, parser, tool or unrelated model failure is not an accepted negative-control result.

## 6. Integration path

This model is a refinement contract for the next Rust work, not a replacement for existing owners:

- #7974 owns the bounded physical candidate receipt and model-only replay archive.
- #7914/#7919 own route-capacity composition and actor-visible timing.
- #7921 owns decision-specific evidence basis and current authority verification.
- Mycelix owns identity, provenance, SCITT transparency, witness and revocation/checkpoint evidence.
- #7811/#7812 own portable assurance capsule composition and offline replay.
- #2608 owns the verified-incumbent principle.
- #7882 owns authority-bounded EVSI evidence acquisition.
- #6338/#6533 own cost receipts and complete episode/tail-risk accounting.

The intended implementation sequence after formal-model qualification is:

1. Add a typed verification result at the candidate/decision boundary; do not parse arbitrary error strings into constraints.
2. Emit candidate-specific no-good receipts only for independently replayed, supported contradictions.
3. Bind each no-good to candidate/plan digest, full input-scope digest, verifier build/profile, exact proof receipt, violated predicate and claim scope.
4. Replay no-goods before candidate generation, with exact scope matching; reject stale ones.
5. Preserve historical candidate receipts and failed attempts; maintain current-incumbent validity separately from archive retention.
6. Do not implement generalized cuts until an independent checker validates their derivation and applicability domain.

## 7. Qualification and claim ceiling

At this stage, the model source, finite configurations and expected negative controls are authored. **No TLC pass is claimed** until the exact-head workflow completes, safe state-space exhaustion is observed, both negative controls fail for the expected invariants, and the artifacts are inspected.

Even a future passing TLC run will establish only the invariants of this finite abstraction and its declared candidate/scope classes. It will not prove unbounded search soundness, cryptographic receipt validity, SCITT completeness, legal authority, physical truth, actual route conditions, dispatch permission or delivered beneficiary service. Those remain owner-specific and must be independently replayed at decision time.
