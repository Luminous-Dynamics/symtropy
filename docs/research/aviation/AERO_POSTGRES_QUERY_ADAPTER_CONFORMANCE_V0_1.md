# AERO PostgreSQL Query Adapter Conformance v0.1 — Research Contract

**Status:** Draft implementation contract for a bounded reference adapter. This document adds no parser, connector, source query execution or CI result. The normalized typed-IR verifier in #7998 remains a separate component. Exact-head tests, independent parser review, source-owner review and operational qualification are pending.

**Tracking issue:** #8018  
**Parent stack:** #7994 → #7998 → #8006  
**Related assurance:** #7901, #7898, #7959, #7899

## 1. Purpose: prove the translation, not only the IR

AERO #7998 verifies whether a supplied normalized relational-query IR covers the required relation obligations. It does not establish that the SQL submitted to a production source actually has those semantics.

The adapter must make and verify a narrow statement:

> For a pinned PostgreSQL source profile, this exact executed query, with these typed parameters, schema/catalogue, execution principal, transaction snapshot and row-access policy, has the normalized semantics committed in the AERO query IR; and the returned inventory is bound to that same execution.

This statement is deliberately narrower than “the source universe is complete.” The required relation manifest from #8006 still bounds what AERO expects. The owner-approved catalogue still bounds what the adapter knows about the source. The query adapter must never elevate either declaration into a claim of global completeness.

## 2. First profile: restricted PostgreSQL SELECT

Choose PostgreSQL as the first executable reference target because it offers a documented relational SQL dialect, transaction isolation semantics and inspectable catalogue/policy metadata. Pin an exact server major version, adapter build, parser/compiler versions, extension set and configuration in every fixture. Do not describe this profile as generic SQL.

The initial profile should support only a frozen, explicitly versioned subset:

- one read-only `SELECT` statement;
- explicit column projections with qualified names and stable aliases;
- one base relation plus a bounded sequence of explicitly typed joins;
- a bounded predicate grammar over typed columns and bound parameters;
- explicit subject and configuration predicates;
- explicit half-open temporal interval predicates;
- a bounded set of deterministic scalar comparisons and null tests;
- named or positional parameters with declared SQL types;
- explicit ordering on stable unique keys when pagination requires it.

The exact grammar, operator set, type system, collation rules, null semantics and temporal semantics must live in a versioned adapter profile and schema. The profile must be frozen before its challenge corpus is evaluated.

### 2.1 Reject rather than approximate

The first version should reject, or explicitly mark OUT_OF_SCOPE/UNVERIFIED, any construct whose semantics are not fully represented in the IR. Candidate initial exclusions include:

- data-changing statements, multi-statement batches and dynamic SQL;
- recursive CTEs, subqueries, lateral joins and correlated subqueries;
- `UNION`, `INTERSECT`, `EXCEPT`, grouping, aggregates, window functions and `DISTINCT`;
- volatile, user-defined or extension-provided functions;
- implicit or unmodelled casts, locale-sensitive collation and ambiguous identifier resolution;
- views, materialized views, stored procedures and rules unless their definitions and transitive dependencies are captured and verified under a later explicit profile;
- temporary tables, foreign tables, external data wrappers and cross-database sources;
- unbound parameters, interpolated literals or caller-dependent session variables;
- `LIMIT`/pagination that cannot prove stable, non-overlapping cursor progression;
- row-level security or policy behavior whose effective role/session context cannot be enumerated and committed.

This is a starting exclusion list, not an assertion that all these constructs must remain unsupported forever. Every expanded construct requires a new versioned semantics contract and differential tests.

## 3. Required source and execution bindings

Every execution receipt should bind the following identities and evidence. Do not infer missing values.

### 3.1 Query and compiler identity

- exact SQL bytes delivered for execution, plus media type and encoding;
- raw-query digest and adapter-profile version;
- parsed syntax tree / canonical AST digest;
- normalized AERO IR and semantic commitment digest;
- parser/compiler source revision, binary/build digest and dependency-lock digest;
- invocation identifier, execution start/end and adapter runtime identity;
- exact parameter names/order, SQL types and value commitments (or disclosed values under the relevant disclosure policy);
- declared parameterization and server-prepared statement identity where applicable.

The receipt must bind the query actually submitted to PostgreSQL, not a UI display string, ORM source template or pre-rewrite query alone. If a proxy, ORM or driver rewrites the query, the actual executed statement must be observed and committed.

### 3.2 Database identity and schema snapshot

- authenticated source server/cluster identity and endpoint trust profile;
- PostgreSQL major/minor build and relevant extension inventory;
- database and schema identities;
- catalogue snapshot digest for all referenced relations, columns, types, constraints, indexes used for stable identity, views and policies;
- schema migration/version marker and relevant DDL history;
- role identity, role memberships, session authorization and effective privileges;
- `search_path`, relevant session variables and collation/encoding settings;
- row-level security enable/force flags and all applicable policy definitions/digests;
- view/stored procedure/function/rule dependencies if the selected profile admits them.

