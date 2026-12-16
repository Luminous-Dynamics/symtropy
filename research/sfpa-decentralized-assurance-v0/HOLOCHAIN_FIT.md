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
As checked on 2026-12-16, the official Holochain releases page lists 0.7.2 as the latest stable release and 0.8.0-dev.19 as the current development pre-release. Mycelix's current README says 0.6.0. Do not silently change Mycelix's pin or mix HDK/HDI/conductor versions.

First make a versioned compatibility matrix and run the same multi-agent validation tests against the pinned Mycelix version and a 0.7.2 candidate. Avoid adopting a 0.8 development build for a security-critical integration without a specific reason and qualification.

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
- [Holochain DHT operations](https://developer.holochain.org/build/dht-operations/)
- [Holochain countersigning](https://developer.holochain.org/concepts///10_countersigning/)
- [Holochain releases](https://github.com/holochain/holochain/releases)
- [Mycelix repository and maturity matrix](https://github.com/Luminous-Dynamics/mycelix)
- [Symthaea swarm capability audit](https://github.com/Luminous-Dynamics/symthaea/blob/main/docs/architecture/SWARM_CAPABILITIES.md)
