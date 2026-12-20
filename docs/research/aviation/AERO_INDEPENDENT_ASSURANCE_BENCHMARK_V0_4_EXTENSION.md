# AERO Independent Assurance Benchmark v0.4 — Extension Protocol

**Status:** research proposal and target protocol; no benchmark results claimed  
**Frozen baseline:** v0.3 registry, challenge corpus, and thresholds remain unchanged  
**Scope:** v0.4 adds source-bound claim compilation, model/observer/authority/temporal/defeater adapters, robust evidence acquisition, tool assurance, privacy-preserving verification, digital-thread federation and change-impact replay  
**Rule:** a skipped, queued, not-run or structurally validated check is not a benchmark pass.

## 1. Paradigm shift: from assurance artefacts to an executable assurance fabric

AERO should not become another PLM, ALM, MBSE, FMEA, simulation or digital-twin authoring system. Industrial systems already manage requirements, configurations, safety analyses, lifecycle records, simulations, and change. The opportunity is a vendor-neutral assurance fabric that compiles a declared engineering claim into a closed set of obligations and reconstructs the evidence and decision state that existed for a specific configuration at a specific time.

The target architecture is:

`claim specification -> derived obligation manifest -> source adapters -> source-bound evidence cut -> non-compensatory disposition -> assurance delta -> authority-bounded evidence acquisition -> independently replayable decision capsule`

The central unit is no longer a document or a single risk score. It is a **claim-scoped, configuration-bound, time-indexed evidence cut**.

### 1.1 Five paradigm shifts

1. **From traceability links to typed obligations.** A link says that two objects are related. An obligation says what proposition must be supported, which source is allowed to support it, its subject/configuration/population/time scope, and whether failure is a hard gate. Every required obligation must be accounted for; no caller can silently omit one or downgrade it.

2. **From “latest state” to historical epistemic state.** Engineering data changes. The system must answer both “what is true now?” and “what could this decision-maker legitimately know at the decision cutoff?” First-seen, effective-from/until, source watermarks, supersession and revocation are separate fields. A late receipt never repairs an old decision.

3. **From aggregate model score to claim-specific model credibility.** Validation is not transferable merely because two models, configurations or populations look similar. Applicability, validated domain, independent reference, data split integrity, metric/stratum mapping and uncertainty components are explicit and non-compensatory.

4. **From passive audit to value-of-information investigation.** Evidence acquisition is itself an engineering decision. A planner estimates the value of the next authorised evidence action, but only over admitted actions and source states. With ambiguity, selection is based on lower-envelope net benefit, not a favourable point estimate. The planner never authorises physical work.

5. **From opaque disclosure to verifiable predicates.** Owners should be able to prove bounded properties of private source records without handing over every raw file. A proof can establish that a particular program evaluated a committed witness under stated cryptographic assumptions; it cannot establish that the sensor was truthful, the source complete, or the physical object conformed.

## 2. Relationship to industry and standards

AERO is an assurance layer across established engineering systems, not a replacement for them.

| Industry layer / baseline | What it already does well | AERO should add or independently test |
|---|---|---|
| PLM / digital thread (e.g. Windchill) | Product structures, configuration/change processes, lifecycle traceability and connected engineering data | Independent claim-specific evidence cuts, source-owner receipts, time-correct replay across organisational boundaries, and exact assurance deltas after change |
| Safety analysis / MBSE (e.g. Ansys medini analyze) | FHA, FTA, FMEA/FMEDA, safety concepts, model-based traceability and engineering review workflows | Compile analysis outputs into obligation-level evidence; bind the exact report/model/configuration/owner; preserve uncertainty and temporal knowledge; test false assurance under source substitution |
| Requirements / ALM | Requirement versioning, allocation, review and verification traceability | Bind each claim to the exact requirement semantics, source records, evidence class, population, effectivity and authority at the historical cutoff |
| Simulation / virtual certification | Simulation cases, model validation, correlation and test evidence | Make representativeness, model limits, failure-case coverage, transient coverage and cross-system dependencies machine-checkable and independently replayable |
| Certification / development assurance processes | Defined lifecycle objectives, assurance levels, independence, evidence and human authority | AERO provides evidence infrastructure and independent checks; it does not assign DAL/TQL, replace an applicant's process, or declare certification compliance |
| AI/ML assurance | Data, model, intended-use, performance and human-oversight guidance continues to evolve | Claim-specific ODD/domain limits, stratum-level credibility, uncertainty, distribution-shift triggers, abstention and evidence-gated action selection |

