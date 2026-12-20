# AERO Independent Assurance Benchmark v0.5 — Proof Composition and Adapter Conformance

**Status:** Proposed additive benchmark protocol. No measured results, independent adjudication or operational reliability claims are made in this document.

**Frozen baselines:** AERO IAB v0.3 registry/corpus and the existing v0.4 extension remain unchanged. v0.5 is a new preregistered extension with its own schemas, fixtures, challenge seeds, adjudicators and holdouts.

**Scope:** Receipt content/authenticity; non-compensatory proof composition; production query/execution and transformation closure; failure-domain independence; historical trust/revocation; portable disclosure; proof-completion/cutset duality; and metrological measurement-chain assurance.

**Tracking:** #8025  
**Related implementation:** #7994, #7998, #8006, #8012  
**Related hardening:** #8017, #8018, #8021, #8022, #8028, #8248, #8249, #8251, #8252, #8253, #8254, #8255, #8265, #8267  
**Related assurance infrastructure:** #7898, #7901, #7909, #7899, #7959

---

## 1. Why v0.5 is additive

The existing v0.4 extension already covers a broad engineering assurance fabric: claim compilation, source identity, temporal knowledge, configuration lifecycle, model applicability, population strata, uncertainty, observer coverage, authority, tool assurance, EVSI, assurance-delta, privacy, digital-thread federation, defeaters and runtime/ODD boundaries.

v0.5 isolates new failure modes created by the move from a collection of evidence evaluators to a proof-composition system:

1. Content integrity is not signer authenticity or delegated authority.
2. A collection of valid component results is not necessarily a valid composition.
3. A normalized query IR is not proof that the production SQL/API/ETL actually executed with those semantics.
4. Distinct namespaces or database sessions do not prove independent failure domains.
5. A missing component is not equivalent to an invalid component.
6. A privacy-preserving proof or owner-hosted receipt must not be presented as a full independent replay.
7. A historical receipt cannot backdate knowledge, authority or revocation.

The v0.5 benchmark must be frozen before evaluating implementations. Do not modify v0.3/v0.4 fixtures, thresholds or holdouts after observing outcomes.

## 2. Benchmark objects and disposition algebra

### 2.1 Proof capsule

The unit under test is an immutable, claim-scoped proof capsule. It binds:

- exact claim profile and derived obligation universe;
- subject, configuration, operating envelope and decision context;
- historical `as_known_at` cutoff;
- exact component receipt set and component schema/profile versions;
- receipt-envelope, signer, delegation and authority-policy evidence;
- evidence and source-inventory commitments, including exclusions;
- model/tool/compiler/adapter identity and intended use;
- predecessor component commitments and assurance-delta graph;
- disclosure class, replay capability and explicit assurance ceiling;
- verifier build, dependency lock, policy snapshot and replay report.

A capsule is portable only to the extent that its referenced evidence is disclosed or a declared, independently verified predicate proof is available. A content digest alone does not make an opaque capsule semantically replayable.

### 2.2 Component status versus composition disposition

Do not collapse per-component status, receipt admission and composition disposition into one field.

Recommended layers:

1. **Envelope admission:** signature, identity, trust chain, role, delegation, exact scope, policy and chronology.
2. **Component verification:** component-specific semantic result, predecessor references and limitations.
3. **Composition:** exact required set, predecessor graph and non-compensatory disposition.

The preregistered composition precedence is:

`REJECTED > UNVERIFIED > INCOMPLETE > READY_FOR_AUTHORITY_REVIEW`

- **REJECTED:** invalid, malformed, contradictory, unauthorized, out-of-scope, replayed or hard-gate-failed evidence; duplicate/unknown component; invalid predecessor commitment; authority-ceiling violation.
- **UNVERIFIED:** material receipt, signer, provenance, chronology, policy or source lineage exists but cannot be verified at the selected cutoff.
- **INCOMPLETE:** one or more mandatory receipts or required predecessor results are absent, with no higher-precedence rejection or unverified condition.
- **READY_FOR_AUTHORITY_REVIEW:** exact closed component profile present; every receipt admitted and every proposition verified.

Missing mandatory component alone must be INCOMPLETE, not REJECTED. Missing plus a failed component is REJECTED. Missing plus a late/unverified component is UNVERIFIED. Duplicate components remain REJECTED. No weighted score, average, override or optional hard-gate downgrade is permitted.

The only positive composition result remains `READY_FOR_AUTHORITY_REVIEW`. It is not engineering acceptance, certification, physical truth, global dependency completeness or authority to perform physical work.

## 3. v0.5 benchmark arms

### A — Authenticated receipt and policy admission

**Question:** Can the verifier distinguish a content commitment from a receipt issued by an authenticated, authorized principal for the exact claim, subject, configuration and historical context?

Root-cause families:
- forged receipt with a correctly recomputed SHA-256;
- unknown signer, untrusted key, altered payload bytes or wrong payload type;
- valid key but wrong role, source namespace, delegation or claim scope;
- expired, suspended, revoked or superseded key;
- revocation effective before cutoff but learned after cutoff;
- compromise discovered later with an unknown compromise interval;
- trust-policy rollback, downgrade, substitution or expired authority snapshot;
- threshold-signature policy not met;
- verifier build, dependency lock, invocation or predicate type substitution;
- caller deserializes or constructs a `VERIFIED` / `AUTHORIZED` typestate;
- action permission asserted as `PERMITTED` without a separate action-specific authorization receipt.

