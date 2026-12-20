# SFPA Architecture: Federated Authoritative Simulation

**Status:** Proposal / design contract. Not implementation evidence.

## 1. Terms

- **Client:** player-controlled endpoint. Untrusted for game-state authority.
- **Peer:** any network participant. A peer may be a client, relay, validator, witness, or operator; these roles are not interchangeable.
- **Validator:** a member of a versioned committee that independently validates and executes a state-transition proposal.
- **Proposer:** a temporary role that orders a candidate input batch. A proposer has no unilateral finality.
- **Authority shard:** the bounded state domain governed by one committee and one monotonic authority epoch.
- **Certificate:** cryptographic evidence binding a transition to a validator set and quorum decision.
- **Speculative state:** locally predicted or proposed state that remains reversible and cannot authorize irreversible outcomes.
- **Certified state:** state covered by the required valid quorum certificate under the applicable policy.

## 2. Three planes, not one central server

### Control plane
Maintains policy and authority metadata: game/ruleset versions, validator membership snapshots, committee assignment, eligibility, epoch changes, key rotation, dispute policy, and sanctions policy. This plane needs decentralized governance and auditable changes. It must not become a hidden central game server.

### Data plane
Carries signed player intents, ordered proposals, replicated state, snapshots, and peer-to-peer messages. Data-plane participants validate all claims against the control-plane membership and current ruleset. Transport identity alone is not application authority.

### Settlement plane
Publishes compact, quorum-certified commitments for ranked results and irreversible or cross-shard changes. It should avoid a global transaction for every input or visual update.

## 3. Committee model

As a starting BFT model, use authenticated committee membership with:
- (n \ge 3f+1) validators;
- at least (2f+1) distinct valid votes for a commit certificate;
- no more than (f) Byzantine validators in the active committee;
- a precisely defined synchrony and timeout model;
- unique validator identities and non-equivocating signing keys;
- a deterministic membership/epoch digest.

This is a model to test, not a production consensus choice. PBFT-family, HotStuff-family, and other protocols must be evaluated against latency, throughput, churn, recovery, implementation maturity, and operational complexity. Do not select one based only on theoretical message complexity.

Committee assignment must address Sybil resistance, operator concentration, geographic/network diversity, collusion, and seed manipulation. Random assignment by itself does not prevent Sybils or correlated ownership. VDF/VRF or beacon-derived randomness is a research candidate, not a complete trust solution.

## 4. Candidate transition flow

1. A player signs an **intent envelope** containing session, player key, ruleset, shard, authority epoch, tick, monotonic sequence, command, and expiry/window metadata.
2. Validators authenticate the envelope, reject replay/out-of-window/duplicate sequence numbers, check role/capability and rate limits, and verify that the requested action is in the allowed input vocabulary.
3. The proposer orders a bounded batch. It cannot replace a player identity, forge a validator vote, or declare finality.
4. Each validator independently checks the canonical batch digest, prior certified state root, deterministic execution profile, game-rule preconditions, state invariants, and shard ownership.
5. Validators vote on the exact tuple:
   - protocol and schema version;
   - game/session ID;
   - ruleset digest;
   - shard ID and authority epoch;
   - tick range;
   - prior state root;
   - ordered input-batch digest;
   - resulting state root;
   - execution-profile digest;
   - validator-set digest.
6. A certificate is valid only if it contains the required number of distinct, authorized signatures over the identical tuple.
7. Verifiers check signer membership and epoch, signature validity, quorum size, prior-root continuity, monotonic tick range, schema, and state-root linkage.
8. The event/checkpoint log stores the certificate and referenced artifacts. Large replay payloads may be stored separately, but the content digest and retention policy must be explicit.

Signing an input proves which key submitted the message. It does not prove human origin, an uncompromised endpoint, or legitimate perception.

## 5. Finality classes

| Class | Meaning | Permitted use |
|---|---|---|
| Presentation | Client-local animation, camera and UI prediction | Visual responsiveness only |
| Speculative | Proposed or locally predicted simulation state | Reversible display; rollback/resync allowed |
| Certified | State transition with valid committee certificate | Competitive state and scoped durable updates |
| Settled | Certified state plus required cross-shard/economic settlement evidence | Irreversible reward, inventory/economy, ranked match closure |

The application must not silently promote speculative state to certified state when a quorum is unavailable.

## 6. Sharding and boundary crossings

Shard domains should be sized to minimize cross-shard interactions while preserving practical network latency. Spatial partitioning is one option; logical partitions may be better for inventory, match results, or economy state.

