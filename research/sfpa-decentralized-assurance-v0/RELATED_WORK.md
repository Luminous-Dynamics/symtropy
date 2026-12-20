# SFPA Related Work and Industry Comparison

**Status:** Literature map, updated 2026-12-15. Research claims are attributed to the cited source; no external result is being claimed as a Symtropy result.

## 1. Direct decentralized multiplayer / anti-cheat research

### IBM CoNEXT 2018 — peer consensus over player actions

Kalra, Sanghi and Dhawan describe a blockchain-based game architecture that uses peer consensus on player actions to manage definitive game state and protect tangible player assets. Their IBM Research abstract reports a Doom prototype that scaled to contemporary client tick rates and prevented a class of cheats in under 150 ms for 32 peers deployed across the Internet.

**Why it matters:** this is a direct performance and architecture baseline. Decentralized game-state consensus is not new, and a 150 ms / 32-peer result already exists in the literature.

**SFPA evaluation:** attempt a reproducible matched workload. Compare end-to-end commit/finality latency, bytes per action, CPU per validator, availability under node failure, explicit Byzantine fault assumptions, committee capture, state-transition validity, cross-shard operations, information disclosure, and replay verification. Do not compare the abstract's headline latency with a different workload or percentile and call it an improvement.

Source: [IBM Research — Blockchain-based real-time cheat prevention and robustness for multi-player online games (CoNEXT 2018)](https://research.ibm.com/publications/blockchain-based-real-time-cheat-prevention-and-robustness-for-multi-player-online-games).

### Tošić & Vičič (2021) — decentralized authoritative architecture for edge devices

This paper proposes a decentralized edge architecture using a blockchain-style consensus mechanism and verifiable delay functions to derive randomness and pseudo-randomly assign players and referees to game instances. Its published abstract reports simulation evidence for pseudo-random assignment and argues this can reduce collusion opportunities.

**Why it matters:** committee/referee selection, edge-node resources, and unpredictable assignments are established research topics.

**SFPA evaluation:** distinguish assignment randomness from actual Sybil resistance, operator diversity, BFT finality, and independent execution. Reproduce the assignment model if an artifact is available, but test correlated ownership and adversarial control of multiple identities.

Source: [Computing and Informatics — A Decentralized Authoritative Multiplayer Architecture for Games on the Edge](https://doi.org/10.31577/cai_2021_3_522).

### Joens, Jillepalli & Sheldon (2024) — Trust-Verify Game Protocol (TVGP)

TVGP supplies game-state evidence to a separate referee/cheat-sensing component, aiming to support behaviour-based sensing in low-trust settings. The authors report a proof-of-solution test on Territorial.io with 300 participants and three prescribed behavioural exploit classes (ping/lag, fabrication, and Sybil). Their analysis discusses the distinction between detecting an anomaly and identifying its cause.

Important documented limitations:
- The referee operates after a delay; sensing does not necessarily prevent the initial cheat.
- Client/server collusion can feed the referee false observations while processing a different state.
- A dishonest server may falsely incriminate an innocent player; anomalous behaviour should not automatically trigger punishment.
- forged timestamps and subtle/dormant cheating remain difficult.

**Why it matters:** this is a strong prior for evidence sensors, independent observation and latency-aware analysis. Its warning about false attribution is directly aligned with SFPA's abstention and appeal requirements.

**SFPA evaluation:** distribute the referee function across independent validators; certify source and authority provenance; use independent state execution and quorum evidence; preserve the TVGP-style delayed sensor as a supplementary signal rather than a root of truth.

Source: [Sensors (2024) — Trustworthy High-Performance Multiplayer Games with Trust-but-Verify Protocol Sensor Validation](https://doi.org/10.3390/s24144737).

### Hon et al. (2024) — Challenger

Challenger proposes a blockchain-agnostic peer-to-peer middleware architecture for narrative multiplayer games. It organizes nine services in a decentralized manner and discusses resilience to cheating.

**Why it matters:** the architecture treats decentralized game services as a composition rather than reducing the problem to one consensus primitive.

**SFPA evaluation:** compare service decomposition, failure assumptions, game-domain suitability, state-transition performance and operator/collusion assumptions. Narrative-game resilience does not establish high-frequency FPS suitability.

Source: [Cryptology ePrint 2024/726 — Challenger](https://eprint.iacr.org/2024/726).

## 2. Industry and platform comparators

### Unity Distributed Authority

Unity's current documentation explicitly says its distributed-authority topology is typically not suitable for high-performance competitive games requiring a single accurate predictive motion model. It also documents that a single client session owner coordinates global state-related tasks and may be replaced when it disconnects.

**SFPA distinction:** decentralize the *validator/server infrastructure*, not competitive trust to arbitrary player-owned state. A session owner or rotating proposer can coordinate, but must not independently certify results.

Source: [Unity Multiplayer — Distributed Authority considerations](https://docs.unity.com/ugs/en-us/manual/mps-sdk/manual/concepts/distributed-authority).

### OWASP Game Security Framework

The OWASP Game Security Framework recommends explicit trust boundaries, server-side validation, client input rather than client-authored state, and minimizing sensitive state sent to a client. It also recommends avoiding peer-to-peer architectures for competitive/economy-bearing features unless compensating controls are justified.

**SFPA distinction:** the project's central research challenge is to design and test those compensating controls for a decentralized server architecture, rather than pretending ordinary client-authoritative P2P is secure.

Source: [OWASP Game Security Framework](https://github.com/OWASP/www-project-gamesec-framework/blob/main/OGSF.md).

### Riot Vanguard

Riot's current support materials describe the use of TPM 2.0, Secure Boot, VBS/HVCI and IOMMU in certain security configurations. Its June 24, 2026 Vanguard Pre-Check announcement describes an optional on-demand mode for systems that satisfy the relevant platform requirements.

**SFPA distinction:** hardware/platform integrity is valuable supplementary evidence, but it cannot establish game-state correctness or protect against a colluding validator committee. It should not be a mandatory baseline for every participant.

Sources: [Vanguard Security Requirements](https://support.riotgames.com/en-us/riot/performance/vanguard-security-requirements) and [Vanguard Pre-Check](https://support.riotgames.com/en-us/riot/performance/vanguard-pre-check).

### Valve Anti-Cheat (VAC)

Valve describes VAC as detecting identifiable cheat software on a user's computer through signatures, and distinguishes VAC bans from server-admin bans.

**SFPA distinction:** client cheat detection remains useful, but SFPA's central objective is to constrain the network's acceptance of unfair state even when client inspection is incomplete.

Source: [Steam Support — Valve Anti-Cheat System](https://help.steampowered.com/en/faqs/view/571A-97DA-70E9-FF74).

## 3. Privacy-preserving platform research

### Tirith — ACM CCS 2026

Tirith executes games inside Protected Virtual Machines and uses a virtualization monitor to inspect host behaviour, aiming to remove the need for an untrusted kernel-level anti-cheat component while preserving a broad set of protections.

**SFPA distinction:** Tirith concerns endpoint execution and platform trust. It does not, by itself, solve decentralized game-state consensus, malicious validator behavior, or cross-shard finality. It is a candidate platform-integrity profile that can complement FAS.

Source: [Microsoft Research — You Shall Not Pass into Ring-0! (CCS 2026)](https://www.microsoft.com/en-us/research/publication/you-shall-not-pass-into-ring-0-a-user-privacy-friendly-anti-cheat-architecture-for-personal-computers/).

### TPM-Attest (arXiv, September 2026)

This preprint describes TPM 2.0 and Linux IMA-based load-time integrity attestation. Its reported 500 constructed tamper sessions achieved 100% detection for the evaluated file-backed cases, but the paper explicitly documents runtime-memory modification paths outside its measurement scope.

**SFPA distinction:** report each attestation's exact scope and bypass envelope. Boot integrity is not proof of honest runtime inputs or valid game-state transitions.

Source: [arXiv:2609.20909](https://arxiv.org/abs/2609.20909).

## 4. What is actually novel for SFPA?

None of the ingredients below should be presented as individually unprecedented. The research contribution, if demonstrated, is their integration into a coherent decentralized competitive-assurance protocol:

1. **No single trusted referee:** independent validator committees and quorum-backed finality, with a stated Byzantine threshold.
2. **Client compromise containment:** player clients submit bounded intents; they do not get to author protected state.
3. **No trusted player-host session owner:** a proposer coordinates but cannot finalize unilaterally.
4. **Sharded finality with explicit handover:** authority epochs and cross-shard certificates prevent silent ownership changes and split-brain outcomes.
5. **Information-flow assurance:** the protocol limits which hidden state a recipient is allowed to receive.
6. **Independent replay and provenance:** an outside verifier can establish which ruleset, inputs, authority set and certificates support a result.
7. **Causal, observer-aware adjudication:** distinguish what a player could legitimately observe from what the network knows, and abstain when the evidence cannot identify the cause.
8. **Privacy-respecting endpoint evidence:** optional hardware/VM integrity is supplementary rather than the sole anti-cheat perimeter.

## 5. What would count as beating the state of the art?

A convincing result must beat a matched baseline on multiple independent dimensions, not just one latency number:

- Match or improve on IBM's reported sub-150 ms cheat-prevention result in a comparable 32-peer deployment, with clearly stated latency percentiles and geographic/network assumptions.
- Demonstrate certificate safety under an explicit Byzantine fault model, including malicious proposers, equivocation and partitions.
- Show no single player-host/session-owner can finalize a result or rewrite a prior certified root.
- Quantify committee capture risk under Sybil and correlated-operator assumptions.
- Demonstrate recipient-scoped information disclosure and cross-shard handover without split-brain.
- Verify committed match evidence independently, including when the original proposer becomes unavailable.
- Publish false-positive bounds, model abstention and appeals; do not claim behavioural detection is infallible.
- Report privacy, platform coverage, performance and availability alongside security.

**A successful design may not dominate every centralized product in every metric.** The defensible goal is a stronger security/decentralization/privacy trade-off with reproducible evidence and known limits.
