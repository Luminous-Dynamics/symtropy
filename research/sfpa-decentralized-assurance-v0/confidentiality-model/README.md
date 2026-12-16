# FAS-CONF-01 confidentiality exposure model

A dependency-free Rust research model for comparing declared knowledge
boundaries across plaintext replication, secret sharing/MPC, ZK verification and
TEE/pVM-style profiles.

## Status

**Research model only — source and tests are authored but not test-verified (22 tests).**

This crate does not implement:
- cryptographic secret sharing, MPC, commitments, zero-knowledge proofs,
  encryption, attestation or signatures;
- side-channel, timing, traffic-analysis or metadata leakage;
- malicious MPC protocol correctness, proof soundness or TEE hardware security;
- real beneficial ownership or operator-domain attestation.

It checks only the architecture's declared knowledge assignment:
- which actors hold plaintext;
- which actors hold abstract secret shares;
- the declared share-reconstruction threshold;
- which actors see commitments, declared-ZK-proof artifacts, ciphertext,
  public projections or attestations;
- the smallest validator-identity compromise sets and declared control-domain
  compromise sets that reconstruct the secret under those declarations.

The labels `DeclaredZeroKnowledgeProof`, `Commitment` and `Ciphertext`
are assumptions supplied by the profile. The model does not cryptographically
verify that a proof is zero knowledge, a commitment is hiding/binding, or a
ciphertext is semantically secure. Public projections may still leak useful
partial information; this model only distinguishes them from full witness
reconstruction.

## Run

```sh
cargo test --offline
cargo fmt -- --check
```

No third-party dependencies are required. This crate has its own Cargo workspace
and is outside the production Symtropy workspace.

## Expected first comparison

Using four validator actors and a declared FAS fault budget f=1:

- **Plaintext replication:** each validator holds the hidden witness. Any single
  compromised validator can disclose it.
- **2-of-4 secret sharing:** each validator holds one abstract share. One
  compromised validator cannot reconstruct the witness; any two colluding
  validators can. This is a knowledge-threshold model, not an actively secure
  MPC implementation.
- **ZK verification:** validators see commitments and declared-ZK proof
  artifacts; the prover role holds the witness. Validator compromise alone
  does not reconstruct the witness under the declared proof-leakage assumption.
- **TEE:** an enclave role holds plaintext while host and validators see only
  declared attestations/proof artifacts. The enclave and its hardware/monitor
  remain a separate trust boundary.

With four separately controlled operator domains, a 2-of-4 share threshold
requires two domain compromises. If one declared operator controls two
validator identities, that one operator-domain compromise collects two shares
and reconstructs the witness. An unresolved shared owner or signing service can
be represented as one common domain and analyzed conservatively.

These are model outputs from fixture declarations, not measured security
properties of any cryptographic protocol.

## Interpretation

A profile should be evaluated at and beyond the FAS fault budget. The minimal
validator compromise sets show how many validator identities must collude to
reconstruct the secret under the declared assignment. The same analysis must
later be grouped by actual operator/key-custody/build control domains; four
validator keys are not necessarily four independent adversaries.

## Next work

- Bind profile declarations to an explicit state/data-flow inventory.
- Map actor knowledge to operator/key-custody/build/unknown control domains and
  compare identity-level with domain-level compromise cut sets.
- Implement one actual MPC/ZK/TEE candidate and independently audit its
  cryptographic assumptions and outputs.
- Measure active abort, malformed input/proof, transcript leakage, side
  channels, latency and resource use against the same frozen fixture.

No confidentiality claim may be inferred from a passing model test alone.
