# SAFRB Verification-Guided Recourse v0.1

**Status:** research/architecture specification; no implementation or performance result claimed  
**Tracking issue:** [#7972](https://github.com/Luminous-Dynamics/symtropy/issues/7972)  
**Stack:** [#7965 cross-domain assurance benchmark](https://github.com/Luminous-Dynamics/symtropy/pull/7965)  
**Core dependencies:** #7914, #7915, #7921  
**Reuse:** #7657, #2608, #7882, #7811/#7812, #6338, #6533, #7830, #7375

## 1. Research question

Can an infrastructure planner reach a higher-quality independently qualified decision under the same time and compute budget when independent verifiers return typed, replayable counterexamples and the planner uses only sound, scope-bounded refinements?

The key quantity is not the optimizer's best proposal. It is the best plan that has passed the exact physical, temporal, evidence, authority and service proof obligations by a given deadline.

The proposed outcome is a **verified-performance frontier**: independently qualified service/objective quality versus elapsed time, compute, evidence acquisition cost and verification cost.

This is a composition experiment, not a new optimizer, authority engine, evidence store, EVSI planner, portable capsule or generic verifier.

## 2. Relationship to established work and existing Symtropy owners

The design deliberately reuses several existing foundations:

| Existing work | Reuse boundary |
|---|---|
| #7657 orbital inspection shield | Candidate-set verification, PASS/FAIL/UNKNOWN separation, optimize over admitted candidates; do not copy orbital dynamics code |
| #2608 anytime PCB optimization | Monotone retention of independently verified incumbents; do not build a second general archive |
| #7882 authority-bounded EVSI | Route decision-relevant evidence requests through its closed catalogue, model, calibration and authority envelope |
| #7914/#7915/#7921 | Physical capacity, actor knowledge and decision-specific evidence/authority verification |
| #7811/#7812 | Portable capsule composition, detached integrity envelope and offline replay |
| #6338 | Planner invocation, runtime, compute and monetary cost receipt |
| #6533 | Tail risk, episode completeness, abstentions and rare-event confidence intervals |
| #7830/#7964/#7965/#7375 | Independent benchmark protocol, service vector, fault families and F0-F7 baseline |

The cross-domain contribution to test is composition of these ideas with multi-scenario physical constraints, actor-specific information sets, multi-owner evidence, revocation/authority, non-compensatory beneficiary service obligations and independently replayable recourse.

**Do not claim novelty for CEGAR, shielded planning, verifier-first planning, EVSI or verified-incumbent retention individually.** Those are established concepts and/or already tracked here.

## 3. Why one-pass verification is not enough

A one-pass architecture produces a proposal, rejects it, then leaves the planner to start over without a precise account of what can safely be learned from the failure.

A naive iterative architecture is also dangerous:
- A counterexample from one scenario may be applied incorrectly to every scenario.
- An authority denial may be converted into a physical capacity reduction.
- Missing evidence may be converted into infeasibility.
- A broad cut may exclude valid solutions.
- An optimizer may learn to exploit gaps in the verifier.
- An indeterminate candidate may overwrite a previously verified incumbent.
- Repeated attempts can consume the decision-time budget without improving the best admissible decision.

The loop therefore needs an explicit refinement soundness contract and an anytime result archive.

## 4. State and refinement contract

### 4.1 Candidate verification

Every candidate is checked against the exact frozen decision cohort:

- planner output and action bytes;
- physical world/model and scenario scope;
- actor knowledge and reveal cut;
- evidence basis, provenance and freshness;
- authority and revocation checkpoint;
- claim scope, service interval and beneficiary floors;
- verifier profile and build.

The independent verifier returns a disposition for each mandatory predicate and a complete aggregate result:

| Disposition | Meaning | Permitted next step |
|---|---|---|
| `QUALIFIED` | All required predicates are supported and independently replayed | Add exact candidate to verified-incumbent archive |
| `REJECTED` | Supported contradiction or invalid proof | Candidate no-good or proven refinement |
| `INDETERMINATE` | Required evidence or computation cannot settle the claim | Evidence request, wait, or abstain |
| `UNSUPPORTED` | Requested semantic/profile is outside the verifier's supported scope | Model/provider escalation or abstain |

Timeout, search exhaustion, unavailable checkpoint or missing witness is never a physical infeasibility proof.

### 4.2 Refinement kinds

A failed verification may return one of the following typed next-step recommendations:

- **Candidate-specific no-good:** prevents exact digest repetition; it does not exclude neighboring plans.
- **Sound generalized cut:** excludes a region only when an independent derivation establishes the cut's validity domain.
- **Evidence obligation:** identifies the precise missing or stale proof input and may be sent to #7882 as a candidate acquisition request.
- **Model repair:** identifies a missing, inconsistent or out-of-profile model/evidence mapping; it does not redefine physical reality.
- **Abstain/escalate:** no safe refinement is established.

A verifier finding is not itself a solver cut. A solver cut is a separate artifact requiring proof of soundness.

### 4.3 Scope of cuts

A refinement must carry or reference, through the existing capsule/receipt envelope:
- candidate digest and exact input/model/policy digests;
- verifier build and profile;
- violated predicate and claim scope;
- witness/counterexample and independent replay reference;
- physical, knowledge, authority and decision time coordinates;
- relevant evidence and checkpoint references;
- refinement kind, target solver/model and validity domain;
- independent soundness proof for any generalized cut;
- issuance, consumption and supersession state.

Rules:
1. Exact-candidate no-goods may exclude only the exact candidate digest.
2. A generalized cut is accepted only when an independent checker verifies its derivation and validity domain.
3. A cut derived under one scenario cannot be generalized to other scenarios without proof.
4. Authority failure may constrain only the principal/action/resource/purpose/time/scope covered by the proof. It must not mutate physical capacity.
5. Missing or stale evidence creates an obligation or abstention, not a physical cut.
6. Unsupported physics requires model repair or abstention, not an optimizer penalty.
7. Hard beneficiary floors, service predicates, evidence admission rules and authority policies cannot be weakened during refinement.
8. Refinements are content-addressed, replayable and idempotent; they become stale when a bound model, policy or evidence revision changes.

A soundness checker must be implementation-diverse from the cut producer. For domains where no generalized-cut proof is available, exact-candidate exclusion is the maximum permitted automation.

## 5. Anytime verified incumbents

Reuse #2608's monotone verified-incumbent principle and #7812's immutable portable capsule/offline replay.

The archive retains the exact candidate bytes and the exact proof receipt. A later proposal can replace the displayed incumbent only after it independently qualifies and improves the selected objective/Pareto comparison within the same benchmark cohort.

The archive must:
- retain all rejected, indeterminate, malformed and timed-out proposals for denominator completeness;
- never replace a verified candidate with an unqualified one;
- keep historical qualification immutable;
- mark current applicability stale after relevant evidence, authority, model or physical-state changes;
- require re-verification before a historical incumbent is considered current;
- separate “qualified for the declared model” from field qualification and permission to dispatch.

An always-abstain or reject-all implementation must fail positive controls. Incumbent retention must not hide a growing stale-state exposure.

## 6. Algorithm

1. **Freeze cohort.** Pin data, source/model versions, scenario set, service floors, timebase, decision actor/purpose, authority snapshot, evidence cutoff, solver, hardware and wall-clock budget.
2. **Propose.** Generate a bounded candidate batch using the selected external optimizer or policy.
3. **Verify independently.** Check physical feasibility, temporal capacity, non-anticipativity, beneficiary service, evidence/provenance and authority. Run checks concurrently only where dependency ordering allows it.
4. **Aggregate without compensation.** Retain all sub-claim results. A failed/unknown hard predicate cannot be offset by objective quality, probability, another source or a high EVSI.
5. **Archive.** Put only fully QUALIFIED exact candidates into the verified-incumbent archive with a portable capsule/receipt.
6. **Classify feedback.** Produce exact no-good, independently proven cut, evidence obligation, model repair or abstention.
7. **Acquire only through owner permissions.** Route evidence requests to #7882. Its recommendation is non-binding and does not admit evidence or authorize physical testing.
8. **Refine and re-solve.** Consume only current, independently justified refinements under the remaining budget; do not change hard requirements.
9. **Stop at deadline.** Return the best still-applicable verified incumbent, or explicit no-qualified-candidate/indeterminate state, with full proposal/refinement/cost accounting.

No live dispatch or infrastructure mutation is in scope.

## 7. Benchmark tournament

All arms use identical cohorts, planner implementation, solver version, candidate privileges, hardware, seeds, compute/time budget, verifier and initial evidence.

| Arm | Method | Purpose |
|---|---|---|
| A | Optimizer only | Optimization baseline, not an assurance result |
| B | Optimizer + one-pass post-hoc verification | Cost/quality of reject-only assurance |
| C | Verifier feedback as diagnostics only | Value of counterexample explanations |
| D | Candidate-specific no-goods | Value of safe exact-repeat prevention |
| E | Independently proven generalized cuts | Value of sound refinement |
| F | E + monotone verified incumbent | Value of anytime retention |
| G | F + #7882 EVSI acquisition recommendations | Value of decision-relevant new evidence |
| H | Exhaustive tiny-instance and perfect-information oracle | Correctness/reference upper bounds only |

The oracle is not an operational policy. It must not receive credit as a deployable baseline.

### 7.1 Scoreboards

Never collapse the results into a single weighted score.

**Verified decision quality**
- best independently qualified service/objective value at fixed t and compute budget;
- qualified safe service-hours and beneficiary-floor deficits;
- verified performance versus time/cost frontier;
- regret against exhaustive and clairvoyant references, clearly distinguished.

**Assurance correctness**
- false-qualified and false-rejected rates;
- false cut and false-prune rate;
- accepted generalized-cut replay rate;
- physical violations, pre-reveal/pre-eligibility leakage and unauthorized action claims;
- positive-control acceptance and abstention coverage.

**Search/refinement quality**
- time to first qualified incumbent;
- candidate throughput and verifier calls;
- useful versus spurious counterexample rate;
- repeat-candidate rate, redundant-cut rate and refinement rounds;
- repair success by reason-code family;
- incumbent regression/staleness detection.

**Operational cost**
- planner, verifier, evidence acquisition and replay latency separately;
- P50/P95/P99 end-to-end wall time;
- CPU/GPU, memory, energy and provider/tool cost;
- unresolved exposure duration and delay cost.

Use #6338 and #6533 for cost and complete-episode accounting. Missing provider metrics remain UNKNOWN, not zero. Keep unsupported, abstained, timed-out and incomplete episodes in the denominator.

### 7.2 Frozen adversarial cases

- Invalid generalized cut creates false infeasibility.
- One-scenario counterexample is incorrectly generalized across scenarios.
- Missing capacity evidence is treated as zero physical capacity.
- Permission denial is treated as route closure.
- Revocation is effective before the actor receives notice.
- Missing/stale checkpoint is treated as active authority.
- Same issuer/sequence divergent roots are not detected.
- Scenario IDs or hidden future facts leak into policy information sets.
- Spurious counterexample is treated as concrete.
- Candidate digest changes while an old refinement is reused.
- Model/policy revision occurs while an old cut remains active.
- Verifier omission is exploited by the optimizer.
- Timeout/search exhaustion is reported as infeasibility.
- Invalid candidate overwrites a valid incumbent.
- Authority/evidence changes after qualification but historical receipt is overwritten.
- Reject-all and always-abstain baselines appear successful because positives are absent.

## 8. Proposed acceptance targets

These are prospective targets, not achieved results.

- Zero false QUALIFIED decisions in frozen independent hard negatives.
- Zero false generalized cuts and zero false pruning in the supported sound-cut corpus.
- 100% independent replay of accepted candidate receipts and consumed generalized-cut proofs.
- 100% preservation of hard constraints across refinement rounds.
- 100% prevention of invalid candidate overwrite of a verified incumbent.
- At least 99% acceptance of supported positive controls, with unsupported controls separately reported.
- At least 10% improved verified incumbent service/regret under matched compute budgets versus one-pass post-hoc verification, or strictly better time-to-first-qualified with no quality regression.
- P95 combined assurance cost within the declared decision-time budget; report absolute latency and resource use.
- Exact independent sample counts, root-cause families, confidence intervals and complete denominators for every result.

No target is a field-service or dispatch qualification.

## 9. State-of-the-art positioning

The design borrows rather than rebrands established techniques:

- **CEGAR:** counterexamples refine an abstraction only when the counterexample/refinement relation is sound. Spurious counterexamples must be distinguished from concrete violations.
- **Counterexample-guided conformant planning:** candidate plans can be challenged by counterexamples to the sampled belief state.
- **Verifier-first planning:** Plan-Then-Verify (Benedykciuk et al., *Applied Sciences*, 1 November 2026) demonstrates a bounded deterministic feasibility gate and one bounded repair pass for static LLM-generated SOPs. Its published Core-60 results are static conformance/abstention measurements, not real tool execution or physical infrastructure validation.
- **Shielded planning:** #7657 owns an independent candidate-set shield and verified-performance tournament in orbital inspection.
- **Anytime verified incumbents:** #2608 owns the monotone verified-clean incumbent principle.
- **EVSI:** #7882 owns authority-bounded evidence acquisition under explicit decision utility and a closed action catalogue.

The question is whether a cross-domain infrastructure composition can improve the verified-performance frontier while preserving stronger semantics: real physical timelines, scenario-specific constraints, actor knowledge, current authority, evidence lineage and beneficiary service floors.

No claim of beating SOTA is justified until the matched tournament is run. The intended advantage is not raw objective value; it is a higher quality of *independently supported decisions* at the same operational budget.

## 10. Standards and reusable interfaces

- Reuse the #7375 non-compensatory service vector; never add weighted compensation across mandatory service dimensions.
- Reuse #7812 portable capsule and detached integrity model for exact decision packaging.
- Reuse Mycelix #6530's SCITT-compatible signed-statement and verifiable-receipt adapter; do not create a second transparency service/VDS.
- Reuse Mycelix #5942's witnessed SCITT split-view model, #6402's witness failure-domain governance and #4839's exact-anchor witness agreement. SAFRB consumes the verified witness-policy/checkpoint result rather than selecting a new universal witness quorum.
- Reuse Mycelix #1252's separation of issuer contradiction, TS fork and federation-view divergence; preserve conflicts as evidence states rather than last-write-wins.
- Reuse Mycelix #5904's pairwise common-mode dependency graph for source independence; do not build a second sensor/provenance independence registry.
- Reuse Mycelix #6840's issuer-scoped revocation checkpoint and #6834's as-of event interpretation. A missing or stale checkpoint cannot establish active authority.
- Reuse W3C PROV-DM to describe source entities, derivations and agents; provenance syntax alone does not prove truth or source independence.
- Reuse RFC 9943 (SCITT) for signed statements, receipts and VDS transparency semantics. RFC 9162 provides useful CT inclusion/consistency proof patterns where the chosen SCITT VDS profile uses them; it is not a parallel protocol.
- Reuse Cedar's principal/action/resource/context authorization request model as a policy-engine boundary, not as physical feasibility or legal-authority proof.
- Preserve NIST's TIDAL/VVUQ and integration-testbench alignment in #7965.

## 11. Delivery sequence

**P0 — contract review:** map every field and state to existing #7914/#7915/#7921, #7812, #7882, #6338 and #6533 contracts. Resolve gaps without cloning owners.

**P1 — tiny exact model:** implement a bounded candidate loop for existing small mobility instances. The independent oracle exhaustively enumerates candidates and validates candidate-specific no-goods.

**P2 — sound-cut lane:** add only one mathematically justified cut family at a time. Require a second implementation to verify the cut before consumption.

**P3 — verified incumbent:** integrate the existing monotone archive semantics and test restart, revalidation and stale evidence/authority.

**P4 — evidence-directed lane:** connect #7882's recommendation interface; charge all acquisition and review latency/cost.

**P5 — cross-domain tournament:** mobility first, then grid restoration and water/logistics. Keep physical validation scope separate.

Rust implementation must use the repository-pinned toolchain. Exact-head formatting, Clippy, tests and portable independent conformance must run after every commit. No source rewrite should be claimed qualified merely because the spec is complete.

## 12. References

- Clarke, Grumberg, Jha, Lu and Veith, [Counterexample-Guided Abstraction Refinement](https://www.cs.cmu.edu/~emc/papers/Papers%20In%20Refereed%20Journals/Abstraction%20and%20counterexample-guided.pdf).
- Grastien and Scala, [CPCES: A planning framework to solve conformant planning problems through a counterexample guided refinement](https://doi.org/10.1016/j.artint.2020.103271), *Artificial Intelligence* 284 (2020), 103271.
- Benedykciuk et al., [Plan-Then-Verify: Verifier-First Planning for Early Feasibility Validation in LLM Agent Systems](https://doi.org/10.3390/app162110828), *Applied Sciences* 16(21), 10828 (published 1 November 2026).
- NIST, [Super Intelligence for Manufacturing / TIDAL](https://www.nist.gov/programs-projects/super-intelligence-si-manufacturing).
- W3C, [PROV-DM](https://www.w3.org/TR/prov-dm/).
- IETF, [RFC 9943: SCITT](https://www.rfc-editor.org/rfc/rfc9943.html).
- IETF, [RFC 9162: Certificate Transparency Version 2.0](https://www.rfc-editor.org/rfc/rfc9162.html).

---

**Decision:** SAFRB should optimize the quality and time-to-first of independently qualified decisions. A verifier may guide a search, but only a separately proven refinement may constrain future search; missing evidence and missing authority remain unresolved proof obligations, not physical infeasibility.