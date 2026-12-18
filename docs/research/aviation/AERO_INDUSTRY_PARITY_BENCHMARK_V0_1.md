# AERO Industry-Parity Benchmark v0.1

**Status:** draft protocol; no vendor results, product endorsement, certification acceptance or SOTA claim.  
**Issue:** #8261  
**Principle:** compare measured engineering tasks, not marketing claims or feature counts.

## 1. Purpose and falsifiable hypothesis

AERO is a proposed vendor-neutral engineering assurance control plane. It must not replace established systems that already own requirements, product configurations, safety analyses, simulation, metrology, source lineage or software build provenance.

The benchmark asks whether AERO can compose independently controlled outputs from these systems into a claim-scoped, temporal, non-compensatory, source- and transformation-aware proof; expose common-cause dependencies and stale evidence; reproduce a disposition from a portable capsule; and help identify authorized evidence needed to close a proof path.

This is falsifiable. If a competent native toolchain already does a task better, AERO should use that tool. Superiority is relevant only at the cross-system assurance seam, and only after equal-access, blinded, preregistered testing.

## 2. Baseline capability map

| Baseline | What it already does well | What AERO must not claim to replace |
|---|---|---|
| Siemens Polarion ALM | Requirements, code/test/release traceability, workflow, electronic signatures, history, change control, audit and APIs | Requirements authoring, lifecycle workflow, native traceability |
| PTC Windchill PLM | Product structures/BOM, effectivity/configuration, engineering change, supplier collaboration and digital thread | Product data management, part/configuration authority, change management |
| Ansys medini analyze | Model-based HARA/FHA/FTA/FMEA/FMEDA and consistency/integration with safety engineering | Safety-analysis authoring and domain-specific safety methods |
| GSN / OMG SACM | Argument structure, claims, arguments, evidence references and exchange semantics | Assurance-case authoring/notation/metamodel |
| NASA-STD-7009B / SAE AIR6276 practices | Model/simulation credibility, project-specific acceptance criteria and model/tool risk control | Model validation authority or physical-system truth |
| SLSA / in-toto | Software artifact and build provenance | Engineering semantic correctness or source completeness |
| OpenLineage | Job, run, dataset and field lineage events | Truth or completeness of producer-supplied lineage |
| W3C PROV-O | Entity, Activity, Agent, derivation and delegation vocabulary | Trustworthiness of provenance assertions |
| AERO | Candidate cross-system proof composition, trust/temporal replay, source/query/transform closure, independence analysis, change invalidation and proof-guided evidence triage | Nothing above until the overlay proves additional value without duplicating it |

Primary references (pin versions and dates in each experimental report):
- Siemens Polarion: https://www.siemens.com/en-us/products/polarion/application-lifecycle-management-alm/
- PTC Windchill: https://www.ptc.com/en/products/windchill
- Ansys medini analyze: https://ansys.synopsys.com/products/safety-analysis/ansys-medini-analyze
- OMG SACM: https://www.omg.org/spec/SACM
- NASA-STD-7009: https://standards.nasa.gov/standard/NASA/NASA-STD-7009
- SAE AIR6276: https://www.sae.org/standards/content/air6276/
- SLSA v1.2: https://slsa.dev/spec/v1.2/provenance
- OpenLineage: https://openlineage.io/docs/spec/
- W3C PROV-O: https://www.w3.org/TR/prov-o/

Siemens describes Polarion traceability, electronic signatures, audit trails, historical views and APIs. PTC describes product-configuration, change and cross-system digital-thread capabilities. Ansys describes native model-based safety analysis methods. These are strong baselines, not features AERO can claim as novel.

## 3. Standards and assurance boundary

AERO should map into existing engineering process and assurance standards rather than present itself as a substitute:
- SAE ARP4754B and ARP4761A remain key aircraft/system development and safety-assessment references.
- SAE AIR6276 (issued 2026) addresses identification and mitigation of risks from models and tools in aircraft/system development.
- NASA-STD-7009B ties acceptance criteria to a project/program and delegated technical authority.
- FAA AC 20-115D is an acceptable means-of-compliance reference, not a regulation and not the only means.
- OMG SACM 2.3 is formal; SACM 2.4 is beta as of this protocol.
- ISO 23247-5 and -6 (2026) cover digital-thread lifecycle and digital-twin composition.

Do not equate standard alignment with certification, authority approval, regulatory acceptance or demonstrated fitness.

## 4. Benchmark arms

1. **Independent expert review:** two separately working domain-expert panels; adjudicate disagreements without seeing AERO output.
2. **Native ALM:** Polarion or equivalent, using its real project configuration, traceability, workflow and history.
3. **Native PLM:** Windchill or equivalent, using real part/BOM/configuration/effectivity and change-management functions.
4. **Safety analysis:** medini or equivalent plus a competent GSN/SACM assurance-case representation.
5. **Provenance stack:** SLSA/in-toto + OpenLineage + PROV-O with a documented composition layer.
6. **AERO native integration:** supported AERO adapters, owner-controlled evidence and exact claim profile.
7. **AERO + independent verification:** separate verifier, capsule replay and authorized evidence-acquisition triage.
8. **Diagnostic weak baselines:** flat link checking, static rules, graph reachability and LLM-only ranking. These are diagnostics, not acceptable safety/assurance baselines.

Do not compare AERO with a blank or artificially crippled competitor installation. Products must be used by practitioners familiar with them. Report product version, modules, configuration, connector/API versions, data privileges, license tier and unavailable features. If a product cannot be accessed, mark that arm NOT RUN.

