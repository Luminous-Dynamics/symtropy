# Symtropy Fair-Play Assurance (SFPA)

**Programme:** Decentralized competitive integrity  
**Status:** Research/design draft — no production implementation or benchmark claims yet  
**Branch:** `research/sfpa-decentralized-assurance-v0`  
**Primary constraint:** Symtropy is a decentralized server/simulation infrastructure. This programme must not quietly turn it into a conventional centralized authoritative-server product.

## Thesis

Build **Federated Authoritative Simulation (FAS)**: a peer-to-peer, multi-operator game-state service in which simulation authority is distributed across independently operated validator committees, clients remain untrusted input/rendering endpoints, and competitive outcomes become final only when supported by verifiable authority evidence.

The aim is not to make a compromised PC impossible. The aim is to constrain what a compromised client can cause the network to accept; prevent any single peer or operator from unilaterally rewriting competitive state; reduce unauthorized information disclosure; and make contested outcomes independently reproducible.

## Foundational principles

1. **No unilateral authority.** A proposer may suggest an ordered transition. A leader, player, host, AI model, or operator cannot finalize it alone.
2. **Decentralized authority is not client trust.** Computation and operations may be distributed while player-originated inputs remain untrusted.
3. **Separate proposal, execution, verification, and finality.** The same node should not be able to author a claim and self-certify it.
4. **Finality is explicit.** Predicted and speculative state is not a ranked result, transferable asset, or irreversible reward.
5. **Evidence qualifies; claims do not self-qualify.** Every certificate binds a ruleset, state transition, execution profile, validator set, and prior state root.
6. **Privacy is an integrity property.** A node must not disclose hidden game state to a client that is not authorized to observe it.
7. **Abstention is a valid outcome.** If quorum, evidence independence, or model adequacy is insufficient, do not manufacture certainty.
8. **No model-only permanent bans.** Behavioural systems can prioritize review and corroborate evidence; they cannot be the sole basis for irreversible punishment.
9. **No global consensus on every keystroke.** Use local prediction and bounded speculative execution, with quorum certification for the state transitions and outcomes that need it.
10. **Security claims are scoped.** Same-machine replay, cross-platform deterministic execution, authenticated evidence, and Byzantine safety are different properties and require separate proofs.

## Why this belongs in Symtropy

The current repository already contains relevant pieces:

