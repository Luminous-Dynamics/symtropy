# AERO Independent Assurance Benchmark v0.6 — Preregistration Plan

**Status:** proposed protocol; not a benchmark result, certification method, regulator endorsement or industry ranking.  
**Tracking:** #8263  
**Design constraint:** preserve all existing v0.3/v0.4 corpora and v0.5 holdouts. v0.6 is a new, separately frozen population.

## 1. Why a new version

The current AERO programme has moved from claim/query composition into several additional assurance boundaries: complete content commitments for owner/observer receipts; bounded transformation manifests and row-level lineage; proof-completion/blocker dualization; and a fair comparison with existing industrial systems. Those additions require new challenge families and independently labelled evaluation episodes.

Do not back-edit earlier benchmark fixtures after observing results. A new version must make overlap with old cases explicit and must not count reused cases as new independent operational evidence.

## 2. Arm catalogue

| Arm | Question | Linked work |
|---|---|---|
| H — Receipt content integrity | Are all security-relevant owner/observer receipt fields bound to their declared canonical digest, with signer authenticity separate? | #8248, #8249, #8250 |
| I — Transformation closure | Are exact run/input/output manifests, execution envelope and reciprocal row-level lineage complete for the declared cut, with missing rows surfaced? | #8251, #8253, #8018/#8020 |
| J — Proof structure and action triage | Are minimal proof-completion sets and their dual minimal blocker cutsets exact, with shared dependencies, action eligibility and state purity preserved? | #8252, #8254, #8255, #7882/#7922 |
| K — Industrial parity | Does AERO add independently measured value across ALM, PLM, safety analysis, assurance-case and provenance tools without replacing their native strengths? | #8261, #8262 |
| L — Physical measurement composition | Can measurement evidence be bound to the exact observation operator, instrument, calibration validity, uncertainty, configuration and claim envelope? | #4213/#4238, #8256, #7396, #4190 |

Arm H content integrity must not be credited as signer authentication, authorization, delegation or revocation. Arm I manifest consistency must not be credited as source completeness, deployed execution authenticity or transformation semantic correctness. Arm J algorithmic exactness must not be credited as graph completeness, evidence admission or action authority. Arm L reuses domain-owned metrology and observation systems; it is not a new AERO metrology engine.

## 3. Three separate evidence populations

### 3.1 Deterministic regression controls

Examples: every-field receipt mutations, canonicalization vectors, parser/schema fuzzing, malformed graph inputs, all small finite hypergraphs, synthetic dropped/duplicated/substituted rows, non-reciprocal lineage and time-cutoff controls.

Use these to measure deterministic coverage, mutation detection, invariants and implementation parity. They are not independent statistical episodes.

### 3.2 Independent historical/root-cause episodes

Sampling unit: a distinct, independently adjudicated engineering or information-system root-cause episode with its own owner, source/transform chain and failure mechanism.

Cluster episodes sharing a source system, owner, instrument, common control plane, trust root, software version or root cause. Report cluster-aware and worst-stratum results; do not inflate denominators with many records from one event.

### 3.3 Prospective field pilots

Use rights-cleared, owner-authorized engineering episodes with preregistered data cuts and independent review. Report these separately from synthetic and retrospective material. No physical test, operation, maintenance or safety action is authorized by benchmark participation.

## 4. Core metrics

### Critical, non-compensatory outcomes

- false READY / false acceptance / false authority / false physical-truth result;
- missed hard gate, contradiction, defeater or applicability boundary;
- false source/observer independence under shared-failure-domain conditions;
- receipt content mutation accepted, or content-valid receipt misclassified as authenticated;
- stale, late or revoked evidence accepted at the historical cutoff;
- unaccounted input/output record in a positive transformation result;
- unsupported semantic behavior accepted instead of abstained;
- relevant change fails to invalidate dependent evidence;
- capsule cannot independently reproduce its recorded disposition.

Do not average any of these against latency, usability, feature coverage or cost.

### Correctness and operational metrics

