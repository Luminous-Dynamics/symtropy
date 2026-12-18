# Incremental journal verification: correctness/performance frontier v0.1

**Status:** benchmark design; no optimization implemented or measured yet.  
**Tracking:** [#8144](https://github.com/Luminous-Dynamics/symtropy/issues/8144), [#8070](https://github.com/Luminous-Dynamics/symtropy/issues/8070), draft [#8135](https://github.com/Luminous-Dynamics/symtropy/pull/8135).

## Finding

The current #8135 draft append path takes an exclusive lock, reads the existing JSONL journal into memory, decodes and verifies every complete event, builds the event-ID set, then validates and appends one new event. This is a conservative correctness reference, but work and I/O grow with journal length. For N one-event appends, repeated full scans produce O(N²) aggregate verification work and O(N) temporary memory per append.

A correct but increasingly expensive append path can become an architectural problem for long-lived settlements, multi-year worldlines and large Chronicles.

## Required approach

Keep the full scan as the bootstrap/recovery oracle. Investigate a versioned verified-head/index manifest that records the last verified byte offset, chain namespace/seed, event count, head event ID/hash/tick, reducer/schema profile and the parent-resolution data required by same-chain causal-parent rules.

Under the existing exclusive journal lock:

1. Verify the manifest's identity/profile and compare its offset/head metadata with the actual journal.
2. If the manifest is absent, stale, malformed, incompatible or inconsistent, fall back to full verification/rebuild or fail closed.
3. Verify only complete records after the verified offset, checking deterministic IDs, hashes, links, ticks, duplicates and direct parents against prior verified state.
4. Append the new record and sync it.
5. Publish an updated manifest with an atomic/durable protocol.
6. On recovery after a crash between journal sync and manifest publication, verify the newly durable suffix and advance the manifest exactly once.

A sidecar must never be treated as authoritative merely because it exists. Its failure semantics are part of the persistence design.

## Benchmark protocol

Compare the full-scan implementation with an incremental candidate at 100, 1,000, 10,000, 100,000 and 1,000,000 historical events. Use identical event sizes, causal-parent distributions, hardware, OS, filesystem and durability settings.

Report append p50/p95/p99, events/second, bytes read/written per append, peak temporary memory, verified-index size, bootstrap/rebuild time, restart/recovery time, full-scan vs incremental accept/reject equivalence, and crash-injection outcomes.

Test one writer, cooperating concurrent writers, readers, stale predecessor, wrong namespace/seed, malformed tail, corrupted prefix, missing/duplicate parent and stale/tampered manifest.

## Non-compensatory acceptance

- Same positive/negative fixtures produce the same acceptance decisions under full-scan and incremental paths.
- No invalid chain/head/parent or deterministic event ID is accepted.
- Crash after journal durability but before manifest publication recovers exactly once.
- Crash before journal durability cannot publish the new head.
- Rebuild from the journal yields the same head/index state as incremental operation.
- Normal append work is bounded by appended suffix/index work rather than rescanning the full historical journal.
- No performance claim is made from synthetic operation counts alone; benchmark the actual Rust implementation on declared hardware and platform profiles.

## Decision rule

Do not prematurely replace the simple full scan. Preserve it as a reference verifier and recovery fallback. Adopt incremental state only when its crash semantics, consistency and performance benefit are demonstrated. Compare a database/WAL backend under matched profiles before making a storage architecture choice.