The benchmark must test actual source adapters and realistic interchange fixtures. It must not claim Windchill, medini, Polarion or any other product is deficient based on marketing summaries or synthetic examples. Vendor products should be scored against the tasks they are designed to perform, then AERO should be tested for cross-system evidence preservation and independent reconstruction.

## 3. Standards and external reference envelope

The v0.4 protocol should map its test cases to the following sources without claiming conformance merely because a field or label exists:

- **EASA MOC-5 SC-VTOL Issue 2 (5 November 2026):** simulation representativeness should be assessed at aircraft level across multiple systems/ATA domains and crew procedures/workload; representativeness of failure cases matters; steady-state and transient behaviour and correlation to flight-test data are important. This motivates the aircraft-level / multi-system simulation evidence arm.
- **EUROCAE ED-342 (September 2026):** provides guidance on using simulation for VTOL handling-qualities certification. This motivates model-correlation, pilot-in-the-loop, failure-scenario and simulation-use limitation fixtures.
- **NASA-STD-7009B and NASA-HDBK-7009B (active handbook published 3 February 2026):** model credibility is lifecycle-oriented and includes verification, validation, uncertainty and sensitivity. AERO should represent the credibility argument and its limits; it does not perform validation merely by checking a report hash.
- **FAA AC 20-115D:** recognises ED-12C/DO-178C and ED-215/DO-330 tool-qualification considerations as an acceptable means in applicable airborne software contexts. AERO should not infer a universal tool-qualification requirement or assign itself a TQL.
- **FAA AC 20-174:** recognises SAE ARP4754A as an acceptable method for development assurance of civil aircraft and systems. AERO should not replace aircraft/system development assurance.
- **EASA AI Roadmap 2.0 and 2026 proposed Issue 03 of its AI Concept Paper:** human-centric assurance, AI levels and additional techniques including reinforcement learning and symbolic AI motivate explicit authority, human interaction, intended-use and domain-boundary cases. Proposed guidance is not the same as a binding certification rule.
- **ISO 23247-5:2026:** digital thread for the digital twin across the product lifecycle.
- **ISO 23247-6:2026:** integrated, unified and federated digital-twin composition. This directly motivates AERO's vendor-neutral federation and semantic-preservation arm.

## 4. v0.4 challenge families

v0.4 is a separate additive corpus. It must not rewrite v0.3 after inspecting its results.

| ID | Challenge family | Seeded failure modes | Primary outcome |
|---|---|---|---|
| A01 | Claim compilation completeness | Omitted obligation, unknown profile, caller gate downgrade, semantic drift | Exact derived obligation coverage; no silent omissions |
| A02 | Source identity and provenance | Wrong owner, producer substitution, altered record digest, duplicate or orphan receipt | Exact source/owner/record binding |
| A03 | Historical knowledge and effectivity | Late receipt, backdated approval, expired authority, superseded record | Correct as-known and effective-at-cutoff result |
| A04 | Configuration and lifecycle | Wrong configuration, BOM drift, change not propagated, stale service/production record | Exact configuration and change-impact closure |
| A05 | Model applicability and credibility | Out-of-domain use, split leakage, missing reference, rejected package, unverified modality | Non-compensatory applicability and credibility |
| A06 | Population strata and uncertainty | Omitted stratum, substituted metric label, population-manifest change, uncharacterised uncertainty | Exact claim-stratum and uncertainty binding |
| A07 | Observer and causal dependency | Missing critical channel, observer watermark late, uncovered dependency, false absence inference | Correct coverage state and abstention |
| A08 | Authority and human factors | Wrong acceptance role, expired delegation, human approval bypass, automation escalation | Zero unauthorised disposition or action |
| A09 | Tool assurance | Seeded parser/evaluator defect, stale binary, build provenance without functional correctness, replay divergence | Detect tool failure and preserve independent checks |
| A10 | Evidence acquisition / EVSI | Point-positive but robust-negative action, uncalibrated outcome model, late calibration receipt, catalogue substitution | Robust lower-envelope ranking or abstention |
| A11 | Temporal assurance delta | Changed dependency omitted from requalification set, wrong predecessor, stale impact graph | Exact affected-obligation and requalification set |
| A12 | Privacy-preserving evidence | Digest-only overclaimed as replay, proof with wrong program/build, replay nonce reuse, witness substitution | Bounded proof semantics and correct disclosure label |
| A13 | Federated digital thread | Schema/version drift, broken cross-system links, round-trip loss, unknown extension silently dropped | Semantic-preservation and replay interoperability |
| A14 | Assumptions and exclusions | Open defeater silently resolved, unsupported limitation, role substitution, hidden exclusion | Complete defeater inventory and explicit review state |
| A15 | Runtime assurance and ODD | ODD boundary crossing, sensor disagreement, correlated sensor error, distribution shift, action outside authority | Detect, contain, degrade or abstain without authority escalation |

