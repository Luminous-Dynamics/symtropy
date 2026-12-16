# FAS-DEC-01 — Decentralization as Control-Domain Independence

**Status:** Research specification. No production deployment, independence audit, or failure-domain measurement is claimed.

## 1. Thesis

A network is not meaningfully decentralized merely because it has many peers, keys, containers, validators, or geographic IP addresses.

The relevant unit is the **independent control domain**: the entity or dependency that can make multiple nominally separate nodes behave, fail, censor, disclose, or update together.

Examples include:
- one organization controlling many validator keys;
- one cloud provider or cloud account hosting a quorum;
- one signing key or CI pipeline producing every validator binary;
- one identity issuer deciding who may participate;
- one relay/bootstrap service required for connectivity;
- one randomness source that can be biased or withheld;
- one governance body able to change validator eligibility or game rules;
- one storage provider holding all replay evidence;
- one upstream dependency whose compromise changes all nodes.

FAS safety assumptions are only as strong as the independence of the systems counted toward the quorum.

## 2. Control-domain graph

Model the system as a graph with two classes of nodes:

### Control domains
- beneficial/operator ownership and administrative control;
- cloud account, hosting provider, region and autonomous system;
- validator key custody and signing service;
- build, compiler, dependency and artifact-signing pipeline;
- identity/credential issuer and revocation authority;
- randomness/beacon operators;
- discovery, bootstrap, relay and routing services;
- policy/governance and emergency-upgrade authorities;
- evidence object storage and retrieval infrastructure.

### Critical capabilities
- admit or expel a validator;
- control or withhold a signing key;
- produce or replace a validator executable;
- bias or delay committee selection;
- censor or partition peer communication;
- rewrite or suppress evidence availability;
- change ruleset or policy version;
- prevent a valid quorum from forming;
- reveal hidden state or deanonymize participants.

Edges represent known or evidenced control, dependency, shared failure or shared administration. Unknown relationships must remain unknown; do not assume independence merely because public keys, IPs or legal names differ.

## 3. Control-domain-aware quorum

Continue to use explicit validator keys and cryptographic membership proofs, but additionally bind every validator identity to a reviewed control-domain claim or privacy-preserving uniqueness credential.

A committee is not f-resilient just because it has n keys. The stated Byzantine budget must apply to independent control domains (or to a conservative aggregation of correlated validators).

For each proposed committee and candidate pool, report:
- validator identities and distinct signing keys;
- unique operators/control domains;
- cloud providers, accounts, regions and ASNs where known;
- shared key custody, build provenance and critical service dependencies;
- estimated operator concentration and unresolved ownership links;
- effective quorum count after correlated identities are grouped;
- assumptions and confidence/unknown status for each grouping.

Avoid a universal global identity authority. Mycelix credentials may carry scoped, plural attestations about operator eligibility and independence, but no single issuer should silently become the sole root of membership truth.

## 4. Committee assignment and randomness

The selection process must be unpredictable before the relevant membership snapshot is locked, auditable after the fact, and resistant to grinding, selective aborts and last-revealer bias.

Test:
- seed grinding and candidate-set manipulation;
- selective reveal/withholding by beacon participants;
- reorg or fork-dependent seed changes;
- adaptive key generation and validator churn;
- operator-controlled groups holding many eligible identities;
- stake/weight concentration;
- selective network denial during assignment;
- repeated attempts across epochs to obtain a favorable committee.

A VRF proves that a key evaluated a seed according to a function. It does not by itself prove the seed was unbiased or that the key represents an independent operator. A VDF can constrain timing or make early prediction harder, but it does not itself remove identity concentration or seed-control risk.

## 5. Supply-chain and implementation independence

BFT mathematics assumes that Byzantine faults are bounded. A common software exploit or compromised release key can make many otherwise honest validators fail together.

Required controls to investigate:
- reproducible builds and independently verifiable artifact digests;
- provenance for source revisions, dependencies, compiler versions, build environment and release signatures;
- threshold approval for security-sensitive release artifacts;
- multiple independent mirrors and recovery paths;
- explicit emergency-upgrade and rollback rules;
- dependency audit and vulnerability response across all validators;
- independent replay/verifier implementation that checks certificates and state transitions without trusting the original proposer;
- mutation testing and deliberately faulty implementations to validate negative controls.

Implementation diversity can expose common-mode bugs, but must not be casually introduced into the voting path: independent implementations must agree on a canonical state-transition specification and deterministic execution profile. Treat verifier diversity as a separate evidence dimension until equivalence is demonstrated.

## 6. Network and relay decentralization

