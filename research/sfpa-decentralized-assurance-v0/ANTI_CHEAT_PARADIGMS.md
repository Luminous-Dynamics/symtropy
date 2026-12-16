# Anti-Cheat Research Frontiers — From Detection to Verifiable Play

**Programme:** Symtropy Fair-Play Assurance (SFPA)  
**Status:** Research and benchmark agenda. No production anti-cheat, cryptographic finality, confidential execution, or measured SOTA advantage is claimed.

## Executive thesis

A next-generation anti-cheat should not begin by asking *how do we detect a cheater?* It should ask:

> **What information, authority, or ability does an attacker need for an exploit to work—and can the protocol remove that capability, contain its blast radius, and produce independently verifiable evidence when prevention is impossible?**

This shifts the goal from a race between attackers and client-side scanners to an assurance architecture with four distinct outcomes:

1. **Prevent** an exploit by never disclosing the hidden information or authority it needs.
2. **Constrain** an exploit by allowing only protocol-valid state transitions.
3. **Detect and explain** residual deviations with calibrated evidence and independent replay.
4. **Contest and recover** through receipts, appeals, and non-unilateral governance.

No anti-cheat can make cheating universally impossible when player endpoints, operating systems, physical devices, information channels, and operators can be compromised. The aim is to eliminate entire exploit classes, bound residual attacks, and make sanctions evidence-qualified rather than claim invulnerability.

## 1. Architecture principle: decentralize authority, not trust assumptions

FAS is a decentralized server architecture. It is not a central server replicated behind a marketing label.

- Player devices are untrusted intent, rendering, prediction and input endpoints.
- Peer transport distributes intents, proposals, certificates and recipient-scoped views.
- Independent validator operators execute or verify bounded transitions under shard-scoped committees.
- No proposer, leader, player, operator, committee member or AI model can unilaterally finalize competitive state.
- Mycelix supplies identity, credential, policy and provenance mechanisms; its records do not replace FAS quorum votes.
- Holochain distributes identity and evidence asynchronously; its DHT is not in the per-tick finality path.
- Symthaea may discover patterns, generate hypotheses and help investigate evidence, but cannot authorize a ban or alter a certified result.

The trust chain is: **intent → authority → execution → observation → independent verification → reproducible evidence**.

## 2. Paradigm shifts

### 2.1 From client inspection to information minimization

Traditional endpoint anti-cheat tries to discover forbidden processes, memory edits, injected code, drivers, automation or suspicious input.

FAS should first prevent a wallhack from working: a client should never receive hidden coordinates, unobserved inventory, opponent cards or private objectives unless a valid game transition authorizes that disclosure.

The baseline is recipient projection. The next research step is stronger: validators themselves should not all receive the complete plaintext witness. Use compartmentalized state, actively secure MPC or ZK transition proofs for selected hidden-information operations.

**New benchmark:** hidden-information exposure, not merely successful detection of a wallhack. Count every field, message, replay artifact, cache and side channel available to each role.

### 2.2 From trusted execution to proof-carrying transitions

Instead of asking players to trust a server's statement that an action was legal, require an independently checkable transition statement:
- exact prior-state root;
- authorized input/intent;
- ruleset and execution-profile digest;
- next-state root;
- disclosure manifest;
- verifier evidence;
- distinct validator votes.

A certificate is only as sound as its canonical bytes, state-transition relation, manifest authority and quorum assumptions. A signature does not prove a game rule is correct; a quorum does not prove operators are independent; a hash does not prove who authored the data.

**New benchmark:** independent verifiability by an implementation that did not produce the state transition.

### 2.3 From per-field privacy to cumulative query privacy

Visibility checks can be individually correct while a sequence of legal queries triangulates a hidden position. Information disclosure composes over time.

The existing query-leakage model makes this concrete: in its frozen four-query grid trace, the posterior candidate set shrinks from 81 possible locations to 3. The next step is a game-specific information budget with:
- query accounting across authority handovers;
- information-gain and posterior-entropy telemetry;
- safe query coarsening, batching or delay;
- explicit rules for repeated observations and collusion;
- no silent reset when a player changes peer, shard or committee.

**New benchmark:** cumulative information gained by adaptive colluding players across a complete match, not only the leakage of one response.

### 2.4 From validator counts to independent control domains

Four keys are not four independent adversaries. A shared operator, signing service, build pipeline, cloud tenant, identity issuer or governance body may compromise several keys at once.

The control-domain model therefore calculates minimal compromise and outage cut sets. A 2-of-4 share threshold is not a two-organization threshold if one operator controls two share-holding validators—or one common build domain can alter every validator binary.

**New benchmark:** the minimum number and diversity of independently controlled domains required to violate safety or availability, with unknown relationships conservatively grouped rather than assumed independent.

### 2.5 From statistical bans to calibrated, contestable evidence

Behavioural models are useful for triage, not ground truth. High recall can coexist with terrible precision when cheating is rare. A 99% accurate detector may still mostly accuse legitimate players.

