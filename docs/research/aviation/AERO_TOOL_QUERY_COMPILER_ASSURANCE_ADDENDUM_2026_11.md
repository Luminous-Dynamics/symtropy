# AERO Tool Assurance — Query Compiler and Adapter Addendum (November 2026)

**Status:** prospective tool-assurance addendum; not a completed qualification or certification artifact.

## 1. New industry cross-check: SAE AIR6276

SAE AIR6276, *Use of Models and Tools for Aircraft Systems Development — A Strategy for Development Assurance Aspects with Examples*, was issued on 1 March 2026. SAE describes its purpose as clarifying ways to identify, prioritize and mitigate risks associated with models and tools used in aircraft and system development activities.

This changes the framing of AERO tool assurance. AERO should not claim that model/tool risk management is an empty category. It should make AIR6276-style model/tool use-risk assessments portable and link them to exact tool/model identities, source evidence, intended-use profiles, reliance decisions, downstream obligations and change-impact receipts.

AIR6276 complements rather than replaces DO-330 tool-assurance considerations. The applicability of any specific guidance, qualification level or acceptance remains a deployment- and intended-use decision for the applicant and competent authority.

Reference: [SAE AIR6276](https://saemobilus.sae.org/standards/air6276-use-models-tools-aircraft-systems-development-a-strategy-development-assurance-aspects-examples).

## 2. New AERO-specific critical tool: source-query compiler / adapter

AERO now has a typed normalized relational-query IR for claim-derived source semantic coverage (#7998). This does not parse or execute arbitrary vendor SQL. A production adapter must transform a vendor query, stored procedure, ETL pipeline or source API into the typed IR.

That transformation is itself a potentially safety-significant tool function. A correct semantic evaluator can still produce a false positive if the adapter misrepresents the query.

### Failure modes to add to a versioned FMEA extension

| Candidate failure | Possible effect | Required independent detection |
|---|---|---|
| SQL parser drops a predicate or join | Query appears to cover a required relation when it does not | Differential parse against source execution plan and golden query corpus |
| Join type normalized incorrectly | Inner join is represented as row-preserving | Query-plan/operator mutation and row-level counterexamples |
| Time boundary or timezone normalized incorrectly | Evidence outside the claim interval enters or valid evidence is excluded | Boundary tests, time-zone and clock-skew mutation suite |
| View or stored procedure changed behind stable name | Stale query commitment appears current | Bind definition/version and execution-plan provenance, not display name |
| Row-level security or tenant filter is omitted from the IR | Actual query population differs from declared semantic scope | Bind effective authorization context and compare source execution receipts |
| Projection mapping drops a field or unit transformation | A later obligation cannot be checked or a value is misinterpreted | Typed projection parity and dimensional/unit mutation tests |
| Two observers share the same defective adapter/compiler | Correlated false semantic coverage | Independent implementation lineage, build provenance and shared-dependency detection |
| Adapter's relation catalogue is incomplete | Required claim relation is not even offered to the query verifier | Independent catalogue adjudication and obligation-to-catalogue parity |

## 3. Candidate TOR extension for a future version

Do not silently alter the frozen v0.1 TOR list. For a versioned v0.2 tool-assurance profile, add:

**AERO-TOR-021 — Query translation semantic preservation.** Every production query adapter shall produce a typed semantic manifest whose relation scans, source identities, projection fields, join-preservation semantics, scope predicates, temporal boundaries, exclusions and lineage dependencies are independently reproducible from the actual source query and execution plan. The verifier shall reject or abstain when translation is unsupported, ambiguous, version-mismatched or not independently testable.

Verification evidence should include:
- an independently implemented parser or query-plan extractor;
- a frozen query corpus across SQL/API/view/ETL source classes;
- mutation tests for joins, predicates, projection, units, temporal boundaries and authorization filters;
- source-result comparison by record identity and relation, not just aggregate counts;
- parser/compiler/build/version provenance;
- correlated-failure tests where owner and observer share a library, view, ETL job or execution infrastructure.

## 4. Benchmark additions

Add a dedicated tool-translation track to the AERO v0.4 benchmark:

1. Correct source query translated into correct typed IR.
2. Mutated source query but stale typed IR.
3. Correct SQL with incorrectly normalized join preservation.
4. Correct SQL with omitted projection field in the IR.
5. Temporal predicate with inclusive/exclusive boundary inversion.
6. View or stored-procedure definition changed while its display name remains constant.
7. Effective row-level security differs from the declared access context.
8. Owner and observer use the same parser/adapter or shared ETL.
9. Query plan changes while normalized semantic hash remains stale.
10. Unsupported vendor query construct: the correct result is **UNVERIFIED/UNSUPPORTED**, not best-effort semantic coverage.

Primary metrics:
- false semantic-coverage rate;
- translation precision/recall against adjudicated source semantics;
- unsupported-query abstention rate;
- mutation detection rate by defect class;
- source-result identity/relation parity;
- shared-dependency detection rate;
- compiler/adapter verification overhead and p50/p95 latency.

A zero-false-positive target is required on the sealed challenge corpus. Report abstentions and false negatives separately; do not trade safety for parser coverage.

## 5. Integration boundary

The assurance chain is:

`Vendor query / ETL / API`
→ independently verified parser / adapter
→ typed query-semantic IR
→ claim-derived relation coverage evaluator
→ source-universe execution closure
→ owner/observer reconciliation
→ assurance-delta impact evaluator.

Each arrow is a separate assurance obligation. A verified query-semantic IR does not establish that execution completed; execution closure does not establish that the relation catalogue is complete; either result does not establish physical truth or engineering acceptance.

The initial typed-IR prototype (#7998) is therefore a bounded verifier, not a production query compiler. Tool assurance for the translation layer must precede any use that could reduce or replace independent engineering verification.
