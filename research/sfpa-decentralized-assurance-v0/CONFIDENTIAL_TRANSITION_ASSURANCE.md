# FAS-CONF-01 — Confidential Verification of Hidden-State Transitions

**Status:** Research specification. No confidentiality protocol has been selected, implemented, or benchmarked for FAS. This is a follow-on to FAS-005, not a replacement for its disclosure model.

## 1. Objective

Move beyond **replicate the complete world state, then filter each recipient's output**.

The research question is:

> Can FAS validators verify and certify a hidden-information game transition without requiring every validator to receive the complete plaintext world state?

This is a stronger property than recipient-specific output filtering. It aims to reduce what validators, operators, relays and other participants must know while preserving independently verifiable game-state finality.

The target is not universal secrecy. Each architecture must define:
- which data each role learns;
- what corruption threshold it tolerates;
- what information is deliberately disclosed;
- what metadata and side channels remain;
- whether it tolerates active malicious behavior or only passive observation;
- what happens when a participant withholds, aborts, or becomes unavailable.

## 2. Relationship to FAS-005 and the existing Rust fixture

FAS-005 / [issue #8068](https://github.com/Luminous-Dynamics/symtropy/issues/8068) provides a deterministic recipient-specific projector. It prevents unauthorized fields from being included in the official projection under the modeled policy.

The current [visibility-model crate](visibility-model/) takes a plaintext `WorldState` as input and recomputes the permitted recipient view. That is valuable as:
- a correctness oracle for expected recipient outputs;
- a known-leakage baseline showing which validator/test process has access to plaintext;
- a frozen policy and field-classification fixture.

It does **not** prove that a validator did not see or retain the underlying plaintext. The model explicitly cannot stop a Byzantine validator from leaking state out of band.

FAS-CONF-01 must preserve the FAS-005 rules and fixture as a common oracle, then independently establish which plaintext, shares, proof witness, transcript, public commitments and outputs each confidential architecture exposes.

## 3. Common transition statement

Every candidate architecture must implement the same small, deterministic transition relation.

A candidate transition is bound to:
- match/session identifier;
- shard and authority epoch;
- monotonic slot/tick and player intent sequence;
- prior state commitment/root;
- ruleset digest;
- deterministic execution-profile digest;
- player authorization/intent reference;
- private witness commitment or secret-share context;
- resulting state commitment/root;
- recipient-specific public output and disclosure manifest;
- proof, MPC transcript or attestation evidence digest;
- validator-set digest and FAS quorum certificate.

Conceptually the verification relation is:

```text
VerifyTransition(
    prior_state_commitment,
    ruleset_digest,
    execution_profile_digest,
    authorized_intent,
    private_witness,
    next_state_commitment,
    public_event,
    recipient_disclosure_manifest
) = accept | reject
```

The private witness may include hidden coordinates, cards, inventory, private resources, random state or other game-specific information. The proof or secure computation must establish that the action was legal and the state transition correct without exposing the witness beyond the explicitly authorized roles.

FAS finality remains a separate layer:
1. the candidate produces a valid transition proof or protocol result;
2. validators verify the proof/transcript and all public bindings under the selected trust model;
3. the FAS committee certifies the identical transition tuple using the chosen Byzantine fault rule;
4. the resulting public event and each recipient's permitted view are published;
5. the evidence receipt may later be distributed through Holochain.

A ZK proof or MPC result is not itself a quorum certificate. A quorum certificate is not itself a proof of hidden-state confidentiality.

## 4. Candidate architectures

Do not combine these profiles into one undifferentiated "secure" design. Compare them independently first.

### A. Plaintext replication plus FAS-005 projection

**Mechanism:** Every validator receives the complete state; the application filters recipient output.

**Value:** Simple correctness oracle and performance baseline.

**Limitation:** Any validator/operator with plaintext access can leak it out of band. This is the known confidentiality failure case, not a target architecture.

### B. Recipient-partitioned / compartmentalized state

**Mechanism:** Divide state into explicitly scoped compartments. Only the player, team, shard or validator roles that need a compartment receive its plaintext or decryption capability. Cross-compartment operations use a narrow interface that returns only authorized facts.

**Potential value:** Reduces plaintext exposure without requiring every ordinary state update to execute inside a general-purpose proof system.

**Risks and questions:**
- Does a spatial shard still need all hidden positions to compute visibility or collisions?
- Can any one committee member see enough compartments to reconstruct the whole world?
- How are shared state, collision resolution, line-of-sight and simultaneous interactions verified?
- Does the partition create a new trusted owner or single point of authority?
- What metadata leaks from access patterns, query timing and shard interaction?
- How do transfers, ownership changes and shard handover preserve confidentiality?

Partitioning must be based on actual knowledge requirements, not merely process boundaries. A group of nodes with access to all compartments is not a confidentiality improvement.

### C. MPC / secret-shared transitions

**Mechanism:** Validators or designated compute parties hold shares of private state and jointly evaluate a transition. No participant should learn the complete witness under the selected MPC scheme's corruption threshold.

**Potential value:** The FAS committee can verify an action without any one participating validator holding the complete hidden state in plaintext.

**Required choices and evidence:**
- passive vs active security;
- honest-majority vs dishonest-majority assumptions;
- tolerated corruptions and whether they are counted by validator or independent control domain;
- authenticated secret sharing / verifiable secret sharing;
- preprocessing and online phases;
- malicious input validation and output consistency;
- selective abort, message withholding, restart and recovery behavior;
- collusion between players and validator operators;
- state refresh, re-sharing and membership changes.

A Shamir sharing threshold alone is not a complete MPC protocol. The transition needs an actively secure computation, verifiable input/state commitments, and authenticated outputs under the chosen adversary model.

A natural design hypothesis is to align the confidentiality corruption threshold with the FAS fault budget, but no exact MPC protocol or threshold is selected here. The adversary model must explicitly test at and beyond the stated threshold.

### D. Zero-knowledge transition proofs / zkVM

**Mechanism:** A prover demonstrates that a committed prior state and authorized intent produce a valid next-state commitment and permitted public outputs, without revealing the hidden witness to verifiers.

**Potential value:** Validators can verify a proof rather than re-execute the private computation with plaintext state. This is particularly attractive for low-frequency, high-value actions such as captures, reveals, inventory transfers, objective resolution and ranked settlement.

**Required choices and evidence:**
- exact public inputs and outputs (anything public may leak);
- hiding/binding commitment scheme and domain-separated canonical encoding;
- circuit/guest correctness and soundness;
- verifier key / setup assumptions;
- witness and transcript leakage;
- proof-generation and verification costs;
- batching and recursive-proof latency;
- state commitment continuity and replay/epoch fencing;
- independent implementation and compiler/toolchain integrity.

Do not put the entire Symtropy physics/game engine into a zkVM as the first experiment. Use one small integer/fixed-point state transition and benchmark proof cost per action.

#### Jolt-specific qualification

[Jolt](https://github.com/a16z/jolt) is a relevant Rust zkVM candidate, but its public repository describes the current target as RV64IMAC and labels the project alpha/not production-ready. The maintainers' [64-bit proving update](https://a16zcrypto.com/posts/article/64-bit-proving-jolt) reported more than 500,000 cycles/second on a MacBook and over 1,500,000 cycles/second on a 32-core CPU for its benchmark. A later November 2026 [Twist-and-Shout Jolt evaluation](https://opencryptology.org/2025/105/versions/20261114T035622Z.pdf#page=94) reports over one million RV64IMAC cycles/second once the trace reaches roughly 2^27 cycles on an AMD Threadripper PRO 7975WX with 32 cores and 768 GB RAM; at 2^28 cycles, reported peak RAM is approximately 91–98 GB depending on the guest workload. These are guest-cycle throughput figures, not game-action proof latency, and they were measured on a very large-memory workstation. Jolt's current target does not provide the RISC-V floating-point F/D extensions in the repository's RV64IMAC profile. Symtropy's physics stack uses floating-point state, so a physics-heavy guest could require compiler/runtime lowering for floating-point operations. That cost and semantic equivalence must be measured; do not silently quantize production state or claim the guest matches the production physics engine.

A 2026 empirical study, [*Proving the Wrong Program: Miscompilations as a Threat to zkVM Guarantees](https://arxiv.org/abs/2611.04701), tested a corpus of 88 known Rust/LLVM miscompilations: 48 reproduced as wrong outputs on SP1 and 46 on Jolt in the study's constructed cases. The authors also found that existing guest projects were rarely affected accidentally in their evaluated corpus. The correct lesson is not that Jolt is generally broken; it is that the exact compiler, toolchain, target and generated guest binary are in the assurance chain. Pin them, reproduce builds, and add differential/compiler negative controls.

### E. TEE / SGX protected state

**Mechanism:** Keep selected integrity-sensitive or secret state inside an enclave or trusted execution boundary; attest the code and platform, then verify output commitments.

**Potential value:** May protect selected state from a hostile host OS or memory-tampering adversary with lower proof cost than general MPC or ZK for some workloads.

**Risks:** Hardware/firmware and attestation trust, rollback, side channels, enclave memory limits, vendor concentration, provisioning and platform availability. A TEE is an explicit trusted computing base, not a cryptographic substitute for the FAS committee.

Gangi (2025) is a useful comparator: it uses Intel Client SGX to protect integrity-sensitive game state and hash-based validation for state kept outside constrained enclave memory. Its claim is a TEE-assisted integrity design, not confidential state verification among Byzantine FAS validators.

### F. Protected VM / Tirith-style endpoint isolation

**Mechanism:** Execute the player game inside a protected VM and use a trusted virtualization monitor for selected host-side observations.

**Potential value:** A privacy-conscious alternative to requiring an untrusted kernel-level anti-cheat driver on supported platforms.

**Boundary:** This addresses the player endpoint and local administrator/host threat. It does not prevent FAS validators from seeing hidden state, replace distributed game-state finality, or solve cross-validator MPC. Treat it as a separate optional client-integrity profile.

## 5. Research baselines and exact comparison boundaries

### [OpenConflict (IEEE Security & Privacy 2011)](https://www.ieee-security.org/TC/SP2011/PAPERS/2011/paper032.pdf) · [Stanford publication abstract](https://cs.stanford.edu/people/dabo/pubs/abstracts/onlinegames.html)

OpenConflict is important prior art for distributed hidden-state games. It uses an optimized oblivious set intersection / oblivious function evaluation construction to give each player only the information within its visibility set. Its evaluation analyses 1,000 high-action StarCraft II replays and reports approximately 22 ms per state synchronization on one CPU core at a typical game's peak.

**Critical threat-model boundary:** the paper explicitly defines its privacy guarantee for passive / honest-but-curious participants who execute the protocol faithfully and inspect protocol flows. It separately discusses active attacks. That formal guarantee is not equivalent to maliciously secure MPC and does not establish confidentiality against active Byzantine FAS validators.

**FAS comparison:** reproduce a small visibility workload, then extend it with active deviation, malformed inputs/proofs, selective abort, validator collusion and FAS quorum finality. Preserve its original number only with its original workload, hardware and semantics; do not compare it with an unrelated shooter benchmark.

### [ZheroTag](https://github.com/kilyig/ZheroTag)

ZheroTag is a public proof-of-concept for a two-player hidden-information grid game. It combines Diffie–Hellman PSI-style exchange and zero-knowledge proofs to validate moves and update player views without a trusted third party.

It is useful for auditing a concrete small-game MPC/ZK implementation and for reusing the same style of visibility predicate in an independently authored fixture. It is not evidence of low-latency production MMO/FPS operation, multi-validator BFT safety, or production-grade malicious security. The public repository declares GPL-3.0; do not copy or port code into Symtropy without an explicit license-compatibility decision.

### MIT *Secrets and Spies*: direct hidden-location MPC comparator (2025)

Nwabueze, Prasanna and Tang, [*Secrets and Spies: Secure Multiparty Computation for Two Spies*](https://65610.csail.mit.edu/2025/reports/spies.pdf), is a particularly close comparator because it implements location privacy for a turn-based graph game rather than an abstract MPC microbenchmark.

The report provides useful protocol patterns:
- secret-share each player's location as a one-hot vector;
- prove a proposed move is valid by jointly computing (\langle x_v,A(G)x_u\rangle) without revealing either location;
- support private, semi-public and public disclosure modes;
- use a recipient-only location-match result for private sharing;
- use Pedersen commitments to contribute to a shared randomness seed;
- include a probabilistic one-hotness check to limit malformed multi-hot location shares.

**Security-model caveat:** the abstract states semi-honest security for (t<N/2) and malicious security for (t<N/3). The detailed implementation section assumes synchronous private/authenticated point-to-point channels, timely communication and well-formed messages; it explicitly says the location-sharing privacy section's security model only considers honest-but-curious parties, with a separate one-hotness-check extension against malformed shares. It therefore should not be treated as a complete asynchronous Byzantine FAS protocol or evidence of resilience to arbitrary message delay, selective abort and network partition.

**Implementation-maturity caveat:** the authors describe their Go network prototype as closer to a proof of concept than production-ready. The reported prototype used plaintext RPC protected with a lightweight sign-then-encrypt layer rather than TLS, and the authors note non-constant-time `math/big` operations. The report does not publish a matched p50/p95/p99 transition-latency or resource benchmark for our game-action workload. Do not invent a throughput comparison.

**What FAS should take from it:** one-hot secret sharing is a clear way to represent discrete hidden locations; MPC can verify move legality and perform recipient-limited predicates; Pedersen commitments offer a principled hiding/binding model for low-entropy intent fields when the group setup is sound. The FAS-CONF fixture is intentionally smaller: one hidden entity and one reveal/scan action with a fixed integer predicate. It should first reproduce the mathematical and leakage properties, then compare a BGW-style active-secure implementation under a declared (n=4,t=1) committee and authenticated transport.

**FAS extensions beyond this report:**
1. tie every private input to an authenticated player intent and authority epoch;
2. enforce one-hotness and range validity on every private location/coordinate input, not only a selected share vector;
3. bind the move/scan to prior and resulting state commitments and a quorum-certified transition;
4. prevent query-composition leakage across turns and committee handovers with a policy-scoped query budget and posterior-information benchmark;
5. explicitly handle abort, malformed messages, out-of-order/duplicate input, recovery and partition assumptions;
6. benchmark authenticated active security, preprocessing and online costs separately under real network conditions.

The report is a direct algorithmic comparator, not a competing production system or a current performance SOTA claim.

### Cross-framework MPC benchmarking methodology (2026)

Harth-Kitzerow et al., [*Benchmarking Secure Multiparty Computation Frameworks for Real-World Workloads in Diverse Network Settings*](https://doi.org/10.1016/j.jisa.2026.104571), *Journal of Information Security and Applications* 102 (November 2026), is a current methodology comparator. The authors analyze 65 MPC applications, derive six reference use cases covering over 70% of their collected cases, and implement them across HPMPC, MPyC, MP-SPDZ and MOTION. Their open-source harness sweeps security settings and network conditions including bandwidth constraints, latency, packet loss and input sizes.

**Important SOTA boundary:** their survey found most published real-world PoCs and deployments still used semi-honest adversaries, more often an honest-majority assumption, and most computation clusters involved two to four servers with three the most common. The paper explicitly leaves n-party benchmarks with more than five compute nodes for future work. Framework support is not interchangeable: HPMPC includes four-party malicious-security protocols, but its three-party paths are semi-honest; MOTION is described as semi-honest even in its dishonest-majority mode; MP-SPDZ offers protocol choices whose security and performance differ substantially. In the paper's tested settings, MP-SPDZ dishonest-majority protocols can be about an order of magnitude slower than honest-majority variants, while adding active security to an honest-majority protocol may add relatively little overhead. Packet loss can also collapse framework performance differences because TCP retransmission/congestion stalls MPC rounds. These observations make the paper a valuable experimental-design baseline, not a directly transferable game benchmark.

**FAS adaptation:** use the transition-model fixture as the single common workload. The first apples-to-apples lane should be n=4/f=1; a 7-node lane is an explicit research extension beyond the paper's usual cluster sizes. For each candidate framework, verify it supports the required *active* security model, corruption threshold, authentication and recovery semantics. Record:
- passive vs active security, honest-majority/dishonest-majority assumptions, party count and tolerated corruptions;
- exact protocol, field/ring, authenticated-sharing mode, preprocessing and communication rounds;
- offline preprocessing time/bytes separately from online action latency;
- p50/p95/p99 online latency, bytes/party, transcript size, CPU, peak RAM and abort/recovery rate;
- sensitivity to RTT, jitter, bandwidth limits, packet loss, reordering, input size and selective abort;
- cost per 1,000 certified actions and per player-hour on named hardware.

Do not compare frameworks using unmatched security profiles. A passive-secure MPC result is not a substitute for an active-malicious / Byzantine FAS threat model, even when the nominal party count and throughput look similar. The benchmark must expose the security-performance Pareto frontier, not collapse it into one score.

### [Gangi (Journal of Information Processing 2025)](https://www.jstage.jst.go.jp/article/ipsjjip/33/0/33_901/_article/-char/en)

Gangi uses Intel SGX to protect integrity-sensitive state and reduce the memory burden of putting an entire game process inside an enclave. It is an integrity/TEE baseline, not validator-confidential MPC.

### [Tirith (ACM CCS 2026)](https://www.microsoft.com/en-us/research/publication/you-shall-not-pass-into-ring-0-a-user-privacy-friendly-anti-cheat-architecture-for-personal-computers/)

Tirith explores protected-VM execution and a trusted virtualization monitor to avoid installing an untrusted kernel anti-cheat component. Its boundary is client-side isolation and endpoint protection, not hidden-state confidentiality across FAS validators. Hardware, hypervisor, monitor and platform support assumptions must be included in comparisons.

### Empirical industry privacy audit: kernel anti-cheat observability (IEEE ISCC 2025)

Viescinski et al., [*How Risky Is It? A Closer Look at Game Anti-Cheat Software*](https://doi.org/10.1109/ISCC65549.2025.11325807), is a useful industry-operation comparator because it instrumented BattlEye, FACEIT and Vanguard rather than relying only on vendor descriptions.

The study monitored registry access, process/thread behavior, DLLs, file/directory operations, drivers and network traffic using Process Monitor and Process Explorer on a Windows 10 Pro 22H2 system. Its three captures per solution found different execution patterns: BattlEye launched with its game in the tested configuration, while FACEIT and Vanguard used drivers that started with Windows; it also observed access to user/system directories, memory/process-inspection components and network communications. The authors recommend less intrusive strategies, including game-rule validation on servers.

**Scope caveat:** the measurements concern the specific software/game versions and Windows test configuration stated in the paper. The authors had capture limitations with Vanguard and adjusted startup ordering to observe its behavior. This is an observational privacy/security study, not a complete audit of every current version, nor an evaluation of cheat-detection accuracy. Do not extrapolate its file-access observations to every deployment.

**FAS comparison dimensions:** record the privilege level, driver/service lifetime outside the game, memory/process inspection, directory and registry access, raw telemetry categories, local retention, egress destinations/bytes, data recipients, consent/opt-out and removal behavior. For Luminous, the baseline profile should require no kernel driver, no broad user-directory scan and no off-device upload of raw client files. Any optional integrity/attestation lane must state its exact trust boundary, data collection and failure modes.

### Behavioural detection as a complementary, calibrated evidence stream (2026 position paper)

Howren's [*Continuous Cheat Detection with Calibrated Decision Models*](https://doi.org/10.5281/zenodo.23138396) argues that server-observed behavior can complement endpoint-integrity measures against off-host assistance such as DMA devices or screen-capture/hardware-input automation. Its proposed flow scores windows of play, calibrates scores on each game's data, accumulates session-level evidence and escalates uncertain/high-risk cases to slower review or a human. The paper proposes cost-derived thresholds, soft actions for intermediate suspicion and human confirmation of bans by default.

**Status caveat:** this is an October 2026 position paper, not an implemented or evaluated anti-cheat system. It notes that early independent tests of decision models are mixed and proposes first comparing against a calibrated conventional classifier. Treat it as a research direction, not current SOTA performance.

**FAS rule:** behavioural evidence is an investigative signal and may trigger bounded, reversible review workflows; it never substitutes for a cryptographically valid FAS state-transition certificate and must not independently mutate competitive state or impose an irreversible sanction. A suspicious but legal action remains a different claim from an invalid transition.


## 6. First bounded vertical slice

Do not start with full-world simulation.

Use one frozen, deterministic fixture:
- one shard;
- two players;
- one hidden entity or private coordinate;
- two recipient roles;
- one reveal/capture action;
- one visibility predicate;
- one monotonic authority epoch;
- one public ruleset and execution-profile digest;
- one prior-state commitment and one resulting-state commitment.

The proof goal is:

> Given a committed prior state and an authorized intent, establish that the transition obeyed the specified game rules and that each recipient receives only its permitted output, without revealing the private witness to unauthorized validators.

Reuse the existing `visibility-model/` fixture as the public correctness oracle. Add one implementation per candidate profile and compare identical inputs, policy, outputs and adversary schedules.

The plaintext FAS-005 implementation remains the known-leakage baseline. MPC/ZK/TEE implementations must record the exact data each role receives; matching outputs alone do not establish confidentiality.

## 7. Required adversary model

At minimum:
- compromised player endpoint and untrusted local administrator;
- malicious player creating malformed or strategically chosen inputs;
- malicious proposer attempting to substitute an intent or state root;
- up to f Byzantine FAS validators;
- validators sharing operator, cloud, key-custody, build or other common control domains;
- colluding players and validators;
- validator attempting out-of-band exfiltration;
- MPC party with selective abort, malformed share, inconsistent message or withheld response;
- malicious proof prover, wrong witness, malformed proof or replayed proof;
- malicious/buggy circuit, guest source, compiler, linker or toolchain;
- TEE host/firmware/attestation/monitor failure;
- network partitions, delayed messages and missing Holochain dependencies.

For each profile classify every adversary as prevented, tolerated within a threshold, detected, causing safe abort, or outside the guarantee. A protocol that only proves passive privacy must not be described as Byzantine-confidential.

## 8. Non-compensatory acceptance gates

1. **Transition correctness:** zero invalid transitions accepted in frozen finite fixtures and adversarial schedules.
2. **FAS safety:** zero conflicting quorum certificates for the same shard/epoch/slot under the declared f-fault model.
3. **Witness confidentiality:** measure exactly which parties receive plaintext, shares, decryption keys, transcripts and proof witnesses.
4. **Disclosure correctness:** zero unauthorized public fields or recipient/policy/epoch mismatches.
5. **Active attack controls:** altered witness, malformed MPC message, bad share, inconsistent prover input, selective abort, invalid proof, wrong program digest and replay all reject or trigger documented safe abort.
6. **MPC corruption threshold:** test at and beyond the chosen threshold, including collusion by shared control domain.
7. **ZK correctness/toolchain:** pin the source, compiler, linker, target ISA, guest binary, circuit/program digest, verifier and build recipe; reproduce artifacts and compare native reference, guest and independent verification against frozen negative controls.
8. **TEE/attestation:** stale measurement, rollback, revoked signer, wrong platform identity, invalid quote and disabled protection must not authorize trusted execution.
9. **Availability:** measure abort/retry/recovery/rekey behavior and ensure no partial output is silently finalized.
10. **Privacy leakage:** report access patterns, packet sizes, timing, number of candidates, proof metadata, and public output leakage separately from the hidden witness.
11. **Query-composition leakage:** replay repeated scan/reveal attempts (including hit/miss alternation, boundary probing, binary-search and triangulation traces). Every action must consume the committed per-epoch query budget or be rejected; budget reset/replenishment must require a separately authorized epoch/ruleset transition. Report residual position uncertainty / information gained by each recipient across the full transcript, not merely whether each individual response omitted a field.
12. **Independent verification:** a verifier that did not author the transition must validate the commitment/proof/certificate chain.
13. **Claim discipline:** state exactly which implementation and adversary threshold was tested; no universal confidentiality or production anti-cheat claim.

## 9. Performance and cost measurements

For identical frozen traces, report separately:
- p50/p95/p99 transition-to-finality latency;
- proof generation, proof verification, MPC online-round and preprocessing costs;
- bytes per transition and per participant;
- proof and transcript size;
- CPU time, peak RAM, enclave/VM memory and storage;
- throughput by committee size (4/7/10/13) and fault budget;
- sensitivity to RTT, loss, reordering, partitions and selective abort;
- state recovery, data availability and proof regeneration latency;
- cost per 1,000 certified actions and per player-hour;
- results by event class (routine movement, reveal/capture, objective, inventory/economic settlement).
- information gained over sequences of authorized queries, remaining query budget, rate/cooldown behavior and whether stale/replayed prior roots can restore consumed query budget.

Do not impose a universal target such as "every proof under 50 ms" before measuring an actual game workload. Keep rendering and presentation prediction independent of confidential proof finality. A successful first result may show that MPC/ZK is practical for low-frequency high-value actions but not every simulation tick.

## 10. Implementation sequence

- **C0 — Data-flow inventory:** identify which parties currently receive each plaintext state component and why.
- **C1 — Frozen reference fixture:** state/action function, commitments, exact expected views, and adversary schedules.
- **C2 — Known-leakage baseline:** current FAS-005 projection; record validators' full-state exposure.
- **C3 — MPC pilot:** implement or independently adapt an actively secure construction for the one-action fixture; do not port GPL code without review.
- **C4 — ZK pilot:** prove the same transition over committed state; use a small integer/fixed-point relation; pin the exact toolchain.
- **C5 — TEE comparison:** measure a narrowly scoped protected-state design with its attestation and hardware assumptions.
- **C6 — Endpoint comparison:** evaluate Tirith-style protected VM separately from validator confidentiality.
- **C7 — Independent review:** inspect circuits/protocol, cryptographic assumptions, compiler/toolchain, leakage, aborts, state reconstruction and measured side channels.

Holochain remains asynchronous: publish FAS-certified receipt and provenance references after the state transition. It is not in the per-action MPC/ZK critical path.

## 11. Prototype status

A dependency-free Rust model has been authored in [`confidentiality-model/`](confidentiality-model/).
It compares declared plaintext, abstract secret-share, commitment, declared-ZK
proof, ciphertext, public-projection and attestation knowledge assignments. It
computes direct plaintext exposure and inclusion-minimal validator-identity
and declared control-domain compromise sets under the fixture's share
reconstruction threshold. It demonstrates that a 2-of-4 share threshold is
only a two-validator threshold when the validator control domains are actually
independent; a single declared operator controlling two share-holding validators
can reconstruct the secret alone. A shared build/release control domain that
can alter all validator binaries is also modeled as a one-domain reconstruction
cut, even when the operators are otherwise distinct.

The 4-validator fixture demonstrates the intended distinction between plaintext
replication (one validator compromise exposes the witness), a declared 2-of-4
share profile (one share is insufficient; any two colluding validator shares
reconstruct), declared-ZK proof artifacts (validators do not receive the witness
under the profile's stated zero-knowledge assumption), and a TEE profile (the
enclave remains the plaintext trust boundary). The player retains their own
plaintext in the MPC fixture.

The model's **21 tests passed** with strict Clippy and formatting in
[standalone-model CI run #49755508522](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49755508522).
These are architecture-model outputs, not cryptographic security results. The
model does not verify that an MPC protocol is actively secure, a ZK proof is
sound/zero-knowledge, a commitment is hiding/binding, ciphertext is secure, or
TEE hardware is trustworthy.

## 12. Shared transition oracle

The standalone [`transition-model/`](transition-model/) crate now provides an
integer-only reference relation for the first hidden-state experiment: one
shard, two players, one hidden entity, a bounded-radius scan/reveal action, and
scanner/owner/spectator views.

It validates match/shard/epoch/slot and prior-root binding, ruleset/execution/
policy digests, scanner authorization, intent sequence, coordinate bounds,
radius bounds and checked integer distance. The public spectator event is
identical on scan hit and miss and does not reveal coordinates or a hit bit.
The reference profile has one visibility-query unit per **visibility-budget epoch**, distinct from the FAS authority epoch. Every scan consumes one unit on hit or miss. The remaining count and budget epoch are committed in the next-state encoding. An FAS authority handover must preserve both; changing the validator committee or authority epoch alone cannot replenish the query budget. A future reset must be an explicit visibility-policy transition authorized under the policy/epoch chain, not a mutable or implicit reset.

The scanner receives coordinates only on a successful reveal; the owner retains its own coordinate view. This is a bounded query-composition control, not differential privacy. The fixture does not implement a budget-reset authorization action and does not establish the absence of other game-mechanic, timing or traffic side channels.

The model has 29 authored tests. It is a deterministic reference oracle, not an
MPC/ZK/TEE implementation. Its prior root and typed `IntentCommitment` are
opaque fixture values; the model equality-checks the prior root and carries
the intent commitment into the public statement without verifying its hash or
signature. The wrapper is deliberately distinct from `StateRoot`, but it does
not itself provide hiding. A production commitment must hide low-entropy
intent fields (such as coordinates and radius); a public unsalted hash is
dictionary-guessable. `ScanIntent::canonical_bytes()` and
`NextState::canonical_bytes()` use explicit domain/version tags and stable
little-endian field encodings, but are not cryptographic commitments. The next
state includes the separate visibility-budget epoch and remaining count. A
candidate must implement a hiding/binding intent commitment, prove the same
integer transition, preserve the budget across authority handover, and bind
prior and resulting state commitments in its separately specified statement.

The original five crate suites passed 69/69 in [run #49755508522](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49755508522). The 29-test transition oracle then passed formatting, strict Clippy and tests in [run #49759978189](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49759978189). The ten-test query-leakage model passed formatting, strict Clippy and tests in [run #49761656005](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49761656005). All seven standalone research suites now pass **108/108 tests**.

## 13. Cumulative query-leakage measurement

The standalone [`query-leakage-model/`](query-leakage-model/) crate complements
the transition oracle by measuring the posterior candidate set after a full
hit/miss transcript. Its frozen 9×9-grid trace narrows 81 possible positions
to 49, 19, 7, then 3 candidates after four circular queries. Under a uniform
prior, this is `log2(27) ≈ 4.755` bits of information gain. The trace spans two
visibility-budget epochs, demonstrating that a later policy reset does not
erase information already learned by a recipient.

The model assumes a finite uniform prior, exact observations and that the
observer knows their own query origin/radius. It is not a real game prior,
differential privacy proof, attacker-optimal strategy search or side-channel
benchmark. Its ten tests include invalid-radius handling, inconsistent
transcripts, policy-budget reset authorization and authority-handover
persistence. Use the posterior counts as exact known-answer fixtures, then
extend with non-uniform priors, adaptive query search, moving targets, noisy
observations, recipient-specific roles and traffic/timing leakage.

The seven research crates contain **108 authored tests**, and all 108
passed formatting, strict Clippy and unit tests in exact-head standalone CI
run [#49761656005](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49761656005).
The separate main workspace matrix in that run was fully green on Ubuntu;
Windows and macOS legs were cancelled before completion and are not counted as
passes. The optional airborne-energy oracle was skipped by its path guard.

## 14. Behavioural evidence, calibration and privacy

Behavioural analysis is a **complementary evidence stream**, not a substitute
for FAS transition certification. A player can produce a suspicious-looking
but legal action; conversely, a protocol-invalid transition can be rejected
without inferring intent. Model output may prioritize review but must not
certify/reject a state transition, alter competitive state, or independently
issue an irreversible sanction.

Industry comparisons have two distinct dimensions:

- The empirical [ISCC 2025 anti-cheat privacy study](https://doi.org/10.1109/ISCC65549.2025.11325807) instrumented specific BattlEye, FACEIT and Vanguard builds on Windows 10 Pro 22H2. It observed different startup/driver lifetimes and system-file, registry, process/memory, user-directory and network interactions. Its scope is a small observational sample with reported Vanguard capture limitations, not a comprehensive audit of current product versions or detection efficacy.
- The October 2026 [Continuous Cheat Detection with Calibrated Decision Models](https://doi.org/10.5281/zenodo.23138396) is a position paper proposing per-window behavioural scores, game-specific calibration, session-level evidence accumulation, soft actions and human escalation. It is not implemented or evaluated; treat it as a design hypothesis.

The standalone [`behaviour-evidence-model/`](behaviour-evidence-model/)
crate now provides deterministic cohort metrics (Brier score, ten-bin ECE,
precision, recall, false-positive rate, confusion counts and separate group
reports) plus a digest/freshness-bound decision policy. Its synthetic cohort
tests cover subgroup false-positive disparity and low-base-rate precision as
well as known-answer Brier/ECE values. Missing telemetry, OOD output,
stale/malformed windows, changed ruleset/schema/model/calibration digests and
low-confidence outputs become `NotAssessable`. Its enum deliberately has no
ban, kick, FAS-finality or game-state mutation variant: outputs are only
`NoEscalation`, `SoftReview`, `HumanReview` and `NotAssessable`.

This is a policy/calibration oracle, **not a classifier**. Its fifteen authored
tests use synthetic known-answer cohorts; they are not live-match performance
or anti-cheat accuracy. Exact-head CI has not yet qualified this eighth crate.

The separate [FAS-BEHAV-01 issue #8095](https://github.com/Luminous-Dynamics/symtropy/issues/8095)
defines the real benchmark. Compare a preregistered conventional calibrated
classifier with learned/sequence candidates on identical player/session/version
splits. Report per-family precision/recall with confidence intervals, Brier,
ECE, calibration drift, realistic-base-rate precision, false positives per
match and player-hour, OOD abstention, accessibility/device subgroup errors,
appeal overturn rate and full telemetry exposure/retention/egress cost.
A proposed target is an upper 95% confidence bound below one false-positive
match per 100,000 legitimate matches, but this is a target, not a measured
result; the sample must be representative and independent.

FAS's default design objective is no mandatory kernel driver, no broad user
directory or unrelated-process scan, no raw user-file/screen-capture upload,
and server-observed game events with minimal purpose-limited features. Any
optional attestation or endpoint-isolation profile has a separate trust,
privacy and false-rejection budget. Maintain an exposure ledger for every
feature. No weighted score may trade an excessive false-positive rate,
accessibility disparity, unappealable sanction or privacy-boundary violation
for a higher aggregate detection score.

## 15. Claim ceiling

A successful fixture establishes only the property tested for its exact program, protocol, adversary threshold, compiler, platform, inputs and output leakage function. It does not establish production anti-cheat, universal confidentiality, fairness, no side channels, physical truth, independent operator ownership, safe governance or production performance.

No SOTA advantage may be claimed until an independent matched benchmark is executed.
