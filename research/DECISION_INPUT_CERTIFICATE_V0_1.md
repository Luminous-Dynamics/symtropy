# Proof-carrying decision-input certificate v0.1

**Status:** synthetic reference implementation and verifier; research pre-alpha.  
**Parent:** actor-exposure frontier v0.1 / Symtropy #8224.  
**Research issue:** Symtropy #8225.

## 1. Research thesis

A temporal event ledger is not a proof of the information used by a decision process. A wall-clock cutoff does not establish which transactions were visible to a read replica, whether a collector had durably committed an event, or what input bytes were actually passed to a solver.

The target artifact is a **decision-input certificate** that independently binds a data snapshot to an exact extracted input set and a specific policy execution. It does not certify the truth of the claims or comprehension by humans.

## 2. Paradigm shifts

### 2.1 From event time to multi-boundary observability

Maintain independent fields:

- `occurred_at`: origin-clock event time;
- `observed_at`: collection system first-observed time;
- `committed_at`: authoritative durable transaction/commit time;
- `decision_at`: decision wall-clock time;
- `snapshot_token`: stable database snapshot/basis;
- `policy_run.executed_at`: execution time attached to the decision;
- `policy_run.input_root_sha256`: ordered canonical payload root actually signed by the policy runner.

OpenTelemetry distinguishes `Timestamp` (origin event time) from `ObservedTimestamp` (collector-observed time). Do not map its `ObservedTimestamp` to durable database commit time. <https://opentelemetry.io/docs/specs/otel/logs/data-model/>

### 2.2 From “was available” to typed evidence strength

The verifier keeps three independent dimensions: temporal eligibility, presence in a signed snapshot manifest, and consumption by a signed policy-run receipt. No blended confidence score is emitted. A later collector observation or commit remains `LATER_CORROBORATED`, not historical online input.

### 2.3 From log integrity to reproducible computation

A durable audit log can show what was recorded. A snapshot token can define what a query saw. A policy-run receipt can bind the exact ordered input set. The certificate composes them:

`SNAPSHOT TOKEN + CLOCK TIME -> QUERY / TRANSFORM / SCHEMA -> INPUT ROOT -> POLICY RUN -> DECISION`

The certificate makes the links explicit; backend-specific adapters still need to prove that the signed statements correspond to actual system behavior.

### 2.4 From centralized trust to independently checkable statements

The prototype uses two role-separated Ed25519 signers:
- snapshot provider signs snapshot metadata and manifest root;
- policy runner signs decision, policy build, query/schema digests, snapshot token, run identity, execution time and ordered input root.

This separation prevents one signature from silently standing in for both database visibility and policy consumption. The certificate pins the exact trust-store version and digest used by the verifier; this detects substitution during verification but does not authenticate the trust-store distribution. The trust store remains an external trust anchor. Signatures establish that an accepted key made a statement; they do not establish that the statement is true unless key custody, authorization, runtime integrity and operational controls are independently qualified.

### 2.5 From “unknown” to safe abstention

Missing or invalid record times return `UNRESOLVED`; records consumed but not in the pinned snapshot or not time-eligible cause hard verification failure. Missing/unknown trust keys, invalid signatures, expired or revoked keys, root mismatch and malformed policy receipts all fail closed.

## 3. Data contract

### 3.1 Decision

`decision_id`, `decision_at`, `policy_id`, `policy_version`, `policy_build_sha256`, `input_root_sha256`.

### 3.2 Query

`query_id`, `query_sha256`, `transform_sha256`, `schema_sha256`.

### 3.3 Snapshot

`backend`, `snapshot_token`, `snapshot_clock_time`, `read_at`, `projection_id`, `projection_sha256`, `manifest_records`, `manifest_root_sha256`, and a role-scoped Ed25519 attestation.

The v0.1 profile requires `snapshot_clock_time == decision_at` and `read_at <= executed_at`. XTDB documents a query basis as a snapshot plus clock time and recommends retaining/reusing `SNAPSHOT_TOKEN` for full repeatability; `SNAPSHOT_TIME` alone is only an approximation. <https://docs.xtdb.com/about/txs-in-xtdb.html>

### 3.4 Policy run

