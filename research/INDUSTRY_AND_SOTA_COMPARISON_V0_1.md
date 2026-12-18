# Industry and SOTA comparison — Decision Input Certificate v0.1

Research snapshot: 18 December 2026. Capability comparison and matched-benchmark plan; not a vendor ranking.

## Existing systems should be composed, not rebuilt

| System / standard | Established capability | How this work should relate |
|---|---|---|
| OpenTelemetry Logs | Distinguishes origin `Timestamp` from collection-system `ObservedTimestamp`. | Preserve both; add durable commit and snapshot/policy receipt boundaries. |
| XTDB | Immutable bitemporal database, query basis = snapshot + clock time, reusable snapshot token. | Primary snapshot/replay backend candidate. Prove exact projection and policy consumption above it. |
| Datomic | Immutable transaction history and `as-of` basis by transaction ID/time. | Matched transaction-history comparator; do not claim application semantics are impossible there. |
| SQL temporal / MVCC | Transactions, isolation levels and valid/system time patterns. | Matched relational baseline with same predicates, consistent snapshot and export. |
| W3C PROV-O | Entity / Activity / Agent provenance interchange. | Map certificate lineage to standard provenance terms; not a verifier or temporal engine. |
| RFC 8785 JCS | Standardized deterministic JSON canonicalization profile. | Adopt full conformance before cross-language cryptographic interoperability. Current code is only a narrower project profile. |
| RFC 8032 Ed25519 | EdDSA signature algorithm and test vectors. | Used for role-separated synthetic snapshot and policy-run signer examples. |
| RFC 9162 CT | Merkle inclusion and consistency proofs. | Used for domain-separated Merkle manifest roots and small proof tests. |
| RFC 9943 SCITT | Signed statements and transparency-service receipts. | Next integration point; this increment does not implement SCITT receipt syntax or services. |

Primary references:
- OpenTelemetry: https://opentelemetry.io/docs/specs/otel/logs/data-model/
- XTDB basis and snapshot tokens: https://docs.xtdb.com/about/txs-in-xtdb.html
- XTDB SQL query basis: https://docs.xtdb.com/reference/main/sql/queries.html
- Datomic as-of: https://docs.datomic.com/reference/filters.html
- W3C PROV-O: https://www.w3.org/TR/prov-o/
- RFC 8785: https://www.rfc-editor.org/rfc/rfc8785.html
- RFC 8032: https://www.rfc-editor.org/rfc/rfc8032.html
- RFC 9162: https://datatracker.ietf.org/doc/html/rfc9162
- RFC 9943: https://www.rfc-editor.org/rfc/rfc9943.html

## The contribution that remains to be qualified

Not bitemporal storage, signatures, or Merkle trees individually. The target is the **cross-layer binding**:

`backend snapshot + clock -> exact query/projection -> canonical row manifest -> ordered policy-input payload root -> policy run -> decision`

A separate snapshot-provider signature and policy-run signature make the two trust assertions independently verifiable. The independent verifier recomputes both roots and all record dispositions. The trust store, signer lifecycle and backend adapter remain external trust infrastructure.

## Fair benchmark design

Use identical source versions, candidate records, actor types, time windows, exact filters, schema/projection, ordered policy input and decision run across each baseline. Compare:

1. naive event-time filter (diagnostic negative control);
2. dual-time SQL query without fixed snapshot (diagnostic only);
3. SQL repeatable-read transaction + transaction/snapshot identifier + canonical export;
4. XTDB `SNAPSHOT_TOKEN` + explicit `CLOCK_TIME` + canonical export;
5. Datomic `as-of` transaction basis + application valid-time filter;
6. signed JSON report without snapshot replay;
7. Merkle-manifest + Ed25519 snapshot receipt;
8. full decision-input certificate + policy-run receipt;
9. SCITT-backed signed statement and receipt once a real service is deployed.

Measure correctness and provenance first. A baseline is not inferior because it implements the same contract in SQL or app logic. Report implementation complexity, operators' burden, retention and privacy footprint alongside performance.

## Targets

Correctness gates:
- 100% exact agreement with an independently written finite oracle;
- zero accepted manifest/policy-root tampering;
- zero invalid/untrusted signer acceptance;
- zero consumed records absent from the signed snapshot;
- zero future-observed or future-committed evidence entering a decision input;
- byte-identical replay from the same snapshot token, clock, query, transform and schema.

Rust performance hypothesis on documented single-core reference hardware:
- p95 < 50 ms at 10^4 records;
- p95 < 500 ms at 10^5 records;
- p95 < 5 s at 10^6 records.

Run >=1,000 warm measurements for stable tail estimates. Separate query, export, canonicalization, Merkle, Ed25519, and full-verifier costs. Include p50/p95/p99, cold starts, CPU, peak RSS, proof bytes, append throughput, correction/revocation behavior and concurrent writers.

## Current evidence, not sales claims

The Python 3.13.5 local prototype passes 46 adversarial tests. Four-record full verifier over 100 warm samples: p50 1.345 ms, p95 2.923 ms, p99 4.782 ms. Component single-pass path: 100 rows 5.616 ms, 1,000 rows 60.390 ms, 10,000 rows 547.992 ms, 100,000 rows 5,103.256 ms. The separate 100,000-leaf streaming Merkle-only primitive measured 4,858 ms with 2,934 bytes traced peak allocation. This does not include certificate parsing or upstream sorting. These are not matched vendor baselines, and the 100k component figure is not full certificate end-to-end p95. No SOTA victory is established.

## Biggest near-term risks

- Project canonicalization profile is not full RFC 8785; cross-language signing is premature.
- Trust store delivery is out-of-band and not signed/anchored by this prototype.
- `signed_at` is self-asserted unless anchored by a trusted timestamp or transparency receipt.
- XTDB snapshot token has not yet been fetched/replayed by a real adapter.
- A trusted policy runner key says who signed the consumed-input assertion, not that its runtime was honest.
- Signatures cannot prove source truth, human reading, comprehension, intent or policy morality.
