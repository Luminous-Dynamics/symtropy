# Firstlight source reconciliation v0.1

**Reviewed base:** `main` at `16e823acab71ed3b99ac720f58735e1320941e30`  
**Date:** 2026-12-16  
**Status:** source-grounded review; no production code changed

## Identity and scope

Firstlight remains the original game concept and opening product lane. The canonical game promise and six playable pillars remain authoritative. Worldwake is a proposed evolution/working title, not a settled rename. Vector is deferred until its source is published.

This review covers the public Firstlight headless composition crate, selected domain crates and canonical/operations documents. It is not a complete audit of every crate, renderer, private workspace file, or authored GDD asset.

## Existing owners (reuse; do not duplicate)

| Concern | Existing owner | Confirmed interface |
|---|---|---|
| Headless opening composition | `symtropy-firstlight` | `FirstlightSession`, `FirstlightWorld`, reference sequence |
| IDs, fixed ticks, event envelope/chain | `symtropy-game-state` | `StableId`, `SimulationClock`, `EventEnvelope`, `EventChain` |
| Snapshot and journal | `symtropy-persistence` | `SaveSnapshot`, `SaveStore` |
| Residents and scoped knowledge | `symtropy-residents` | `Resident`, needs, obligations, `KnowledgeBase`, privacy context |
| Field Deck / bounded IRIS assessment | `symtropy-iris` | `IrisState`, assessment, explicit permissions |
| Bent Feeder operation | `symtropy-firstlight-bent-feeder` | deterministic operation/action state machine |
| FC-1 catastrophe | `symtropy-firstlight-catastrophe` | seeded field, infrastructure state and observer-local observations |
| Crawler continuity | `symtropy-crawler-core` | cargo, capacity and route qualification |

The Firstlight README explicitly says that gameplay truth, persistence, residents, IRIS, catastrophe progression and Crawler budgets remain headless/testable without renderer or network. The Old Waterworks Bevy example is a presentation/interaction prototype; new product rules belong in the app or owned domain crates first.

## Confirmed gaps

### A. Canonical headless fixture is a product spine, not the complete first-40-hour population

The audited `FirstlightSession::canonical(seed)` path seeds a single resident fixture (Mina) with a need and obligation. `advance(ticks)` deterministically derives and returns resident intents, but the audited application path does not itself turn those intents into a complete autonomous multi-resident action/evidence loop. This is not necessarily a defect in a bounded vertical-slice fixture; it means the existing Four-NPC Household Protocol and 40-hour player-love benchmark have not been demonstrated by this one headless path.

The app has a runnable reference sequence for Bent Feeder -> catastrophe state -> Crawler cargo/route -> departure. Treat that as an integration harness and scenario proof, not as evidence that the authored Firstlight first-40-hour experience is already playable.

### B. Application event chronology is not yet a causal/replay record

`FirstlightSession::record()` appends `FirstlightEvent { kind, summary }` with an empty `causal_parents` list. The app-level payload is useful for display but is not a typed replay command or state transition.

`EventChain::verify()` checks deterministic IDs, predecessor hashes, monotonic ticks and event hashes. It does not check causal-parent existence, uniqueness, ordering, self-reference or cross-chain resolution.

### C. Snapshot anchoring is weaker than snapshot equivalence

`SaveStore::verify_snapshot_anchor()` checks whether the snapshot head is `GENESIS` or appears in the loaded journal. It does not replay the journal and compare a canonical world-state digest, logical tick and reducer/content version with the snapshot.

### D. Evidence writing is sequential and assumes an empty destination

`FirstlightSession::write_evidence()` writes the snapshot, then appends events one at a time. The docstring assumes an empty evidence store, but the method does not enforce a fresh generation or publish a verified snapshot+journal bundle atomically.

`SaveStore::append_event()` verifies an event's own hash but does not compare its `previous_hash` with the currently durable journal head before append. Full-chain validation occurs on journal load.

### E. Knowledge/privacy controls already exist

Residents distinguish Public, Household, ConsentRequired, LifeSafetyRestricted and Private claims. IRIS applies disclosure filtering and separately checks explicit device-control authority. Reuse these owners; do not create parallel resident-memory or authorization stores.

Draft PR [#8051](https://github.com/Luminous-Dynamics/symtropy/pull/8051) already addresses an actual fail-open consent defect in `assess_bent_feeder()`, adds regression tests, updates README/ENGINE Bevy references from 0.18 to the manifest's 0.19, and records related integration gaps. This work must not duplicate its consent fix. The observed PR head's Ubuntu, Windows and macOS Test Suite jobs completed successfully; the PR was still draft at the time checked. An unrelated preservation-service workflow run was separately observed failed, so this is not a claim that every repository workflow is green.

## Firstlight design guardrails

The canonical design already defines:
- six playable pillars: Traverse, Investigate, Transform, Contend, Coordinate, Belong;
- the nine broader product pillars in the game constitution;
- the Firstlight Breaking, variable evacuation and continuity into a mobile base;
- the first 10/40-hour experience and 7-day delayed recall;
- four-NPC household and cognition ablation protocols;
- accessibility, player legibility and non-manipulative retention constraints.

Do not narrow the game to a scanning/diagnostic loop. Do not expand into planetary breadth before the existing Firstlight vertical-slice gates are earned. The existing design-to-code traceability standard, Firstlight 40-hour benchmark, four-NPC benchmark, Chronicle schema and Worldline persistence protocol are the acceptance framework.

## Recommended execution order

1. Review/land PR #8051 independently; preserve its fail-closed consent behavior.
2. Implement causal event-parent closure and a typed replayable transition profile.
3. Require replay-to-snapshot state equivalence, not mere anchor presence.
4. Publish snapshot+journal as a recoverable generation with failure injection.
5. Bind each feature claim to existing FL tickets, automated tests, runtime evidence and human playtest evidence.
6. Only then extend world-model/LOD/agent layers against the actual product path.

## Source limitations

The reviewed source was public `main` at the pinned commit above. This document does not claim to cover the private monorepo or all production content. Rust formatting, compilation, crate tests and platform CI must run against the implementation head before any source change is described as passed.