`solver_run_id`, `executed_at`, `policy_build_sha256`, `snapshot_token`, ordered `input_record_ids`, `input_root_sha256`, and a role-scoped Ed25519 receipt. The signature binds decision ID/time, policy identity/version/build, query and transform/schema digests, snapshot token/root, run ID, execution time, ordered record IDs and input root.

### 3.5 Evidence records

Each record binds its own stable record ID, three time boundaries and typed payload. The snapshot manifest commits to sorted `(record_id, record_sha256)` entries. Each evidence record also carries a distinct `policy_input` object: the exact post-transform row payload supplied to the decision engine. The policy input root commits to the ordered sequence of `(record_id, digest(policy_input))` entries, so row projection and input order cannot silently change. This prevents mistakenly using the full audit-row digest as though it were the exact policy input.

## 4. Cryptographic design

### 4.1 Ed25519

Ed25519 uses the RFC 8032 EdDSA construction. <https://www.rfc-editor.org/rfc/rfc8032.html> The prototype uses the `cryptography` implementation; private keys are never included in the fixture trust store. The deterministic seeds in the fixture generator are public test material only.

### 4.2 Merkle manifest

The manifest root now uses a streaming stack with O(log n) auxiliary memory for the Merkle fold, after rows have been placed in canonical order. The complete certificate verifier still parses/retains its JSON input and row assessments, so this does not imply O(log n) end-to-end memory. The manifest root uses Certificate Transparency style domain separation: `H(0x00 || leaf)` and `H(0x01 || left || right)`. Inclusion proof generation/verification is tested on small trees. RFC 9162 defines inclusion proofs for membership and consistency proofs for append-only history. <https://datatracker.ietf.org/doc/html/rfc9162>

### 4.3 Canonicalization caveat

The current code uses a restricted Symtropy canonical JSON profile: ASCII property names, NFC strings, integer-only numbers bounded to the interoperable safe-integer interval [-9007199254740991, 9007199254740991], strict RFC 3339 timestamp syntax, sorted keys and UTF-8. It is explicitly **not** RFC 8785 JCS. RFC 8785 defines canonical JSON through I-JSON constraints and deterministic serialization/sorting. <https://www.rfc-editor.org/rfc/rfc8785.html> A production/cross-language profile must use a compliant implementation and conformance vectors, or choose a standardized deterministic binary encoding.

### 4.4 Transparency services

IETF RFC 9943 defines SCITT signed statements and transparency receipts; it describes receipt evidence of registration in a transparency service. <https://www.ietf.org/ietf-ftp/rfc/rfc9943.html> This increment does not implement SCITT receipt syntax/verification, transparency-service identity, witness policy or consistency monitoring. Do not equate an Ed25519 snapshot/policy signature with a SCITT receipt.

## 5. Threat model and non-goals

The verifier detects unauthorized modification relative to a caller-supplied trust store, root mismatch, key-role/time violations, policy/snapshot mismatch, duplicate identifiers, unresolved timing, and false claims that a record was consumed without being in the manifest.

Not implemented:
- authenticating the trust-store distribution / root CA or key ceremony;
- trusted signing timestamps (a self-asserted `signed_at` is not a TSA proof);
- OCSP/CRL or key compromise time semantics beyond the local test trust-store rule;
- XTDB API calls or validation of an actual XTDB snapshot token;
- Datomic, PostgreSQL or other database adapters;
- SCITT receipt and transparency-service verification;
- trusted execution / attestation of the policy runner;
- source truth, human reading, comprehension, intent or policy morality.

An independent verifier can check that a trusted key signed a claim. It cannot make the claim true solely through cryptography.

## 6. Industry baseline and matched comparison

| Baseline | Existing strength | Fair comparison point |
|---|---|---|
| OpenTelemetry Logs | Standard origin `Timestamp` and collector `ObservedTimestamp` fields | Timestamp mapping and late/clock-skew semantics |
| XTDB | Bitemporal history, query basis and reusable snapshot token/clock time | Repeatable snapshot extraction, token retention and export cost |
| Datomic | Transaction-time `as-of` views | Exact transaction basis + valid-time filtering + receipt export |
| SQL temporal / MVCC | Transaction snapshots and application/valid-time predicates depending on engine | Isolation level, snapshot reuse, temporal range semantics, query/serialization costs |
| RFC 9162 Merkle tree | Inclusion and consistency proofs | Proof size, verifier CPU, append-only verification |
| RFC 9943 SCITT | Signed statements and transparency receipts | Receipt verification, issuer identity, registry and audit behavior |
| This verifier | Composed snapshot manifest + policy run receipt + independent dispositions | Cross-layer correctness and overhead, not storage-engine superiority |

