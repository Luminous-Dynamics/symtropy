# SAFRB Cross-Domain Evidence Assurance Benchmark v0.1

**Status:** research contract; proposed protocol and targets, not achieved results  
**Parent:** [SAFRB service-assurance vector and matched benchmark protocol](https://github.com/Luminous-Dynamics/symtropy/pull/7375)  
**Tracking:** [#7964](https://github.com/Luminous-Dynamics/symtropy/issues/7964)  
**Dependencies:** #7914, #7915, #7921; Mycelix #6834 and #6840

## 1. Purpose

Extend the existing SAFRB service-assurance benchmark from its initial fuel/service-resilience application into a solver- and vendor-neutral decision-assurance benchmark for transport, electricity, water, logistics and industrial operations.

This document deliberately reuses the parent protocol's non-compensatory service vector, matched planner/assurance/independent-verifier comparison and physical qualification ladder. It does not create a competing weighted score or a second service evaluator.

The benchmark asks a different question from an optimizer leaderboard:

> Given the same proposed action and the same operational evidence, can an independent verifier reconstruct the physical claim, the decision-maker's knowledge, the evidence lineage, the applicable authority and the service consequences—and reject a decision when any required proof is missing, stale, revoked, out of scope or manipulated?

## 2. Assurance object and synchronized state

A decision proof obligation is:

\[
D = (A, W, K, E, P, C, R)
\]

where:

- \(A\): exact action and plan digest;
- \(W\): physical world state and effective intervals;
- \(K\): actor-specific observable and admitted knowledge at decision time;
- \(E\): evidence basis, source bytes, lineage, admission and freshness;
- \(P\): actor identity, purpose, resource scope, authority and revocation state;
- \(C\): claim scope, service boundary, beneficiaries and obligation interval;
- \(R\): independent replay and verifier receipt.

These are synchronized but non-substitutable state machines.

| State | Governing time | Example | Must not be confused with |
|---|---|---|---|
| Physical effect | effective_from / effective_until | Corridor capacity derated at t=4 | Sensor observation |
| Observation | observed_at | Sensor detects derating at t=6 | Physical onset |
| Admission | admitted_at | Source and schema checks complete at t=7 | Actor eligibility |
| Actor eligibility | eligible_from | Dispatcher may rely on evidence at t=8 | Issuer authority |
| Authority | authority effective interval | Permission revoked at t=5 | Revocation notice delivery |
| Notice | notice_visible_at | Dispatcher learns of revocation at t=9 | Revocation effective time |
| Decision | decision_at | Dispatch policy commits at t=6 | Later evidence |
| Claim | claim interval | Service must be maintained t=6..t=12 | Point-in-time action |

A physical restriction applies from its physical effective time even if nobody has observed it. A policy may use only information eligible to that actor at its decision boundary. A decision cannot be qualified merely because a revocation notice has not yet reached the actor: authority is evaluated as of the decision time independently of notice visibility.

## 3. Evidence lineage and source independence

### 3.1 Provenance graph

Represent evidence lineage as a directed acyclic graph of entities, activities and responsible agents. Each node carries a canonical identity and content digest; each edge describes generation, derivation, transformation, aggregation, calibration, signing or admission.

Use W3C PROV-DM as the conceptual interoperability model, not as a substitute for domain-specific evidence semantics. Map SAFRB evidence records to PROV entities, derivation activities and responsible agents while retaining typed domain fields for physical subject, unit, quantity boundary, timebase, calibration interval, issuer and claim role.

### 3.2 Independence is a graph property

Do not count records as independent merely because they have different IDs, signatures, vendors or storage locations.

The evaluator must detect declared common ancestry, including:
- the same raw sensor sample copied into multiple systems;
- multiple feeds derived from one upstream provider or dataset;
- common calibration equipment or calibration certificate;
- the same model output republished by different organizations;
- the same issuer signing multiple statements about one underlying observation;
- transformed or aggregated records whose parent set is incomplete.

A source-independence claim must state the independence model and the level at which independence is asserted. Cryptographic uniqueness proves byte identity or signer identity under a key model; it does not prove independent physical observation.

### 3.3 Provenance attack corpus

Include relabelled evidence, digest substitution, byte mutation, omitted parents, forged derivation edges, cycles, shared calibration, common upstream data, replayed attestations and false quorum construction. The independent verifier reconstructs the provenance graph from source records and rejects inconsistent or incomplete lineage.

## 4. Authority and revocation contract

Model authorization requests with explicit principal, action, resource and context (PARC), including purpose, decision time, service interval, geography, resource identity and claim scope.

Cedar's authorization model is a useful reference for policy separation, schema validation and default-deny semantics. SAFRB must not assume that a generic Allow result proves physical feasibility, evidence authenticity, issuer checkpoint freshness or service qualification. It consumes an independently verifiable authority receipt and checks that the receipt covers the exact decision.

The authority proof must bind:
- actor/principal identity and authenticated agent;
- action and declared purpose;
- resource identity and canonical physical subject;
- region, role and organizational scope;
- decision time and intended service interval;
- policy/schema version and determining policy references;
- issuer authority and revocation checkpoint;
- evidence IDs/digests that the decision relies upon.

### 4.1 Issuer checkpoint semantics

Mycelix #6834 supplies local as-of effective-time interpretation and distinguishes `RecordObserved` from `NoRecordObserved`. Mycelix #6840 tracks issuer-declared versioned checkpoints. The benchmark must preserve the boundary: a credential-level DHT query cannot prove issuer-feed completeness from absence alone.

A checkpoint proof should bind issuer DID, list/namespace scope, monotonic sequence, event-set digest or Merkle root, latest included event sequence, source action hashes, issuer authority, publication/recording time, supersession pointer and declared propagation/freshness limits.

The verifier must reject:
- missing checkpoint or uncovered credential namespace;
- stale checkpoint at the decision cutoff;
- sequence rollback;
- same-sequence divergent roots (fork);
- omitted or unavailable included events;
- invalid issuer signature/authority;
- broken supersession;
- relabelled credential identity;
- future-effective reinstatement used before its effective boundary.

Historical as-of verification may accept a superseded checkpoint only when it is proven to be the correct checkpoint for that historical cutoff. It must not accept it as current.

### 4.2 Transparency-log integration and anti-equivocation

**Do not implement a new transparency service, VDS, Merkle format, witness committee or universal source-independence registry in SAFRB.** Mycelix already owns the relevant primitives and contracts. SAFRB's responsibility is to bind their exact, independently verified outputs to the evidence items and decisions whose claims rely on them.

Reuse these owners:

- Mycelix #6530: SCITT-compatible signed-statement/receipt integration into PCOE evidence graphs. Consume the signed statement, verifiable receipt, VDS inclusion/consistency state and exact statement identity. A registration receipt proves inclusion under a TS profile; it does not prove physical truth, legal authority or service.
- Mycelix #5942: Pulse witnessed-SCITT split-view/anti-equivocation model, including the explicit distinction between append-only/inclusion proofs and consistent views across clients.
- Mycelix #6402: witness governance, exact-context gate quorum, and administrative/build/runner/source failure-domain independence. Distinct keys are not necessarily independent witnesses.
- Mycelix #4839: independent witness agreement on exact anchor manifest version/digest/predecessor.
- Mycelix #1252: separate issuer contradiction, transparency-service fork and federation-view divergence; preserve conflicting valid histories instead of last-write-wins.
- Mycelix #5904: pairwise common-mode source-dependency evidence and explicit UNKNOWN dependency relationships. SAFRB should consume this graph rather than clone sensor calibration, identity, time-source or common-mode registries.
- Mycelix #6840: issuer-scoped, versioned revocation checkpoints and as-of status completeness. The checkpoint adapter must bind this to #6834's event-effective and lookup-state semantics.

RFC 9943 (SCITT) is the primary interoperability boundary. Its VDS requirements already include append-only, non-equivocation and replayability. RFC 9162 is a useful CT-style implementation/proof reference for suitable VDS profiles, not a reason to invent another log or override SCITT's chosen VDS.

### 4.3 SAFRB checkpoint-consumption contract

For each decision evidence item, the SAFRB receipt references the exact Mycelix-native statement, registration receipt, checkpoint, witness-policy digest, verified witness set, independence/failure-domain result, coverage namespace, freshness/currentness result and revocation as-of result. SAFRB independently checks the mapping from these source-owner receipts to the claim, physical resource, actor, purpose and decision interval; it does not reimplement their signature, DHT, SCITT, witness or source-independence engines.

Preserve three separate equivocation classes from #1252:
1. issuer contradiction: two valid but conflicting issuer statements;
2. transparency-service fork: different accepted histories/checkpoints for the same service/log scope;
3. federation-view divergence: different current views due to lag, partition or intermediary behavior.

Each is a first-class conflict/unknown state. None is resolved by highest timestamp, last-write-wins, record count, model preference or a simple majority unless a separately qualified domain authority rule explicitly says so.

Do not claim universal non-equivocation from one witness, a single DHT query or an inclusion proof. If the required Mycelix receipt/profile, witness policy, checkpoint freshness or namespace coverage is unavailable, SAFRB returns `INDETERMINATE`/`UNSUPPORTED`; it must not infer current authority or qualify the dependent decision.

## 5. Typed decision dispositions

Keep decision assurance separate from physical optimization status.

| Disposition | Meaning |
|---|---|
| `QUALIFIED` | Every required physical, knowledge, evidence, authority and claim check is supported and independently verified for the declared scope |
| `REJECTED` | A supported check positively contradicts a required claim or detects an invalid proof |
| `INDETERMINATE` | Evidence or computation is insufficient to settle a required predicate |
| `UNSUPPORTED` | The requested claim exceeds the verifier's declared semantic or implementation scope |

A missing authority checkpoint does not set physical capacity to zero. A permission denial does not establish physical infeasibility. Search exhaustion is not an infeasibility proof. A valid optimizer result is not a qualified operational decision.

The top-level decision may be qualified only if every mandatory predicate is qualified. Any rejected mandatory predicate rejects the claim; any unresolved mandatory predicate prevents qualification. Preserve the vector of sub-results so operators can identify exactly which obligation failed.

## 6. Benchmark scoreboards

Do not collapse these into one scalar.

| Scoreboard | Primary measures | Comparator |
|---|---|---|
| Optimizer | objective, feasible quality, optimality gap, runtime, memory | VROOM, OR-Tools, HiGHS, PyPSA, applicable commercial MIP |
| Semantic correctness | false feasibility/infeasibility, temporal leakage, non-anticipativity, status semantics | exhaustive tiny-instance oracle, independent implementation |
| Evidence assurance | provenance integrity, source dependence, freshness, revocation, authority scope, checkpoint rollback/fork | known-truth and adversarial proof corpus |
| Operational service | safe service-hours, beneficiary floor deficits, restoration, relapse, decision regret, lifecycle cost | matched planner-only and assurance-enabled runs |
| Integration | source-to-decision latency, adapter effort, portability, verifier overhead, data coverage | identical source exports and planner output bytes |

### 6.1 Optimizer comparators

- **Routing:** VROOM and OR-Tools on Solomon, Li & Lim and time-dependent routing instances. Blauth et al. (2024) is a useful real-road/time-dependent family, but its delivery instances use an unlimited homogeneous uncapacitated fleet. Preserve original instances and publish infrastructure extensions separately.
- **Energy:** PyPSA deterministic and stochastic formulations, including CVaR where applicable. PyPSA already implements scenario-indexed two-stage stochastic optimization; SAFRB's novelty claim must not be stochastic recourse. Compare evidence/authority assurance around identical investment and dispatch outputs.
- **Flow:** DIMACS Network Flows 2.0 and modern application-derived cases for kernel performance; do not use historical easy instances as evidence of field superiority.
- **Industrial data:** historian/OT exports and documented API boundaries. AVEVA PI, Siemens Gridscale X and Schneider EcoStruxure Microgrid Advisor are integration comparators, not presumed deficient products. Test whether SAFRB adds independent evidence continuity and decision replay across system boundaries.

### 6.2 NIST alignment

Align the benchmark vocabulary and artifacts with NIST's 2026 Super Intelligence for Manufacturing / TIDAL agenda: layered intelligence, human-machine teaming, contextualized OT data, integration testbeds and digital-twin VVUQ. NIST identifies benchmark harness/toolkit work as FY28 work; this is an opportunity for compatible measurement contributions, not evidence that a completed public suite already exists.

## 7. Matched F0-F7 assurance ablation

Freeze the optimizer, input, solver version, hardware, time budget, seed, observation cutoff and exact planner output bytes.

| Arm | Added assurance capability |
|---|---|
| F0 | Optimizer output only |
| F1 | Typed schema and model validation |
| F2 | Physical capacity, route/corridor and service-floor verification |
| F3 | Actor-specific knowledge, reveal/expiry and non-anticipativity |
| F4 | Evidence integrity, provenance, freshness and revocation |
| F5 | Decision-specific purpose/resource authority and issuer checkpoint |
| F6 | Independent end-to-end decision reconstruction and replay |
| F7 | EVSI-guided evidence acquisition and refresh |

Measure each layer's marginal change in false-qualified decisions, valid-positive rejection, service outcomes, regret, acquisition cost and P50/P95/P99 latency. Failed runs, abstentions, unsupported cases and missing evidence remain in the denominator. F7 must include acquisition and verification delay; a perfect-information oracle is an upper bound, never an operational policy.

## 8. Fault families and statistical discipline

Create independent base cases and held-out fault families across:
1. physical capacity, asset identity and shared-corridor constraints;
2. observation, admission, eligibility, expiry and effective-time ordering;
3. actor, purpose, resource, role, region and service-interval authority;
4. source-byte, digest, parent-lineage and common-source dependence;
5. checkpoint staleness, rollback, fork, missing events and scope;
6. clairvoyance, information-set split/merge and action/plan/beneficiary mutation;
7. service restoration, correlated outages, queue spillover and recovery relapse.

Report base-case count, independent fault-family count, mutation count and clustering assumptions separately. Repeatedly mutating a small number of fixtures does not create independent statistical trials.

For zero observed adverse outcomes in n genuinely independent Bernoulli trials, report the exact one-sided 95% Clopper-Pearson upper bound:

\[
p_{upper}=1-0.05^{1/n}.
\]

Reuse the preregistered sample-size arithmetic in Symtropy #7830 rather than creating a competing confidence-bound protocol:
- n = 299 independent positive controls with zero false rejections gives an upper bound below 1%;
- n = 2,995 independent negative controls with zero false-qualified events gives an upper bound below 0.1%;
- n = 29,956 independent trials with zero adverse outcomes gives an upper bound below 0.01%.

These are per-claim/per-critical-stratum interpretations, not a license to aggregate correlated root-cause siblings. Root-cause siblings, generated mutations and multiple copies of one fixture do not increase independent n. For clustered or shared-root cases, use cluster-aware estimates and do not apply the independent-trial bound. A zero denominator is NOT_ESTIMABLE, never PASS.

### 8.1 Calibration and selective prediction

Probabilistic predictions and deterministic proof checks are different outputs.

For probabilistic outage/service-risk predictions, report Brier score, log loss, reliability diagrams, calibration error and performance under distribution shift. For service intervals, report empirical coverage and interval width. For abstaining systems, report selective risk versus coverage and false-qualified rate conditional on evidence age, completeness, source dependence and shift.

A calibrated probability is not a proof of authority or physical truth. A proof receipt is not a calibrated forecast.

## 9. Proposed acceptance targets

These are prospective targets, not achieved results.

- Zero false `QUALIFIED` decisions in the frozen supported hard-negative corpus.
- Zero physical-capacity violations and zero pre-reveal/pre-admission/pre-eligibility policy leakage.
- 100% rejection of supported action, plan, evidence, provenance, authority and checkpoint mutations.
- 100% detection of declared checkpoint rollback/fork and common-source quorum attacks.
- At least 99% acceptance of valid positive controls; report unsupported and indeterminate controls separately.
- Publish calibration, interval-coverage and selective-risk curves rather than one universal confidence threshold.
- P95 verifier plus authority-check overhead within 10% of the reference decision-time budget; also report absolute latency and resource use.
- At least 10% decision-regret reduction or equivalent service-floor improvement in matched operational cases; 20% stretch target. Report confidence intervals and per-beneficiary outcomes.
- Reproduce all results from versioned fixtures, source/data/solver/evaluator digests, seeds, hardware and machine-readable receipts.

## 10. Portability and implementation boundaries

Use existing standards and components where they fit:
- W3C PROV-DM for provenance entities, activities, derivations and agents;
- OpenTelemetry event semantics for timestamped lifecycle/state-change observations, retaining both event time and observed/received time;
- Cedar or equivalent typed policy evaluation as an authorization engine reference, with default-deny and schema validation;
- SLSA/in-toto attestation concepts for artifact provenance and verifiable predicate envelopes.

These are interoperability references, not claims of conformance. SAFRB's domain-specific contribution is the binding of those records to physical subjects, evidence eligibility, decision scope, service obligations and independent replay.

Adapters must consume documented exports or public interfaces. Do not infer private vendor API behavior. Start with reproducible file/API adapters for PyPSA and VROOM/OR-Tools, then add OT historian and grid/microgrid integration profiles. Preserve source licensing; the Blauth2024/MAMUT family is non-commercial (CC BY-NC 4.0) and must not be included in commercial distributions without separate license review.

## 11. Qualification ladder and claim ceiling

Advance through:
1. frozen synthetic known-truth fixtures;
2. independent exhaustive and mutation testing;
3. historical/replay datasets with documented provenance;
4. software-in-the-loop adapters;
5. controller/operator-in-the-loop under approved test conditions;
6. hardware-in-the-loop and domain-specific VVUQ;
7. field commissioning and periodic requalification.

A successful synthetic benchmark qualifies only the declared synthetic profile. It does not establish source authenticity, legal authority, global DHT completeness, asset condition, field service or dispatch permission. Every public report must label each result as implemented, structurally specified, CI-qualified, replay-qualified, HIL-qualified or field-qualified.

## 12. Research references

- Symtropy #7830, [independently preregistered assurance benchmark v0.3](https://github.com/Luminous-Dynamics/symtropy/issues/7830), for exact Clopper-Pearson sample-size arithmetic and blinded root-cause-family holdouts.
- NIST, [Super Intelligence (SI) for Manufacturing](https://www.nist.gov/programs-projects/super-intelligence-si-manufacturing), 2026.
- NIST, [Digital Twins Workshops Summary Report / NISTIR 8620](https://www.nist.gov/publications/digital-twins-workshops-summary-report), 21 July 2026.
- Blauth et al., [Vehicle routing with time-dependent travel times: Theory, practice, and benchmarks](https://www.sciencedirect.com/science/article/pii/S1572528624000276), Discrete Optimization 53 (2024), 100848.
- PyPSA, [Stochastic optimization documentation](https://docs.pypsa.org/latest/user-guide/optimization/stochastic/).
- W3C, [PROV-DM: The PROV Data Model](https://www.w3.org/TR/prov-dm/).
- OpenTelemetry, [Semantic conventions for events](https://opentelemetry.io/docs/specs/semconv/general/events/).
- Cedar, [Authorization semantics](https://docs.cedarpolicy.com/auth/authorization.html) and [policy validation](https://docs.cedarpolicy.com/validation.html).
- SLSA, [Build provenance specification](https://slsa.dev/spec/v1.2/provenance).
- IETF, [RFC 9943: An Architecture for Trustworthy and Transparent Digital Supply Chains](https://www.rfc-editor.org/rfc/rfc9943.html).
- IETF, [RFC 9162: Certificate Transparency Version 2.0](https://www.rfc-editor.org/rfc/rfc9162.html).

---

**Decision:** SAFRB should be evaluated as a vendor-neutral assurance plane that makes infrastructure decisions reconstructable and falsifiable. It should not claim to replace specialist optimizers, operational historians, protection systems, or human authority.