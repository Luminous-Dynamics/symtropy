# Firstlight causal event and replay conformance contract v0.1

**Status:** proposed implementation contract; documentation only  
**Tracking:** [#8069](https://github.com/Luminous-Dynamics/symtropy/issues/8069) and [#8070](https://github.com/Luminous-Dynamics/symtropy/issues/8070)  
**Related existing work:** [PR #8051](https://github.com/Luminous-Dynamics/symtropy/pull/8051)

## Purpose

Close the gap between a chronological hash-linked log and a replayable causal record of Firstlight world transitions. Reuse `symtropy-game-state`, `symtropy-persistence` and `symtropy-firstlight`. Do not add another Chronicle, event store, world state or save subsystem.

## Distinguish five properties

- **Order:** event B committed after event A.
- **Integrity:** event bytes/payload match content hash and predecessor link.
- **Causal dependency:** event B requires event A or a defined set of direct parents.
- **Replay:** applying typed committed events under a named reducer profile reconstructs state.
- **Snapshot equivalence:** replayed canonical state digest and logical tick equal the checkpoint manifest.

None implies all the others. In particular, a hash chain is not a causal model, and the presence of a snapshot anchor is not proof of state equivalence.

## Event causal-parent rules

Reuse the existing `EventEnvelope<T>` fields where possible. For a verified same-chain event stream:

1. Deterministic event IDs match namespace/seed/ordinal derivation.
2. Previous-hash linkage matches exactly.
3. Logical ticks obey the declared monotonicity rule.
4. Every direct parent resolves to an earlier event in the same declared event universe.
5. Parents are unique; self-parent, forward-parent, missing-parent and future-tick parent are rejected.
6. A cross-chain parent is not represented by a bare `StableId`; it requires chain identity, event identity and a declared verification policy.
7. Parent lists contain *direct dependencies*, not every preceding event.
8. Unknown required event kinds or payload schemas are preserved/quarantined or rejected under an explicit compatibility policy; they are never silently treated as no-op.

A parent edge means “required input/dependency for this transition”; it is not proof of a complete scientific causal explanation. Observations, reports, inferences, predictions and causal hypotheses remain distinct.

## Typed transition payloads

The existing `FirstlightEvent { kind: String, summary: String }` may remain useful as a presentation projection, but it should not be the only authoritative replay representation for consequential transitions.

Use versioned typed events or domain-owned transition payloads for actions such as:
- Bent Feeder action accepted, including actor, precondition digest and resulting domain state digest;
- catastrophe preparation applied;
- simulation interval advanced under a named reducer profile;
- Crawler cargo loaded/secured with custody and measured state;
- route qualification recorded with evidence references;
- departure started with eligibility receipts.

Do not introduce a duplicate event language if an existing domain event already represents the transition.

## Replay profile

A replay profile must bind:
- event schema version;
- reducer/application version;
- content version;
- deterministic simulation profile;
- required external inputs/evidence receipts;
- migration profile, if used.

Replay begins from a declared genesis or checkpoint and applies a contiguous, verified event suffix. It fails closed on missing causal parents, unknown required event kinds, reducer incompatibility, invalid transition preconditions or state digest mismatch.

Canonical state hashing must define explicit included/excluded state. Do not hash arbitrary unordered maps or transient render/ECS presentation state.

## Snapshot and generation publication

A saved generation manifest should bind:
- generation ID;
- snapshot schema and content version;
- reducer profile;
- snapshot tick;
- event-chain identity and head hash;
- canonical state digest;
- file digests and sizes;
- parent generation and migration receipt.

Recommended protocol:

1. Write to a unique staging generation.
2. Write snapshot and complete journal segments.
3. Flush/sync files and required directory metadata for the declared platform profile.
4. Verify journal continuity, causal-parent closure, snapshot anchor, replay result and canonical state digest.
5. Write and sync the generation manifest.
6. Atomically publish the current-generation pointer under the declared filesystem contract.
7. Retain the previous verified generation until the new generation passes post-publication validation and the retention policy permits collection.

A failed staged generation must not replace the last verified generation. Filesystem rename atomicity is not a universal durability guarantee; Linux/macOS/Windows semantics must be measured and stated separately.

## Failure-injection matrix

Interrupt after: staging creation; snapshot write; journal record N; file sync; directory sync; manifest write; pointer temp write; pointer rename; post-commit verification. Also test disk-full, permission error, truncated final record, malformed complete record, duplicate append, stale predecessor, unknown event schema, missing parent and snapshot/journal digest mismatch.

Required behavior:
- restore selects the previous verified generation or explicitly reports none;
- no partial generation becomes current;
- no committed event is silently lost or applied twice;
- corruption is not rewritten to appear valid;
- recovery itself is recorded;
- prior verified generations remain available under policy.

## Acceptance criteria

- [ ] Same event sequence + reducer profile yields identical canonical state digest.
- [ ] Missing, duplicate, self, forward and unresolved cross-chain parents fail closed.
- [ ] An unrelated earlier event is not automatically treated as a causal parent.
- [ ] A present journal anchor without state equivalence does not qualify the snapshot.
- [ ] Replayed snapshot tick and digest match the generation manifest exactly.
- [ ] A failed staged generation leaves the previous current pointer unchanged.
- [ ] A complete malformed journal record is never silently discarded as a crash tail.
- [ ] Event append rejects stale/wrong predecessor before durable write.
- [ ] Reducer/schema mismatch defers or migrates with an explicit receipt.
- [ ] Chronicle can explain event, evidence, inference and causal hypothesis separately.

## Benchmarks

Report separately:
- replay throughput (events/s) and wall time;
- p50/p95/p99 save and recovery latency;
- bytes written per event and generation;
- peak working memory;
- recovery result by injected failure point;
- exact replay-equivalence rate;
- corruption detection latency;
- false acceptance rate under negative controls;
- migration success and preservation of unknown state.

Correctness gates are non-compensatory. Performance cannot offset an accepted invalid causal parent, falsely qualified snapshot or partially published generation.

## Scope boundaries

Phase 1: single-process/local Firstlight deterministic reference profile.  
Phase 2: process/OS crash testing across Linux, macOS and Windows.  
Phase 3: worldline fork/confluence, remote evidence, network partitions and multi-authority commits.

Do not claim Phase 3 from Phase 1. Do not add a second game state, memory DB, Chronicle or save system.
