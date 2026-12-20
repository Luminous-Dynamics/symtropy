# FAS-005 — Visibility-Bounded Disclosure and Information-Flow Assurance

**Status:** Research specification / first-vertical-slice proposal. No implementation or security result is claimed.

## 1. Thesis: reduce what can be known, not only what can be detected

A large class of game cheats exploits information that the player should not yet know: occluded enemy positions, hidden inventory, undisclosed map state, unrevealed objectives, or future events. If a client receives that information, a compromised client can expose it to a human or external tool regardless of whether the normal renderer hides it.

The primary design objective is therefore:

> A client receives only a versioned, recipient-specific projection of the certified game state that its role and game rules permit it to know.

This is **knowledge minimization**. It is not a claim that a hostile player can be made ignorant of information obtained from an external source, a colluding teammate, or a malicious validator that already knows the hidden state.

OWASP's Game Security Framework identifies pre-emptive delivery of unseen game state as a root cause of wallhacks and map hacks and recommends minimizing data sent to each client. SFPA extends that guidance to a decentralized authority topology by making disclosure policy, state provenance, and recipient-specific projection independently verifiable.

## 2. Security boundary and honest limitation

Information-flow controls must state the adversary they address.

### Profile V0 — protocol-level minimization

Protects against:
- compromised player clients exploiting unnecessary state in normal protocol payloads;
- accidental over-broadcast, debug endpoints, replay/export leaks, stale caches, and role-confusion bugs;
- an untrusted relay or proposer attempting to substitute a payload that lacks the required projection commitment;
- inconsistent visibility behavior between shards or policy versions.

Does **not** guarantee confidentiality against:
- a Byzantine validator that has plaintext access to hidden state and deliberately leaks it out of band;
- colluding players sharing legitimately received information;
- external cameras, screen capture, voice, social engineering, or other side channels;
- a compromised recipient that has legitimately received information and exports it.

This limitation is fundamental: if every validator independently receives the complete plaintext world state, any one validator that is permitted to be Byzantine can disclose what it knows. Quorum signatures on egress messages do not erase that validator's knowledge.

### Stronger confidentiality profiles — separate research

Evaluate only after V0:
- **State compartmentalization:** restrict which validator groups ever receive particular secret state; assess cross-domain gameplay cost and collusion assumptions.
- **Threshold encryption / MPC:** keep selected secrets encrypted or secret-shared and compute only the necessary predicates/projections; measure round trips, bandwidth, fault tolerance, and implementation maturity.
- **Protected execution:** isolate sensitive simulation components in a TEE or protected VM, with explicit remote-attestation, rollback, side-channel, and vendor-root assumptions.
- **Zero-knowledge transition or disclosure proofs:** prove that a projection satisfies a rule without exposing all underlying state. This is a research track, not a presumed low-latency solution.

Do not advertise Profile V0 as Byzantine-confidential computation.

## 3. State classification

Every network-visible field must be assigned a policy class. Default to deny when a class or recipient rule is missing.

| Class | Example | Default recipient |
|---|---|---|
| Public match state | public score, round phase, public map events | all authorized match participants |
| Team-scoped | teammate location, team resources, team pings | current authorized team |
| Recipient-scoped | own inventory, own cooldowns, own private objectives | the named session/agent |
| Conditionally visible | opponent position, audio cue, objective marker | recipient-specific rule and time window |
| Secret simulation state | hidden opponent state, undisclosed RNG material, server-only anti-abuse evidence | validators/components that require it; never broadcast as a convenience |
| Administrative | moderation case data, operator diagnostics, appeal evidence | explicitly authorized role with audit |

This classification is game-specific and versioned. An entity may be visible while some of its fields remain hidden. Audio, radar, spectator, tournament observer, replay, admin, and post-match review are separate disclosure channels; visibility in one does not imply permission in another.

## 4. Recipient projection contract

For every recipient and disclosure epoch, derive a deterministic projection from:

- the last certified state root and any explicitly permitted speculative state;
- recipient/session pseudonym and authenticated role;
- game ruleset and visibility-policy digests;
- shard identifier and authority epoch;
- current tick and monotonic disclosure sequence;
- the explicit field/entity allow-set and disclosure reason;
- the declared anticipatory window, if the game deliberately reveals information before visual occlusion ends.