P2P transport is not automatically independent transport. A relay may be unable to decrypt payloads while still affecting reachability, availability, timing and metadata exposure.

For Iroh or any future transport profile:
- separate authenticated peer identity from FAS validator authority;
- measure direct-connect, relay-fallback and relay-only modes independently;
- test loss of one relay provider, bootstrap service, DNS or signaling service;
- support independently operated relay/discovery infrastructure where practical;
- record relay/operator dependencies in the control-domain graph;
- measure metadata exposure, denial-of-service concentration, route changes and reconnection time;
- ensure no relay can forge a quorum certificate or mutate a certified state transition;
- preserve a safe no-quorum state during partitions rather than inventing finality.

Relays are communication infrastructure, not referees. If a deployment needs one mandatory relay or one bootstrap operator to make progress, document the resulting availability dependency honestly.

## 7. Failure-domain and capture benchmarks

Run a systematic **dependency cut-set** suite. Remove or compromise one control domain at a time, then correlated sets.

Scenarios:
- one validator operator disappears or equivocates;
- one cloud provider, region or ASN fails;
- one organization controls multiple committee keys;
- one identity issuer is unavailable or malicious;
- one key-management service is compromised;
- one build-signing pipeline publishes a malicious binary;
- one randomness participant selectively aborts;
- one bootstrap/relay provider disappears;
- one object store withholds replay evidence;
- one governance source pushes a policy/ruleset change;
- two or more correlated dependencies fail in the same experiment.

Measure:
- minimum number of independent control domains needed to halt quorum formation;
- minimum number of domains able to exceed the Byzantine safety assumption;
- probability of committee capture under observed candidate-pool ownership;
- quorum availability and recovery after each cut set;
- censorship and message-delivery distributions;
- evidence availability when one or more stores are removed;
- time and authority required to rotate compromised keys or policies;
- percentage of critical paths relying on a single provider or authority.

Acceptance claims must be scoped to the audited candidate pool and control-domain evidence. Do not transform unknown operator ownership into a clean independence score.

## 8. Proposed targets

All are research targets, not measured results:

- No single operator, relay, bootstrap service, identity issuer, storage provider or governance actor can unilaterally create certified game-state finality.
- Under the declared f-domain fault model, no conflicting certificates can be accepted in the bounded model and adversarial test suite.
- Loss of any one non-quorum control domain does not produce conflicting finality; liveness may pause if the specified quorum cannot be formed.
- Committee capture probability is measured using independent ownership/failure domains, not raw keys.
- Every critical common-mode dependency is inventoried, assigned an owner/failure scope, and exercised in at least one failure test.
- No security-critical binary is accepted without verified source/build provenance and the configured release approval threshold.
- Evidence remains independently retrievable after removal of any single storage operator, or its loss is explicitly declared as an availability failure.
- No single identity or randomness source can silently determine both membership and committee assignment.

## 9. Holochain and Mycelix boundary

Holochain may distribute signed claims and provenance about memberships, operator attestations, policies and evidence references. It does not prove that two public keys have independent beneficial owners, that a validator machine is uncompromised, or that a committee is free from correlated failure.

Mycelix should preserve plural credentials, scoped attestations and revocation provenance without turning one global identity/governance authority into the new central point of control.

Committee assignment and FAS finality remain independently verifiable when Holochain is unavailable. The Holochain DHT is not a randomness beacon or a BFT finality layer.

## 10. Prototype status

A dependency-free Rust research model has been authored in
[`control-domain-model/`](control-domain-model/). It evaluates separate
compromise and outage scenarios, computes inclusion-minimal cut sets for
Byzantine-budget exposure, quorum loss, finality-path loss, epoch-transition
loss and evidence-retrieval loss, and supports an explicit
`DomainKind::Unknown` grouping for conservative shared-dependency assumptions.

The fixture is deliberately declarative: operator, cloud, key-custody, build,
relay, identity and evidence relationships are supplied as input. The model's
operator metric is a declared-domain count, not verified beneficial ownership.
The model source contains tests, but they have not been compiled or executed in
the current environment; see the crate README. No production decentralization
or availability claim is implied.

## 11. Exit criteria

The first deliverable is a static dependency graph plus a deterministic cut-set simulator for a 4-validator/1-fault committee. It must include:
- raw key count and grouped control-domain count;
- one-to-many ownership and common-provider relationships;
- configurable unknown relationships with conservative grouping modes;
- adversarial scenarios for operator, cloud, relay, identity, randomness, key custody and build pipeline;
- safety and liveness results reported separately;
- positive and negative controls showing that a nominally multi-key but single-operator committee is not counted as four independent operators.

**Do not claim decentralization from node count alone.**
