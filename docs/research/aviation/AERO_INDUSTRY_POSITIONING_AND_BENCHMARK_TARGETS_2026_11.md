# AERO: Industry Positioning and Benchmark Targets — November 2026

**Status:** research strategy and proposed benchmark protocol. This document does not claim that AERO has passed these benchmarks or outperformed any commercial or regulatory baseline.

## Executive conclusion

AERO should not become another requirements manager, safety-analysis workbench, simulation environment, digital-twin platform or certification database. Those categories already contain mature products, established methods and domain-specific authority structures.

A further architectural distinction is **assurance composition**. Mature safety-case and assurance-case methods already organize claims, arguments, context, assumptions and evidence. AERO should not replace that argumentation or a regulator's accepted safety case. It should make cross-system evidence propositions, temporal validity, predecessor commitments and non-compensatory component dispositions machine-checkable, then emit inspectable evidence that an authority or an existing assurance-case system can consume.

The stronger product thesis is an **assurance control plane** that connects those systems without replacing them. For one exact engineering claim, configuration and historical cutoff, AERO should be able to compile the required assurance obligations, bind each obligation to evidence and source-owner receipts, establish what was knowable at the time, test model applicability and uncertainty, calculate change impact, and recommend only permitted evidence-acquisition actions.

The product should make the boundary between “the source says this”, “the evidence is admissible for this claim”, “the model is applicable here”, “the obligation is covered”, “the result is accepted by the responsible authority” and “physical work is authorized” explicit and machine-checkable.