Use a signed-envelope model such as DSSE with an in-toto Statement as a candidate interoperable representation, but benchmark trust-policy admission separately. DSSE authenticates the exact payload bytes and payload type; its optional key identifier is an unauthenticated hint. An in-toto Statement binds subject digests and predicate type. Neither format alone proves that a key is trusted for a given authority role, claim, intended use or time. See the public specifications: [DSSE protocol](https://github.com/secure-systems-lab/dsse/blob/master/protocol.md), [in-toto Statement v1](https://github.com/in-toto/attestation/blob/main/spec/v1/statement.md).

### B — Independent ClaimGate obligation derivation parity

**Question:** Does the closed claim-profile registry and obligation compiler derive every mandatory obligation for the supported engineering claim, or explicitly abstain?

Use a frozen engineering-claim corpus independently adjudicated before seeing compiler outputs. Cover structures/load paths, materials/process/suppliers, software and tools, electrical/power/thermal, model/simulation, safety/hazards, configuration/effectivity, manufacturing/inspection/NDT, digital-thread lineage and cross-domain claims.

Implement a separately authored ClaimGate oracle that does not reuse the #8006 Rust compiler, its registry/mapping tables, code generator, canonicalizer or relation-lowering path. A separate adjudicator labels the expected obligation set, hard-gate severity, relation mapping, projections, scope, prerequisites, exclusions and permitted abstentions.

Bind each claim to profile/version, subject, configuration, operating envelope, intended use, authority, source catalogue and historical cutoff. Test registry omissions, mandatory-to-optional downgrades, caller-supplied partial registries, profile substitutions, relation-family aliasing, hidden exclusions, missing temporal predicates, scope narrowing, incomplete mappings, profile migrations and common-source/oracle coupling.

**Acceptance:** 100% exact mandatory-obligation parity on the frozen supported corpus or explicit abstention; zero omitted mandatory obligations accepted as complete; zero caller-controlled hard-gate downgrades; 100% scope/effectivity/intended-use binding; every exclusion authority-approved and justified. Precision/recall may be reported diagnostically, but a critical false negative cannot be compensated by surplus obligations.

The executable compiler under evaluation is #8006; the parity programme is tracked by #8028. Its own generated fixtures do not count as independent evidence.

### C — Proof-composition correctness

**Question:** Can a verifier prove that exactly the closed set of mandatory propositions is present and correctly related?

Root-cause families:
- one, multiple or all mandatory receipts omitted;
- duplicate or unknown component kind;
- failed component mixed with missing components;
- late/unverified component mixed with missing components;
- predecessor missing, duplicated, reordered or bound to another result digest;
- claim/subject/configuration/operating-envelope/decision-context mismatch;
- stale receipt replayed into another composition;
- component ordering changes the digest or disposition;
- mandatory component/profile downgraded by caller input;
- one component claims engineering acceptance, certification, physical truth or physical-work authority;
- EVSI/advisory recommendation changes the assurance-state digest;
- recommendation escalates from evidence acquisition to physical action.

Controls must exercise the full disposition precedence, including combined cases. No test may infer the expected state from the implementation under test.

### D — Production query-to-IR and execution conformance

**Question:** Does the actual query submitted to an engineering source mean what AERO's typed IR says it means, and did that exact query execute over the committed source cut?

Start with the restricted PostgreSQL profile proposed in #8020. The initial profile must pin server major version, parser/compiler, grammar subset, adapter build, extensions and source policy. It must reject unsupported syntax rather than best-effort lower it.

Root-cause families:
- INNER/LEFT/RIGHT/FULL join semantics and outer-join predicates that remove unmatched rows;
- wrong relation alias, join key or relation family;
- NULL and three-valued logic;
- cast, precision, overflow, collation and identifier-case differences;
- missing/renamed projection;
- query parameter or prepared-statement substitution;
- subject/configuration predicate omission or narrowing;
- inclusive/exclusive time boundary, timezone, daylight saving, late-arriving data and historical cutoffs;
- row-level security, tenant filters, role membership, session variables and policy drift;
- views, rules, functions, stored procedures, ORM or ETL rewriting;
- query compiled differs from query executed;
- unstable ordering, cursor gaps/loops/overlaps and duplicate IDs;
- concurrent source mutation, snapshot drift, replica lag, CDC gap and retention loss;
- schema migration between semantic compilation and execution;
- count-preserving row omission/substitution;
- unknown or incomplete relation catalogue and source lineage.

Compare row identities and typed projected values, not counts alone. Use an independently authored semantic oracle that does not share the implementation parser, query builder or lowering library. The exact supported grammar must be preregistered.

### E — Failure-domain independence

**Question:** Are the owner and observer actually independent in the dimensions relevant to the claim?

Represent separate dimensions:
1. translation/parser/compiler independence;
2. adapter/build and dependency independence;
3. execution/runtime and infrastructure independence;
4. source access, ETL/CDC, view and replica independence;
5. identity-provider, authority and control-plane independence;
6. source-data/truth independence.

A second process, namespace, API token or database connection is not automatically independent. A shared source database can be an unavoidable common dependency; it must be disclosed, not hidden.

Required dependency identity is a three-state value:
- `PRESENT(identity, provenance)`;
- `VERIFIED_ABSENT(policy, evidence)`;
- `UNKNOWN(reason)`.

UNKNOWN must never be interpreted as different or absent. VERIFIED_ABSENT is allowed only when an authenticated architecture/catalogue manifest establishes absence. A flat list of dependencies is not complete merely because the list is hashed; the manifest must bind its declared coverage and its source of authority.

Root-cause families:
- both paths missing an ETL/view/replica identity;
- only owner or only observer identity missing;
- equal dependency IDs;
- distinct leaf IDs sharing one parent control plane;
- parser, compiler, adapter, database, view, ETL, CDC, replica, access policy, identity provider or time source omitted from lineage;
- empty or partial lineage list marked complete;
- caller-modified or unsigned independence policy;
- owner-hosted verifier represented as independent execution;
- independent execution incorrectly represented as independent source data/truth.

### F — Historical trust, chronology and revocation

**Question:** Does the capsule reconstruct exactly what was effective and knowable at the decision cutoff?

Use bitemporal semantics:
- `effective_at`: when the assertion, authority, policy or revocation applied;
- `first_seen_at`: when the receiving verifier/organization learned it;
- `as_known_at`: historical replay cutoff;
- source event/transaction time and source watermark;
- supersession, revocation and compromise discovery events.

Root-cause families:
- receipt first seen after cutoff;
- authority not yet effective or already expired at cutoff;
- revocation effective before cutoff but learned after cutoff;
- key compromise discovered later with interval unknown;
- policy version substituted or rolled back;
- clock uncertainty, timestamp source failure and time-zone conversion;
- later evidence silently backfills a prior decision.

Append revocations and supersession as authenticated events. Do not erase or silently rewrite historical receipts.

### G — Capsule portability and bounded disclosure

**Question:** Does a recipient verify the exact same propositions and limitations after crossing system, supplier or organizational boundaries?

Score these disclosure classes separately:
- full-disclosure replay;
- authorized source replay;
- owner-hosted verifier receipt;
- privacy-preserving bounded predicate proof;
- digest-only;
- withheld/unavailable.

A valid owner-hosted receipt is not full independent replay. A ZK/zkVM proof establishes only the declared computation over the committed witness under the proof system's assumptions. It does not establish sensor truth, witness completeness or global dependency completeness. Digest-only establishes identity/integrity pointer, not semantic truth.

Test export/import, unknown extension preservation, schema evolution, verifier version migration, key rotation, revocation, offline replay, replay nonce handling and exact assurance-ceiling preservation.

### H — Complete receipt content integrity

**Question:** Does the verifier prove that every security-relevant owner and observer receipt field is bound to the declared content digest, rather than merely checking that a digest-shaped string is present?

This arm isolates content integrity from signer authenticity. A correct unkeyed SHA-256 proves only that the supplied body matches the digest under a specified canonicalization profile. It does not establish issuer identity, trusted role, delegation, historical revocation state, operational observer independence or physical truth. Those remain separate arms.

Root-cause families:

- owner receipt status, namespace, source-system reference, scope, claim, subject or configuration changed without digest refresh;
- query, projection, exclusion, page, inventory, Merkle-root or snapshot commitment changed while the old receipt digest is retained;
- count or sequence-range mutation with a stale owner receipt digest;
- first-seen chronology or authority effectivity changed while retaining the old digest;
- observer identity, source/snapshot reference, query/projection/exclusion commitment, page/inventory/exclusion manifest, match counts or first-seen chronology changed with a stale reconciliation digest;
- receipt digest itself malformed, omitted or replaced;
- canonicalization profile, body schema version, field order, Unicode/escaping, integer representation or serializer behavior diverges between implementations;
- owner and observer bodies share an accidental canonicalization implementation or generated code;
- caller recomputes the digest after a semantic change but the verifier improperly upgrades an UNVERIFIED or failed receipt;
- receipt-body digest matches but signature/role/delegation/revocation is missing, untrusted or out of scope (must be caught by Arm A, not credited as an Arm H pass).

The candidate contract in [#8248](https://github.com/Luminous-Dynamics/symtropy/issues/8248) and draft implementation [#8249](https://github.com/Luminous-Dynamics/symtropy/pull/8249) define versioned owner and reconciliation bodies. The Rust implementation and Python oracle must be independently authored at the serialization layer. The verifier must recompute the digest before interpreting receipt status, authority, chronology, observer identity or reconciliation counts.

**Acceptance targets (proposed):**

- zero accepted stale-body mutations across every owner and observer field;
- zero acceptance of malformed, missing or unsupported-schema receipt commitments;
- 100% Rust/Python known-answer vector parity on independently authored fixtures;
- 100% field-mutation coverage in deterministic regression controls;
- 100% semantic disposition preservation when validly recomputed receipts are late, failed, unverified or out of scope;
- zero cases where a content-valid receipt is treated as authenticated without Arm A;
- publish false-rejection rate for valid canonical bodies and measured hashing/serialization overhead separately.

Every body field should have an individual stale-digest regression control in each implementation. Also include positive controls where a legitimate field change is re-committed and then evaluated under the correct semantic rules. Keep generated field mutations distinct from independent operational episodes.

**Statistical design:** Use a separately adjudicated negative corpus of independent receipt-producing and transport root-cause episodes; do not count 36 field variants of one synthetic fixture as 36 independent observations. For zero accepted failures, publish the exact one-sided 95% binomial upper bound 1 - 0.05^(1/n). A planning target of 2,995 independent negative episodes corresponds approximately to a 0.1% upper failure bound. This target is not an achieved result and does not substitute for common-cause/cluster analysis.
### I — Transformation execution and row-lineage closure

**Question:** For an exact transformation run and declared source cut, can an independent verifier bind the implementation that ran, its runtime/policy context, every output's contributing inputs, and one terminal disposition for every declared input?

This arm extends query-to-IR/execution conformance (D) into the ETL/view/CDC/replica/ingestion path. It is not enough to prove that the query is correct if downstream transforms can silently drop, rewrite, duplicate or substitute rows.

**Challenge families**
- filter/predicate changes that silently drop required source rows;
- count-preserving identity substitution and identity reuse;
- one-to-many and many-to-one mapping errors, incomplete aggregation membership;
- excluded rows without authorized policy identity/reason;
- deduplication that erases distinct lots, parts or revisions;
- inputs without terminal dispositions and outputs without input lineage;
- CDC watermark gaps, duplicate delivery, retry, replay, compaction, backfill and late arrivals;
- deployed artifact/build differs from the declared source commit;
- RLS, tenant/session, schema or parameter drift;
- output partition/snapshot changes between execution and receipt;
- common scheduler, queue, transformation runtime, storage, identity or control-plane dependency hidden by different process IDs;
- producer omits a source record before constructing the input manifest.

**Required disposition:** consumed, authorized exclusion, superseded/deduplicated with survivor, proven out-of-scope boundary, or UNKNOWN. UNKNOWN and unaccounted rows prevent positive closure. Every output must bind its complete input set and operation path. Counts alone do not constitute lineage closure.

**Interoperability:** consume OpenLineage Run/Job/Dataset identities and pinned lineage facets where implemented; use explicit lineage edges only when the producer actually emits them. The 2026 explicit-lineage facets are still an experimental proposal and missing facets are UNKNOWN, not empty lineage. Use SLSA v1.2/in-toto provenance for artifact/build identity, but do not treat build provenance as proof of runtime execution or row-level closure. Source records must stay source-native and lossless. 

**Proposed gates**
- zero unaccounted in-scope inputs in a positive declared-run result;
- zero output rows with missing/ambiguous lineage;
- zero seeded count-preserving substitutions, silent drops, unauthorized exclusions or stale run receipts accepted;
- exact row-identity and typed-value parity for the bounded supported profile; unsupported semantics abstain;
- 100% deterministic replay for the declared deterministic subset;
- global source-universe completeness, producer authenticity, business-semantic correctness and physical truth reported separately.

Generated row mutants and repeated rows from one transform run are deterministic regression controls, not independent statistical episodes.

### J — Proof-completion and blocker-cutset duality

**Question:** Does the planner compute both mathematically distinct dual families from a complete, claim-bound proof graph, without mistaking a blocker cutset for an action bundle or a partial enumeration for a complete result?

For a monotone AND/OR graph:
- **minimal proof-completion sets** are the minimal unresolved obligation bundles that satisfy one admissible proof path;
- **minimal blocker cutsets** are minimal hitting sets intersecting every admissible proof path.

For `(A AND B) OR (C AND D)`, completion sets are `{A,B}` and `{C,D}`; blocker cutsets are `{A,C}`, `{A,D}`, `{B,C}` and `{B,D}`. A cutset is a diagnostic barrier set, not a set of actions to execute. Acquisition planning must select and satisfy a completion path, and every resulting artifact must still be separately admitted.

**Challenge families**
- nested AND/OR alternation and shared subproofs;
- common-cause root blocking several apparent paths;
- already-satisfied and ineligible/out-of-scope alternatives;
- rejected, unverified, stale, contradictory and change-invalidated evidence;
- missing/duplicate/orphan nodes, unknown JSON fields, bad child references and noncanonical IDs;
- cycles anywhere in the root-reachable DAG, including semantically impossible branches;
- graph with missing mandatory claim obligations or an unauthenticated relation universe;
- duplicate/dominated completion paths and high-overlap hypergraphs;
- exponential output, timeout, cancellation and configured memory/set limits.

**Correctness gates**
- 100% exact completion/cutset duality and minimality over exhaustive small-graph oracle cases;
- every completion set is valid and inclusion-minimal;
- every cutset hits every admissible proof path and is inclusion-minimal;
- 100% parity with brute-force powerset enumeration on the bounded exhaustive corpus;
- structural validation examines all root-reachable branches before logical pruning;
- full graph JSON schema is strict; orphan nodes, cycles and unknown fields never silently pass;
- enumeration overflow/timeout returns an explicit abstain/incomplete state, never a partial family labelled complete;
- a correct finite graph result does not imply claim-obligation universe completeness.

Compare the reference enumerator with pMMCS, pRS, Berge, FK-A, BM, MMCS and the August 2026 MMCS heuristic extension under #8255, plus brute force on small graphs and SAT/BDD/ZDD encodings when semantics are exact. The MMCS extension is an arXiv preprint and remains a research comparator. Include the ICDT 2025 incidence-treewidth-parameterized algorithm as a specialized arm only after an exact encoding and incidence-treewidth measurement. That result reports FPT preprocessing and fixed-parameter-linear delay `O((n+m)w)` for treewidth `w`, with exponential dependence on width in preprocessing/memory; it does not solve general Trans-Enum. General minimal-transversal enumeration remains a major open complexity question, with the ICDT paper describing the best known general algorithm as quasi-polynomial total time. Report output cardinality, intermediate antichains, preprocessing, p50/p95/p99 delay, full enumeration runtime, peak memory, actual incidence treewidth, witness-verification cost and worst-stratum behavior. These are established algorithmic lines; AERO's novelty hypothesis is typed assurance integration and decision-value linkage, not inventing hitting-set theory.

**Proof-carrying output:** draft implementation [#8273](https://github.com/Luminous-Dynamics/symtropy/pull/8273) emits a graph-bound completion derivation, structural no-path certificate, and reciprocal private-edge witnesses for completion/cutset minimality. A separate Python verifier checks the frozen certificate fixture. Score this extension on invalid-certificate rejection, private-witness coverage, exact Rust/Python fixture parity, certificate bytes, generation overhead and independent verification cost. The current known-answer fixture is one synthetic graph, not an operational reliability sample. Full graph-universe completeness remains a separate authenticated prerequisite.

### K — Metrological traceability and measurement-chain assurance

**Question:** Does every admitted physical measurement result have a defined measurand and an unbroken calibration/reference chain, with the uncertainty contribution of every link and calibration validity bound to the acquisition?

This arm composes, rather than duplicates, #7383 (specimen/configuration/acquisition-time calibration binding), #7396 (physical material/metrology/NDE pilot), #7412 (uncertainty/dependence/sampling provenance), #4236 (instrument-aware observation operators) and #4165 (NDE/POD/SHM observability).

A calibration sticker or certificate filename is not measurement traceability. ISO/IEC 17025 and JCGM GUM provide methodological anchors: traceability belongs to the measurement result and requires a documented unbroken calibration chain, with uncertainty contributions at each step. The competent laboratory/owner and applicable method remain authoritative.

**Required bindings**
- measurand, quantity kind, SI/non-SI unit, frame, spatial/temporal support and decision threshold;
- instrument serial, channel, firmware/hardware configuration, range, bandwidth and method/procedure revision;
- calibration evidence-record identity distinct from certificate artifact identity;
- every reference/calibration link, result, uncertainty, method, validity interval, competent provider and uncertainty contribution;
- acquisition time, clock source/uncertainty, synchronization and receiver-first-seen/as-known chronology;
- exact specimen, sample event, panel, batch, lot, material, process, article and intended configuration;
- environmental/conditioning state, fixture, operator, deviations and failed/aborted acquisition;
- immutable raw bytes and digest, channel inventory, missing/censored/excluded state;
- every derived correction/filter/unit/frame transform, observation operator and parent reference;
- uncertainty budget, covariance/dependence, estimator provenance, coverage factor and interval;
- drift, out-of-tolerance events, damage, calibration corrections and affected historical results.

**Challenge families**
- missing or ambiguous measurand, unit, coordinate frame or physical quantity;
- one broken/unqualified calibration link;
- calibration valid at report time but invalid at acquisition time;
- instrument/method/certificate misbinding and retroactive revocation;
- untrusted clock or acquisition time after historical cutoff;
- missing uncertainty at a chain link, double-counted uncertainty or ignored covariance;
- environmental cross-sensitivity, drift, hysteresis, saturation, aliasing, filtering, masking and sensor fault;
- raw data mutated or corrected signal overwrites the original;
- wrong specimen/configuration/process/method association;
- model-to-instrument comparison that omits the sensor spatial/temporal observation operator.

**Proposed gates**
- zero positive traceability dispositions with a missing/unqualified chain link;
- zero positive results when calibration is invalid at acquisition time;
- 100% uncertainty-component accounting or explicit UNKNOWN/NOT_ESTIMABLE;
- 100% immutable raw-record retention and lineage to every derived result;
- 100% reject/abstain on measurand, unit or frame mismatch;
- blind reference-artifact interval coverage and width reported by instrument/method/environment stratum;
- synthetic fixtures never produce a physical measurement claim.

Sample sizes and uncertainty coverage criteria are method- and decision-specific. Derive them prospectively from the governing method, independent lots/runs, pilot variance and desired precision; do not impose a generic N or universal 95% interval rule.

### L — SACM/GSN interoperability and machine-checked subproofs

**Question:** Can AERO preserve the semantics, scope, provenance and assumptions of its proof/assurance graph when exchanging it with established assurance-case notations, and can a formal theorem be linked to—but not silently substituted for—its empirical and authority-dependent evidence obligations?

This is an interoperability arm, not a claim that AERO invented formal assurance cases. OMG SACM 2.3 is a formal standard; SACM 2.4 is a beta in-process version (September 2026). GSN Standard v3 is current. Research on Isabelle/SACM already demonstrates formal subproofs integrated with heterogeneous SACM assurance artifacts and a Tokeneer security-case study. AERO should build on that work and validate the cross-system execution, source provenance and temporal links around it.

**Challenge families**
- AERO → SACM 2.3 and GSN v3 export, native SACM/GSN → AERO import, and round-trip AERO → SACM/GSN → AERO;
- separate SACM 2.4 beta profile; unsupported beta features must not be silently treated as formal 2.3;
- missing/duplicate argument nodes and relations; unknown extensions and schema migration;
- lost claim context, assumptions, justifications, scope, defeaters, configuration/effectivity or authority ceiling;
- formal theorem whose assumptions or imported theory versions change;
- valid proof object linked to the wrong deployed or physical configuration;
- theorem-to-claim inference that overstates what the theorem actually establishes;
- empirical measurement, safety analysis, physical test or expert judgement incorrectly marked as formally discharged;
- proof checker/kernel/toolchain identity or artifact provenance mismatch;
- source/evidence/calibration revocation, historical replay or changed predecessor graph;
- withheld evidence or privacy/disclosure class silently upgraded by export/import.

**Formal subproof envelope**
Bind theorem and specification digests, assumptions/axioms, imported theories, proof object/checker result, proof assistant/kernel/toolchain, verifier build, source/build provenance, exact intended claim and configuration, plus the typed inference linking the theorem to its assurance claim.

A machine-checked proof establishes a theorem under its formal assumptions and model. It does not independently establish that the model describes the deployed/physical system, that measurements are true, that requirements are complete, or that the configuration under test is the one modelled. These links remain separately typed empirical/authority obligations. A formal proof may discharge only its declared formal proposition.

**Proposed gates**
- 100% preservation of identity, claim scope, assumptions, context, evidence and predecessor links on the frozen supported profile;
- zero silent loss of unknown/unsupported fields or argument nodes;
- 100% round-trip semantic equivalence on the supported subset; unsupported portions abstain explicitly;
- zero empirical/physical/authority requirements discharged by a theorem unless the requirement profile explicitly declares the formal proposition sufficient;
- 100% pinned formal proof replay for the supported Isabelle subset;
- exact dependent-subgraph invalidation when proof assumptions, theories, requirements, configuration, source or calibration change;
- zero unrelated-claim invalidation;
- reviewer effort and argument maintenance cost reported separately from formal theorem validity.

Compare manual GSN/SACM authoring, native SACM/GSN export/import, AERO exchange adapters and an Isabelle/SACM formal-subproof baseline. No replacement of assurance-case tools, proof assistants, domain experts or regulators is claimed.

## 5. Preregistered targets

These are proposed acceptance targets, not achieved results.

| Gate | Target |
|---|---:|
| Critical false admissions in frozen challenge corpus | 0 |
| False-ready composition | 0 |
| Forged/unauthorized/out-of-scope receipt admission | 0 |
| Mandatory claim obligations derived or explicit abstention | 100% |
| Required query semantic coverage on supported grammar | 100% or abstain |
| Unsupported query syntax silently accepted | 0 |
| Seeded required-source omissions/substitutions missed | 0 |
| Missing required provenance treated as independence | 0 |
| Predecessor commitment mismatch accepted | 0 |
| Historical knowledge/revocation backfill accepted | 0 |
| Missing mandatory receipt classified as invalid evidence | 0 |
| EVSI/advisory assurance-state mutations | 0 |
| Physical-work authority escalations | 0 |
| Exact deterministic replay on declared replayable subset | 100% |
| Disclosure-class or assurance-ceiling upgrades without proof | 0 |

The benchmark must publish each failure family and worst-stratum result. Averages and weighted scores cannot hide a critical failure.

## 6. Three distinct measurement programmes

### 5.1 Challenge correctness

Use frozen, independently adjudicated challenge cases, positive controls, negative controls, boundary cases, metamorphic controls and implementation-diverse oracles. The primary questions are: did the system detect the planted failure, preserve the correct disposition, and explain why?

Mutation counts are not statistical operational episodes. Multiple generated variants from one parser defect, common code path or authority failure count as one root-cause family for operational reliability.

### 5.2 Operational reliability

Use independently adjudicated engineering episodes separated by programme, supplier, component, source system or root-cause family as appropriate. Preregister independence assumptions, cluster handling, sampling frame, severity strata, excluded cases, missing data and sealed holdout access.

With zero observed failures, report the exact one-sided 95% binomial upper confidence bound:

`p_upper = 1 - 0.05^(1/n)`

The familiar rule-of-three approximation gives the following planning targets:

| Independent zero-failure episodes | Approximate 95% upper failure bound |
|---:|---:|
| 299 | 1% |
| 2,995 | 0.1% |
| 29,956 | 0.01% |

These are sample-size planning targets, not a reliability claim. Correlated replays, repeated mutations and multiple records from one engineering episode do not increase the independent denominator.

### 5.3 Efficiency and human value

Only after all safety/assurance hard gates pass, measure:
- human review minutes and reviewer disagreement;
- time to a reproducible authority-review package;
- source-adapter onboarding and maintenance effort;
- evidence-acquisition cost and robust EVSI;
- requalification set precision/recall and unnecessary requalification;
- deterministic replay latency and proof size;
- query parsing/execution latency, throughput and supported grammar coverage;
- operational integration and governance burden.

Reuse the v0.4 targets only as separately reported hypotheses: ≥80% reduction in avoidable requalification effort; <5% unnecessary requalification of unaffected obligations; ≥99% replay success on the declared supported interchange subset; ≥50% lower evidence-review search effort without reducing independent-review coverage or increasing false acceptance. Do not claim these targets as results or optimize efficiency before correctness gates pass.

## 7. Baseline comparison design

Compare identical adjudicated claims, source snapshots, lifecycle changes, access rights, authority roles and adversarial episodes across these arms:

1. controlled manual assurance-case review;
2. existing assurance-case notation/management using GSN/SACM;
3. native ALM/requirements/test/change workflows (e.g. Siemens Polarion);
4. native PLM/configuration/digital-thread workflows (e.g. PTC Windchill);
5. native safety-analysis methods and evidence (e.g. Ansys medini);
6. native model/simulation credibility and validation workflows;
7. AERO as a cross-system assurance overlay;
8. independent blinded adjudication as the reference label.

Do not score vendor tools on functions outside their scope. Preserve their system-of-record status and domain authority. Measure source export quality and integration privileges explicitly. AERO must not receive privileged evidence unavailable to baseline arms.

**Primary comparative outcomes:**
- adjudicated false admissions and undetected omissions;
- temporal replay accuracy;
- predecessor/change-impact closure;
- source query semantic fidelity;
- independence/common-cause detection;
- capsule replay and evidence portability;
- disclosure-ceiling correctness;
- review burden and time-to-decision after correctness parity.

AERO outperforms only if it demonstrates better cross-system proof closure, false-assurance detection, historical reconstruction or replayability under the same constraints—without increasing review burden or encouraging organizations to abandon proven PLM/ALM/safety workflows.

## 8. Interoperability strategy
The assurance-case interchange profile must preserve SACM 2.3 as the formal baseline and isolate SACM 2.4 beta as a separately versioned experimental profile. GSN v3 is a native notation target. Use stable source/target IDs, mapping-profile identity, exact schema versions and lossless extension storage. Where a round trip cannot preserve a field or relation, report an explicit semantic loss/unsupported result instead of silently flattening it.

For formal subproofs, use a proof-assistant integration (Isabelle/SACM is the first reference candidate) to carry theorem/proof objects and the assumptions, imported theories, checker/kernel and configuration to which they apply. Do not duplicate a proof kernel. The formal proof is one evidence artifact with a bounded proposition; it cannot turn unvalidated assumptions, measurements, models or physical statements into formally established facts.



AERO should map to, export to and consume established schemas rather than invent a competing universe:

| Ecosystem | Integration purpose | AERO boundary |
|---|---|---|
| OMG SACM 2.3 (formal) / 2.4 beta | Assurance claim, argument, evidence structure | Export proof graph and limitations; treat 2.4 as experimental until formal |
| GSN | Existing safety/assurance-case argumentation | Preserve human-readable rationale and responsibility |
| SysML v2 / API Services | Engineering model identities, relationships and change context | Bind model/configuration references and obligation provenance |
| OSLC RM / Configuration Management | Requirements and configuration resources | Link source-owned resources without claiming ownership of their semantics |
| ISO 23247-5 / 23247-6 | Manufacturing digital thread and federated digital-twin composition | Attach cross-system assurance provenance to lifecycle and twin identities |
| W3C PROV-O | Entities, activities, agents and derivation provenance | Use as a portable provenance vocabulary, not a truth guarantee |
| DSSE / in-toto / SLSA | Signed artifact and build/attestation provenance | Authenticate exact envelope/build artifacts; keep authorization and engineering semantics in AERO policy |

The standards above address different layers. AERO must not imply that interoperability mapping equals formal conformance or regulatory approval.

## 9. Standards and intended-use comparison envelope

The benchmark should use version-aware mappings to the standards relevant to the engineering programme.

- **FAA AC 20-115D / RTCA DO-178C / DO-330:** AC 20-115D is an active acceptable means (not the only means and not itself a regulation) and recognizes DO-178C and DO-330 families. AERO may carry software/tool evidence and provenance; it must not assign itself a TQL or claim software compliance.
- **SAE ARP4754B / ARP4761A:** current SAE recommended-practice revisions for aircraft/system development and safety assessment. AERO can bind requirement validation, implementation verification and safety evidence across sources. Note that FAA AC 20-174's published recognition text references ARP4754A; do not infer automatic acceptance of every later revision without authority-specific review.
- **SAE AIR6276 (March 2026):** information report on identifying, prioritizing and mitigating model/tool-use risks in aircraft/system development. AERO should complement it with exact model/tool/version/intended-use/assurance bindings, not claim to invent this discipline.
- **NASA-STD-7009B / NASA-HDBK-7009B:** model and simulation lifecycle credibility, with programme/project acceptance criteria approved by delegated technical authority. AERO should transport model identity, validation, uncertainty, intended-use boundary and approval evidence; it does not replace technical authority.
- **EASA MOC-5 SC-VTOL Issue 2 (5 November 2026) / EUROCAE ED-342 (September 2026):** aircraft-level and VTOL-specific simulation evidence, including representativeness and simulation-based handling qualities. AERO should capture multi-system/failure-case scope, transient behaviour, pilot-in-loop context and correlation evidence; it does not validate a simulator by hashing its report.
- **ISO 23247-5:2026 / ISO 23247-6:2026:** manufacturing digital-thread and integrated/unified/federated digital-twin composition. AERO is an assurance overlay, not a competing digital twin or PLM.
- **OMG SACM 2.3 formal / SACM 2.4 beta:** use 2.3 as the stable assurance-case interchange baseline; research 2.4 separately without assuming formal maturity.
- **SysML v2 / OSLC / W3C PROV-O:** use for typed model/resource and provenance interoperability.

Public reference links are included for reproducibility:
- [FAA AC 20-115D](https://www.faa.gov/regulations_policies/advisory_circulars/index.cfm/go/document.information/documentID/1032046)
- [SAE ARP4754B](https://saemobilus.sae.org/standards/arp4754b-guidelines-development-civil-aircraft-systems)
- [SAE ARP4761A](https://saemobilus.sae.org/standards/arp4761-guidelines-methods-conducting-safety-assessment-process-civil-airborne-systems-equipment)
- [SAE AIR6276](https://saemobilus.sae.org/standards/air6276-use-models-tools-aircraft-systems-development-a-strategy-development-assurance-aspects-examples)
- [NASA-STD-7009B](https://standards.nasa.gov/standard/NASA/NASA-STD-7009)
- [NASA-HDBK-7009B](https://standards.nasa.gov/standard/nasa/nasa-hdbk-7009)
- [EASA MOC-5 SC-VTOL Issue 2](https://www.easa.europa.eu/en/downloads/144423/en)
- [EUROCAE ED-342](https://www.eurocae.net/product/ed-342-guidance-on-using-simulation-in-handling-qualities-certification-of-vtol/)
- [ISO 23247-5:2026](https://www.iso.org/standard/87425.html)
- [ISO 23247-6:2026](https://www.iso.org/standard/87426.html)
- [OMG SACM 2.3](https://www.omg.org/spec/SACM/2.3)
- [OMG specifications catalogue — includes SACM 2.4 beta](https://www.omg.org/spec)
- [OMG SysML v2 final-adoption announcement](https://www.omg.org/news/releases/pr2025/07-21-25.htm)
- [W3C PROV-O](https://www.w3.org/TR/prov-o/)
- [DSSE protocol](https://github.com/secure-systems-lab/dsse/blob/master/protocol.md)
- [in-toto Statement v1](https://github.com/in-toto/attestation/blob/main/spec/v1/statement.md)

## 10. Frozen dataset, oracle and governance deliverables

Before execution, freeze:
1. protocol/schema versions and exact implementation commits;
2. supported query grammar and source adapter profile;
3. authority/trust-policy and key-state fixtures;
4. source catalogues and completeness declarations;
5. challenge root-cause definitions and challenge seeds;
6. positive, negative, boundary and common-cause controls;
7. independent oracle implementations and shared-dependency declarations;
8. blinded holdout and adjudication rubric;
9. sampling frame and statistical analysis plan;
10. vendor/manual baseline configurations and access privileges.

Every result card must distinguish:
- authored;
- structurally/schema validated;
- exact-head CI passed;
- implementation-diverse oracle passed;
- independently reviewed;
- source-owner qualified;
- domain/technical authority accepted.

Queued, skipped, not-run, unavailable, structurally validated and self-asserted checks are not passes.

## Current base-branch verification notes

The earlier exact-head formatting failures in the stacked IAB branches were inherited from the AERO v0.5 base. The six-file rustfmt cleanup is now present on the parent benchmark branch and the receipt-integrity branch; refreshed exact-head workflows are required before declaring the cleanup verified. The shared evidence-binding evaluator also distinguishes late/missing mapping approvals from scope/commitment failures: late or expired approvals remain `UNVERIFIED`, missing approval remains `INCOMPLETE`, and verified scope mismatch / failed verification remains `REJECTED`. These are disposition semantics, not compensable benchmark scores.

## 11. Release and decision gates

A v0.5 benchmark result may be published only when:
- v0.3 and v0.4 frozen artefacts remain unchanged;
- v0.5 preregistration and holdouts are frozen before evaluation;
- exact-head tests, schema validation, formatting and Clippy pass;
- a second implementation reproduces the declared composition disposition and digest;
- production adapters pass grammar-specific differential tests;
- source owners verify realistic export/execution fixtures;
- missing lineage and common dependencies produce UNKNOWN/abstention;
- independent adjudicators review all critical disagreements and false admissions;
- disclosure classes and limitations survive round-trip replay;
- the public report shows worst-family results, not only aggregates.

No benchmark result authorizes engineering acceptance, type certification, physical construction, maintenance release or physical work. Those remain decisions of the responsible engineering and regulatory authorities.

## 12. Expected research outcomes

v0.5 should answer a falsifiable question:

> Does AERO reduce false assurance and improve reproducible cross-system evidence closure, historical reconstruction and change-impact accuracy compared with existing engineering workflows, while preserving their authority boundaries and without increasing human review burden?

Until the benchmark demonstrates that claim, AERO's differentiated position is a research hypothesis: a vendor-neutral, proof-carrying assurance control plane over existing engineering systems—not a proven replacement and not a certification product.
