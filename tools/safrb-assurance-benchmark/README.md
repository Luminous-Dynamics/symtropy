# SAFRB Assurance Benchmark Core v0.1

**Parent:** [#7964 — cross-domain evidence-assurance benchmark](https://github.com/Luminous-Dynamics/symtropy/issues/7964)  
**Specification:** [#7965 — cross-domain assurance benchmark v0.1](https://github.com/Luminous-Dynamics/symtropy/pull/7965)  
**Implementation task:** [#8003 — immutable cohorts and matched F0–F7 / R0–R5 experiments](https://github.com/Luminous-Dynamics/symtropy/issues/8003)  
**Reuse:** #7830 statistical preregistration, #7375 service vector, #6338 planner/cost receipts, #6533 episode and tail-risk accounting.

## Purpose

This crate validates experiment identity, arm configuration, episode lineage and paired-comparison integrity. It is not a solver, verifier, authority engine, evidence registry, statistical estimator or service scorer. It carries content digests and references to the existing owner-native contracts.

The first implementation milestone is deliberately an **experiment-integrity core**, not a claim that the full cross-domain benchmark has been executed.

## Immutable cohort

The CohortManifest binds:
- source commit and preregistration reference;
- dataset, case, scenario, physical model, policy, evidence and authority/checkpoint digests;
- optimizer build/configuration, verifier build/profile, hardware and adjudicator profiles;
- sealed holdout commitment;
- operational deadline and wall-clock/compute budgets;
- fixed replicate seeds;
- independent root cases, root-cause-family labels and derived mutation lineage;
- exact F0–F7 and R0–R5 arm declarations.

The canonical cohort digest sorts order-insensitive collections before hashing. Reordering a list cannot create a different experiment identity. Unknown JSON fields are rejected by Serde, and portable JSON Schemas are versioned with additionalProperties=false.

### Statistical denominator separation

The contract keeps separate:
- independent root-case count;
- root-cause-family count;
- positive-control count;
- hard-negative count;
- boundary/calibration/holdout counts;
- derived mutation count;
- replicate-seed count.

Generated siblings and repeated seeds never increase the independent root-case count. independence_basis_sha256 is a commitment used to detect known duplicate origins; it does **not**, by itself, prove statistical independence. Root-cause-family clustering and the exact interval/sample-size protocol remain with #7830.

Every declared root requires a content commitment to adjudicated truth. The truth itself stays outside the planner-facing receipt. The cohort has explicit holdout roots and a separate sealed holdout commitment.

## Assurance axis F0–F7

F0–F7 is a cumulative assurance ladder. Its exact enabled-layer vector is validated:

| Arm | Layers added |
|---|---|
| F0 | Optimizer output only |
| F1 | Typed model/schema validation |
| F2 | Physical capacity and service floors |
| F3 | Actor knowledge and non-anticipativity |
| F4 | Evidence provenance, freshness and revocation |
| F5 | Current authority and issuer checkpoint |
| F6 | Independent end-to-end reconstruction |
| F7 | F6 plus authorized EVSI evidence acquisition |

F0–F5 are ablation/diagnostic arms and cannot earn qualified-plan or beneficiary-service credit. Only F6/F7 are eligible to supply the full decision-level qualification outcome, and even those arms earn credit only when every required proof predicate actually passes.

For a given case and replicate seed, F0–F7 must evaluate the **same initial candidate-output digest**. F0–F6 are fixed-output assurance ablations: a final output digest, when present, must remain equal to the initial candidate digest. F7 may differ after its independently logged, authorized evidence-acquisition/replanning step. Acquisition/review time and cost must be charged to F7.

## Recourse axis R0–R5

The recourse strategy comparison holds the strongest supported mandatory verification profile constant:

| Arm | Strategy | v0.1 contract |
|---|---|---|
| R0 | Reject/restart, no retained incumbent | Executable baseline |
| R1 | Typed diagnostics only | Executable baseline |
| R2 | Exact candidate+scope no-goods | Requires a versioned no-good contract digest |
| R3 | Generalized cuts | Not admissible until independent checker digest is supplied |
| R4 | Monotone verified-incumbent retention | Requires incumbent contract digest |
| R5 | R4 plus authorized EVSI evidence acquisition | Requires incumbent and EVSI profile digests |

The default manifest fixture marks R3 not_admissible. The validator rejects an R3 run receipt unless its arm is declared executable with an independent cut-checker digest. No run is silently attributed to an unavailable capability.

## Run receipts and complete episode accounting

Each EpisodeRunReceipt binds:
- cohort digest, case and parent root;
- replicate seed, axis and arm;
- exact initial candidate digest and optional final digest;
- disposition (completed, incomplete, timed_out, abstained, malformed, infrastructure_failed);
- references to verifier and adjudication receipts;
- measured planner, verifier and acquisition time, CPU, energy and provider cost.

Optional cost values preserve the difference between None (unknown/unmeasured) and Some(0) (measured zero). Missing cost is never rewritten to zero.

validate_cohort_episode_coverage requires one receipt for every declared case × seed × executable arm. It rejects missing/duplicate/unexpected episodes. A timed-out or abstained receipt still satisfies accounting coverage; it does not count as a successful decision. This is denominator integrity, not scoring.

The helper deliberately requires full cohort coverage. Any later intentional sub-cohort/holdout protocol must be declared as a separate versioned manifest policy rather than quietly dropping rows.

## Current limits / next work

This v0.1 core does not yet:
- execute PyPSA, OR-Tools or VROOM;
- independently adjudicate hidden truth;
- score regret, service vectors, tail risk or calibration;
- calculate confidence intervals (reuse #7830);
- ingest #6338 or #6533 receipts beyond their references;
- implement a sealed-holdout execution firewall;
- execute R2 search refinement or R4/R5 incumbent logic.

Next implementation steps:
1. Add a deterministic tiny known-truth cohort fixture and independent adjudicator interface.
2. Bind actual planner execution and cost receipts from #6338 and episode/tail-risk outputs from #6533.
3. Build a paired F0–F7 evaluator over the exact same frozen candidate bytes.
4. Add R0/R1/R2/R4/R5 execution after their owner-native contracts qualify; R3 stays disabled until a separate checker is independently validated.
5. Add public routing and energy adapters while preserving original CVRPLIB, OR-Tools/VROOM and PyPSA task semantics. Assurance-on-identical-output remains a separate scoreboard.

A successful manifest validation proves only that the declared experiment is internally well-formed. It does not prove that a root is truly independent, that a source dataset is physically representative, that an optimizer is correct, or that SAFRB outperforms any SOTA or industry system.


EVSI arms require a measured evidence-acquisition elapsed value, including an explicit measured zero when no acquisition was needed. A null/absent acquisition duration is not accepted for F7 or R5. Other arms cannot silently attach acquisition latency and make it appear that acquisition occurred outside the EVSI treatment.


## Frozen tiny cohort fixture

The first machine-readable example is `fixtures/tiny-cohort-v0.1.json`. It includes positive and hard-negative controls, a sealed holdout root, a derived mutation, one fixed replicate seed, the complete F0–F7 ladder, and R0–R5 with R3 explicitly not admissible. A Rust test deserializes the fixture through the strict type, validates it, and checks the independent-root, family, mutation and replicate denominators. The fixture is a structural known-answer example, not a measured benchmark result.


## Sealed evaluator manifest vs blinded participant view

The CohortManifest is an **evaluator-only** artifact. It contains root IDs, root-cause families, positive/hard-negative/boundary/calibration/holdout roles, mutation parentage and commitments to adjudicated truth. It must never be passed to a candidate planner.

The participant-facing projection is ParticipantCohortView. It exposes only:
- an opaque participant-cohort token digest;
- pinned source/data/scenario/model/policy/evidence/authority/optimizer/hardware digests and operational budgets;
- fixed replicate seeds;
- opaque case-token digests and planner-input digests.

It intentionally omits all root IDs, case roles, root-cause families, expected outcomes, mutation ancestry, adjudication commitments and holdout commitments. The custody/evaluator layer retains the mapping from opaque case tokens to evaluator roots. The participant view does not provide that mapping and cannot be used to infer positive/negative/holdout labels.

The builder verifies slot count against the evaluator case inventory, and the validator rejects duplicate blind tokens, invalid digests and unknown fields. This is a structural privacy boundary: actual secrecy still depends on the benchmark runner keeping the evaluator manifest, custody map and hidden truth outside the planner process. A schema alone is not a holdout firewall.

Portable schema: schemas/participant-cohort-view-v0.1.schema.json.