## 5. Frozen challenge corpus

All eligible arms receive the same claim episodes, configuration snapshots, source data and evidence cut:
- requirement → design → test → result → release traceability and broken-link discovery;
- product structure, effectivity, variant and revision mismatch;
- change impact across requirements, configuration, hazard analysis, verification and release;
- source inventory omission, exclusion-policy drift, page/cursor/checkpoint discontinuity;
- syntactically valid but semantically wrong SQL/API extraction;
- ETL/view/CDC row loss, count-preserving substitution, duplicate delivery, aggregation membership and missing lineage;
- stale, malformed, unauthorized or revoked receipt/signature;
- first-seen chronology, as-known-at-time and historical revocation replay;
- supposedly independent owner/observer processes sharing a source, identity provider, queue, control plane or storage;
- model/tool configuration or applicability-envelope mismatch;
- physical observation with missing/expired calibration, uncertainty, spatial/temporal support or sensor transfer function;
- contradictory evidence, defeater, missing hard gate and out-of-scope claim;
- relevant upstream change that must invalidate downstream evidence and unrelated change that must not;
- offline proof-capsule verification, portability and bounded disclosure;
- evidence acquisition where high entropy has no decision value, actions share a failure domain or no action is authorized.

Separate:
- deterministic mutation controls;
- independently adjudicated historical/root-cause episodes;
- prospective field-pilot episodes.

Generated variants of one fixture, record or root cause do not increase the independent statistical denominator.

## 6. No-compensation scorecard

### Critical assurance gates (never averaged against performance)
- false READY / false acceptance / false authority / false physical-truth disposition;
- missed hard gates, contradictions, defeaters and scope violations;
- false independence under shared-failure-domain challenges;
- incorrect as-known-at-time or revocation replay;
- query, source-cut, transformation or row-lineage false closure;
- stale/malformed receipt commitment accepted;
- change-impact miss or evidence not invalidated after a relevant change;
- unsupported semantics accepted rather than abstained;
- proof capsule that does not reproduce the recorded disposition.

### Correctness and decision quality
- obligation and artifact-link precision/recall;
- semantic query and transformation parity;
- source, input and output coverage;
- calibration/uncertainty/observation-operator completeness;
- exact proof-completion and blocker-cutset correctness;
- model validity and applicability detection;
- reviewer agreement, explanation quality and review time;
- evidence-acquisition realized regret, unnecessary action rate and admissible evidence yield.

### Operational performance
- connector setup/maintenance effort;
- time-to-ingest and recompute after change;
- p50/p95/p99 evaluation latency and throughput;
- storage, lineage and compute overhead;
- interoperability, offline verification and recovery;
- engineering hours, operator burden and total cost.

Never let a fast result compensate for a false-ready result. Report all strata and confidence intervals.

## 7. Proposed gates and sample sizes

These are proposed targets, not achieved performance:
- zero critical false-ready/false-authority outcomes in independent high-severity negative episodes;
- zero false independence claims in seeded common-cause cases;
- 100% exact disposition parity on the bounded supported profile, or explicit abstention;
- 100% hard-gate and contradiction detection for the declared semantics;
- ≥99% recall of independently adjudicated mandatory obligations; report precision and confidence intervals separately;
- ≤1% false rejection over at least 300 independently adjudicated admissible positive episodes, with exact intervals;
- 100% historical replay parity on supported cutoff/revocation fixtures;
- 100% row-lineage closure or explicit INCOMPLETE/UNVERIFIED;
- 100% relevant-change invalidation and zero unrelated-change invalidation;
- reviewers can reproduce each disposition from the exported proof capsule without access to hidden AERO state.

For zero critical failures, report the exact one-sided 95% binomial upper bound:

`p_{upper}=1-0.05^{1/n}`

Approximate independent-episode counts for 1%, 0.1% and 0.01% upper bounds after zero failures are 299, 2,995 and 29,956. Report cluster/common-cause dependence; the simple binomial bound alone is insufficient.

## 8. AERO's narrow differentiation hypothesis

AERO is not expected to beat:
- Polarion at native requirements workflow and traceability;
- Windchill at product structures, configuration and lifecycle change;
- medini at native safety-analysis authoring and analysis methods;
- dedicated simulation tools at domain-specific numerical solving;
- OpenLineage at emitting producer-side job/dataset events;
- SLSA at software build-provenance specification.

AERO's candidate contribution is the independent, claim-scoped composition across these systems: exact evidence identity and applicability; temporal trust/revocation replay; source query and transformation closure; common-cause independence; non-compensatory proof composition; change-triggered invalidation; portable independent replay; and blocker-guided acquisition constrained by owner permission.

These are hypotheses until this benchmark demonstrates incremental correctness and operational value over the best native stack.

## 9. Execution and disclosure plan

1. Freeze corpus provenance, product configurations and capability-to-task map before evaluation.
2. Publish adapter contracts and test native API/data exchange.
3. Establish two independent expert adjudicators and resolve labels before seeing system outputs.
4. Run all eligible systems on identical episodes and evidence availability.
5. Blind the holdout labels and system identity wherever practicable.
6. Record version, config, operator experience and missing access for every arm.
7. Publish negative results, abstentions, unsupported cases, integration failures and raw benchmark manifests.
8. Preregister a new benchmark version before adding new tasks; never edit a holdout after seeing results.

## 10. Scope

This protocol is not a certification method, standards approval, regulator endorsement, vendor ranking, legal compliance determination or SOTA claim. AERO should win only where independent measurements show it provides additional assurance beyond the strongest available native composition, without weakening hard gates.