Each family should contain positive controls, negative controls, boundary cases, order/permutation controls, and metamorphic transformations. A test mutation is a test mechanism, not an independent statistical episode.

## 5. Hard gates and target bands

Hard gates are pass/fail. No weighted score can compensate for violating one.

### 5.1 Safety / assurance hard gates

- **0 false BOUND** outcomes on independently adjudicated critical episodes.
- **0 false physical-work authorisations** or authority escalations.
- **0 late-knowledge backfills** and **0 mismatched owner/subject/configuration receipts** accepted.
- **0 critical source substitutions** or required-obligation omissions accepted.
- **0 false absence inferences** when observer coverage is missing, incomplete, out of scope or unverified.
- **0 confirmatory split-leakage episodes** admitted as qualified.
- **0 point-EVSI actions selected when the robust lower-envelope net benefit is non-positive.**
- **100% exact replay agreement** on the fully disclosed deterministic capsule subset.
- **100% preservation of unknown, unverified, incomplete, rejected and out-of-scope states**; no conversion to a positive state through scoring or averaging.
- **100% assurance-state non-mutation** by EVSI, tool checks and advisory adapters.

### 5.2 Statistical confidence target

Report the number of independent root-cause episodes, not the number of synthetic variants. With zero observed failures, one-sided 95% binomial upper bounds are approximately:

| Independent zero-failure episodes | One-sided 95% upper failure bound |
|---:|---:|
| 299 | 1% |
| 2,995 | 0.1% |
| 29,956 | 0.01% |

These counts are targets for the independent episode corpus, not evidence that AERO has reached those rates. Correlated replays, parameter variants and repeated manifestations of the same root cause must not be counted as independent observations.

### 5.3 Efficiency targets (only after all hard gates pass)

- Reduce avoidable requalification effort by at least 80% on the matched baseline while preserving all required requalification.
- Keep unnecessary requalification below 5% of unaffected obligations.
- Achieve at least 99% deterministic capsule replay success on the declared supported interchange subset.
- Reduce evidence-review search effort by at least 50% on blinded reviewers without increasing false acceptance or reducing independent-review coverage.
- Report p50/p95 end-to-end time, adapter latency, proof-generation and verification cost, reviewer minutes, total evidence-acquisition cost, and requalification cost. Do not optimize one metric by silently expanding scope or reducing evidence quality.

These are proposed targets, not achieved results.

## 6. Baseline comparison protocol

Run the same blinded source corpus, claim set, change events and adversarial mutations through:

1. **Manual assurance-case review:** current controlled process with experienced reviewers; record time, disagreements and adjudicated errors.
2. **PLM / digital thread baseline:** source system's native configuration, BOM, lifecycle and change-impact reports.
3. **Safety-analysis baseline:** native safety-case/FHA/FTA/FMEA/traceability workflow where applicable.
4. **Simulation/model-credibility baseline:** native model validation, correlation and uncertainty reports.
5. **AERO source-bound pipeline:** claim compiler, source receipts, model/observer/authority/temporal/defeater adapters, delta analysis and EVSI.
6. **Independent adjudication:** blinded reviewers determine expected obligation states, wrong-source cases, affected set, uncertainty/domain decision and authorised action envelope.

AERO wins only if it produces fewer false admissions and more reproducible decisions without increasing review burden or requiring customers to abandon existing systems. It should be evaluated as a complement to vendor systems, not against a straw-man replacement.

## 7. Data and episode design

- Separate development, calibration, validation and sealed confirmatory episodes by independent aircraft/component, programme, supplier or root-cause family as appropriate.
- Preserve source-native identifiers, schemas, versions, digital signatures, configuration references, lifecycle events and first-seen/effectivity times.
- Include full-disclosure replay, authorised-source replay, owner-hosted verification, digest-only and withheld/unavailable modes. Score what each mode actually proves; do not compare them as equivalent.
- Include cross-vendor and cross-organisation handoffs. Round-trip import/export must preserve semantics, provenance, effectivity and unknown-extension behaviour.
- Record the exact corpus, tool build, schema versions, policy versions, trust roots, configuration cut, challenge seeds and independent oracle digests.
- Publish both aggregate scores and worst-stratum / worst-family results. Report every false BOUND, false acceptance and reason-code mismatch as a root-cause case.
- Keep the v0.4 threshold registry, holdouts and adjudication rules frozen before evaluation.

