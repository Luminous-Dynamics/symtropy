# Firstlight persistence baseline comparison v0.1

**Status:** benchmark design; no comparative measurements yet.

## Why compare against established storage engines?

Firstlight currently owns a compact local persistence implementation: JSON snapshot plus append-only JSONL event journal, file synchronization, crash-tail handling and event-chain verification. This is a useful human-readable baseline and should not be discarded without measured reason.

However, atomic multi-record publication, optimistic concurrency and mature WAL recovery are established database capabilities. Worldwake/Firstlight should test whether its custom file store offers a meaningful advantage for the actual product workload rather than assume that a custom journal is automatically better.

## Comparators

### A. Current Firstlight SaveStore

Measure the current implementation as-is:
- snapshot write through temporary file, file sync and rename;
- JSONL event append and sync_data;
- incomplete final-record recovery;
- full journal hash-chain verification;
- snapshot anchor membership check.

Known current boundary: anchor membership is not replay-to-state equivalence. Append validates each event's own hash but does not compare previous_hash against the durable current journal head before append. The exact platform durability profile needs testing.

### B. SQLite in WAL mode

SQLite WAL is a serious embedded baseline. Its documentation describes append-oriented commits in the WAL, concurrent readers with a writer, sequential I/O and checkpointing. The durability profile matters: synchronous=FULL syncs the WAL on each transaction commit; NORMAL can preserve consistency while allowing a recent transaction to roll back after power loss/hard reboot. Do not report WAL results without naming journal_mode, synchronous setting, VFS, checkpoint policy and OS.

References:
- https://www.sqlite.org/wal.html
- https://www.sqlite.org/atomiccommit.html
- https://www.sqlite.org/pragma.html

### C. KurrentDB / event-native server baseline

KurrentDB documents an append-only immutable event log, durable acknowledged writes, consistent event ordering and sequential event numbering. Its stream model and expected-revision/optimistic-concurrency behavior are useful comparators for online/shared-world authority, but a server-side event database is not automatically the best offline single-player save backend.

References:
- https://docs.kurrent.io/getting-started/features
- https://docs.kurrent.io/getting-started/introduction
- https://github.com/kurrent-io/KurrentDB/issues/4287

## Matched protocol

All comparators must use:
- the same canonical event payloads and event sizes;
- the same event count and payload distribution;
- identical checkpoint cadence;
- identical hardware, filesystem, OS, storage device and power profile;
- declared durability settings;
- warm and cold runs;
- 1 writer, concurrent readers, and multi-writer contention where supported;
- batch sizes (1, 16, 128, 1024);
- injected crash points and corrupted-tail/record conditions.

Do not compare SQLite FULL durability with JSONL without sync, or Kurrent's server acknowledgement with local buffered writes.

## Metrics

Report independently:
- append latency p50/p95/p99;
- batch commit latency;
- snapshot/checkpoint duration;
- restart and recovery time;
- events/second;
- bytes written per committed event;
- database/journal growth and checkpoint amplification;
- concurrent read latency;
- lost acknowledged commits;
- duplicate applications;
- false acceptance of malformed or stale events;
- generation replay/state-equivalence rate;
- portability/export time and output readability.

## Hard qualification rules

- Acknowledged/durable semantics must be declared and matched.
- No invalid predecessor append may be accepted.
- No partial snapshot+journal generation may become current.
- No committed event may be silently lost or applied twice.
- Recovery must preserve the last verified generation or explicitly report no safe recovery point.
- A database's internal integrity check does not replace application-level event semantics or causal-parent verification.
- Human-readable export remains available even if a binary or database backend is selected.

## Decision rule

Do not replace SaveStore merely because SQLite or KurrentDB is faster on one benchmark. Choose per deployment profile:
- offline/single-player local save;
- local co-op/shared device;
- dedicated server/worldline;
- player-exportable archival worldline.

A hybrid can be appropriate: transactional local storage for commits plus a canonical, signed/exportable event bundle for portability. That is a candidate architecture, not a decision.

## Sources and current evidence

SQLite WAL and atomic-commit behavior is documented by SQLite. KurrentDB documents its event-native log and durable acknowledged writes. These are capability references, not independent performance comparisons against Symtropy. All comparative outcomes remain unmeasured.
