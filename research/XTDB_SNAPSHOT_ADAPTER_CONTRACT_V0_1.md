# XTDB snapshot adapter contract — proposed v0.1

## Purpose

Use XTDB's existing repeatable-read basis rather than rebuild temporal storage. The adapter must connect a real XTDB snapshot basis to the exact exported projection and the downstream policy-run receipt.

## Existing XTDB capabilities to preserve

XTDB documents a query basis as two distinct values:
- snapshot: an upper bound on visible transactions;
- clock time: the time used by current-time and valid-time semantics.

A read-only transaction pins a stable basis across its queries. XTDB supports retrieving a `SNAPSHOT_TOKEN` and reusing it in a later transaction. Its documentation warns that `SNAPSHOT_TIME` alone is weaker: a lagging node can catch up between calls and produce different results for the same nominal time. For audit-grade replay, retain and reuse the token and explicit clock time.

References:
- https://docs.xtdb.com/about/txs-in-xtdb.html
- https://docs.xtdb.com/reference/main/sql/queries.html

## Adapter boundary

The adapter should expose a small interface, not own a second database:

```text
begin_read_only(snapshot_token?, clock_time)
query_projection(query_digest, params, schema_digest)
export_ordered_rows(ordering_contract)
show_snapshot_token()
close_read_only()
replay_same_snapshot(snapshot_token, clock_time, query_digest, params)
```

The interface names above are conceptual; no executable XTDB client is included in this increment.

## Required capture receipt

For each run, the adapter should persist:
- XTDB version and node/database identity;
- transaction/read-only basis identifier;
- exact returned `SNAPSHOT_TOKEN` (do not substitute `SNAPSHOT_TIME`);
- explicit `CLOCK_TIME` matching the declared decision basis;
- transaction's first-query boundary and read timestamp;
- query text/AST digest, parameters digest and stable ordering contract;
- projection/transform/schema digests;
- ordered returned row IDs and row digests;
- manifest Merkle root and adapter attestation signature;
- exact bytes or content-addressed object location for the exported canonical projection.

A snapshot token is a backend locator, not itself a proof to an independent verifier. An XTDB-specific adapter must actually re-open/re-query that token and compare the resulting projection root. The signed adapter receipt asserts which backend and token were used; the independent replay checks the database behavior.

## Conformance experiments

1. Open read-only basis, query once, capture snapshot token; re-run same query with same token and clock time: byte-identical canonical projection and root.
2. Append new transactions after token capture; same token replay must not expose them.
3. Use same token but different clock time; demonstrate/record valid-time differences while system snapshot remains pinned.
4. Use same snapshot time without token on a lagging/catching-up node; test whether result changes. This is a negative control demonstrating why snapshot time alone is insufficient.
5. Change query filter, parameter, sort order, schema or transform while keeping snapshot token: query/projection digest and result root must change or reject.
6. Drop one row or inject a row in the export layer: manifest root and adapter receipt must fail independent replay.
7. Replica failover and node lag: distinguish unavailable/BOUNDED from empty results.
8. Cross-database/multi-database transaction basis: test whether one token defines the required consistency boundary across all relevant relations.

## Security and consistency rules

- Never infer `PRESENT_IN_DECISION_SNAPSHOT` from timestamps alone.
- A result from a lagging replica is not equivalent to a token-pinned result.
- A token's scope, database set, clock time and backend version belong in the receipt.
- An adapter signer proves only that the trusted adapter key attested to a result; actual replay is still required.
- Missing token, changed projection, non-deterministic ordering, read errors or incomplete pages => `UNRESOLVED` / `BOUNDED`, not a passing certificate.
- Retain a policy-run receipt with the exact post-transform input bytes/root to distinguish snapshot presence from solver consumption.

## Implementation plan

1. Build a disposable XTDB test instance at a pinned release and publish the fixture dataset.
2. Implement a Rust adapter crate using a supported XTDB client/HTTP API, while keeping the semantic oracle independent of the adapter.
3. Store capture receipts as immutable artifacts; no bespoke event store.
4. Re-query using the same snapshot token and compare exact canonical projection and manifest roots.
5. Run mutation/lag/failover attacks before comparing latency.
6. Only after exact-root agreement, compare end-to-end query + export + verification against a SQL baseline.
