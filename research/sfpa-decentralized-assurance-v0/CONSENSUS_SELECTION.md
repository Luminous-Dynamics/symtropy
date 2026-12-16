# FAS-BFT-01 — Consensus Family Evaluation for Real-Time Game State

**Status:** Research evaluation plan. No production BFT protocol has been selected or implemented.

## 1. Decision principle

Do not invent a consensus protocol before comparing established families. FAS is a game-state and authority architecture; it should adopt, adapt, or compose a reviewed consensus implementation only after the threat model, execution profile, and latency budget are explicit.

Do not select from TPS headlines. Compare:
- safety and liveness assumptions;
- commit/finality latency distribution;
- behavior under leader faults, partitions, DDoS and churn;
- communication complexity and bytes per committed transition;
- committee size and operator-domain assumptions;
- implementation maturity, language/runtime, upgrade process and audit history;
- reconfiguration, evidence/accountability and cross-shard behavior;
- cost per player-hour and deployment complexity.

## 2. The real-time constraint: two clocks, multiple finality classes

A high-performance game should not require a global BFT round trip for every render frame or raw input. OWASP's Game Security Framework explicitly identifies the performance cost of synchronous validation for every action and recommends risk-based synchronous/asynchronous authority. It also requires the server to minimize the state sent to each client.

Use separate, explicit classes:

| Class | Examples | Required assurance |
|---|---|---|
| Presentation | camera, animation, local effects | client-local; never competitive truth |
| Speculative simulation | locally predicted movement, interpolation, reversible state | replay/rollback; bounded speculative window |
| Combat-critical transition | damage, hit, cooldown, objective capture | local shard/region authority; choose synchronous quorum or provisional result by measured latency and game semantics |
| Competitive checkpoint | score, round closure, match result | quorum-certified transition and reproducible evidence |
| Economic/irreversible settlement | inventory, transfer, reward, ranked rating | certificate plus required cross-shard/settlement evidence |

The design must not hide a pending certificate behind UI or describe speculative state as final. When quorum is unavailable, either preserve a clearly marked provisional state or stop ranked progression; never allow a minority partition to invent finality.

This suggests two timing domains:
- a **gameplay clock** for deterministic local prediction and bounded speculative execution;
- an **authority/finality clock** for certified transitions and irreversible settlement.

The mapping between them is game-specific. A competitive FPS may need a local/regional committee for combat-critical events and a slower finality path for settlement; a turn-based game can wait longer for every critical action. These are hypotheses to measure, not predetermined implementation choices.

## 3. Candidate consensus families

### A. CometBFT / Tendermint-style round-based BFT

The public CometBFT specification describes a proposal, prevote, precommit and commit flow. A commit requires more than two-thirds of validator voting power, with safety and liveness dependent on the protocol's fault and network assumptions.

**Why evaluate it**
- explicit state-machine protocol and vote semantics;
- clear membership and commit certificates;
- evidence and validator accountability ecosystem;
- useful conservative baseline for committee finality.

**Risks for game use**
- block/height-oriented semantics may not map cleanly to high-frequency simulation transitions;
- rounds, proposal timeouts and retries may increase tail latency;
- weighted voting may hide ownership concentration unless weights are grouped by independent operator domains;
- the mature reference implementation is not Rust-native, so integration and operational cost require review.

Use it as a reference implementation/baseline, not an automatic choice.