The projection function must be deterministic under a named execution profile. It must not depend on local wall-clock time, unordered map iteration, hidden process state, or nondeterministic callbacks.

A projection envelope should bind at least:

1. protocol/schema version;
2. match/session identifier;
3. recipient binding (use a match-scoped pseudonym where possible);
4. shard and authority epoch;
5. certified parent state root;
6. ruleset and visibility-policy digests;
7. tick/sequence interval and expiry;
8. canonical payload digest;
9. field/entity disclosure manifest digest;
10. disclosure reason/policy rule identifier;
11. validator-set digest and required certificate/signatures.

The client verifier rejects an envelope with a stale epoch, duplicate or out-of-window sequence, unknown schema, mismatched payload digest, unauthorized recipient, or absent/invalid authority evidence. A relay cannot transform a committed view into an accepted different view.

The certificate proves what the authorized protocol committed to disclose. It does not prove that a compromised recipient did not receive data through an out-of-band path.

## 5. Disclosure pipeline

1. **Classify:** game-state schemas declare sensitivity and field-level visibility class.
2. **Decide:** a versioned visibility policy evaluates recipient role, team, geometry, game phase, authorized sensory channels, and anticipation rules.
3. **Project:** a deterministic projector creates a recipient-specific allow-listed payload.
4. **Commit:** bind the payload digest, disclosure manifest, prior state root, policy digest, recipient, shard, epoch, and sequence.
5. **Certify:** the applicable authority committee validates the projection and signs the same canonical commitment under the specified quorum rule.
6. **Deliver:** transport sends only the certified projection; application-level message framing rejects uncommitted extras.
7. **Verify:** clients and independent auditors validate commitment continuity, policy version, membership, signatures, and payload digest.
8. **Record:** retain compact disclosure commitments and evidence references for disputes; do not publish hidden payloads or private player telemetry to a public DHT.

A design may choose not to quorum-certify every render update. It must state which updates are locally speculative, which projections are committee-validated, and what rollback or exposure risk follows. Do not quietly upgrade speculative disclosure into certified evidence.

## 6. Required observability

Track metrics per game mode, role, field class, and policy version:

- **Unauthorized-field count:** fields delivered outside the declared projection (target: zero in frozen and property-generated protocol fixtures).
- **Pre-visibility exposure lead:** how long before the first policy-authorized reveal a recipient receives the field. Compute only against an explicit game visibility model and report distributions, not a single mean.
- **Excess disclosure volume:** bytes and distinct fields delivered beyond the minimum declared projection.
- **Projection mismatch rate:** independently recomputed projections that differ from the transmitted commitment (target: zero under the named deterministic profile).
- **Recipient binding failures:** payloads accepted for the wrong player/team/role (target: zero).
- **Boundary leakage:** unauthorized state disclosed during shard handover, rollback, reconnect, replay, spectator transitions, and policy changes.
- **Side-channel exposure:** packet sizes, timing, update frequency, and observable traffic patterns reported separately. Do not claim these are eliminated by field filtering.

A legitimate prefetch/anticipation window is an explicit game-design parameter. It must not be silently broadened to improve perceived smoothness.

## 7. Frozen adversarial fixtures

Build deterministic fixtures for at least:

- opponent behind a wall, around a corner, in smoke, or outside radar range;
- an authorized audio cue without opponent coordinates;
- teammate versus opponent versus neutral observer;
- team switch, spectator promotion, reconnect, disconnect, and account/session rebind;
- shard-boundary crossing while an entity becomes visible or hidden;
- stale policy digest, stale authority epoch, old disclosure sequence, replayed receipt;
- hidden field inserted into a known payload, debug field enabled, unknown schema extension;
- replay export, crash dump, cache, telemetry, and admin API paths;
- state rollback and resynchronization after packet loss or committee handover;
- one malicious proposer and up to the modeled Byzantine validator budget;
- corrupted payload with a valid receipt, valid payload with the wrong receipt, missing quorum, duplicate signer, and signer not in the active committee.

Negative controls must demonstrate that each fixture actually exercises the intended path. A skipped test, compile-only test, or unexercised fixture is not a pass.

## 8. Performance and comparison plan

Compare the same deterministic game workload across:
- current Symtropy replication/lockstep baseline;
- a conventional single-operator authoritative reference implementation;
- a recipient-filtered authoritative baseline;
- FAS committee-certified projections;
- optional protected-execution and threshold-computation profiles.