A cross-shard action must be validated by both affected authorities. Suitable designs include:
- joint certificates over a canonical cross-shard transition;
- escrow/prepare-commit with timeout and abort rules;
- a domain-specific atomic handoff protocol.

The protocol must prove that assets/state cannot be spent or mutated twice, that one side cannot unilaterally finalize, and that retry/timeout paths cannot create conflicting finality.

## 7. Authority handover

A spatial authority transfer is a security-critical reconfiguration, not a proximity update.

Proposed sequence:
1. Define the last tick/root accepted by the old committee.
2. Obtain the old committee's handover certificate.
3. Transfer a verifiable snapshot plus the event segment after the last checkpoint to the successor committee.
4. Successor validators independently verify the snapshot, event chain, ruleset and prior certificate.
5. Commit a new membership/authority epoch using a reconfiguration rule that prevents old/new committees from certifying conflicting histories.
6. Enforce fencing: all messages from the old epoch after the cutoff are rejected.

Network partitions must not create two valid authorities for the same shard/epoch. If safety and liveness cannot both be preserved during a partition, preserve safety and let the affected service become unavailable or downgrade to non-ranked play.

## 8. Determinism contract

The current Symtropy documentation states that replay is deterministic in the intended same-machine/single-threaded conditions and does not promise cross-platform bitwise equality. The lockstep module labels its present milestone same-architecture.

Therefore:
- bind every certificate to an explicit execution-profile and ruleset digest;
- keep same-host replay claims separate from cross-platform replay claims;
- evaluate fixed-point or carefully specified deterministic arithmetic for cross-platform verifier profiles;
- define NaN, infinity, overflow, rounding, collision ordering, RNG, and serialization behavior;
- never use an unqualified floating-point state hash as an adversarial security proof.

FNV-1a64 can be useful for fast divergence diagnostics. It is not a cryptographic commitment or signature. Use a cryptographic hash with domain separation and canonical encoding for security-critical roots.

## 9. Event evidence

The existing `symtropy-game-state::EventChain` provides deterministic IDs, causal parents, monotonic tick validation, SHA-256 event hashes, and predecessor links. This is a useful event-journal substrate.

A hash-linked chain alone does **not** establish:
- which peer created an event;
- whether the peer was authorized;
- whether other validators agreed;
- whether the event was finalized;
- whether an operator withheld an alternative fork.

Extend the evidence model with signed peer/validator envelopes, membership proofs, quorum certificates, explicit fork/checkpoint handling, and durable publication/retention policy. Preserve source, gateway, trust-root and dependency diversity as first-class fields.

## 10. Information-flow security

Do not send hidden state and rely on the client renderer to hide it. Define server-side disclosure policies for each recipient and each state class.

The verifier should be able to check:
- recipient identity and authorized role;
- ruleset/visibility epoch;
- disclosed entity/field set;
- disclosure reason and event/tick;
- whether the data was eligible for that recipient at that point;
- whether a later replay or export leaked additional data.

Test protocol payloads, caches, snapshots, debug channels, replay endpoints, logs, and telemetry. Timing and traffic analysis remain side channels and must be reported separately rather than claimed eliminated.

## 11. Detection and adjudication

Use separate evidence families:
- deterministic rule/invariant violations;
- quorum and protocol evidence;
- information-disclosure provenance;
- behavioural anomaly evidence;
- optional platform-integrity attestations;
- independent human review and appeals.

Behavioural models must be calibrated against legitimate cohorts and held-out attack families. Account for skill, input devices, accessibility configurations, latency, frame rates, game patches and population shifts. A score is a hypothesis; a model cannot certify its own conclusion.

The `civdyn-observation-integrity` research crate's authenticated evidence, freshness, source/gateway/trust-root diversity, and abstention patterns are relevant prior art to reuse and adapt. It is not itself an anti-cheat detector.

## 12. Failure behavior

| Failure | Required behavior |
|---|---|
| Proposer unavailable | Rotate/reassign proposer from the valid committee |
| Fewer than quorum | No new certified state; preserve prior certified root |
| Conflicting proposals | Reject equivocation; retain both signed artifacts for audit |
| Network partition | No conflicting certificates; non-quorum side cannot finalize |
| Validator churn | Use explicit epoch reconfiguration, not ad hoc peer claims |
| Cross-shard timeout | Abort/reconcile according to protocol; never assume success |
| Client attestation unavailable | Continue baseline server-side protections; do not treat as guilt |
| Behavioural uncertainty | Observe, request independent evidence, or abstain |
| Replay mismatch | Mark verification incomplete and investigate; do not silently rewrite state |