A missing or opaque policy dependency does not mean “no filter.” It means access semantics are not established and the adapter must abstain.

### 3.3 Transaction and source cut

- transaction isolation level and read-only state;
- transaction/snapshot identity and the evidence used to establish a consistent snapshot;
- source sequence/CDC watermark, retention boundary and known lag;
- query start/end and snapshot lifetime;
- stable ordering key and page/cursor chain;
- page input/output cursor commitments and returned row identity commitments;
- explicit exclusion set and reason manifest;
- source-owner execution receipt and, where required, independently authorized observer receipt.

A timestamp alone is not a database snapshot. A transaction identifier alone does not establish repeatable visibility. The chosen PostgreSQL snapshot procedure must be documented and tested against concurrent inserts, updates, deletes, schema migrations, failover and pagination.

## 4. Translation pipeline

The adapter must expose a deterministic pipeline whose intermediate commitments are inspectable:

1. **Capture** the exact SQL statement, bound parameter types/values and execution identity.
2. **Parse** the statement under the pinned PostgreSQL grammar/profile.
3. **Resolve** names against a pinned catalogue snapshot, including schema qualification and types.
4. **Normalize** accepted constructs into a canonical syntax/semantic representation.
5. **Lower** that representation into the existing AERO typed IR.
6. **Independently check** the translation using a separately authored semantics checker or independently implemented parser path.
7. **Execute** the same bound statement in a read-only transaction under the recorded principal and security context.
8. **Reconcile** the actual execution receipt, snapshot, cursor chain, row-level identities, exclusions and inventory commitments.
9. **Emit** a typed result with separate query-semantic, execution-closure, lineage, observer and disclosure dispositions.

No stage may silently drop an unsupported node, predicate, join, field, policy or parameter. The normalized IR must be traceable back to the exact syntax-tree nodes and catalogue entries from which it was derived.

The independent checker must not simply call the same parser and the same lowering library under a different process or namespace. Shared compiler, grammar, transformation and dependency roots must be recorded and included in common-cause analysis.

## 5. SQL semantics that require explicit treatment

### 5.1 Joins and row preservation

For every join, bind:
- join kind;
- exact left/right relation family and alias;
- exact key expressions and types;
- null behavior;
- join predicate digest;
- whether unmatched parent/child rows are preserved;
- any post-join filter that may convert an outer join into an effective inner join.

An outer join followed by a WHERE predicate on the nullable side can remove unmatched rows. The IR must represent this behavior; it cannot infer preservation from the JOIN keyword alone.

### 5.2 NULL, casts and comparison semantics

SQL uses three-valued logic. The adapter must not reduce UNKNOWN to FALSE or TRUE without a typed, explicit rule. Column and parameter types, casts, numeric precision, overflow, date/time semantics, collation and comparison operators must be fixed. Implicit conversions outside the supported profile cause rejection or abstention.

### 5.3 Time and effectivity

The profile must distinguish:
- physical/source event time;
- effective-from/effective-until time;
- receiver-first-seen / ingestion time;
- database transaction/snapshot time;
- claim decision cutoff.

For effectivity, use explicitly declared half-open interval semantics `[start, end)` unless the claim profile specifies otherwise. Timezone, timestamp-with/without-time-zone conversion, daylight-saving behavior and clock-source provenance must be represented. A query that uses `now()`, an implicit session timezone or an unbound time parameter is not replayable as a historical query without an explicit committed evaluation value and policy.

### 5.4 Security predicates and RLS

Query text is not the complete result definition when PostgreSQL row-level security, role membership, `current_user`, `session_user`, security-definer views/functions or session variables affect visibility. Bind the effective execution principal and all security-relevant context. Commit the applicable policy definitions and prove the relevant policy set is complete for that role and relation. If the adapter cannot observe or reproduce the effective security context, semantic coverage is UNKNOWN/UNVERIFIED.

## 6. Independent execution and source-owner boundaries

The owner and observer may necessarily consult the same authoritative engineering source. This means AERO must distinguish:

- **translation independence:** whether a second implementation independently derives semantics from the exact query;
- **execution independence:** whether a separate execution path independently runs the declared query;
- **data-source independence:** whether the observer is independent of the source records themselves;
- **policy independence:** whether the observer relies on separate access, trust and control-plane decisions.

Do not claim independent source truth merely because two database connections run the same query. A separate execution against the same view, ETL, replica, access policy, control plane or parser is not independent evidence for that shared dependency.

Require a dependency manifest for both paths with known/unknown status for each material layer:
- parser/compiler;
- adapter/build;
- database cluster and source namespace;
- view/function/rule/ETL/CDC lineage;
- replica and replication path;
- identity provider and role policy;
- access-control and RLS policy;
- network, time and audit control plane.

