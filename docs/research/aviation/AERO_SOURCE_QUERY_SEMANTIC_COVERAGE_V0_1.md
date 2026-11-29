# AERO Source Query Semantic Coverage v0.1 — Research Contract

**Status:** v0.1 executable typed-IR prototype added on this branch. The verifier does not parse arbitrary SQL, execute a vendor query, certify the source catalogue, authenticate signatures or prove source/physical-world completeness. Exact-head CI and independent engineering review remain pending.

## 1. Problem statement

Source-universe attestation v0.1 can bind a declared query to an owner inventory, explicit exclusions, pagination/cursor closure, sequence continuity, record commitments, historical receiver knowledge and an optional observer reconciliation.

That proves no more than closure **for the declared query and extraction contract**. It cannot establish that the query selects every relation required by the engineering claim. Two processes can agree perfectly because they share the same wrong SQL view, filter, join, projection, access policy, ETL job, or lagging replica.

Therefore, “independent observer” must mean more than a different namespace or a second execution of the same query. AERO needs an explicit semantic-coverage argument for the query itself, derived from the claim's complete obligation manifest.

## 2. Two distinct assurance questions

Do not collapse these into a single completeness bit:

1. **Execution closure:** Did this exact query finish over its declared snapshot, time window, source sequence range and pagination path, producing the committed inventory and exclusions?
2. **Semantic coverage:** Does the query's logic cover every relation, predicate, configuration, time interval, population stratum and evidence class required by this claim's compiled obligations?

A query may be execution-closed but semantically incomplete. A query may be semantically well-formed but fail to execute to completion. Both are required before AERO may label a source inventory complete for the registered scope.

## 3. Threat model

The contract must consider:

- omitted join/table/relation in the query;
- incorrect inner join that drops rows with missing optional attributes;
- incorrect outer join or join-key normalization that merges or loses identities;
- predicate inversion, off-by-one temporal boundaries, timezone/clock conversion and half-open interval errors;
- subject/configuration scoping accidentally widened or narrowed;
- hidden row-level security or tenant filter not represented in the declared query;
- implicit database views or stored procedures changed behind an unchanged query string;
- stale replica, partial ETL, CDC lag or event-log retention gap;
- projection that omits a field needed for later applicability or defeater review;
- exclusion rule that silently removes required evidence;
- same defective query, library, schema mapping, ETL or infrastructure reused by both owner and “independent” observer;
- owner and observer comparing only aggregate counts, allowing one omission to cancel one spurious extra row;
- stable IDs reused with changed content;
- relation catalogue omitted, stale, or authored by the same party whose completeness is under review.

Threat models must distinguish malicious suppression, accidental engineering error, schema evolution and ordinary distributed-system delay.

## 4. Claim-derived relation obligations

The expected relation universe must be compiled from the bound claim specification and approved obligation profile—not selected solely by the data exporter.

A relation obligation should include:

- stable relation-family identifier and governing obligation IDs;
- source-system namespace and catalogue/version commitment;
- subject and configuration scope;
- required join path or typed relationship semantics;
- temporal predicate and effectivity interval;
- minimum required projection fields;
- applicable population strata and required evidence classes;
- whether the relation is mandatory, conditional or advisory;
- allowed exclusion/defeater conditions and who may authorize them;
- observation requirement and independent-verification policy.

A required relation with zero returned records is not automatically satisfied. It needs an explicit policy-approved reason why zero is a valid population result, or the adapter must return a coverage gap.

The relation catalogue itself needs an owner and an independent authority. AERO cannot infer every physically meaningful relationship from table names or natural-language descriptions.

## 5. Query semantic manifest

Compile the query to a versioned, typed representation instead of hashing only a SQL string. The manifest should bind:

- query language/dialect, parser/compiler and canonicalization profile;
- source catalogues, schemas, table/view identifiers and their versions;
- selection predicates and normalized AST;
- join graph, join type, key mapping, null semantics and cardinality assumptions;
- projection fields and type/unit transformations;
- time-window semantics, timezone, clock source, inclusive/exclusive boundaries;
- subject/configuration/population constraints;
- row-level security, tenant, authorization and soft-delete filters;
- exclusions and defeater policy;
- pagination/ordering keys, cursor semantics and snapshot isolation;
- query plan and execution artifact provenance.