## 13. Open decisions

Do not lock these prematurely:
- BFT family and quorum-certificate representation;
- committee sizes and reconfiguration protocol;
- operator eligibility and Sybil resistance;
- committee assignment randomness;
- shard granularity and cross-shard transaction model;
- deterministic arithmetic profile;
- content-addressed storage and data retention;
- sanctions and appeal thresholds;
- integration boundary with Mycelix identity/governance.


## 14. Current repository integration constraints

The existing code should be reused selectively, but the current multiplayer surface is not yet a production-ready decentralized server or an anti-cheat baseline.

### Transport status

The `crates/domains/symtropy-net/README.md` explicitly states:
- `LoopbackTransport` is the only transport in that crate proven to move bytes between peers (single-process/in-memory).
- `RelayTransport` compiles but has not been validated end-to-end against a live signaling server.
- `IrohTransport` is a stub: it has no `iroh` dependency or QUIC endpoint and only pushes/drains in-memory queues.

The current `symtropy-lightyear::iroh_io` adapter constructs `symtropy_net::iroh_transport::IrohTransport` and forwards Lightyear buffers through it. Therefore the adapter does not by itself provide real Iroh/QUIC connectivity today. Comments describing the intended Iroh/QUIC architecture or latency are not transport-validation evidence.

**FAS consequence:** begin with deterministic model-level and multi-process harnesses only after a real process boundary is available. Before any live-decentralized deployment claim, implement and validate a real transport with authenticated peer identity, key lifecycle, message framing, replay/ordering behavior, NAT/discovery handling, and multi-process tests.

### Multiplayer demo status

The current `crates/apps/symtropy-multiplayer-demo/src/main.rs` is a prototype integration surface:
- `main` registers the Symtropy protocol and adds `SymtropyNetPlugin`, but does not configure Lightyear's client/server plugins; the Lightyear plugin comments say those must be configured separately.
- `handle_input` iterates all queried player entities and applies the same local keyboard movement to every `NetPosition`; the current handler does not filter by local player ownership or validate a player-specific intent envelope.
- The demo's `NetAuthority` fields and `SpatialZone` markers are not, on their own, certificates of authority.

This does not imply the demo is defective for its intended scaffolding purpose. It means it must not be used as evidence of per-player input isolation, secure authority, real network connectivity, or anti-cheat enforcement.

### Event encoding and authenticity

The current `symtropy-game-state::EventChain` hashes `serde_json::to_vec` over generic serializable payloads. The chain's integrity is only as portable as the payload's serialization contract. For cross-node certificates, define canonical encoding (including ordered map representation, float policy, schema/versioning, and domain separation) and reject payload types without a deterministic encoding contract.

The current chain verifies deterministic IDs, monotonic ticks, predecessor hashes and event hashes. It does not authenticate the author, validator membership, quorum agreement, or finality. Extend it with authenticated envelopes and quorum certificates rather than treating its SHA-256 link as a complete trust proof.

### Lockstep is not BFT finality

The current lockstep design uses a deterministic round-robin leader over the known sorted peer set and a state hash for divergence/resynchronization. The code's `snapshot_hash_fnv1a64` is a non-cryptographic diagnostic hash. The message model does not itself provide a quorum certificate over an independently verified state transition. Keep this useful for synchronization/replay experiments, but do not label it Byzantine-resistant state finality.

### Implementation ordering

1. Keep the first FAS committee model independent from production networking and explicitly label it a model.
2. Establish canonical serialization and signed identity envelopes.
3. Implement and validate a real multi-process transport.
4. Integrate committee finality into one small game-state vertical slice.
5. Only then use the full multiplayer demo for end-to-end anti-cheat evaluation.


## 15. Holochain integration boundary

The recommended design is to use Holochain as an optional asynchronous agent-identity, membership, provenance and evidence-distribution layer. It must not be used as the real-time simulation engine, global player-input ordering service, or FAS Byzantine quorum finality protocol. Holochain explicitly does not maintain one globally agreed state; it uses agent-owned source chains, DHT validation and distributed witnessing. See [HOLOCHAIN_FIT.md](HOLOCHAIN_FIT.md) for the detailed data model, privacy constraints, version/maturity audit and FAS-HC-01 integration benchmark.