- `symtropy-physics` exposes deterministic record/replay primitives and bitwise snapshots.
- `symtropy-net` has a lockstep session, ordered command handling, peer membership, state divergence checks, and leader-based resynchronization.
- `symtropy-net-core` contains peer and spatial-authority abstractions.
- `symtropy-game-state` provides deterministic identifiers, fixed simulation time, causal event envelopes, and a SHA-256 hash-linked event chain.
- `symtropy-lightyear` and `symtropy-multiplayer-demo` provide an integration surface to investigate; current source inspection shows the Iroh transport is a stub and the demo input path does not enforce per-player ownership. See [ARCHITECTURE.md](ARCHITECTURE.md#14-current-repository-integration-constraints).
- `research/civdyn-observation-integrity` already implements provenance-aware evidence admission, dependency checks, and abstaining dispositions that can inform anti-cheat evidence handling.

These are foundations, not proof of an adversarially secure decentralized anti-cheat. The research documents describe the proposed architecture, current integration gaps, committee selection, Holochain boundary, information-flow controls, control-domain independence, and consensus-family evaluation.

- [ARCHITECTURE.md](ARCHITECTURE.md) — architecture and repository integration constraints.
- [COMMITTEE_SELECTION.md](COMMITTEE_SELECTION.md) — committee capture-risk calculations.
- [HOLOCHAIN_FIT.md](HOLOCHAIN_FIT.md) — Holochain scope and maturity.
- [INFORMATION_FLOW_ASSURANCE.md](INFORMATION_FLOW_ASSURANCE.md) — visibility-bounded disclosure and confidentiality limits.
- [DECENTRALIZATION_ASSURANCE.md](DECENTRALIZATION_ASSURANCE.md) — operator/control-domain independence.
- [CONSENSUS_SELECTION.md](CONSENSUS_SELECTION.md) — established BFT family evaluation.
- [CERTIFICATE_FORMAT.md](CERTIFICATE_FORMAT.md) — FAS-002 deterministic 17-field transition envelope, domain-separated digest, membership manifest and q-of-n COSE/Ed25519 certificate profile.
- [CRYPTO_LIBRARY_REVIEW.md](CRYPTO_LIBRARY_REVIEW.md) — conditional Ed25519-Dalek/SHA-2 recommendation, curve25519-dalek advisory, lockfile/backend requirements and isolated crypto qualification gates.
- [crypto-profile/](crypto-profile/) — isolated Ed25519/COSE Sig_structure implementation and strict FAS quorum verification (**23 tests authored; CI pending**).
- [CONFIDENTIAL_TRANSITION_ASSURANCE.md](CONFIDENTIAL_TRANSITION_ASSURANCE.md) — separate research on proving hidden-state transitions without plaintext-wide validators; profiles for compartmentalization, MPC, ZK, TEE and protected VMs.
- [ANTI_CHEAT_PARADIGMS.md](ANTI_CHEAT_PARADIGMS.md) — prevention-first anti-cheat paradigms, cumulative information leakage, independent verification, calibrated behavioural evidence, industry comparisons and matched benchmark targets.
- [INDUSTRY_COMPARISON.md](INDUSTRY_COMPARISON.md) — public threat-boundary comparison of Vanguard, VAC, FACEIT, EAC and Tirith, with matched endpoint/protocol/adjudication benchmarks.
- [FINALITY_LEDGER_DESIGN.md](FINALITY_LEDGER_DESIGN.md) — stateful checkpoint continuity, equivocation freeze, typed indeterminate outcomes and explicit authority handover.

**FAS-002 / issue #8091** tracks the byte-exact transition and certificate contract. The protocol profile is a specification only; cryptographic implementation and language-neutral vectors remain unqualified.

**FAS-CRYPTO-01 / issue #8093** tracks dependency, signing API, lockfile, backend and key-custody qualification. An isolated RustCrypto profile now exists outside the production workspace; its direct dependencies are pinned, while its generated lockfile is currently a CI artifact pending review and commit.

**FAS-VERIFY-01 / issue #8098** tracks the independent `ring` verifier, cross-library test vectors, full COSE parser qualification and membership trust-chain verification.

## Proposed logical architecture

### 1. Player endpoints

Clients submit authenticated **intent**, not authoritative state. Session signatures prove which key submitted a message and protect against replay; they do not prove that a human generated the input or that the client is uncompromised.

Clients may predict presentation locally. Their predicted state never becomes competitive finality without the relevant distributed certificate.

### 2. Authority shards

The simulation is partitioned into bounded authority domains (for example, spatial regions, match instances, or logical subsystems). Each domain is served by a committee of independently operated validators.

A committee has:
- a versioned membership snapshot;
- an unpredictable, auditable assignment process;
- an explicit Byzantine fault assumption;
- a deterministic execution profile;
- a monotonically increasing authority epoch;
- a quorum rule;
- an authenticated handover protocol.

A rotating proposer is a liveness optimization, not a root of trust. Validators independently validate inputs and execute the same transition rules before voting.

### 3. Cross-shard verification

Interactions crossing shard boundaries require evidence from every affected authority domain, or a separately specified atomic handoff/escrow protocol. A shard cannot unilaterally spend, transfer, damage, or otherwise mutate state owned by another shard.

### 4. Evidence and replay

Each committed batch binds:
- game/session and ruleset digest;
- shard identifier and authority epoch;
- tick interval and canonical input-batch digest;
- prior and resulting state roots;
- deterministic execution profile and version;
- validator-set digest;
- quorum certificate and signer identities;
- relevant evidence/provenance references.

Hash chains and Merkle trees make changes detectable; signatures and quorum certificates establish origin and authority. A hash alone does not prove who created an event or that a committee accepted it.

### 5. Control, data, and settlement planes

- **Control plane:** membership, validator eligibility, committee assignment, game rules, policy versions, key rotation, disputes, and appeals. Mycelix is the natural authority/provenance/governance integration point.
- **Data plane:** low-latency peer-to-peer input delivery, replicated execution, shard-local state exchange, and prediction.
- **Settlement plane:** quorum-certified checkpoints, cross-shard transfers, rankings, rewards, inventory/economy changes, and durable audit commitments.

Do not put every movement input on a global ledger. Do not allow control-plane governance to rewrite a match retroactively without an explicit, auditable process.

## First research hypotheses

- **H1 — No unilateral cheating authority:** a malicious player or single malicious validator cannot cause a conflicting competitive state transition to finalize under the stated committee assumptions.
- **H2 — Bounded client compromise:** completely compromising a client does not grant that client authority to mutate protected game state beyond its authorized intent budget.
- **H3 — Distributed operator integrity:** a malicious proposer cannot commit an invalid transition without the required quorum; a minority network partition cannot create finality.
- **H4 — Information minimization:** protocol-level delivery excludes state a client is not authorized to observe, subject to explicitly measured side-channel limitations.
- **H5 — Reproducible adjudication:** an independent verifier can validate a committed batch's signatures, membership, state roots, and execution profile without trusting the original proposer.
- **H6 — Privacy-respecting detection:** optional platform attestations and calibrated behavioural evidence improve detection without becoming unconditional access or guilt signals.

## Work phases

1. **FAS-001 — Authority and threat-model contract.** Define what "decentralized server" means operationally, committee assumptions, shard boundaries, trust roots, and non-goals.
2. **FAS-002 — Certificate and event format.** Specify canonical transition digests, validator identities, quorum certificates, authority epochs, and replay protection.
3. **FAS-003 — Adversarial committee simulator.** Test malicious proposer, equivocation, Byzantine votes, partitions, churn, leader rotation, and shard handover.
4. **FAS-004 — Client intent and game-rule invariants.** Separate player input vocabulary from direct state mutation; test the invariant boundary.
5. **FAS-005 — Information-flow and visibility controls.** See [INFORMATION_FLOW_ASSURANCE.md](INFORMATION_FLOW_ASSURANCE.md); build a deterministic recipient projection, disclosure receipts, negative fixtures, and leakage measurement.
6. **FAS-006 — Evidence and behavioural assurance.** Reuse observation-integrity principles; calibrate per attack family, preserve uncertainty, and require independent corroboration.
  
**Independent confidentiality follow-on — [FAS-CONF-01 / issue #8079](https://github.com/Luminous-Dynamics/symtropy/issues/8079).** FAS-005 prevents accidental disclosure through recipient projections, but cannot stop a Byzantine validator from leaking plaintext hidden state it already receives. FAS-CONF-01 separately evaluates recipient-partitioned state, MPC, zero-knowledge transition proofs, SGX/TEE and protected-VM approaches against that stronger threat. It is not a renumbering of the existing FAS-006–008 phases, and no candidate is selected or benchmarked yet.
7. **FAS-007 — Platform integrity profiles.** Evaluate optional TPM/Measured Boot/TEE/Protected VM claims as one evidence source, not a prerequisite for all players.
8. **FAS-008 — Independent verification SDK.** Produce small, portable verifier APIs and a public reproducibility suite.

## Executable research artifacts

Eleven standalone Rust research crates are now present; nine are dependency-free and two are separate cryptographic verification profiles:

- [FAS-003 committee model](committee-model/) — 4 validators, 1 modeled Byzantine fault, 3-vote quorum, admitted-intent binding, honest vote locking, Byzantine equivocation, replay/stale-epoch checks and bounded quorum-intersection fixtures (**13 tests**).
- [FAS-005 visibility model](visibility-model/) — public/team/recipient/conditional/secret field rules, default-deny projection, deterministic ordering and independent projection verification (**9 tests**).
- [FAS-DEC-01 control-domain model](control-domain-model/) — operator/key-custody/build relationships, common cloud/provider outage, relay/membership/evidence services, unknown shared-dependency grouping and minimal cut-set enumeration (**15 tests**).
- [FAS-CONF-01 confidentiality exposure model](confidentiality-model/) — declared plaintext/share/proof/commitment/TEE knowledge boundaries, validator and control-domain compromise sets, 2-of-4 reconstruction and common operator/build cuts (**21 unique tests**).
- [FAS-002 certificate-envelope model](certificate-envelope-model/) — strict restricted-deterministic-CBOR 17-field transition-envelope encoder/decoder, frozen synthetic vector and malformed-input/canonicality controls (**11 tests**).
- [FAS-CONF-01 common transition oracle](transition-model/) — integer-only hidden-state scan/reveal relation, prior-state and typed hiding-intent-commitment placeholder, authority/budget-epoch/sequence checks, one query per visibility-budget epoch persisted across authority handovers, distinct scanner/owner/spectator projections, and domain-separated canonical encodings (**29 tests**).
- [FAS-CONF-02 cumulative query-leakage model](query-leakage-model/) — finite-grid posterior filtering, exact triangulation known-answer trace (81 candidates to 3), information-gain metrics, and policy-scoped budgets that survive authority handover (**10 tests**).
- [FAS-BEHAV-01 behavioural evidence model](behaviour-evidence-model/) — deterministic Brier/ECE/precision/recall/FPR metrics, grouped calibration/FPR, rare-base-rate precision controls, digest/freshness-bound output admission, OOD/low-confidence abstention, and a policy with no sanction or game-state mutation outcome (**15 tests authored; CI pending**).
- [FAS-FINALITY-01 checkpoint ledger](finality-ledger-model/) — append-only stream continuity, replay idempotency, conflicting-certificate freeze, indeterminate dependency handling, quorum-bound epoch handover and old-epoch fencing (**25 tests authored; CI pending**).
- [FAS-CRYPTO-01 cryptographic vote profile](crypto-profile/) — domain-separated SHA-256 transition digest, deterministic COSE protected headers, RFC 9052 Sig_structure, strict Ed25519 vote verification and 2f+1 quorum checks (**35 tests authored; exact-head CI pending**).
- [FAS-VERIFY-01 independent verifier](independent-verifier/) — a separately implemented manifest digest and COSE Sig_structure encoder, Ed25519 verification through `ring`, and externally generated 3-of-4 signature vectors (**17 tests authored; CI pending**).

**Verification status:** the first seven crates passed formatting, strict Clippy and **108/108 tests** in [run #49761656005](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49761656005); the cumulative query-leakage fixture reduced 81 candidates to 3 after four queries. The behavioural-evidence model has **15 authored tests**; its earlier run stopped at rustfmt before Clippy/tests, and the exact diffs have since been applied. The primary Ed25519-Dalek crypto profile has **35 authored tests**, including a strict FAS COSE_Sign encoder/decoder and malformed-container negative controls. The independent `ring 0.17.14` verifier has **17 authored tests**; both now consume one shared language-neutral fixture for identical manifest, envelope, digest, protected-header, COSE structure and signature vectors. Both crypto profiles and the behavioural model await exact-head CI. Total authored suite: **200 tests** (108 CI-verified; 92 pending exact-head CI: behavioural 15, primary crypto 35, independent verifier 17, finality ledger 25). Nine crates are dependency-free; the two crypto profiles each generate and audit a separate lockfile in CI. All eleven use `#![forbid(unsafe_code)]`.

These are bounded research models, not production BFT, confidential-computation or anti-cheat implementations. The behavioural-evidence policy model has no training pipeline and cannot issue bans or mutate state. Its calibration tests use synthetic cohorts only; there is no live game data or detection-accuracy result. They do not claim cryptographic signatures, real player authentication, cryptographic MPC/ZK/TEE security, verified real-world operator independence, liveness, committee reconfiguration, cross-shard atomicity or live transport. The certificate model implements canonical bytes only, not SHA-256 or Ed25519. The transition oracle equality-checks an opaque prior root and carries a typed but unverified IntentCommitment; its domain/version-separated canonical bytes are not cryptographic commitments or signatures. Production intent commitments must hide low-entropy scan fields, and the visibility-budget epoch persists across authority handovers. See each crate README for its boundaries.

## Non-goals

- Claiming that any system makes a player device impossible to compromise.
- Requiring a proprietary always-on kernel driver as the baseline.
- Treating peer count, votes, stake, or popularity as truth.
- Assuming P2P transport or a blockchain automatically provides application-level correctness.
- Treating current Symtropy lockstep as Byzantine fault tolerant.
- Using Φ, consciousness metrics, or a general AI confidence score as evidence of cheating.
- Requiring global consensus for every render frame or raw input event.
- Issuing permanent bans based solely on model output or failed optional hardware attestation.

## Initial acceptance gates

No gate is a measured result yet. The proposed benchmarks in [BENCHMARKS.md](BENCHMARKS.md) must be run with frozen fixtures and independent negative controls. A test skipped by CI, a planned test, or a successful compile is not a security pass.

## Research references

- Tošić & Vičič (2021), [A Decentralized Authoritative Multiplayer Architecture for Games on the Edge](https://doi.org/10.31577/cai_2021_3_522).
- Hon et al. (2024), [Challenger: Blockchain-based Massively Multiplayer Online Game Architecture](https://eprint.iacr.org/2024/726).
- [Trustworthy High-Performance Multiplayer Games with Trust-but-Verify Protocol Sensor Validation](https://doi.org/10.3390/s24144737) (2024).
- Unity, [Distributed Authority](https://docs.unity.com/ugs/en-us/manual/mps-sdk/manual/concepts/distributed-authority) — useful comparator; its own documentation describes competitive-game limitations.
- Narayanan et al. (ACM CCS 2026), [You Shall Not Pass into Ring-0!](https://www.microsoft.com/en-us/research/publication/you-shall-not-pass-into-ring-0-a-user-privacy-friendly-anti-cheat-architecture-for-personal-computers/).
- OWASP, [Game Security Framework](https://github.com/OWASP/www-project-gamesec-framework).

## Status discipline

**This branch contains research specifications and bounded Rust models.** Seven models have CI-verified tests; the behavioural-evidence and cryptographic profiles await exact-head CI. No production consensus, production-grade cryptographic certificate, anti-cheat detector, confidential-computation protocol, production network transport, client attestation, or benchmark/SOTA advantage is claimed.