Reference: [CometBFT consensus specification](https://github.com/cometbft/cometbft/blob/main/spec/consensus/consensus.md) and [CometBFT specification overview](https://github.com/cometbft/cometbft/blob/main/spec/README.md).

### B. HotStuff family: HotStuff, Jolteon and Ditto

HotStuff is a leader-based BFT state-machine replication family designed to reduce communication in the common case. Jolteon uses a two-chain variant and different view-change behavior; Ditto adds an asynchronous fallback.

The Jolteon/Ditto paper reports Jolteon's commit latency improving on HotStuff by 200–300 ms in the authors' evaluated settings and describes Ditto's adaptive asynchronous fallback.

**Why evaluate it**
- leader/proposer model fits a coordinator that cannot finalize alone;
- linear communication in the happy path is attractive for bounded committees;
- pipeline and view-change designs can be compared against per-game timing budgets;
- asynchronous fallback is relevant to network churn and adversarial delay.

**Risks for game use**
- reported latency gains are workload- and network-dependent; the paper's 200–300 ms figure is not a game-ready target;
- leader and view-change paths need adversarial benchmarking;
- asynchronous fallback complexity and cryptographic implementation need careful review;
- committee membership and reconfiguration must fit operator-diversity requirements.

References: [HotStuff/Jolteon/Ditto paper](https://arxiv.org/abs/2106.10362) and [author publication page](https://lefkok.github.io/publications/jolteon-and-ditto-network-adaptive-efficient-consensus-with-asynchronous-fallback/).

### C. DAG-based BFT: Narwhal/Bullshark

Bullshark uses a DAG-based asynchronous atomic-broadcast design optimized for synchronous periods. Its paper reports 125,000 transactions per second with a two-second latency for a deployment of 50 parties in one evaluated setting.

**Why evaluate it**
- high-throughput dissemination and ordering may fit checkpoint batching, inventory/economy settlement and large match-end evidence;
- DAG dissemination can exploit parallelism;
- asynchronous liveness and fairness properties are research-relevant.

**Risks for game use**
- high throughput does not imply low latency;
- a two-second reported latency is unsuitable for many combat-critical events;
- the measurement is not comparable to IBM's Doom prototype without a matched workload;
- implementation complexity and node/resource needs may outweigh benefits for a small shard.

Reference: [Bullshark: DAG BFT Protocols Made Practical](https://arxiv.org/abs/2201.05677).

### D. Mysticeti-family DAG consensus

Mysticeti-C is a DAG-based BFT design aiming for a three-message-round lower bound. The paper includes measurements from a large validator deployment and provides a current-generation candidate for comparison.

**Why evaluate it**
- modern DAG architecture;
- explicit latency-oriented design rather than only throughput;
- a useful candidate for settlement/checkpoint benchmarking.

**Risks for game use**
- blockchain validator deployments are not equivalent to edge game committees;
- geographical RTT, validator operator concentration and game transition validation can dominate protocol-round improvements;
- the paper's reported measurements cannot be directly transferred into a game latency promise.

Reference: [Mysticeti: Reaching the Latency Limits with Uncertified DAGs](https://www.cs.cornell.edu/~babel/papers/mysticeti.pdf).

## 4. Existing game-specific baselines remain mandatory

IBM CoNEXT 2018 already reported a Doom prototype using peer consensus on player actions, with cheat prevention in under 150 ms for 32 peers over the Internet. This is a direct game-specific comparator. Reproduce the workload and semantics before claiming that a general-purpose BFT protocol beats it.

Reference: [IBM Research — Blockchain-based real-time cheat prevention and robustness for multi-player online games](https://research.ibm.com/publications/blockchain-based-real-time-cheat-prevention-and-robustness-for-multi-player-online-games).

Also compare with Tošić–Vičič's decentralized edge/referee assignment and TVGP's sensor/referee evidence plane. The FAS contribution must be more than consensus borrowed from another domain.

## 5. FAS-003 model before protocol selection

Start with the already-tracked [FAS-003 committee simulator](https://github.com/Luminous-Dynamics/symtropy/issues/8036), but keep it protocol-neutral.

Model the transition certificate as a small deterministic state machine:
- fixed membership/epoch;
- proposer is not authority;
- validators vote over the identical canonical transition tuple;
- distinct identity and key per validator;
- quorum threshold and certificate validation;
- conflicting proposal/equivocation;
- vote withholding and leader rotation;
- partition and recovery;
- stale epoch and reconfiguration fencing;
- cross-shard prepare/commit/abort.

First verify safety under n=4/f=1. Only then implement candidate protocol adapters and compare them on the same workload.

## 6. Required evaluation matrix

Run the same transition engine and fixed event traces with candidate protocols and node placements.

Vary:
- committee sizes 4, 7, 10 and 13;
- one and multiple shards;
- regional LAN, metro, cross-region and heterogeneous Internet RTT;
- honest/Byzantine proposer;
- up to the stated f Byzantine validators;
- message loss, delay, duplication, reordering, selective withholding and DDoS;
- validator churn and reconfiguration;
- correlated operator/cloud/ASN ownership;
- batches of 1, 4, 16, 64 and 256 input events;
- transition sizes and validation cost from simple movement to cross-shard state mutation.

Measure:
- p50/p95/p99 proposal-to-certificate latency;
- event-age at client and rollback count;
- certified transitions per second and bytes per certificate;
- CPU, memory, storage and network per validator;
- liveness/recovery after leader loss and network partition;
- safety violations (target zero within modeled assumptions);
- committee capture and effective independent-domain count;
- cost per concurrent-player-hour;
- the difference between local prediction, provisional state and actual finality.

Publish raw traces and test environment. Do not compare a local-region p95 with a wide-area mean or a protocol's block TPS with player-input throughput.

## 7. Proposed acceptance goals

Research targets, not current measurements:
- zero conflicting certificates in bounded and adversarial scenarios under f faults;
- no finality from a minority partition;
- no invalid transition certified by the defined protocol test suite;
- same-region p95 finality at or below 150 ms for settlement-class events, with a stretch goal at or below 100 ms;
- for the IBM-style 32-peer wide-area comparison, reproduce the same test semantics and report percentiles before claiming improvement over its under-150-ms result;
- no extra client round trip for presentation-only prediction;
- game-specific limit on speculative age and rollback, defined with the game design rather than generalized across genres;
- cost, availability, privacy and operator concentration reported alongside latency and throughput.

A protocol that produces 125k TPS but finalizes seconds later may be excellent for settlement and wrong for combat. A protocol with a low p50 but disastrous p99 under leader failure is not acceptable for competitive play.

## 8. Decision gate

Select no production protocol until:
1. FAS-003 has executed bounded safety and liveness tests;
2. at least two candidate protocol families have been evaluated on matched traces;
3. the target game's event classes and maximum speculative windows are defined;
4. independent operator/control-domain assumptions are evidenced;
5. production libraries, dependencies, licenses, maintenance, key management and upgrade process are reviewed;
6. a multi-process and live-network test establishes the actual latency envelope.

The aim is not to invent consensus. It is to choose a defensible consensus substrate and make the game-specific authority, privacy, sharding and evidence layers measurably better.