Measure p50/p95/p99 projection cost, certificate/finality delay, bandwidth per recipient, bytes saved versus full-state broadcast, CPU/memory per validator, player-visible update age, rollback rate, and partition behavior. Report local prediction separately from certified visibility changes.

Initial objectives, not measured claims:
- zero unauthorized fields accepted in the frozen suite;
- zero receipt/payload/recipient binding mismatches accepted;
- no security regression when reconnecting, changing roles, exporting replays, or crossing shards;
- no hidden state broadcast just to simplify reconciliation;
- projection CPU overhead below 5% p95 versus the same recipient-filtered simulation without certificate verification, subject to a reproducible workload;
- no additional client round trip for presentation-only prediction.

A faster system that leaks hidden state fails. A slower system that preserves safety must report its actual latency and identify the game modes where it is suitable. No aggregate score may compensate for a disclosure failure.

## 9. Holochain and Mycelix boundary

Holochain may asynchronously distribute:
- visibility-policy and schema-version manifests;
- validator/member credential references;
- compact projection/disclosure receipt commitments;
- dispute, appeal, and retention-policy records.

Do not put hidden positions, private objectives, full match state, raw packet captures, player IPs, or sensitive moderation evidence into a public DHT. DHT publication is not part of the render/update critical path and is not the source of FAS finality.

Mycelix can govern who may act in a role and preserve credential/policy provenance. It cannot make a disclosure safe merely by recording it after the fact.

## 10. Research references and positioning

- [OWASP Game Security Framework — current OGSF project](https://owasp.org/projects/gamesec-framework): the framework identifies unnecessary pre-emptive game-state delivery as a source of wallhack/map-hack exposure and recommends data minimization per client.
- [OWASP OGSF authoritative-server and disclosure controls](https://github.com/OWASP/www-project-gamesec-framework/blob/main/OGSF.md): useful control baseline. SFPA adapts the recipient-minimization requirement to a multi-operator authority topology; it must not misrepresent OWASP's baseline as a new discovery.
- [Tirith / You Shall Not Pass into Ring-0! (ACM CCS 2026)](https://www.microsoft.com/en-us/research/publication/you-shall-not-pass-into-ring-0-a-user-privacy-friendly-anti-cheat-architecture-for-personal-computers/): optional protected-execution comparator for client integrity, not a substitute for visibility policy or distributed finality.
- [Trust-Verify Game Protocol (2024)](https://doi.org/10.3390/s24144737): complementary sensor/referee evidence model; behavioural detection must remain separate from protocol prevention and must be evaluated per attack class.
- [IBM CoNEXT 2018 peer-consensus game-state work](https://research.ibm.com/publications/blockchain-based-real-time-cheat-prevention-and-robustness-for-multi-player-online-games): prior art for decentralized peer agreement; FAS must show improvements beyond merely adding peer votes.

## 11. Prototype status

A narrow deterministic Rust projection model has now been authored in
[`visibility-model/`](visibility-model/). It exercises field-level
public/team/recipient/conditional/secret rules, default-deny behavior,
recipient projection, exact recomputation, and header/payload mismatch
rejection.

The current model does **not** implement geometric visibility, authenticated
headers, cryptographic payload commitments, live transport, replay/export
coverage, or confidentiality from a Byzantine validator that already knows
plaintext state. Its source and tests are committed but have not been compiled
or executed in the current environment; see the crate README for the exact
verification status and limits.

## 12. Acceptance and exit criteria

The first vertical slice is a narrow, deterministic visibility scenario (one hidden entity, two recipient roles, one reveal rule, one shard). It is ready for implementation only when:

- the state schema and field classifications are explicit;
- a deterministic projector has positive and negative fixtures;
- disclosure envelopes bind recipient, state root, policy, epoch, sequence, and payload digest;
- independent verification rejects all altered/stale/unauthorized envelopes;
- the test harness distinguishes ordinary protocol leakage from malicious validator out-of-band leakage;
- a benchmark reports bytes, exposure lead, CPU, and end-to-end age;
- every result is labeled as model, unit, multi-process, or live-network evidence.

**No anti-cheat guarantee is implied by this specification.** The next step is a small executable model and red-team fixture suite, not integration into the full multiplayer demo.
