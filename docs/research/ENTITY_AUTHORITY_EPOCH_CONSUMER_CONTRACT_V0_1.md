# Per-Entity Authority Epoch Consumer Contract v0.1

**Status:** additive Symtropy reference implementation; production integration is not yet qualified.  
**Date:** 2026-12-18

## Purpose

This contract closes a narrow gap between Symtropy's existing proximity-based physics authority and the persistent, cross-region entity handoff model.

The existing `SpatialAuthority` maps process-local `BodyHandle` values to peers and can replace a claim without an epoch or version check. That is useful for local proximity scheduling, but it is not sufficient as the only write gate for persistent network entities.

The new `EpochSpatialAuthority` is keyed by stable physics `NetId` and checks:

- entity owner;
- monotonically increasing ownership epoch;
- authority lease generation;
- expected entity state version;
- deterministic simulation-tick admission window; and
- frozen/active handoff status.

The change is additive. It does not change the existing `SpatialAuthority` behavior.

## Existing ownership boundaries (reuse-first)

| Concern | Canonical owner | Symtropy consumer responsibility |
|---|---|---|
| Stable physics network identity | `symtropy-physics::body::NetId` | Use NetId, not process-local BodyHandle, for cross-peer state |
| Proximity-based physics scheduling | `symtropy-net-core::SpatialAuthority` | Keep as a scheduler hint; do not treat it as the sole durable write gate |
| Gameplay event identity, ticks and causal chain | `symtropy-game-state` | Bind mutations and handoffs to the existing event/history layer |
| Lockstep, transport and resync | `symtropy-net` | Carry commands/receipts; this PR does not redesign transport |
| Entity authority epoch consumer | `symtropy-net-core::EpochSpatialAuthority` | Reject stale owner/epoch/version and freeze during transfer |
| Database-primary authority, signed DB write leases and DB epochs | Mycelix-DeSci | Do not reinterpret a PostgreSQL primary lease as a per-game-entity lease |
| Cognitive intentions, beliefs and memory | Symthaea | Agents may propose actions; cognition never self-authorizes a world mutation |
| Spatial region/cell identity | Sol-Atlas | Supplies region context; spatial position does not itself confer authority |
| Rendering and presentation | Bevy / Symtropy render bridge | Render the authoritative state; do not derive ownership from client visuals |

### Important Mycelix distinction

Mycelix-DeSci's current `AuthorityWriteLease` binds a database deployment, PostgreSQL primary, system identifier, timeline, generation, governed database epoch and database mutation scopes. Its purpose is fencing stale database primaries.

That is not the same object as a lease over a game entity identified by NetId. Reusing it directly would conflate two different authority domains.

A future game-scoped Mycelix credential should be a distinct, domain-separated protocol. Candidate bound fields include:

- world/shard/region identity;
- NetId and current entity state digest/version;
- source and destination peer/DID identities;
- predecessor and successor entity epochs;
- handoff ID and finality/commit reference;
- validity and revocation state;
- allowed action scopes; and
- issuer key ID, protocol/schema version and canonical payload digest.

The Mycelix adapter must verify the actual signature, issuer trust, scope, expiry/revocation and any required quorum/finality evidence before constructing the control-plane receipt passed into Symtropy. The reference structs in this PR are data contracts, not signatures.

## Reliable transport envelope

The networking layer defines an additive, versioned entity-authority envelope in `symtropy-net::transport`:

- four-byte frame discriminator: `SYEA`;
- protocol version (currently 1);
- non-zero world ID;
- typed message: prepare, commit, abort, lease renewal or entity mutation receipt;
- a 64 KiB maximum encoded frame size checked before MessagePack decoding; and
- carried on the existing reliable channel.

The old `AuthorityMessage` (`body_ids: Vec<u32>`) is unchanged and remains the legacy BodyHandle/proximity protocol. The new frame is explicitly discriminated so a malformed new frame is not reinterpreted as a legacy claim.

`NetworkSession` records the transport-level sender separately from the envelope and drops malformed, oversized, unsupported-version and zero-world frames. Decoding is not authentication. The receiver must also compare the envelope world ID against the active world before processing it, then verify the trusted receipt issuer/signature/scope/revocation/finality. The transport sender ID is not a cryptographic principal and payload fields such as `source_owner` or `actor` are not proof of identity.

The reliable channel is an ordered transport facility, not a distributed authority service. Per-entity epochs, generations, state versions and idempotency receipts remain mandatory even on reliable transport.

## State transition

### Initial import

A trusted snapshot imports an entity with:

`(NetId, owner, epoch, lease_generation, state_version, tick_window)`

Epoch and lease generation must be positive. The entity can be registered only once in a given authority table.

### Lease renewal