The query commitment should include every semantic input capable of changing the result, not just its display name or source text. Where the database query planner is nondeterministic or vendor-managed, bind the plan/version details that affect the exported result and record the actual snapshot/execution metadata.

## 6. Independent verification design

The observer should independently derive a query from the claim-derived relation obligations and the registered source catalogue. It should not be required to have the same query digest as the owner.

The two query executions must bind to the same semantic scope and compatible source snapshot/sequence cut, but carry separate commitments for:
- query AST / compiler / extraction adapter;
- projection mapping;
- exclusion policy;
- execution artifact and dependency provenance;
- observer identity, authority and execution domain;
- snapshot and temporal cutoff.

The comparison must reconcile record identities and relation keys, not just counts. Differences must be classified as owner-only, observer-only, content mismatch, temporal mismatch, relation-family mismatch or unobservable dependency.

A second process is not independent merely because its namespace differs. Independence requires a policy-defined profile covering control-plane separation, source access path, implementation lineage, build/provenance, authority and conflict-of-interest controls. If both paths use the same underlying database view or ETL, the shared dependency must be disclosed and the independence claim downgraded.

For high-risk obligations, require multiple distinct observations or an alternative authoritative source, not two replicas of the same ingestion pipeline.

## 7. Upstream relation-manifest derivation