A model output should be bound to:
- model, calibration, feature schema and ruleset digests;
- telemetry completeness and freshness;
- match/window boundaries;
- subgroup calibration and false-positive metrics;
- out-of-distribution and confidence abstention.

The model may produce no escalation, soft review, human review or not-assessable. It must not mutate certified game state, revoke a credential or issue an automatic irreversible ban.

**New benchmark:** false-positive confidence bounds at realistic base rates, calibration drift and subgroup-level FPR/precision, with independent evidence adjudication.

### 2.6 From kernel surveillance to privacy-preserving endpoint integrity

Kernel-level anti-cheat can observe powerful parts of the client, but it raises significant trust and privacy concerns. Tirith (ACM CCS 2026) explores protected virtual machines and a mutually trusted virtualization monitor as an alternative to untrusted ring-0 anti-cheat code. Its security and performance assumptions are a separate endpoint profile.

FAS should not require every player to trust a proprietary kernel driver merely to participate in decentralized finality. Protected-VM, TEE and conventional endpoint signals should be optional, explicitly scoped and reported as evidence with a trust level—not treated as universal proof of honesty.

### 2.7 From per-frame consensus to two clocks and finality classes

A network round-trip or BFT certificate on every rendered frame is the wrong abstraction for most games.

Separate:
- **presentation clock:** local prediction, interpolation and speculative rendering;
- **competitive settlement clock:** batched, deterministic transitions and certified checkpoints.

Classify actions by consequence:
- presentation-only motion may remain speculative;
- ranked damage, capture, reveal, inventory and objective transitions need certified or independently verifiable checkpoints at a game-appropriate cadence;
- rewards, tournament results, trades and irreversible economic changes require the strongest finality and audit receipt.

Never allow a speculative client state to be mistaken for ranked finality. A failed or unavailable validator quorum should pause, defer or safely roll back the relevant competitive transition; it must not silently accept a client assertion.

### 2.8 From one referee to adversarial independent verification

A proposer should order candidates, not determine truth. Independent validators should re-execute or verify the transition. Independent challengers should be able to retrieve receipts and replay the evidence without trusting the original proposer.

Future research could explore incentives for independent verification, but economic rewards must not replace fault assumptions, identity assurance or proof validity. Reputation is an input to discovery, never a substitute for a certificate.

## 3. Industry and research comparison

| Approach | What it contributes | Boundary for FAS |
|---|---|---|
| Centralized authoritative servers | Simple single authority for game state; well-understood deployment | Concentrates operation, availability and finality authority in one service/domain |
| Kernel/driver anti-cheat (industry class) | Strong endpoint observation against some local tampering and automation | Does not establish fair distributed state, hidden-state confidentiality or independent finality; creates privileged-client trust |
| OpenConflict (IEEE S&P 2011) | Secure hidden-information distribution for peer-to-peer RTS; reports 22 ms per synchronization on one CPU core across 1,000 expert StarCraft II replays | Its privacy model is not a malicious Byzantine-validator guarantee; compare only with the original RTS workload and threat model |
| MPC game protocols | Compute game transitions over private inputs without a trusted moderator; malicious-security models are now explored for small hidden-information games | Turn-based strategic prototypes are not evidence of real-time FPS throughput, production key custody or FAS finality |
| Tirith (ACM CCS 2026) | Protected-VM endpoint isolation and a privacy-conscious alternative to an untrusted kernel driver | Endpoint boundary, not distributed state-machine finality or validator confidentiality |
| BFT consensus systems | Proven families for ordering and agreement under stated fault models | Blockchain TPS is not game-action latency; compare checkpoint finality, certificate cost, WAN behavior and failure recovery on matched traces |
| zkVMs (e.g. Jolt) | Proofs that a program executed over committed inputs | Guest ISA, compiler correctness, proving cost and maturity matter; Jolt is an alpha RV64IMAC research candidate, not a production-ready floating-point game engine |

### Specific prior-art anchors