An externally authenticated `EntityAuthorityRenewalReceipt` extends the current simulation-tick window while preserving owner, ownership epoch and entity state version. Its previous generation must match the active record and its new generation must be strictly greater. Exact renewal retries are idempotent; a reused renewal ID with different content is rejected. Renewal is blocked while a handoff is pending.

This separates lease renewal from ownership transfer: renewal advances generation only; transfer advances both generation and ownership epoch.

### Prepare/freeze

The source proposes a handoff binding:

- handoff ID;
- NetId;
- source owner, source epoch and exact source lease generation;
- exact expected state version;
- destination owner;
- exactly-next epoch; and
- frozen state digest.

The source record becomes frozen. Neither source nor destination can pass `authorize_write` while the handoff is pending. An exact proposal retry is idempotent; reusing an ID with different content is rejected.

### Commit

Only after the upstream control plane has authenticated the final receipt may the consumer apply it. The receipt must exactly match the pending source, including its current lease generation, destination, state version, digest and next epoch. The destination lease generation must be strictly greater than the source generation.

The table then changes owner and epoch and activates the destination. An exact receipt retry is idempotent.

### Abort

An authenticated abort names the exact source generation being revoked and advances to a strictly newer resumed-source generation while keeping the source owner. This prevents the pre-transfer source token from becoming valid again after cancellation.

## Write admission

`authorize_write(NetId, actor, epoch, lease_generation, expected_state_version, simulation_tick)` admits only when:

- the entity exists and is active;
- actor equals current owner;
- request epoch equals current epoch;
- request lease generation equals current generation;
- expected version equals current state version; and
- the simulation tick is inside the inclusive admission window.

The version is not incremented by this admission check. After a successful domain transition, the caller records an `EntityMutationCommit` with a unique mutation ID, predecessor/successor versions, simulation tick, command digest and effect digest. The consumer advances the state version by exactly one and makes exact retries idempotent; an ID reused with different content is rejected.

The caller must apply the domain state change and record its mutation receipt in the same durable transaction, or in the same exclusive deterministic Bevy system. The reference type does not mutate physics or persist state itself. A separate check followed later by a mutation is vulnerable to TOCTOU and is not production-safe.

The tick window is a deterministic simulation admission bound. It is not a wall-clock lease and does not by itself fence a process isolated by a network partition. Cross-host fencing requires externally issued monotonic epochs and an independently governed/linearizable authority service.

## Error and uncertainty policy

Missing entities, pending transfers, stale owners, stale epochs, stale state versions, out-of-window requests, non-sequential epochs, regressing generations and conflicting receipt reuse are rejected. No last-write-wins path exists.

A caller must not infer successful migration merely because the source froze or the destination prepared. Activation requires the authenticated commit receipt. An unresolved/unknown control-plane result remains frozen pending reconciliation.

## Qualification cases

The integration target `crates/domains/symtropy-net/tests/epoch_authority.rs` currently contains **32 tests**, grouped across these cases:

- initial grants: positive epoch/generation, valid tick window, duplicate NetId;
- write admission: exact owner, epoch, lease generation, state version and tick boundary;
- handoff prepare: source generation binding, freeze, exact retry, conflicting/invalid proposal;
- handoff commit: exact source/destination/version/digest/epoch binding, generation advance, activation, stale-source rejection and receipt idempotency;
- handoff abort: epoch and resumed-generation advance, exact retry, digest/generation validation;
- entity mutation receipts: one-step version progression, duplicate idempotency, mutation-ID collision, invalid digests/IDs, version jumps/overflow and frozen-entity rejection;
- lease renewal: same-epoch extension, exact retry, renewal-ID collision, stale owner/epoch/generation/version, invalid window/ID/generation and frozen-entity rejection; and
- independent authority state across separate NetIds.

The repo CI adds an explicit `cargo test -p symtropy-net --test epoch_authority` step on the existing Ubuntu, Windows and macOS matrix.

## Next qualification required

This is a pure in-memory consumer state machine. Before production use:

1. Bind `authorize_write` and the actual entity mutation inside the same durable transaction or formally constrained single-writer Bevy system.
2. Add a game-specific Mycelix authority credential and independent signature verifier; do not reuse database-primary lease scope.
3. Add persistence/restart semantics for entity epochs and terminal handoff receipts.
4. Connect transport delivery, retry and read-only reconciliation.
5. Model-check source/destination crashes, partitions, delayed messages, equivocation and issuer rollback.
6. Test multi-host fencing against an independently operated authority service.
7. Run long-horizon multiplayer and player-experience evaluation.

## Claim ceiling

This PR does **not** implement cryptography, quorum consensus, distributed persistence, a cross-host lease issuer, atomic physics mutation, or a production cross-region transfer service. It adds the deterministic per-NetId consumer gate and tests its local state transitions.