Missing identity is UNKNOWN, not different. Common dependencies are explicit nodes, not inferred away. AERO should report common-cause cuts and the residual assurance ceiling instead of emitting a single `independent=true` flag.

## 7. Differential conformance oracle

Build an independently authored test harness that creates disposable PostgreSQL fixtures and executes frozen SQL fragments under controlled schema, role, RLS and transaction policies.

For each case, compare:
- accepted/rejected/abstain disposition;
- normalized relation scans, projections, predicates and joins;
- row-level stable identities;
- projected typed values where disclosed;
- null and temporal boundary outcomes;
- exclusion records and reasons;
- page/cursor coverage and inventory commitments;
- source and observer dependency disclosures.

Count-only comparison is insufficient: one missing row and one spurious row can preserve the count. Compare identity-level sets and, where required, exact typed projected values.

The oracle must not share the adapter's query parser, AST lowering code or semantic transformation library. Where exact independence is impossible, record the common dependency and do not count the comparison as independent.

## 8. Frozen challenge families

Freeze independent root-cause families covering at least:

1. inner/left/right/full join confusion and missing optional rows;
2. post-outer-join filter that changes preservation;
3. incorrect join key, alias substitution or relation-family remapping;
4. NULL and three-valued logic error;
5. type cast, overflow, precision or collation divergence;
6. subject/configuration predicate omission or substitution;
7. inclusive/exclusive temporal edge, timezone and DST mutation;
8. implicit current-time/session parameter and historical replay;
9. row-level-security policy / role / session-context drift;
10. view, function, stored procedure or ORM rewrite outside declared grammar;
11. parameter position, type or value substitution;
12. duplicate or reused primary identifiers;
13. stable pagination order failure, cursor loop, gap, overlap or restart;
14. concurrent source mutation and inconsistent snapshot;
15. schema migration between compilation and execution;
16. CDC gap, retention loss, late arrival or replica lag;
17. count-preserving row omission/substitution;
18. common parser/compiler/ETL/view/control-plane/access-policy failure;
19. incomplete or unknown lineage declared as independent;
20. exclusion manifest disagreement;
21. unsupported syntax silently lowered to a weaker IR;
22. SQL executed differs from SQL that was compiled and attested.

Use independent root causes for operational episode denominators. Many mutations of a single parser bug are one root-cause family, not many independent successful trials.

## 9. Benchmark targets

These are proposed acceptance targets, not results:

| Measure | Target |
|---|---:|
| Supported grammar semantic classifications | 100% correct or explicit abstention |
| Unsupported syntax silently accepted | 0 |
| Supported SQL → IR parity | 100% on frozen conformance corpus |
| Seeded row omission/substitution/scope/time errors missed | 0 |
| Cursor/page/sequence/exclusion closure errors missed | 0 |
| Unknown critical lineage admitted as independent | 0 |
| Query/execution byte or scope substitution accepted | 0 |
| Deterministic replay for pinned source cut and adapter build | 100% |
| Reason-code loss / unexplained disposition changes | 0 |

Only after all correctness gates pass should the programme compare throughput, latency, supported grammar coverage, operator onboarding effort, source-owner integration cost, human review time and evidence acquisition cost.

## 10. Integration and staged delivery

- #8006 supplies the closed claim-derived required-relation manifest.
- #7998 remains the typed-IR semantic verifier; do not duplicate it inside the parser.
- #7994 remains responsible for declared-query execution closure, cursor/page commitments and included/excluded inventory reconciliation.
- #8012 composes the independent component receipts; it must not interpret query compilation as execution closure.
- #8017 supplies authenticated receipt and authority-policy admission.
- #7898 governs owner-hosted execution and disclosure classes.
- #7901 governs tool operational requirements and intended-use risks.
- #7959/#7899 govern additive benchmark evolution; keep the v0.3 corpus and current v0.4 registry frozen.

Suggested stages:
1. freeze one PostgreSQL version and a small SELECT grammar;
2. implement parser-to-IR lowering and typed semantics tests;
3. add exact executed-query capture and a consistent read-only snapshot;
4. implement RLS/catalogue/access-policy binding;
5. add pagination, source sequence and exclusion reconciliation;
6. build independent semantic oracle and mutation corpus;
7. run a separate observer with fully declared failure domains;
8. package clean-room replay and independent review.

## 11. Explicit non-goals and limits

This first adapter does not claim generic SQL support, vendor-wide connector coverage, source catalogue completeness, truthful source-owner records, measurement validity, physical truth, engineering acceptance, certification or authorization for physical work.

A successful result means only that the pinned adapter established the declared SQL-to-IR translation and execution binding for the specific committed source cut and supported grammar. It remains subject to #7994's execution-closure boundary, #8006's obligation universe, #8017's authenticated trust boundary and #8012's composition authority ceiling.