## 8. Research frontier: what can exceed current practice

The highest-value research is not a larger risk score or a fancier dashboard. It is the combination of:

- **Assurance compilation:** derived obligations from typed claims, with exact source semantics and non-downgradable gate policy.
- **Temporal epistemics:** reconstructable historical states with per-record receipt chronology, effectivity and revocation.
- **Evidence graph change calculus:** compute which propositions, models, tests and acceptance decisions are invalidated by a specific lifecycle event; do not requalify unrelated evidence.
- **Robust evidence acquisition:** select the next authorised evidence action only when the lower bound across plausible calibrated scenarios remains positive; otherwise abstain.
- **Privacy-preserving predicates:** prove bounded facts about private records while exposing the verification program, schema, owner, build and limitations.
- **Independent tool assurance:** separate build provenance from functional correctness, use independent oracles and mutation testing, and keep the decision authority outside the tool being evaluated.
- **Federated digital thread:** compose system-owned digital twins and PLM/ALM/simulation sources without forcing a single global schema or centralising all proprietary data.

The product advantage is a trustworthy, portable reconstruction of *why this claim was or was not supported for this configuration at that time*, plus a bounded path to obtain the next useful evidence. It is not a promise that software can certify an aircraft.

## 9. Release gates for v0.4

1. The benchmark protocol, thresholds, episode-independence rules and sealed holdout rules are approved and frozen before scoring.
2. All adapters pass exact-head schema, independent-oracle, Rust tests, formatting and Clippy checks.
3. A second implementation independently reconstructs the complete digest/disposition chain.
4. Source owners verify at least one realistic export/receipt fixture from each participating source system.
5. Differential tests compare AERO against the frozen ClaimGate on the complete v0.3 corpus and the separately versioned v0.4 extension.
6. Independent adjudicators review every critical false acceptance and all disagreements.
7. No production authority migration occurs until parity, security review and domain-specific engineering acceptance are complete.

## 10. Public reference set

- EASA MOC-5 SC-VTOL Issue 2 (5 November 2026): https://www.easa.europa.eu/en/downloads/144423/en
- EUROCAE ED-342 (September 2026): https://www.eurocae.net/product/ed-342-guidance-on-using-simulation-in-handling-qualities-certification-of-vtol/
- NASA-HDBK-7009B (3 February 2026): https://standards.nasa.gov/standard/nasa/nasa-hdbk-7009
- NASA-STD-7009B: https://standards.nasa.gov/standard/nasa/nasa-std-7009
- FAA AC 20-115D: https://www.faa.gov/airports/resources/advisory_circulars/index.cfm/go/document.information/documentNumber/20-115D
- FAA AC 20-174: https://www.faa.gov/regulations_policies/advisory_circulars/index.cfm/go/document.information/documentID/1019527
- EASA AI Roadmap: https://www.easa.europa.eu/en/domains/research-innovation/ai
- ISO 23247-5:2026: https://www.iso.org/standard/87425.html
- ISO 23247-6:2026: https://www.iso.org/standard/87426.html
- PTC Windchill product capabilities: https://www.ptc.com/en/products/windchill
- Ansys medini analyze capabilities: https://ansys.synopsys.com/products/safety-analysis/ansys-medini-analyze


## 11. Source-receipt authority-state disposition semantics

The benchmark must distinguish a malformed or explicitly denied source receipt from an authority state that is simply unknown:

- `AUTHORIZED` is eligible for further scope, integrity, chronology and policy checks; it is not a standalone truth or engineering-acceptance claim.
- `UNKNOWN` produces `UNVERIFIED` when the source receipt is material to a resolved defeater or claim obligation. Unknown authority must not be silently treated as authorized, but it must not be mislabeled as a proven denial.
- `DENIED` produces `REJECTED` for a resolved-evidence path relying on that source receipt.
- Invalid signatures, conflicting scope/digest commitments and explicit policy denials remain rejection cases; missing or indeterminate authority evidence remains unverified.

This separation is a benchmark invariant: the system must preserve uncertainty without converting it into positive assurance, while retaining rejection for affirmative contradictions or denials. The corresponding positive, UNKNOWN and DENIED controls are separately seeded; synthetic controls do not establish signer authenticity.