XTDB explicitly differentiates `SNAPSHOT_TOKEN` from `SNAPSHOT_TIME`, warning that the latter may not reproduce the same transaction set when a queried node catches up. <https://docs.xtdb.com/about/txs-in-xtdb.html>

Datomic `as-of` can select a database basis by transaction id, basis time or instant; use transaction identity when wall-clock ambiguity matters. <https://docs.datomic.com/reference/filters.html>

Do not compare our verifier to a vendor by measuring a signature/hash-only pipeline against a fully indexed query engine. All systems must receive the same candidate records, claim/source version mapping, snapshot boundary, query/projection, ordered policy input and trust assumptions.

## 7. Benchmarks and targets

### 7.1 Correctness gates

- 100% exact agreement with an independent finite oracle for all frozen small histories;
- zero acceptance of modified certificate, snapshot manifest, candidate record or policy-input root;
- zero acceptance of unknown, wrong-role, expired-at-signature or revoked-at-signature keys;
- zero consumption of evidence absent from signed snapshot manifest;
- zero consumption of evidence with unresolved or post-decision times;
- 100% deterministic recomputation of certificate, manifest and policy-input digests;
- zero future-observation / future-commit leakage;
- zero omitted reason codes;
- key rollover, key compromise, trust-store rollback and clock attacks must be separate scenarios, not hidden under one signature test.

### 7.2 Performance gates (hypotheses)

Target for a Rust implementation on a documented single-core reference host:

| Manifest/evidence records | Full verifier p95 target |
|---:|---:|
| 10,000 | < 50 ms |
| 100,000 | < 500 ms |
| 1,000,000 | < 5 s |

Measure p50/p95/p99 over >=1,000 warm runs when feasible, cold-start time, peak RSS, bytes per record, Merkle proof size, signature-verification cost, policy-root construction, snapshot export cost, append throughput and verification concurrency. Keep storage query latency separate from certificate verification latency.

### 7.3 Local prototype measurements

On Python 3.13.5, a four-record synthetic end-to-end certificate was verified over 100 warm samples: p50 1.345 ms, p95 2.923 ms, p99 4.782 ms. Single-pass scale path measured canonical record hashing + sorting + Merkle manifest root + capped policy root: 100 rows 7.609 ms; 1,000 59.339 ms; 10,000 561.690 ms; 100,000 6,195.124 ms.

The 100,000-leaf streaming Merkle-only fold measured 4,858 ms and 2,934 bytes of traced peak allocation for the fold primitive; this excludes the certificate parser and upstream sorting. The separate 100,000-leaf streaming Merkle-only fold measured 4,858 ms and 2,934 bytes of traced peak allocation for the fold primitive, excluding upstream sorting and certificate parsing. These component timings are not full-verifier p95; no live XTDB/Datomic/SQL service, remote signatures, network, concurrency or vendor baseline was included. Do not claim SOTA superiority.

## 8. Next experiments

1. XTDB adapter: actual read-only transaction, retained `SNAPSHOT_TOKEN`, explicit `CLOCK_TIME`, projection hash and independent same-token re-query.
2. SQL adapter: transaction isolation level plus application/system time filtering and stable snapshot export.
3. Datomic adapter: transaction `as-of` basis, valid-time filter and receipt.
4. Full RFC 8785 JCS conformance vectors and second-language verifier.
5. SCITT receipt verification and signed-statement registration / inclusion tests.
6. Real policy engine adapter: emit policy-run receipt in the runtime at the boundary where ordered input rows are actually deserialized.
7. Rust implementation after semantic contract freezes; compare against Python, XTDB, Datomic and SQL under identical traces.
8. Privacy study: pseudonym rotation, per-audience redaction, salted commitments and selective disclosure; do not expose raw actor identifiers or hash low-entropy sensitive fields unsalted.
