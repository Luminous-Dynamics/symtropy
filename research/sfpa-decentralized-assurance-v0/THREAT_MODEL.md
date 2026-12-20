# SFPA Threat Model

**Status:** Initial adversarial scope; must be reviewed before implementation.

## 1. Assets to protect

- Competitive match outcomes and rankings.
- Player movement, health, damage, inventory, cooldowns and other protected state.
- Hidden information, opponent positions, objectives and unrevealed map state.
- Validator membership, authority epochs, signing keys and policy versions.
- Event history, replay artifacts, state roots and match-finality certificates.
- Player privacy, endpoint integrity and legitimate access.
- Availability and latency of the distributed simulation.

## 2. Adversaries

1. **Compromised player endpoint:** controls the client process, memory, input path or operating system; may automate or manipulate its own submitted intents.
2. **Malicious player:** attempts invalid actions, timing manipulation, replay, information advantage, account/identity abuse, or collusion.
3. **Malicious proposer:** equivocates, censors, reorders, delays, or proposes invalid batches.
4. **Byzantine validator:** signs conflicting or invalid votes, withholds messages, lies about state, or colludes with other validators.
5. **Compromised operator:** controls a validator host, deployment, key store, or log retention.
6. **Colluding committee:** multiple validator operators coordinate to censor or produce false state.
7. **Network adversary:** delays, drops, reorders, replays, partitions, floods, or eclipses participants.
8. **Information-leaking peer:** sends hidden state to unauthorized clients or reveals it through debug/replay/telemetry endpoints.
9. **Model adversary:** adapts behaviour to evade a detector or exploits distribution shifts to frame legitimate users.
10. **Governance/identity adversary:** creates Sybils, captures a committee, manipulates membership or exploits key recovery/revocation.

## 3. Required security properties

### Safety
Two conflicting transitions for the same shard and epoch must never both become validly certified under the documented Byzantine threshold and cryptographic assumptions.

### State validity
A certificate must not authorize a transition that violates the versioned game rules, ownership boundaries, tick limits, resource constraints, or required preconditions.

### Input-origin integrity
Messages must be bound to session identities, authority epochs, tick windows and monotonic sequence numbers. This protects origin and replay properties, not human origin.

### Information minimization
A protocol-level client must not receive fields it is not authorized to observe under the applicable state/visibility policy. Side-channel limits must be explicit.

### Auditability
A third-party verifier must be able to validate certificate membership, signatures, quorum, ruleset, prior-root continuity and referenced evidence.

### Privacy
The default design must avoid broad privileged inspection of player machines. Any hardware attestation must be minimal, scoped, documented and optional where possible.

### Fairness of adjudication
Uncertainty, missing telemetry, attestation absence or an anomaly score alone must not be treated as proof of cheating.

### Availability
The network should recover from node failure and bounded churn where possible. During a partition, safety takes precedence over creating competing certified histories.

## 4. Threat-to-control matrix

| Threat | Primary controls | Residual risk |
|---|---|---|
| Client memory/state tampering | Intent-only API; state transitions checked by validators | External tools can still influence input/perception |
| Macro/automation | Server rate/invariant controls; behavioural evidence | Human-like automation and accessibility overlap |
| Aim assistance | Information provenance + calibrated behavioural evidence | External visual/hardware assistance may be hard to distinguish |
| Hidden-state disclosure | Server-side information-flow policy; recipient-scoped data | Timing, audio, teammate and physical side channels |
| Packet replay/reorder | Signed envelopes; sequence/tick/epoch checks | Key theft and implementation bugs |
| Malicious leader | Independent execution and quorum certificate | Committee collusion |
| Byzantine validator | BFT threshold; signer accountability; state-root checks | More than f colluding validators; common software bugs |
| Sybil/committee capture | Eligibility, operator diversity, unpredictable assignment | Governance/economic concentration |
| Authority split brain | Epoch fencing; quorum handover; joint reconfiguration | Incorrect membership or reconfiguration logic |
| Cross-shard double action | Joint certification/escrow and idempotency | Cross-domain liveness/availability |
| Evidence log rewrite | Signed checkpoints, quorum certificates, externally witnessed roots | Withholding data; compromised quorum |
| Detector evasion/framing | Held-out attacks, calibration, independent evidence, abstention | Novel attack families and data drift |

## 5. Explicit assumptions

The first BFT design is only meaningful if:
- the active committee has no more than f Byzantine members;
- validator identities are non-duplicative for the security model;
- quorum membership is independently verifiable;
- signatures are secure and keys are not all controlled by one operator;
- reconfiguration cannot create overlapping conflicting quorums;
- network timing assumptions are stated for liveness claims;
- the execution profile is deterministic to the level required by the verifier;
- canonical encoding and hash domain separation are implemented consistently.

A network of many keys owned by one organization is not meaningfully decentralized. Measure administrative, geographic, cloud-provider, software-stack and key-custody concentration.

## 6. Out of scope for a first proof

- Proving that a player is human.
- Proving that the player's monitor, room, audio environment or external devices are uncompromised.
- Eliminating all side channels.
- Guaranteeing availability under arbitrary global network partitions.
- Defending against an attacker controlling more than the committee's stated Byzantine threshold.
- Treating blockchain consensus as a substitute for game-rule correctness.
- Claiming that cryptographic signatures make submitted gameplay honest.
