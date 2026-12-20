# SFPA Holochain Integration Decision

**Decision:** Adopt Holochain as an optional, asynchronous identity / membership / provenance / evidence-distribution plane. Do **not** use Holochain's DHT as the real-time simulation transport or as the protocol that supplies Byzantine quorum finality for competitive game-state transitions.

**Status:** Architecture decision proposal. Integration not implemented or runtime-validated.

## 1. Why use Holochain?

Holochain is architecturally complementary to Symtropy's intended decentralized-server design:

- Each agent owns a signed source chain.
- Public application data is published to a distributed hash table.
- DHT authorities validate operations against deterministic application validation rules before storing them.
- Data can be retrieved by content-derived address.
- Source-chain continuity and peer validation provide tamper-evident accountability.
- Holochain applications can define membership admission via membrane proofs and consent/capability rules.

See the official [Holochain architecture overview](https://www.holochain.org/how-does-it-work/), [DHT documentation](https://developer.holochain.org/concepts/4_dht/), and [validation guide](https://developer.holochain.org/build/validation/).

These properties make Holochain useful for durable agent-authored records, membership, attestations, rule/policy metadata, audit references, and later verification.

## 2. Why not use it as game-state consensus?

Holochain explicitly does not attempt to maintain a globally agreed single state in the way a blockchain does. Its model is local source-chain state, application validation, and DHT witnessing. The DHT can operate in partitioned networks and later heal. Validation can be indeterminate while dependencies are unavailable, and validations must be deterministic regardless of who performs them and when.

This is valuable for local-first applications, but is not a substitute for the SFPA/FAS properties required by competitive game outcomes:

- one canonical ordered sequence of accepted simulation batches per shard/epoch;
- an explicit Byzantine fault threshold;
- quorum certificates over the exact prior root, input batch and result root;
- safe rejection of equivocation and conflicting finality;
- epoch-fenced authority handover;
- cross-shard atomicity or explicit prepare/commit/abort rules;
- latency bounded tightly enough for the game's specific settlement tier.

Holochain countersigning supports agreement between participating agents on a shared entry. It should not be mistaken for a general-purpose network-wide BFT state machine or a proof of deterministic game simulation.

**Rule:** FAS produces competitive finality. Holochain can witness and distribute the resulting evidence; it does not create that finality.

## 2.1 Two independent validation domains

Keep these two validation domains separate in protocol types, telemetry and security claims:

| Domain | What it validates | What its acceptance does not establish |
|---|---|---|
| **FAS transition certification** | A configured FAS validator committee signed the exact domain-separated transition tuple and met its epoch's quorum/fault rule. | That the committee is independent in beneficial control, that the execution code is bug-free, or that the input originated from a human. Those require separate controls and evidence. |
| **Holochain DHT integrity validation** | The published entry/action conforms to the DNA's deterministic rules; required DHT dependencies, signatures, schemas and policy references validate. | That a gameplay transition actually happened, that it is physically true, or that Holochain has re-executed and independently endorsed the game simulation. |

The Holochain source-chain action signature proves that the publishing agent authored that Holochain action under its key. It is not a FAS validator vote. Holochain DHT validation authorities are not FAS committee members by virtue of storing or validating a receipt, and their keys must never be added to the FAS quorum count. Conversely, a FAS certificate does not prove that its copy has propagated to every Holochain peer.

Some operators may run both roles, but the control-domain map must record that overlap. Independence claims must not double-count one operator, key custodian, cloud account, build pipeline or governance authority as two independent witnesses merely because it runs both a FAS validator and a Holochain conductor.

A valid Holochain record is therefore a **validated provenance envelope around a separately verifiable FAS certificate**. It is not another layer of gameplay finality and must not silently promote speculative or uncertified state.

## 3. Recommended responsibility split

| Component | Responsibility | Must not be trusted to do |
|---|---|---|
| Symtropy simulation | Game rules, deterministic execution profile, valid state transitions, state roots | Prove its own deployment/operator is honest |
| FAS committee protocol | Ordered batches, independent execution, quorum finality, epoch fencing | Claim a larger Byzantine tolerance than proved |
| Iroh / real QUIC transport | Low-latency peer messaging and connectivity | Establish application authority or game-state validity |
| Holochain | Agent source chains, DHT validation, credentials/membership references, evidence indexes, policy/provenance records | Supply global ordering, per-tick real-time transport, or BFT match finality |
| Mycelix | DIDs/credentials, membership policy, governance, dispute/appeal policy, accountable authority | Turn popularity or scalar reputation into truth |
| Symthaea | Discover suspicious patterns, propose hypotheses, support investigations | Self-authorize a sanction or certify a game transition |

The current Symtropy Iroh transport remains an in-memory stub according to `symtropy-net`'s own README and source. Holochain does not replace that transport work. See [FAS-004 issue #8037](https://github.com/Luminous-Dynamics/symtropy/issues/8037).

## 4. Holochain data model for competitive assurance

Keep Holochain records compact and asynchronous. Publish checkpoint evidence, not every frame or mouse movement.

### A. Agent and validator credential references
- Holochain AgentPubKey and associated Mycelix DID / verifiable credential reference.
- Role: player, validator, operator, observer, tournament organizer.
- Scope, issuer, expiry, revocation reference and policy version.
- Membership proof and admission decision evidence.
- No claim that an agent key means one unique human or one independent operator.

### B. Ruleset and policy manifests
- Ruleset / simulation-profile digest.
- Canonical schema and execution-profile identifiers.
- Match policy, ranked/casual tier and enforcement-policy digest.
- Validator-set snapshot reference and activation epoch.
- Governance approval or policy provenance.

### C. Match checkpoint receipts
At a configurable checkpoint or match settlement boundary, publish:
- match and shard identifiers;
- authority epoch and tick interval;
- prior and resulting state-root digests;
- canonical input-batch digest;
- ruleset and execution-profile digests;
- validator-set digest;
- FAS quorum-certificate digest and content-addressed certificate reference;
- event-log/replay artifact digest;
- publication and retention metadata.

Holochain integrity validation can check schema, signatures, credential references, epoch consistency and the internal structure of the receipt. It cannot infer that the event happened merely because the receipt is present.

### C1. Deterministic certificate dependency closure

A checkpoint receipt must not rely on a mutable URL or an external object store as the only place where its FAS certificate can be found. The integrity zome needs a deterministic dependency graph that every DHT validator can independently resolve.

The first profile should define the following immutable records:

- `MatchCheckpointReceipt`: the signed/checkpoint tuple, `certificate_entry_hash` (a Holochain `EntryHash`), the FAS canonical-certificate digest, schema version, DNA/profile version, and any required artifact references.
- `FasCommitCertificate`: canonical certificate bytes or a typed representation that can be re-encoded under one versioned canonical encoding; it contains the exact tuple, unique signer identities, signature algorithm/key identifiers, and signature bytes.
- `ValidatorSetManifest`: validator identities, key material or verifiable credential references, fault bound/quorum rule, authority epoch, validity interval, previous-manifest digest, activation/cutover rule, and a content-derived manifest digest. Its signature/transition must chain to an explicit genesis policy or versioned governance/authority trust anchor; a validator may not self-publish its own membership.
- `RulesetExecutionManifest`: ruleset digest, execution-profile digest, serialization version, and protocol parameters needed to identify the transition being certified.
- `MembershipSnapshot`: issuer, credential subject, scope, key binding, authority/policy epoch and validity interval. This is a historical, signed snapshot for the relevant epoch, not an unqualified query for current membership.

The integrity `validate` callback should:

1. Parse the receipt and reject unknown schema, protocol, hash, signature or canonical-encoding versions.
2. Resolve the certificate and any validator-set / ruleset dependencies by deterministic DHT addresses (for example, `must_get_entry`). Do not use HTTP, IPFS gateways, mutable link collections or time-dependent external lookups inside validation.
3. Recompute the FAS certificate digest from the exact canonical bytes and compare it with the receipt field. Keep this digest distinct from the Holochain `EntryHash`: Holochain's `EntryHash` address is its Blake2b-256 content-address; the FAS digest is the protocol's separately specified SHA-256 cryptographic commitment.
4. Reconstruct the domain-separated FAS signing message from the exact protocol version, match, shard, epoch, tick interval, prior root, input-batch digest, result root, ruleset digest, execution-profile digest and validator-set digest. The receipt fields and certificate fields must match byte-for-byte after canonical encoding.
5. Verify the validator-set manifest's authorization chain back to the declared trust anchor. Then verify each FAS signature against the key bound to that snapshot, reject duplicate signers and unknown/expired-for-this-epoch keys, and enforce the quorum rule recorded in that manifest. Do not infer operator independence from distinct public keys.
6. Check epoch and prior-root continuity using immutable, addressable authority/checkpoint dependencies. Any revocation or membership change that affects a future epoch must be represented by a new signed snapshot/epoch transition, not by a mutable `latest` lookup.
7. Return invalid for malformed, mismatched, unauthorized or cryptographically invalid data. Return indeterminate when a required DHT dependency is not yet available; missing replication is not evidence that the receipt is invalid or that the match never occurred.

Holochain's documented validation host-function set permits deterministic DHT retrieval (`must_get_action`, `must_get_entry`, `must_get_valid_record`, and `must_get_agent_activity`) and Ed25519 cryptographic functions inside `validate`. Confirm the exact API under the pinned HDI/HDK before implementation. This permits an integrity-zome verifier for an Ed25519 FAS profile, subject to compatibility and negative-control tests; it is not a reason to assume every signature scheme or verifier will work in WASM.

The receipt and certificate must remain small enough for the DHT entry-size limit. Store large replay/video artifacts outside the DNA, with content digests, retrieval metadata, encryption/access controls and retention policy. The integrity zome can verify an addressable certificate and its signatures; it cannot guarantee that an external artifact remains available, decrypt a private artifact for every reviewer, or prove that a signed simulation was physically truthful.

**Important validation semantics:** Holochain requires validation outcomes to be deterministic. A missing dependency produces an indeterminate result and is retried when it becomes available. Therefore receipt publication, certificate publication and dependency availability must be observable as separate lifecycle states. A timeout in an application UI must not be converted into either a pass or a permanent invalidity verdict.

The first vertical slice should use a deliberately shallow dependency graph (receipt → certificate + validator-set manifest + ruleset/execution manifest). Bound dependency count, bytes, signature count and validation work. Add inductive validation or a separately justified proof/manifest scheme only if real workloads show that a larger dependency tree is needed.

### D. Disputes and appeals
- Signed dispute statement and evidence references.
- Independent witness declarations with source/dependency provenance.
- Status transitions: filed, evidence-requested, under-review, upheld, overturned, unresolved.
- Reviewer authority and policy version.
- Explicitly preserve the original certificate and record a reversal rather than erase history.

### E. Warrant / invalid-record handling
Holochain's native integrity/warrant mechanisms are appropriate for invalid application-level DHT operations, malformed records, invalid source-chain activity, and violations of deterministic DNA validation rules.

They must **not** be equated with proof of gameplay cheating. A cheating finding requires game-rule evidence, relevant visibility and input provenance, calibrated inference where needed, and an appealable adjudication process.

## 5. Privacy and data minimization

Holochain documentation states that source-chain actions are public and that public data is shared to the DHT, while private entries stay on the agent's device. Therefore:

- Never publish raw hidden opponent state, private voice/chat, raw screen captures, personal device fingerprints, home IPs, or unnecessary player telemetry to a public DNA.
- Store only the minimum certificate, digest, policy, and evidence-reference data needed for verification.
- Keep bulky artifacts in separately secured, replicated storage with explicit access/retention policy; publish content hashes and retrieval references.
- Use private entries or separately authorized storage for private material, and test what metadata remains publicly observable.
- Treat pseudonymous keys as privacy identifiers, not anonymity guarantees.
- A hash of a sensitive low-entropy value is not adequate anonymization.

Privacy is an information-flow property of the complete system, not merely an Holochain setting.

## 6. Membership, Sybil resistance and trust

Holochain agent identity proves control of a key, not a unique person, device, operator or beneficial owner.

Membrane proofs can enforce an application's admission rule, but the rule must be backed by an appropriate issuer, credential or costly/limited admission mechanism. An invitation or vouch is not a complete Sybil defense.

For validators, count independent operational control domains, not agent keys. Mycelix should express:
- credential issuer and scope;
- validator role and expiry;
- operator/ownership disclosure appropriate to the threat model;
- revocation and key recovery;
- policy for correlated hosting, geography and software stacks;
- conflict-of-interest and delegation declarations.

Random DHT validation-authority selection is not equivalent to the FAS committee's explicitly selected BFT validator committee.

## 7. Latency and availability posture

Do not add a Holochain round trip to every game tick or player input.

1. Authenticate the agent and resolve membership/role before a ranked session.
2. Cache a short-lived, signed membership credential in the FAS session; include expiry and revocation/refresh rules.
3. Use Iroh or another validated transport for live input/validator messaging.
4. Execute and certify gameplay through FAS.
5. Queue compact checkpoint receipts for asynchronous Holochain publication.
6. Allow Holochain DHT partitions to delay evidence replication without rewriting an already valid FAS certificate.
7. Expose publication lag and evidence availability as explicit status; never present a missing DHT copy as proof that a match did not happen.

If an application chooses to require a durable evidence publication before a tournament payout, that is a settlement policy and must define what happens during DHT unavailability. It must not retroactively change simulation finality.

## 8. Existing Luminous implementation audit

### Mycelix
The current Mycelix repository README describes the overall hApp as pre-alpha and explicitly cautions that most clusters have not been exercised with real multi-agent Tryorama/Sweettest coverage; only a small number have live applications. Its current quickstart documents Holochain 0.6.0. The Holochain 0.6 migration status is a historical project status document, not proof that the game-integrity use case is production-ready.

The 0TML PoGQ zome README labels itself a scaffold. It explicitly states that its current proof check is journal-only and does not perform full RISC Zero proof verification inside WASM; nonce freshness, some tests, and multi-agent Byzantine integration tests remain TODO in that document.

### Symthaea
The current `docs/architecture/SWARM_CAPABILITIES.md` calls its Holochain Cortex a mock DHT and says actual conductor connection is not implemented; it also identifies placeholder identity handling and missing Ed25519 signatures in that integration. `src/swarm/holochain.rs` contains a placeholder AgentPubKey type rather than a production Holochain client.

Do not treat the aspirational Iroh + Holochain architecture diagram in Symthaea as an operational Holochain connection.

### Holochain version posture

As checked on **16 December 2026**, Holochain 0.7.2 is the current recommended stable release. The official [0.7 compatibility table](https://developer.holochain.org/resources/compatibility/holochain-0.7/) lists conductor / `hc` / `hcterm` 0.7.2, HDK 0.7.2, HDI 0.8.2, Kitsune2 bootstrap 0.5.4, Lair 0.9.0, JavaScript client 0.21.2 and Rust client 0.9.2. Holochain announced 0.7.2 on **14 December 2026** as a bug-fix release with performance and compatibility fixes and no breaking changes within the 0.7 line. Keep 0.8.0 development builds outside the security-sensitive acceptance lane unless separately justified. Sources: [0.7 compatibility table](https://developer.holochain.org/resources/compatibility/holochain-0.7/) and [0.7.2 release note](https://blog.holochain.org/dev-pulse-158-holochain-0-7-2-brings-ios-fixes/).

**Repository pin discrepancy found during review:** Mycelix's top-level README still says conductor/HDK 0.6.0 and HDI 0.7.0, and the older 0TML conductor guide still says 0.6.0. However, the current `mycelix-workspace/Cargo.toml` at repository revision `85e00d2a225169e878032b14357f43b723dd4657` pins the workspace family to:
- `holochain = 0.6.1`, `hdk = 0.6.1`, `hdi = 0.7.1`;
- `holochain_client = 0.8.1`, `holochain_types = 0.6.1`, `holochain_serialized_bytes = 0.0.57`;
- `kitsune2 = 0.4.1`, `lair_keystore = 0.6.3`.

This makes **0.6.1, not 0.6.0, the actual workspace-manifest baseline to reproduce first**. It is not the latest 0.6 maintenance tuple: the official [0.6 compatibility table](https://developer.holochain.org/resources/compatibility/holochain-0.6/) lists Holochain / HDK 0.6.3, HDI 0.7.3, Kitsune2 0.4.1, Lair 0.6.3, JS client 0.20.8 and Rust client 0.8.3 as the latest compatible 0.6 components. Since 0.6 is now in maintenance mode, preserve the 0.6.1 reproduction as the source-baseline lane and optionally test a **separate 0.6.3 maintenance lane** before moving to 0.7.2.

The official tooling guidance also matters for the test plan: **Tryorama and Playground ceased to be officially supported in the Holochain 0.6.1 Holonix environment**. A community-maintained Tryorama package exists for Holochain 0.6.x, but official Holochain guidance recommends Rust Sweettest for multi-conductor DHT validation. Therefore, for the current 0.6.1 baseline, use the actual maintained test harness in the repository (e.g. Sweettest) or explicitly pin and qualify the community Tryorama dependency; do not label it “official Tryorama support”. Sources: [general compatibility guidance](https://developer.holochain.org/resources/compatibility/) and [Holochain 0.6 upgrade guide](https://developer.holochain.org/resources/upgrade/upgrade-holochain-0.6/).

The documentation/config discrepancy should be resolved from the actual runtime and Nix environment; do not infer the installed conductor version from a README line. Capture the resolved Cargo dependency graph, flake lock, installed conductor binary and built DNA/hApp artifact together as one reproducible profile. If the workspace does not check in a Cargo lockfile, generate and pin the exact resolved dependency graph before comparing conductors.

The 0.6 → 0.7 upgrade is a genuine migration boundary, not a patch-level swap: the Action model changes and affects integrity callbacks; tx5/WebRTC are removed in favor of Iroh over QUIC; DNA hashes and database names change; and the official guide states there is no in-place data-migration path. Integrity-zome dependency changes also change the DNA hash and therefore create a separate DNA/DHT network. Test 0.7.2 in a separate test DNA/network and specify cross-DNA evidence export/import before selecting it. Do not present this as an in-place migration.

The qualification matrix therefore starts with:
1. **Baseline A — actual Mycelix workspace manifest:** Holochain/HDK 0.6.1 + HDI 0.7.1, with resolved dependency graph and toolchain captured.
2. **Maintenance B — coherent 0.6.3 stack:** conductor/HDK 0.6.3 + HDI 0.7.3 and matching client/keystore/bootstrap dependencies; separate from the exact A reproduction.
3. **Candidate C — coherent 0.7.2 stack:** conductor/HDK 0.7.2 + HDI 0.8.2 and matching clients, keystore, bootstrap server and toolchain from the official table, on a separate DNA/network.
4. **Development lane — 0.8.0-dev:** excluded from acceptance unless a specific capability requires it and it receives its own qualification.

Do not silently change Mycelix's pinned hApps while the FAS-HC vertical slice is being developed.
## 9. Integration benchmark

Create `FAS-HC-01` as a separate test profile:

| Area | Required measurement / gate |
|---|---|
| Validation correctness | 100% rejection of frozen invalid-entry, invalid-signature, stale-policy and bad-dependency fixtures |
| Multi-agent validation | Real multi-conductor tests; never infer DHT behavior from single-agent unit tests |
| Checkpoint authenticity | Invalid FAS certificate, wrong validator set and wrong prior-state root rejected by the application validation rules |
| Provenance | Author, issuer, authority epoch, schema, policy and source references recoverable |
| Eventual convergence | Measure p50/p95/p99 propagation and reconciliation after reconnect; do not assume instantaneous global visibility |
| Partition resilience | DHT partition does not create new FAS finality or rewrite an existing valid certificate |
| Availability | Measure checkpoint receipt retrieval under node churn and partial DHT availability |
| Performance | Record zome validation time, DHT publication/lookup latency, bytes and storage per checkpoint |
| Privacy | Verify no unauthorized or sensitive gameplay data is published in source-chain/DHT records |
| Appeals | Dispute, overturn and unresolved records preserve original receipts and provenance |

Do not use inherited headline TPS or sub-millisecond cache numbers as acceptance evidence. Benchmark the actual schema, validation dependencies, number of conductors, network topology, data sizes and cold/warm lookup conditions.

## 10. Decision and implementation sequence

**Adopt Holochain as optional infrastructure for:**
- agent identity and signed source-chain provenance;
- Mycelix credential and membership references;
- ruleset and policy provenance;
- asynchronous match checkpoint/evidence publication;
- disputes, appeals and long-lived accountability records.

**Do not use Holochain for:**
- authoritative per-tick simulation;
- high-frequency game transport;
- global ordering of all player inputs;
- BFT quorum finality for competitive transitions;
- automatic cheating judgments based solely on DHT warrants or reputation;
- public storage of hidden game information or personal telemetry.

### First implementation spike

1. Define one small integrity zome for `MatchCheckpointReceipt`.
2. Define strict canonical payload/encoding and digest fields.
3. Add validator-set and FAS certificate verification to the validation contract (or verify the referenced certificate with a separately versioned native verifier, with explicit trust boundary).
4. Publish checkpoints from four independent local conductors.
5. Test invalid certificate, stale epoch, unknown issuer, duplicate receipt, replay, network partition and reconnection.
6. Verify retrieval and dispute records from another agent that did not author the receipt.
7. Test pinned Mycelix conductor/HDK/HDI compatibility and a 0.7.2 upgrade candidate before selecting a supported version.

**Release gate:** this integration is complete only after real multi-agent tests exercise actual DHT authorities, not merely compiled zomes or a mock HolochainCortex.

## 11. Research references

- [Holochain: How it works](https://www.holochain.org/how-does-it-work/)
- [Holochain DHT](https://developer.holochain.org/concepts/4_dht/)
- [Holochain validation](https://developer.holochain.org/build/validation/)
- [Holochain validation host functions and deterministic dependencies](https://developer.holochain.org/build/validation/)
- [Holochain cryptography functions](https://developer.holochain.org/build/cryptography-functions/)
- [Holochain 0.7 compatibility table](https://developer.holochain.org/resources/compatibility/holochain-0.7/)
- [Holochain 0.6 → 0.7 upgrade guide](https://developer.holochain.org/resources/upgrade/upgrade-holochain-0.7/)
- [Holochain DHT operations](https://developer.holochain.org/build/dht-operations/)
- [Holochain countersigning](https://developer.holochain.org/concepts///10_countersigning/)
- [Holochain releases](https://github.com/holochain/holochain/releases)
- [Mycelix repository and maturity matrix](https://github.com/Luminous-Dynamics/mycelix)
- [Symthaea swarm capability audit](https://github.com/Luminous-Dynamics/symthaea/blob/main/docs/architecture/SWARM_CAPABILITIES.md)