- [OpenConflict — Stanford publication page](https://cs.stanford.edu/people/dabo/pubs/abstracts/onlinegames.html) and [full paper](https://theory.stanford.edu/~dabo/papers/onlinegames.pdf). Its 22 ms result is an RTS replay result, not a current FAS benchmark.
- [Secrets and Spies: Secure Multiparty Computation for Two Spies (MIT, 2025)](https://65610.csail.mit.edu/2025/reports/spies.pdf). The report explores semi-honest t < N/2 and malicious t < N/3 adversary models in a turn-based hidden-information game. This is a useful malicious-MPC design baseline, not a real-time shooter performance claim.
- [Tirith — ACM CCS 2026](https://www.microsoft.com/en-us/research/publication/you-shall-not-pass-into-ring-0-a-user-privacy-friendly-anti-cheat-architecture-for-personal-computers/). Protected-VM endpoint isolation and virtualization-monitor trust boundary.
- [Anole — dynamic asynchronous BFT (2026)](https://www.frontiersin.org/journals/blockchain/articles/10.3389/fbloc.2026.1849457/full). A contemporary reconfiguration comparison with LAN/WAN experiments; note its workload, batch size and deployment topology before comparing latencies.
- [Jolt](https://github.com/a16z/jolt). Rust zkVM research candidate; the current guest target is RV64IMAC and the project itself labels the implementation alpha/not production-ready.
- [Ed25519-Dalek 3.0.0 documentation](https://docs.rs/ed25519-dalek/3.0.0/ed25519_dalek/). Strict verification and feature boundaries. Its microbenchmarks are not FAS certificate benchmarks.

## 4. Benchmark programme

All metrics must be measured on matched workloads, with hardware, compiler, network topology, committee size, adversary schedule, ruleset and trace digests published. Report p50/p95/p99; never hide worst-case partitions behind averages.

### Safety and finality

- Zero invalid state transitions accepted in the frozen negative-control suite.
- Zero conflicting quorum certificates for the same network/match/shard/epoch/height under the declared f fault model.
- Zero finalization without 2f+1 distinct authorized validator identities.
- Zero duplicate signer/key counting, stale-epoch acceptance or parent-root discontinuity.
- Measure recovery, reconfiguration and handover under partial failure and split-brain schedules.

### Privacy and information leakage

- Zero unauthorized state fields in recipient projections.
- Zero hidden witness plaintext at roles that are declared not to receive it.
- Measure cumulative posterior entropy and information gain over adaptive query traces, colluding clients and authority handovers.
- Report packet size, timing, access patterns and metadata leakage separately from payload leakage.
- No private player, operator, key-custody or identity data in public Holochain DHT receipts.

### Behavioural evidence

- Brier score, ECE, precision, recall, FPR, subgroup FPR and calibration drift.
- Report precision at realistic cheating base rates; do not select a threshold on a balanced test set and deploy it into a rare-event population.
- Long-term aspiration: false-positive upper confidence bound below 1e-5 per legitimate match, supported by representative independent data. Zero observed false positives in roughly 300,000 independent legitimate matches gives a one-sided 95% upper bound near 1e-5; clustered matches require an effective-sample-size adjustment.
- Held-out attack-family recall target can begin at 95%, but it is subordinate to false-positive, calibration, subgroup and abstention gates.
- No model score by itself may issue a sanction or mutate game state.

### Performance, cost and availability

- Measure local prediction/rendering separately from network-certified checkpoints.
- Report p50/p95/p99 transition-to-finality latency, validator CPU, peak memory, bandwidth, proof/MPC bytes, storage and recovery time.
- Benchmark 4/7/10/13-validator committees over regional WAN and stressed WAN conditions.
- Candidate initial target: regional competitive checkpoint p95 below 150 ms for the relevant event classes, not for every input or rendered frame. Treat as a hypothesis until measured.
- Report cost per 1,000 certified actions and per player-hour; decentralization that cannot be afforded is not operational decentralization.
- Compare normal, 1-fault, f-fault, correlated-control, partition, message-loss and selective-abort conditions.

### Confidential computation

- Run the same frozen scan/reveal transition through plaintext, compartmentalized, MPC, ZK and TEE profiles.
- Report proof generation/verification, MPC preprocessing/online rounds, abort rates, recovery, CPU/RAM and data exposure for each role.
- Test active malformed inputs, collusion and selective abort—not only honest-but-curious privacy.
- No universal per-action latency target until the target game workload and event cadence are frozen.

## 5. Matched baseline methodology

Use the same input trace, ruleset, hardware class, committee topology and adversary schedule for:
1. centralized dedicated-server reference (where available);
2. current Symtropy lockstep/transport baseline;
3. plaintext replication + recipient projection;
4. hidden-state compartmentalization;
5. MPC transition;
6. ZK transition proof;
7. optional TEE/pVM profile;
8. behavioural triage with calibrated outputs.

Publish both functional and adversarial results. A candidate that is faster but exposes more hidden information, accepts invalid transitions or has unbounded false-positive risk is not a better anti-cheat.

## 6. Execution order

1. Qualify canonical bytes and cryptographic vote vectors; verify them independently.
2. Connect the crypto verifier to the committee model and add membership trust-chain verification.
3. Keep the FAS transition oracle as the shared correctness target for MPC/ZK/TEE experiments.
4. Expand cumulative query-leakage tests to colluding players, noisy observations, concurrent actions and long matches.
5. Add the real authenticated Iroh multi-process transport; the current stub must not be called a production transport.
6. Replay real game traces, not just synthetic toy traces, with privacy-safe labels and independently reviewed ground truth.
7. Publish matched baselines and external red-team results before making SOTA claims.

## 7. Claim discipline

Do not claim unhackable, impossible to cheat, zero false positives, production Byzantine confidentiality, decentralized based only on node count, or SOTA based on unmatched TPS or synthetic tests.

State what was prevented, what was detected, what was merely correlated, what remained unobservable, which assumptions were required, and which implementation/commit was tested.