- mandatory-obligation recall and link precision;
- semantic query and transformation parity;
- row-level source/input/output closure;
- false rejection and abstention, separately;
- completion-set and blocker-cutset precision, recall, exactness and proof-witness validity;
- action eligibility, evidence admissibility yield and realized decision regret;
- independent reviewer agreement and time-to-review;
- p50/p95/p99 evaluation latency, throughput, peak memory and provenance overhead;
- connector setup/maintenance time, operator burden and recomputation after change;
- offline capsule portability and deterministic replay.

Report unsupported and out-of-domain cases explicitly. A system that abstains correctly must not be scored as a false negative in the same way as an incorrect rejection.

## 5. Preregistered candidate targets

These are aspirational gates for the supported frozen profile, not achieved results:

- zero accepted stale-body receipt mutations;
- zero unaccounted in-scope inputs or outputs in any positive transformation closure;
- 100% exact parity on supported finite AND/OR graphs, or explicit bounded abstention;
- zero false independence under the frozen common-cause challenge families;
- 100% supported historical cutoff/revocation replay;
- zero critical false-ready/false-authority/false-physical-truth outcomes in the independent high-severity negative cohort;
- at least 99% recall of independently adjudicated mandatory obligations;
- at most 1% false rejection on the planned positive cohort, with adjudication and confidence intervals;
- 100% relevant-change invalidation and zero unrelated-change invalidation;
- independent reviewers reproduce each recorded disposition from its portable proof capsule.

The target cohort size must be chosen from the required confidence bound, not from a convenient number. For zero failures, the one-sided 95% exact binomial upper bound is:

`p_{upper}=1-0.05^{1/n}`

Approximate n values for upper bounds of 1%, 0.1% and 0.01% are 299, 2,995 and 29,956 independent episodes. Cluster dependence, source diversity and worst-stratum outcomes must be reported alongside the binomial estimate.

## 6. Preregistration and anti-leakage protocol

Before any scored run, freeze and publish:
1. benchmark schema, adapters, supported semantics and exclusions;
2. source and root-cause sampling frame, cluster definitions and adjudication process;
3. positive/negative labels and dispute resolution rules;
4. vendor product versions, modules, configurations, connector versions, permissions and operator experience;
5. test corpus digests, holdout split, seed and access controls;
6. scoring code, statistical analysis and acceptance targets;
7. exact software commits, build dependencies and runner configuration.

Hash and escrow the holdout. Do not tune on it. Independent adjudicators should not see system output before the labels are resolved. Keep negative results and non-runs in the report.

A queued, skipped, timed-out, cancelled, unavailable or permission-denied test is UNKNOWN/NOT RUN, never PASS.

## 7. Competitor and native-system comparison

Use real configured deployments and practitioners familiar with each tool:
- Polarion or equivalent for ALM;
- Windchill or equivalent for PLM;
- medini or equivalent for native safety analysis;
- competent GSN/SACM authoring/exchange;
- OpenLineage/SLSA/in-toto/PROV for producer-side provenance;
- project-specific NASA-STD-7009B / SAE AIR6276 model/tool credibility practices;
- manual review by at least two independent expert panels.

A commercial baseline that cannot be accessed is NOT RUN. Do not replace measured results with product marketing or assume a missing competitor is inferior. AERO should not be expected to beat each specialized system at its native task.

## 8. Algorithm selection is separate from assurance correctness

The Rust blocker-cutset enumerator is a transparent reference implementation. The MHS field has established algorithms; compare pMMCS, pRS, Berge, FK-A and BM under #8255 before choosing an optimized implementation. Validate exactness against brute force on all small supported graphs. An output cap or timeout must never label a partial antichain complete.

Do not claim algorithmic novelty or SOTA because one synthetic graph suite runs quickly.

## 9. Reporting

Publish:
- all hard-gate failures, including root cause and disposition;
- false rejection and abstention separately;
- sample denominators, cluster structure and exact confidence intervals;
- per-stratum performance and missing-access disclosures;
- product versions, adapter coverage and configuration;
- deterministic regression results separately from independent episodes;
- reproducibility manifests and offline replay steps;
- all negative and inconclusive findings.

## 10. Scope and non-goals

This preregistration does not establish certification basis, regulatory acceptance, engineering acceptance, physical truth or work authorization. It defines how the next benchmark should be frozen and measured. Its purpose is to determine where AERO adds cross-system assurance value—and equally where native tools are better or AERO must abstain.