The new source-universe work (#7990 / draft PR #7994) addresses one critical weakness: completeness of a supplied dependency graph is not the same as completeness of the source inventory from which it was derived. Its current v0.1 contract is deliberately bounded to a committed source query and receipt. It is not a proof of the physical world's entire dependency universe.

## 1. Industry baseline: what already exists

| Standard or product category | Existing strength | AERO's correct relationship |
|---|---|---|
| FAA AC 20-115D; DO-178C / DO-330 ecosystem | Recognized airborne software development and tool-assurance means of compliance. AC 20-115D is an active acceptable means, not the only means and not itself a mandatory regulation. | Consume software and tool evidence, bind it to exact engineering claims and intended use, preserve evidence provenance and replay; do not self-assign tool qualification or certification credit. |
| SAE ARP4754B | Aircraft/system development guidance spanning requirements validation, design verification, safety, certification and product assurance. | Bind system-level lifecycle evidence across tools; preserve the responsibility of the applicant, design organization and authorized engineering/certification actors. |
| SAE AIR6276 (March 2026) | Model/tool-use risk considerations for aircraft and system development, including identifying, prioritizing and mitigating risks from models and tools used in development activities. | Do not claim to invent model/tool risk assurance; bind AIR6276- and DO-330-related assessments to exact tool/model versions, intended uses, reliance, evidence and cross-system change impact. |
| NASA-STD-7009B / NASA-HDBK-7009B | Lifecycle practices for model and simulation credibility; project-specific acceptance criteria are approved by delegated technical authority. The 2026 handbook provides implementation guidance. | Make model identity, solver/configuration, validation package, applicability domain, uncertainty, intended use and approval basis portable across evidence systems. |
| EASA MOC-5 SC-VTOL Issue 2 / EUROCAE ED-342 | Current, domain-specific guidance for simulation-based compliance demonstrations and handling-qualities certification. MOC-5 Issue 2 is dated 5 November 2026; ED-342 was published in September 2026. | AERO must encode model representativeness, inter-system interactions, failure-case validity, steady/transient coverage, crew workload and flight-test correlation as claim-scoped obligations. It must not substitute a generic model score. |
| ISO 23247-5:2026 / ISO 23247-6:2026 | Digital-thread connectivity over the product lifecycle and integrated, unified or federated composition of manufacturing digital twins. | Interoperate with these threads and federated twins; add exact claim scope, historical knowledge, source ownership, model applicability, uncertainty and independently inspectable assurance dispositions. |
| Siemens Polarion ALM | Requirements and test traceability, work-item workflows, change/configuration management, audit history, signatures and integrations. | Consume requirement/test/change links and add cross-system assurance semantics; do not rebuild a general ALM platform. |
| Ansys medini analyze | Domain-specific safety/reliability methods including FMEA/FMECA, FMEDA, HAZOP, FTA, component fault trees and reliability block diagrams. | Preserve safety-analysis semantics and authority; bind findings, assumptions, safety requirements and evidence to AERO claim obligations without recomputing or overwriting authoritative analyses. |
| Dassault Systèmes Certification by Analysis / Smarter Testing | Hybrid virtual/physical test workflows, repeatability and traceability between simulation and physical testing. | Make the evidence supporting each simulation-based claim, applicability boundary, model discrepancy and requalification consequence explicit across vendors. |
| SLSA / in-toto provenance | Verifiable evidence of where, when and how software artifacts were produced; provenance integrity is concerned with completeness, authenticity and accuracy. | Reuse provenance patterns for engineering evidence while carefully separating origin/integrity from functional correctness, source completeness and physical truth. |

### What the newest guidance means

EASA MOC-5 SC-VTOL Issue 2 describes simulation evaluations from an aircraft-level, multi-ATA/inter-system view, including crew procedures and workload. It calls for representativeness evidence across steady and transient phases and, where available, flight-test correlation. For hazardous or catastrophic failure cases where direct flight-test evidence is unavailable, the underlying simulation model should be validated using flight-test data. EUROCAE ED-342 provides a structured simulation/analysis approach for VTOL handling-qualities certification, including pilot-in-the-loop simulation. These are active engineering practices, not an unoccupied niche. [EASA MOC-5 Issue 2](https://www.easa.europa.eu/en/downloads/144423/en) · [EUROCAE ED-342](https://www.eurocae.net/product/ed-342-guidance-on-using-simulation-in-handling-qualities-certification-of-vtol/)

ISO 23247-5:2026 specifies digital-thread principles and methods for maintaining manufacturing digital twins over the product lifecycle. ISO 23247-6:2026 defines integrated, unified and federated digital-twin composition across parties and vendors. AERO should therefore be a federated assurance layer over those threads, not a competing digital-twin composition standard. [ISO 23247-5:2026](https://www.iso.org/standard/87425.html) · [ISO 23247-6:2026](https://www.iso.org/standard/87426.html)

SAE's March 2026 AIR6276 is particularly relevant to the competitive boundary: it addresses the risks introduced by models and tools used in aircraft and system development, and offers a strategy for identifying, prioritizing and mitigating those risks. AERO should therefore complement AIR6276 and the DO-330 tool-assurance ecosystem by maintaining exact model/tool identity, intended-use and reliance boundaries, source-linked evidence, temporal validity and change propagation across tools—not present model/tool assurance as an empty category. [SAE AIR6276](https://saemobilus.sae.org/standards/air6276-use-models-tools-aircraft-systems-development-a-strategy-development-assurance-aspects-examples)

NASA-STD-7009B remains active and requires M&S acceptance criteria to be defined by the project/program and approved by delegated technical authority. The 2026 NASA-HDBK-7009B explains implementation practices. The implication is that AERO should carry the authority's criteria and intended-use context; it must not replace technical authority with an opaque global credibility score. [NASA-STD-7009B](https://standards.nasa.gov/standard/NASA/NASA-STD-7009) · [NASA-HDBK-7009B](https://standards.nasa.gov/standard/nasa/nasa-hdbk-7009)

Likewise, FAA AC 20-115D describes an acceptable means, but not the only means, of showing software compliance and recognizes the DO-178C/DO-330 family. SAE ARP4754B remains relevant system-development guidance. AERO should provide traceable, evidence-qualified support without declaring itself a certification authority. [FAA AC 20-115D](https://www.faa.gov/regulations_policies/advisory_circulars/index.cfm/go/document.information/documentID/1032046) · [SAE ARP4754B](https://saemobilus.sae.org/standards/arp4754b-guidelines-development-civil-aircraft-systems)

Polarion's public product material describes versioned requirements, test traceability, historical state and change/configuration management; medini documents multiple safety/reliability analysis methods; Dassault describes a hybrid physical/virtual testing approach. These are complementary products with substantial existing functionality. AERO's differentiation must be demonstrated in cross-system assurance closure and independent replay, not feature-count comparisons. [Polarion ALM](https://www.siemens.com/en-us/products/polarion/application-lifecycle-management-alm/) · [medini safety analysis](https://ansyshelp.ansys.com/public/Views/Secured/medini/v242/en/medini_analyze_ug/chap_safety_analysis.html) · [Dassault Certification by Analysis](https://www.3ds.com/industries/aerospace-defense/certification-analysis)

SLSA is a useful provenance analogy, but not a complete assurance model: SLSA provenance records where, when and how software artifacts were produced, while engineering evidence also needs claim semantics, source-query scope, physical measurand, model applicability, operational envelope and decision authority. The current SLSA 1.2 specification explicitly separates build and source provenance tracks. [SLSA Provenance v1.2](https://slsa.dev/spec/v1.2/provenance) · [SLSA tracks v1.2](https://slsa.dev/spec/v1.2/tracks)

## 2. The paradigm shifts

### 2.1 Assurance as a compiler, not a document workflow

Compile a versioned claim specification into an obligation intermediate representation (IR). The IR should be deterministic, typed and reviewable. Required evidence classes, population strata, uncertainty treatment, model applicability, authority role, observer coverage and defeater rules are derived from the claim and the governing profile—not selected ad hoc by the party submitting evidence.

**Research direction:** treat the obligation compiler like a safety-critical compiler. Add semantic-preservation tests, mutation testing of the compiler itself, schema evolution checks and independent derivation oracles. A changed profile must produce an explicit new obligation manifest and digest.

### 2.2 Temporal assurance as bitemporal/event-sourced state

Do not store a single timestamp called “evidence date”. Preserve independently:
- when the underlying event or measurement occurred;
- when the producing system recorded it;
- when the receiving authority first knew it;
- when the evidence and authority were effective;
- which configuration and decision context applied.

A query “what could this decision-maker know at cutoff T?” must be replayable without future evidence leaking backward. Corrections should append new events, never rewrite the historical view.

### 2.3 Change impact as a proof of non-impact

The default after a change should be “impact not yet bounded”. A retained obligation needs a dependency closure proof. A graph being internally complete is insufficient if the source export omitted dependencies before graph construction.

The source-universe adapter therefore binds the query, projection, exclusion policy, cursor/page chain, sequence partition, record inventory, owner receipt and optional independent reconciliation. A later integration can only use it to support a bounded retained-closure proof if the obligation graph is demonstrably generated from the same attested inventory. It still cannot prove that the source query describes every physical dependency.

### 2.4 Typed dispositions, never a compensatory assurance score

Authority, evidence integrity, temporal knowledge, scope, model applicability, observer coverage, uncertainty and dependency closure are different predicates. A strong value on one axis must never compensate for a failed hard gate on another. Advisory assumption/exclusion dispositions must not downgrade a mandatory gate or grant engineering acceptance.

### 2.5 Active assurance, constrained by permission

Point EVSI and robust EVSI should choose the next **permitted** evidence-acquisition action, not simply the action with greatest expected information gain. The action space must include authority receipts, acquisition cost and delay uncertainty, evidence admissibility, owner response distributions and downstream dependency effects. The planner must preserve the assurance state and must not authorize physical work.

### 2.6 Evidence provenance beyond software supply chains

Adapt the SLSA lesson: provenance quality is not just a digest. It includes who produced the evidence, through which trusted process, with what dependencies, under which policy, and how the consumer can verify those statements.

For engineering sources, add:
- source query and projection commitments;
- snapshot and cursor/page continuity;
- explicit exclusion records;
- independent observation or reconciliation where policy requires it;
- authenticated owner and observer authority;
- receiver-first-seen and effectivity history.

A self-attested boolean `complete=true` is not a completeness proof.

### 2.7 Privacy as selective verification

Benchmark full disclosure, redacted replay, owner-hosted verification, trusted-execution attestation and zero-knowledge predicates. State precisely what each proves: authenticity, a bounded predicate, execution environment or selective disclosure. None independently proves the underlying physical measurement is true.

### 2.8 AI outside the trusted decision boundary

AI can extract, normalize, map candidate obligations, propose defeaters, correlate evidence and prioritize review. It must not set a hard-gate result, silently reinterpret an authority role, or decide that an unobserved dependency does not exist. The trusted result is reconstructed by deterministic evaluators and independently checked source commitments.

## 3. Benchmark architecture

Use one sealed, versioned challenge corpus and one canonical input package per episode across every comparison arm. The statistical unit must be an independently adjudicated engineering/root-cause episode, not every generated mutation of a single defect.

### Baseline comparison arms

1. **Manual expert baseline:** independent engineers using the organization's existing records and approved process.
2. **Native-system baseline:** each source system's own export, reports and impact tools.
3. **ALM/traceability baseline:** native requirements, configuration and test-link analysis.
4. **Safety-analysis baseline:** native FMEA/FTA/FMEDA/HAZOP workflow and approved safety outputs.
5. **Graph baseline:** dependency closure over the supplied graph without source-universe attestation.
6. **Full-requalification baseline:** conservative requalification after any relevant change.
7. **AERO:** source-bound obligations, temporal state, typed dispositions, dependency impact and constrained EVSI.

All arms must receive equivalent source access and the same frozen case cut. Do not compare AERO's independent source access against a baseline denied that access. Use expert adjudication blinded to the tool output when possible.

### Track matrix and proposed targets

| Track | Primary measures | Hard target before efficiency claims |
|---|---|---|
| Assurance admission | Critical false-admit rate; wrong owner/configuration; late-knowledge acceptance; hard-gate downgrade | Zero critical false admissions, zero scope/authority/time violations on the sealed challenge corpus |
| Obligation compiler | Derived obligation precision/recall; profile mutation sensitivity; independent manifest parity | 100% parity with the approved reference derivation on the frozen corpus; zero omitted mandatory obligations |
| Claim-to-relation compiler | Mandatory-obligation-to-source-relation mapping recall; caller downgrade attempts; catalogue/profile/context/policy digest parity | 100% mapping of mandatory obligations or explicit incomplete/rejected disposition; zero caller-controlled hard-gate downgrade |
| Source-universe closure | Missed in-scope record rate; skipped/overlapping pages; broken cursor chain; sequence gaps; hidden exclusions; query drift | Zero false-closure cases; every injected omission/control must reject or abstain, never return a positive closure |
| Assurance composition | False-ready rate; omitted component detection; scope mismatch; predecessor-chain integrity; temporal and authority consistency; action-state preservation | Zero false-ready compositions; every mandatory component and predecessor must be present and verified; EVSI recommendations must preserve the exact assurance-state digest |
| Change impact | Recall of affected hard-gate obligations; false-retained rate; requalification scope; closure proof completeness | 100% recall of affected critical obligations; zero retained hard-gate obligations without complete source and dependency closure |
| Temporal replay | Future-evidence leakage; first-seen/effectivity mistakes; historical replay determinism | Zero late-evidence acceptance at earlier cutoffs; 100% deterministic replay for identical admitted inputs |
| Model credibility | Applicability/stratum coverage; validation package identity; uncertainty treatment; flight-test correlation and discrepancy | Zero acceptance outside declared applicability or without a mandatory evidence class/stratum |
| Model/tool reliance | Tool/model identity, version drift, intended-use boundary, tool-chain dependency changes and reliance risk against AIR6276 / DO-330-aligned baselines | Zero use outside approved intended-use/reliance scope; every material model/tool change triggers bounded requalification |
| EVSI acquisition | Decision regret; acquisition spend; delay; action admissibility; owner response; confidence calibration | Zero unauthorized actions; no assurance-state mutation; lower regret than cheapest-action and point-EVSI baselines on pre-registered cases |
| Privacy/replay | Predicate correctness; omitted-record detection; disclosure leakage; proof size; generation/verification time | No increase in false admission versus full replay; explicit leakage report and proof-verification parity |
| Operations | Review hours; time-to-decision; unnecessary requalification; expert overrides | Target ≥30% reduction in review effort only after safety gates pass with no increase in missed critical findings |
| Scale | Runtime, memory, incremental/full recompute ratio, evidence package size | Publish p50/p95 and resource curves at 10^4, 10^5 and 10^6 graph nodes; aim for ≥10× lower change-impact work than full requalification on sparse-change cases without reducing recall |

The 30%, 10× and regret values are **proposed engineering targets**, not measured AERO results or published industry SOTA. Register them before experimentation and report misses as well as wins.

## 4. Statistical evidence requirements

With zero observed failures in (n) independent episodes, the rule-of-three approximation gives a one-sided 95% upper failure-rate bound of roughly (3/n):
- (n=299): approximately below 1%;
- (n=2{,}995): approximately below 0.1%;
- (n=29{,}956): approximately below 0.01%.

Use exact binomial confidence bounds in the final report. Clustered records, repeated runs and synthetic mutations of one root cause are not independent episodes. Publish the number of root-cause families, source systems, aircraft/system domains, configuration families and independent adjudicators.

Separate:
- **challenge sensitivity:** whether the control catches deliberately injected defects;
- **operational error rate:** how often real episodes fail;
- **calibration:** whether probabilistic estimates correspond to observed frequencies;
- **efficiency:** how much human effort or requalification can be saved after hard gates pass.

Do not combine these into a single “assurance score”.

The AERO implementation now separates query execution closure (#7994) from query semantic coverage (#7998), and adds an upstream claim-to-relation compiler (issue #8005 / child draft branch) that derives the required relation universe from the full registered claim-obligation profile. The latter has an executable typed relational-query IR prototype: mandatory relation-family presence, source catalogue alignment, required projections, subject/configuration scoping, half-open temporal predicates, row-preserving join semantics and independent execution lineage. It intentionally does not parse arbitrary SQL or prove the vendor database implements the typed IR correctly. Its production value depends on trusted query compilers/adapters and independently adjudicated source-catalogue coverage.

## 5. New source-universe challenge set

AERO v0.4 should add a sealed source-census track, including:
- missing and skipped pages;
- duplicate/overlapping pages and repeated records;
- disconnected or replayed cursor tokens;
- stale snapshot or snapshot drift during pagination;
- sequence gaps, rollback and out-of-order records;
- changed record content under a reused identifier;
- hidden exclusions or policy drift;
- query and projection changes under an unchanged display name;
- missing, stale or expired source-owner authority;
- late receiver-first-seen time;
- owner/observer correlated failure and a deliberately non-independent observer;
- inventory reconciliation disagreement;
- valid owner inventory with a query predicate that omits an in-scope relation;
- a source export that is internally complete but incomplete relative to an independent system of record.

The last two cases are especially important. They demonstrate the boundary of the proof: cursor exhaustion and a valid owner receipt only establish closure for the committed query and trusted extraction process. Independent source semantics and cross-system reconciliation are needed to challenge whether the query itself covers the relevant dependency relation.

### Assurance-case interoperability and differentiation

Goal Structuring Notation (GSN), assurance-case management tools and established safety-case workflows already provide structured claim/argument/evidence organization. AERO should treat them as upstream/downstream partners, not competitors to replace. Its differentiated contribution is the deterministic composition of cross-vendor evidence propositions that those arguments cite: exact scope and historical cutoff, owner and tool provenance, source-universe execution closure, query semantic coverage, typed hard-gate dispositions and explicit predecessor commitments.

The composition benchmark must compare:
- a conventional GSN/assurance-case workflow with human-managed evidence links;
- a structured assurance-case tool with its native traceability and review process;
- a graph-only evidence aggregator;
- AERO's proof-carrying composition kernel.

Use identical claims, configurations, source snapshots and adjudicated defects. Compare false-ready conclusions, missing-component detection, scope/chronology errors, review effort and deterministic replay. Do not score argument elegance or certification authority as if they were AERO's product features.

The proposed composition invariant is monotonic and non-compensatory: adding a valid component cannot erase another component's failure; removing or invalidating a mandatory component cannot improve the disposition; changing the predecessor digest must reject; and no number of satisfied components can compensate for one failed hard gate. A successful composition remains `READY_FOR_AUTHORITY_REVIEW`, not accepted or certified.

## 6. What AERO must beat — and what it must not claim

AERO should outperform existing approaches on **cross-tool assurance closure**, not on every feature inside those products. It should be measured on:
- exact claim-to-evidence binding across heterogeneous systems;
- historical “as-known-at” reconstruction;
- source-universe and dependency-closure detection;
- correct requalification scope after changes;
- independent result reconstruction and replay;
- safe, permission-bounded selection of the next evidence action.

AERO should not claim to replace:
- aviation safety and systems engineering processes;
- model/simulation credibility assessments performed under NASA or domain-specific criteria;
- FMEA/FTA/FMEDA/HAZOP tools;
- requirements/ALM/test management;
- PLM and digital-thread systems;
- regulator, technical authority, delegated engineering authority or certification decisions.

The commercial wedge is an integration layer with measurable reductions in assurance review friction and requalification cost while preserving the decision authority of existing institutions.

## 7. Release gates

**Gate 0 — deterministic contract:** schema and canonicalization locked; all fixtures reproducible; independent oracle agrees with Rust.

**Gate 1 — source/temporal integrity:** no late-knowledge, wrong-owner, wrong-configuration, query-scope or missing-page false positives on adversarial challenge suites.

**Gate 2 — independent closure:** at least 299 independent adjudicated episodes for an initial <1% upper-bound claim, then progressively larger corpora for stronger reliability statements; source systems and root causes diversified.

**Gate 3 — cross-system parity:** demonstrated adapters for at least three different system classes (for example ALM, safety analysis and PLM/digital twin), with identical claim semantics and no lossy downgrade.

**Gate 4 — field efficiency:** only after Gates 0–3, demonstrate review-time and requalification savings against blinded expert/native-system baselines.

**Gate 5 — external replication:** independent organization reproduces the challenge suite and the measured outcomes. Only then consider an industry-leading or SOTA claim.

## 8. Immediate engineering priorities

1. Complete and verify the source-bound evidence, authority/observer, model, defeater and census stack; do not accept a queued or skipped workflow as a pass.
2. Reach exact ClaimGate parity from the full derived obligation universe on a frozen corpus.
3. Integrate #7994's source-universe receipt into #7926 retained-closure logic only in a versioned follow-on after independent page/record/cursor reconciliation parity.
4. Add source-query semantic coverage and correlated-observer failure tests; a different namespace alone is not independence.
5. Extend robust EVSI to uncertainty over action authority, acquisition cost/delay, admissibility, delivery and owner response without changing frozen v0.1 semantics.
6. Produce a public, reproducible benchmark harness and report confidence intervals, failures, abstentions, cost and resource use.

**Decision rule:** AERO earns the right to optimize speed only after it proves it does not make an unsafe assurance decision faster.
