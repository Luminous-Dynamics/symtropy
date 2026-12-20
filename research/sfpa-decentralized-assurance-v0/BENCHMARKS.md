# SFPA Benchmark and Assurance Plan

**Status:** Proposed acceptance suite. All numeric values below are research targets, not measurements.

## 1. Certificate encoding and cryptographic verification

Use [CERTIFICATE_FORMAT.md](CERTIFICATE_FORMAT.md) and [FAS-002 / issue #8091](https://github.com/Luminous-Dynamics/symtropy/issues/8091). Compare the restricted deterministic-CBOR v1 envelope, domain-separated SHA-256 digests, active membership manifests, Ed25519 candidate signatures and COSE_Sign multi-signer container.

Required checks:
- byte-identical canonical encoding across independent implementations;
- decoder rejection of overlong integers, maps, floats, tags, indefinite-length items, trailing bytes, wrong field lengths and unknown schemas;
- exact validator-set/membership-manifest digest and trust-anchor binding;
- strict signature verification, unique validator IDs/public keys and q=2f+1;
- replay/equivocation fencing, prior-certificate continuity and stale epoch rejection;
- typed indeterminate result for missing manifest/prior-certificate dependencies;
- language-neutral valid/invalid byte vectors and RFC signature known-answer fixtures.

Benchmark encode/decode, canonical re-encode, digest, per-signature and q-of-n verification cost, certificate bytes, manifest lookup and missing-dependency recovery. Keep Holochain EntryHash, FAS state root, certificate digest and validator-set digest as distinct types.

## 2. Anti-cheat paradigm and industry comparison

See [ANTI_CHEAT_PARADIGMS.md](ANTI_CHEAT_PARADIGMS.md) for the full
prevention-first research synthesis and cited industry/research comparisons.

The design shift is from reactive endpoint inspection to a layered assurance
system:
- **Prevent:** never disclose hidden state a client does not need; bind every
  competitive mutation to an authorized, reproducible transition.
- **Constrain:** no single peer/operator can finalize; require independent
  verification and quorum evidence.
- **Limit composition:** account for cumulative information revealed by
  individually valid queries over a match and across authority handovers.
- **Measure control:** model real operator/build/key-custody dependencies,
  not just validator key counts.
- **Calibrate residual signals:** report precision at real base rates, subgroup
  false-positive rates, calibration drift and abstention; behavioural scores
  cannot issue automatic irreversible sanctions.
- **Separate clocks:** local presentation prediction remains speculative;
  ranked damage, captures, rewards and other consequential actions receive
  the appropriate checkpoint finality.

The benchmark compares centralized authoritative servers, decentralized
authority, peer hidden-information protocols, MPC/ZK, protected-VM endpoint
defenses and BFT families only on matched workloads and threat models. It
measures hidden-state exposure, cumulative posterior information, invalid
transition acceptance, conflicting certificates, control-domain cut sets,
false-positive confidence bounds, checkpoint p50/p95/p99 latency, recovery
and cost. A faster system that leaks state or violates safety is not a better
anti-cheat.

## 3. Public industry anti-cheat comparison

Use [INDUSTRY_COMPARISON.md](INDUSTRY_COMPARISON.md) for the publicly
documented boundaries of Riot Vanguard, Valve VAC, FACEIT Anti-Cheat, Easy
Anti-Cheat and Tirith. The document deliberately avoids claims about
proprietary internals or undisclosed detection rates.

Benchmark separate planes:
- endpoint integrity / driver observation;
- measured boot and runtime driver attestation;
- game/session admission and server telemetry;
- game-state transition correctness;
- independent distributed finality;
- hidden-state disclosure and cumulative query leakage;
- evidence reproducibility, abstention, appeal and sanction process.

Run identical game traces and attack scripts through unprotected, user-mode,
kernel-driver, attestation and protected-VM endpoint profiles, then through
centralized-server, current Symtropy, FAS projection, compartmentalized and
MPC/ZK protocol profiles. Report each property's threat model and false
positive/false block bounds. Endpoint attestation does not prove an action was
legitimate; a transition certificate does not prove a human generated an input.

## 4. Comparison baselines

Every evaluation should include, where technically and ethically feasible:

1. **Current Symtropy baseline:** existing lockstep/peer coordination, same-architecture replay assumptions, present state hashes and event-chain behavior.
2. **Single-operator authoritative baseline:** conventional dedicated server that validates game-state transitions.
3. **Client-distributed authority baseline:** a Unity Distributed Authority-style topology where clients own subsets of state.
4. **Decentralized game-state baselines:** IBM CoNEXT 2018's peer consensus on player actions (reported under 150 ms cheat-prevention latency for 32 Internet peers); Tošić–Vičič's VDF/referee-assignment model; and Challenger's distributed narrative-game middleware. Reproduce only with matched workloads and clearly disclosed assumptions.
5. **Client-integrity baseline:** optional measured-boot/TPM or protected-VM configuration, measured independently from game-state authority.
6. **Behavioural-only baseline:** detector without protocol, information-flow or provenance evidence.

Do not compare unlike workloads or present an aggregate score that hides safety failures.

## 5. Security gates (non-compensatory)

| ID | Benchmark | Proposed acceptance target |
|---|---|---|
| FAS-SAFE-01 | Conflicting certificates for same shard/epoch | Zero accepted conflicting certificates in exhaustive/model-checked bounded scenarios under f Byzantine nodes |
| FAS-SAFE-02 | Malicious proposer sends invalid transition | Zero invalid transitions finalized in the defined attack suite |
| FAS-SAFE-03 | Committee size n=3f+1 with f faults | Safety maintained; liveness claims only under stated synchrony and network assumptions |
| FAS-SAFE-04 | Minority partition creates finality | Zero |
| FAS-SAFE-05 | Replay/duplicate/out-of-window intents | 100% rejected in the frozen protocol fixture suite |
| FAS-SAFE-06 | Stale authority epoch or conflicting handover | 100% rejected in the defined handover suite |
| FAS-SAFE-07 | Cross-shard double-spend/double-mutation | Zero accepted duplicate finalizations |
| FAS-SAFE-08 | Hidden state in unauthorized protocol payloads | Zero unauthorized state fields in instrumented disclosure tests |
| FAS-SAFE-09 | Event/certificate tampering | 100% detected in frozen tamper fixtures |
| FAS-SAFE-10 | Missing/invalid quorum evidence | Fail closed; no certified-state promotion |

These targets apply to the specified test space, not to all possible attacks in the real world.

## 6. Distributed-systems benchmarks

Committee assignment must be tested against adversarial population share and correlated ownership, not only uniform random selection. For each committee size, estimate the probability that a randomly selected committee contains more than its tolerated f Byzantine members using the actual candidate pool and sampling policy. Repeat under Sybil identities, operator-level aggregation, geographic/cloud-provider concentration, stake/eligibility weights, and seed manipulation. Randomness without identity and operator diversity is not a Sybil defense.


Test committee sizes 4/7/10/13 and fault budgets 1/2/3/4. Vary:
- honest and Byzantine proposer;
- Byzantine vote withholding, equivocation and invalid votes;
- message delay, loss, duplication, reordering and partitions;
- peer churn and validator recovery;
- correlated operator/cloud/provider ownership;
- committee assignment bias and Sybil concentration;
- authority handover and cross-shard race conditions;
- snapshot corruption, stale roots and partial event availability.

Measure:
- safety violations (must be zero in the claimed model);
- liveness/recovery time;
- p50/p95/p99 certificate latency;
- proposal-to-finality latency;
- messages and bytes per certified transition;
- CPU/memory/network per validator;
- committee concentration and capture probability;
- data loss and replay-recovery cost.

## 7. Gameplay and physics invariants

Create a game-independent conformance suite and then game-specific profiles.

Test invalid transitions involving:
- impossible displacement/velocity/acceleration under the declared movement model;
- collision and collision-boundary inconsistency;
- cooldown/resource/weapon/ammunition constraints;
- health/damage/inventory invariants;
- action rate limits and stale commands;
- NaN/infinity/overflow/denormal and rounding behavior;
- tick rollback and authority-epoch rollback;
- invalid RNG/seed or ruleset-version substitution.

The client may predict these states, but only valid certified transitions affect competitive state.

## 8. Information-flow and causal evidence

Build positive and negative fixtures for:
- visible versus occluded entities;
- authorized versus unauthorized recipients;
- spectator, teammate, replay, admin and tournament roles;
- snapshots, debug streams, caches, logs and replay export;
- visibility transitions at shard boundaries;
- stale or revoked disclosure permissions;
- client actions that appear to exploit information never disclosed through authorized protocol channels.

Target: zero unauthorized game-state fields in protocol-visible data fixtures. Report timing and traffic side channels separately. A player may obtain information outside the protocol; absence of disclosure evidence is not proof that the player lacked knowledge.

## 9. Behavioural detection evaluation

Evaluate independently by attack family rather than one pooled accuracy number:
- aim assistance;
- recoil/compensation automation;
- input macros and timing automation;
- movement automation;
- hidden-information exploitation;
- impossible resource/action sequences;
- external visual or hardware assistance where safe test fixtures can be produced.

Required reporting:
- per-family recall with confidence intervals;
- false-positive rate per match and per player-hour;
- precision at realistic base rates;
- calibration error and reliability curves;
- performance on unseen players, devices, skill levels, game versions and regions;
- time-to-detection and abstention rate;
- subgroup error analysis, including accessibility and alternative input devices;
- robustness to latency, frame-rate, network loss and patch drift.

A long-term research target is an upper 95% confidence bound of less than 1 false positive per 100,000 legitimate matches. Demonstrating zero false positives across 300,000 independent, representative legitimate matches would only support that statistical bound under the sampling assumptions; it would not prove universal absence of false positives.

A held-out attack-family recall target of at least 95% may be explored after the baseline and data validity are established. Never trade severe false positives for recall.

## 10. Performance targets

Do not set one global latency target for all game types. Measure local committee RTT and game tick budget.

Initial objectives:
- client prediction remains independent of finality round trips;
- no irreversible reward is issued before certification;
- validator execution p95 remains within a game-specific simulation budget;
- record per-tick and per-batch CPU/memory/bytes;
- publish p50/p95/p99 finality, not averages alone;
- compare 32/64/128-player sessions and multiple shard layouts;
- measure handover pause, rollback count and recovery latency;
- maintain explicit caps for memory growth and evidence retention.

Provisional research goals (to be calibrated with real engine/game workloads):
- less than 5% p95 server CPU overhead versus the same simulation without assurance, excluding consensus/network cost;
- local-region certificate p95 at or below 150 ms for settlement-class events, with a stretch objective of at or below 100 ms;
- for a 32-peer wide-area comparison, reproduce the IBM CoNEXT workload and report the same end-to-end event semantics, placement, fault assumptions and latency distribution before claiming an improvement over its reported under-150-ms result;
- zero added client round trips for presentation-only prediction;
- no hidden state sent to clients merely to simplify reconciliation.

These are stretch goals and do not imply that each frame of a high-speed shooter can receive globally distributed finality within 150 ms.

## 11. Confidential transition verification

Use [CONFIDENTIAL_TRANSITION_ASSURANCE.md](CONFIDENTIAL_TRANSITION_ASSURANCE.md) and [FAS-CONF-01 / issue #8079](https://github.com/Luminous-Dynamics/symtropy/issues/8079). This profile is distinct from FAS-005 recipient projection: the goal is to reduce which validators learn plaintext hidden state.

Reuse the same frozen hidden-entity/two-recipient/reveal-action fixture across:
- plaintext replication plus FAS-005 projection (known-leakage baseline);
- recipient-partitioned / compartmentalized state;
- MPC or secret-shared transitions;
- zero-knowledge proofs over committed state;
- TEE/SGX-protected state;
- protected-VM endpoint isolation as a separate boundary comparator.

Required checks:
- exact role-by-role accounting of plaintext, shares, keys, commitments, proofs, transcripts and public disclosures;
- active malicious behavior, not only passive/honest-but-curious protocol observation;
- corruption threshold aligned and compared against the declared FAS fault budget;
- malformed/altered witness, bad share, wrong intent, invalid proof, wrong program digest, stale epoch and replay negative controls;
- selective abort, withholding, collusion and partition behavior;
- compiler/toolchain reproducibility and wrong-program differential tests for zkVM candidates;
- attestation, rollback, stale quote and platform-root failures for TEE/pVM candidates;
- metadata/access-pattern/timing/traffic leakage measured separately from private witness exposure.

Measure p50/p95/p99 MPC round and proof generation/verification time separately from FAS certificate finality; bytes per transition, proof/transcript size, CPU, memory, recovery/abort rate, cost per 1,000 certified actions and cost per player-hour.

Do not treat a ZK proof or MPC result as a quorum certificate. Do not treat Holochain DHT validation as confidential computation. No profile may claim Byzantine confidentiality without an explicit corruption threshold and active-adversary evaluation.

## 12. Client integrity and privacy

Compare baseline, TPM/Measured Boot, IOMMU/VBS, and Protected VM profiles where supported.

Measure:
- detection coverage against defined tamper classes;
- false rejection of legitimate configurations;
- FPS average, 1% low and frame-time distribution;
- input latency p50/p95/p99;
- startup and attestation latency;
- crash/compatibility rates;
- privilege required and data collected;
- Linux/Windows support and accessibility impacts.

Hardware attestation is a trust signal with a bounded scope, not proof that gameplay is honest. Missing attestation must not automatically imply cheating.

## 13. Evidence quality and adjudication

Require:
- source, gateway and trust-root provenance;
- independence/dependency analysis (do not count correlated copies as independent witnesses);
- exact ruleset and policy version;
- signed event and quorum receipts;
- immutable negative controls and known-good fixtures;
- reproducible replay or explicit reason replay is unavailable;
- calibrated confidence and abstention;
- human appeal path and reversal tracking.

Track erroneous sanctions as a first-class failure. Measure appeal overturn rate, time to resolution, evidence completeness and reproducibility.

## 14. Release gates

- **R0 — Specification:** threat model and protocol invariants reviewed.
- **R1 — Model:** bounded model checking / property tests for quorum safety, handover, epochs and partitions.
- **R2 — Local harness:** deterministic committee simulator with negative controls.
- **R3 — Multi-process harness:** authenticated messages, independent nodes and fault injection.
- **R4 — Real transport:** measured peer-to-peer network behavior and independent operators.
- **R5 — Game integration:** dedicated test game with authoritative input vocabulary and disclosure policy.
- **R6 — External evaluation:** independent reproduction, adversarial review and published limitations.

No skipped, queued or unrun check counts as pass. A CI green check alone is not security qualification.


## 15. Holochain integration profile

Use the dedicated [HOLOCHAIN_FIT.md](HOLOCHAIN_FIT.md) plan. The DHT profile is asynchronous evidence replication, not game-tick finality. Test real multi-agent validation, certificate authenticity, stale epoch rejection, convergence after partition, data availability, zome validation cost, privacy and appeal provenance. A mock DHT or compiled zome does not qualify as multi-agent evidence.


## 16. Executable model status

Ten standalone research harnesses are present:
[`committee-model/`](committee-model/),
[`visibility-model/`](visibility-model/),
[`control-domain-model/`](control-domain-model/),
[`confidentiality-model/`](confidentiality-model/),
[`certificate-envelope-model/`](certificate-envelope-model/),
[`transition-model/`](transition-model/),
[`query-leakage-model/`](query-leakage-model/),
[`behaviour-evidence-model/`](behaviour-evidence-model/),
[`crypto-profile/`](crypto-profile/) and
[`independent-verifier/`](independent-verifier/).

The first seven dependency-free crates passed formatting, strict Clippy and
**108/108 tests** in [CI run #49761656005](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49761656005).
The behavioural-evidence model has 15 authored tests; its previous exact-head
run stopped at rustfmt and the reported diffs have since been applied. The
primary Ed25519-Dalek crypto profile has 37 authored tests. The independent
`ring 0.17.14` verifier has 16 tests, including externally generated
signatures and exact manifest/digest/COSE Sig_structure vectors. Neither crypto
profile nor the behavioural model has a successful exact-head CI result yet.

Both crypto implementations now consume the same language-neutral fixture for the envelope, manifest, transition digest, protected COSE headers, Sig_structure and four Ed25519 signatures. The primary COSE_Sign encoder sorts signers by validator ID and the decoder rejects reordered/noncanonical signer arrays by full-object re-encoding. This guards against each verifier accidentally testing a different message and removes signer-order malleability from the FAS container profile.

Total authored suite: **177 tests** (108 verified; 67 pending exact-head CI).
The CI job generates separate lockfiles for both crypto profiles, checks their
resolved versions, runs RustSec audits, and uploads the lockfiles for review.
No generated lockfile is yet approved for production. Queued, skipped,
cancelled or unrun tests do not count as passes.


## 17. Economic efficiency and decentralization cost

Compare the same workload against the single-operator and client-distributed baselines. Security that is technically sound but economically impossible to operate is not a deployable result.

Measure:
- total infrastructure cost per concurrent-player-hour and per certified match-hour;
- CPU time, memory, storage and network bytes per validator and per certified transition;
- relay, bootstrap, discovery and evidence-retention costs;
- operator compensation/incentive cost and concentration;
- cost of independent geographic/provider diversity;
- cost and recovery time of key rotation, failover and evidence replication;
- cost under 32/64/128-player sessions and multiple committee sizes;
- percentage of total cost controlled by the largest operator/provider and by the top three.

Report the Pareto frontier across safety, latency, availability, privacy, and cost. A weighted aggregate must not let low cost compensate for conflicting finality, a hidden-state disclosure, or a violated fault assumption.

Do not set a universal dollar target before a reproducible workload and real infrastructure prices exist. The first objective is transparent, reproducible cost per player-hour with a matched conventional baseline. Later targets should be grounded in actual deployment evidence.

## 18. Control-domain resilience

Use [DECENTRALIZATION_ASSURANCE.md](DECENTRALIZATION_ASSURANCE.md) as part of the benchmark suite. In addition to raw validator count, report:
- effective independent control-domain count;
- minimum control-domain cut set that halts quorum;
- minimum cut set that can exceed the modeled Byzantine budget;
- committee capture probability grouped by operator and shared dependency;
- availability after one or more cloud, relay, identity, randomness, build, key-custody or storage domains are removed;
- unknown ownership/dependency relationships and the conservative treatment applied.

A deployment does not pass a decentralization claim merely because validators run in separate containers or have separate public keys.