A caller-supplied required-relation manifest is not enough: a caller could omit a mandatory claim obligation, recompute the relation-manifest digest, and ask the query verifier to cover that smaller universe. The separate claim-to-relation compiler workstream (issue #8005 / draft PR to follow) addresses this by re-deriving the complete registered claim-obligation profile from the typed claim specification, then requiring an authority-controlled source-relation mapping for every mandatory obligation. It preserves obligation kind, mandatory/hard-gate status, requirement source and decision-context digest in the output manifest.

The query-semantic verifier must reject a relation manifest whose mandatory and hard-gate flags disagree or whose obligation provenance is invalid. The compiler and query verifier answer different questions: the compiler derives *what relations are required*; the query verifier assesses *whether the declared query IR covers those relations*.

## 8. Executable v0.1 prototype

The branch now contains `source_query_semantic_coverage_v0_1.rs`, a typed, deterministic verifier for a normalized relational-query IR. It evaluates:
- presence of every mandatory relation family derived from the obligation manifest;
- source-object and source-system identity against a versioned relation catalogue;
- required projection fields;
- exact subject and configuration scope predicates;
- half-open temporal overlap predicates for the claim window;
- parent/child join keys and row-preserving relation semantics;
- unreviewed row filters and policy-approved exclusions;
- owner and observer execution provenance, historical first-seen time and authority effectivity;
- distinct adapter/compiler builds, execution domains, control planes, ETL paths, views, replicas and access policies, plus undeclared shared lineage dependencies.

The semantic digest normalizes set-like scan, projection, predicate, join and obligation ordering. The query paths may use different implementations while independently satisfying the same claim-derived relation obligations. The verifier intentionally does not require their implementation digests to match; it requires their trusted execution paths to be distinct under the registered independence policy.

The branch also contains a Draft 2020-12 schema, a two-relation synthetic fixture and a CI-only Python oracle. The authored Rust tests cover full coverage, omitted relation, row-dropping inner join, missing projection, unreviewed filter, shared compiler/ETL, late observer knowledge and owner/observer semantic divergence. The Python oracle adds source/catalogue/manifest/query commitment checks, corresponding mutation controls and set-order permutation.

**Important trust boundary:** the verifier consumes an upstream-verified claim-obligation manifest, source catalogue and execution receipts. It verifies that the typed IR expresses the required relations; it does not prove that a SQL parser/compiler faithfully translated production SQL into that IR. A later database adapter must carry authenticated parser/compiler build provenance and test the translation against source-system fixtures. The typed IR is a portable contract, not a universal query engine.

## 9. Bounded dispositions

Use separate, non-compensatory states for query semantics and execution closure:

| State | Meaning |
|---|---|
| `SEMANTICALLY_COVERED` | The independently reviewed query representation covers all required relation obligations for the registered catalogue and policy |
| `SEMANTIC_COVERAGE_GAP` | A required relation, predicate, projection, temporal rule or stratum is missing or unsupported |
| `INDEPENDENCE_UNVERIFIED` | The observer shares material query, code, data, infrastructure or authority dependencies that defeat the required independence profile |
| `EXECUTION_INCOMPLETE` | Pagination, snapshot, sequence, cursor or reconciliation closure is incomplete |
| `UNVERIFIED` | Source catalogue, authority, compiler or receipt lacks required verification |
| `REJECTED` | Commitment, scope or integrity contradiction |

Only the conjunction of semantic coverage and execution closure can support a positive source-scoped inventory result. A consumer must preserve which of the two failed; do not compress them into one opaque score.

The positive statement remains bounded:

> Complete for these claim-derived relation obligations, against this registered source catalogue, using these independently reviewed query paths, at this configuration and historical cutoff.

It is not a claim about all real-world dependencies or physical truth.

## 10. Verification and benchmark protocol

### Frozen challenge families

1. Omit an entire required join/table/relation.
2. Change an inner join to drop missing-value rows.
3. Invert a predicate or change a half-open boundary.
4. Remove a required projection field.
5. Change a source view or stored-procedure version without changing query display text.
6. Hide rows using row-level security, tenant scope, soft-delete or access-control policy.
7. Reuse a stale replica or truncate event history.
8. Apply the same defect to both purportedly independent paths.
9. Reconcile only row counts where one omitted and one extra row cancel.
10. Return duplicate IDs or the same ID with changed payload.
11. Hide required evidence through an exclusion rule.
12. Present a required relation with zero records and no approved zero-population justification.
13. Change the catalogue after the claim obligation manifest was compiled.
14. Make the relation unobservable to the source adapter and see whether AERO abstains.

### Baselines

- owner query with execution receipt only;
- same query rerun by a second process;
- independently reimplemented query over the same source;
- independently sourced export or authoritative cross-system reconciliation;
- static AST/relational-algebra analysis without runtime reconciliation;
- AERO semantic relation manifest plus independent query and execution closure.

### Measures

- false semantic-coverage rate;
- recall of omitted required relations;
- false independence rate under shared dependencies;
- row-identity and relation-key reconciliation precision/recall;
- temporal-boundary and configuration-scope errors;
- hidden-filter and projection omission detection;
- abstention rate when relation coverage cannot be established;
- incremental query verification cost and latency.

The primary hard gate is zero false positive `SEMANTICALLY_COVERED` dispositions in the adjudicated challenge corpus. Report false negatives and abstentions separately; do not optimize coverage recall by relaxing the authority or evidence rules.

## 11. Architecture integration

The dependency order should be:

1. Claim specification → complete claim obligation manifest.
2. Obligation manifest + owner-approved source catalogue → required relation manifest.
3. Required relation manifest → canonical query semantic manifest.
4. Owner and independently derived observer queries → separate execution receipts.
5. Each query execution → source-universe page/inventory/exclusion attestation.
6. Independent identity-level and relation-level reconciliation → bounded semantic coverage disposition.
7. Source-universe result + dependency graph built from the exact reconciled inventory → temporal assurance-delta impact evaluator.

This contract should remain separate from AERO source-universe v0.1. A later versioned adapter may compose the two, after parity tests establish that each layer preserves its own scope and limitations.

## 12. Implementation order

1. Define a typed relation-obligation IR from the claim specification profile.
2. Build a minimal source catalogue fixture with three relation families and temporal/configuration constraints.
3. Define a typed query AST manifest and a deterministic serializer.
4. Build an independently implemented query oracle with a different derivation path.
5. Freeze positive, negative and correlated-failure fixtures before adding live database adapters.
6. Add schema evolution, query mutation, observer-correlation and omission tests.
7. Only then integrate with owner source receipts and the change-impact graph.

No SOTA claim should be made until the benchmark is independently replicated across at least three source-system classes and the held-out challenge corpus.
