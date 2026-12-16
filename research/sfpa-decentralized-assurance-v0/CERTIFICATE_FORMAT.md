# FAS-002 — Canonical Transition Envelope and Quorum Certificate Profile

**Status:** Protocol specification draft. No cryptographic signer, canonical encoder, certificate verifier, or production BFT integration is yet implemented.

## 1. Purpose and trust boundary

FAS needs a byte-exact transition statement so validators in different processes, languages, architectures and organizations agree on exactly what they are signing.

A valid certificate establishes that the required authorized validator identities signed the same canonical transition tuple. It does not by itself prove the game rule was correct, inputs were human-generated, validator operators are independent, or hidden information was not leaked out of band. Those are separate verification layers.

This profile bridges intent admission, proposer ordering, independent execution, validator votes, quorum certificate formation, independent verification and asynchronous evidence publication.

## 2. Deterministic encoding

Use the deterministic encoding requirements in [RFC 8949 §4.2](https://www.rfc-editor.org/rfc/rfc8949.html#section-4.2) as the CBOR foundation.

FAS v1 restricts signed payloads to:
- definite-length arrays;
- unsigned integers using preferred/shortest serialization;
- fixed-length byte strings for IDs, roots, digests and keys;
- no floats, maps, tags or indefinite-length items;
- exact array length and positional field types for each schema version.

Using fixed-order arrays removes map-key ordering from the signed payload. Decoders must reject non-preferred integer representations, indefinite-length values, tags, floats, trailing bytes, wrong field lengths, wrong array lengths and unknown versions. Decode and re-encode, then require byte-for-byte equality before digest or signature verification.

RFC 8949 allows protocols to define their own deterministic profile. “CBOR” alone is not a canonicalization guarantee. FAS avoids floating-point edge cases, including negative zero, by excluding floats from the signed envelope entirely.

Generic JSON serialization is not an adequate cross-language certificate format: serializers may differ in map ordering, number handling and optional-field treatment. The existing EventChain's generic `serde_json::to_vec` hashing is not the FAS certificate encoding contract.

## 3. Transition envelope v1

The signed payload is a fixed 17-element CBOR array in exactly this order:

| Index | Field | Type / constraint | Meaning |
|---:|---|---|---|
| 0 | schema_version | uint, exactly 1 | Envelope schema |
| 1 | message_kind | fixed bytes, `FAS-TRANSITION` | Domain/type discriminator |
| 2 | network_id | 32 bytes | Network / deployment namespace |
| 3 | match_id | 16 bytes | Match identity |
| 4 | shard_id | uint32 range | Authority shard |
| 5 | authority_epoch | uint64 | Active shard membership epoch |
| 6 | height | uint64 | Monotonic certified batch/slot |
| 7 | tick_start | uint64 | First simulation tick covered |
| 8 | tick_end | uint64 | Last simulation tick covered |
| 9 | prior_certificate_digest | 32 bytes | Previous certified checkpoint; fixed genesis value only at match genesis |
| 10 | prior_state_root | 32 bytes | State commitment from which transition begins |
| 11 | input_batch_digest | 32 bytes | Canonical ordered admitted-intent batch |
| 12 | ruleset_digest | 32 bytes | Exact game rules and policy version |
| 13 | execution_profile_digest | 32 bytes | Determinism/runtime/arithmetic profile |
| 14 | resulting_state_root | 32 bytes | Resulting state commitment |
| 15 | disclosure_manifest_digest | 32 bytes | Recipient-specific output/disclosure commitments |
| 16 | validator_set_digest | 32 bytes | Exact active voting membership/key snapshot |

The implementation must reject `tick_end < tick_start`, height rollback, prohibited zero IDs and values outside declared ranges before hashing. The schema is intentionally positional: changes require a new version and new test vectors. Do not silently add optional fields or reinterpret indexes.

## 4. Digest and signature domains

Use fixed v1 algorithm identifiers and domain-separated digest preimages:

```text
transition_digest =
    SHA-256("LUMINOUS-SYMTROPY-FAS-TRANSITION-V1\0"
           || canonical_transition_bytes)

validator_set_digest =
    SHA-256("LUMINOUS-SYMTROPY-FAS-VALIDATORS-V1\0"
           || canonical_validator_set_bytes)

membership_manifest_digest =
    SHA-256("LUMINOUS-SYMTROPY-FAS-MEMBERSHIP-V1\0"
           || canonical_membership_manifest_bytes)
```

The prefix is part of the signed domain. Different FAS object kinds must never share an unqualified hash/signature domain. Payloads from another protocol or schema must not be replayable as FAS transitions.

SHA-256 is a proposed v1 baseline partly because Symtropy already uses it in its event journal. That does not make the existing EventChain digest interchangeable with this transition digest. Exact implementations, test vectors and migration rules must be pinned before production use.

### Ed25519 candidate and COSE signature input

Evaluate Ed25519 under [RFC 8032](https://www.rfc-editor.org/rfc/rfc8032.html) for per-validator votes. The proposed COSE profile is:

1. The FAS `transition_digest` is the exact 32-byte COSE_Sign payload.
2. The FAS external AAD is a fixed empty byte string in v1.
3. Each signer's protected headers bind `alg = -8` (EdDSA), FAS profile/schema version, validator key ID and key version. Any FAS-specific critical header must be understood by every verifier.
4. The Ed25519 signature is over the RFC-defined COSE `Sig_structure` bytes (including body-protected headers, signer-protected headers, external AAD and the transition-digest payload).
5. The verifier reconstructs that exact `Sig_structure` and uses a strict verification API, such as Ed25519-Dalek's `VerifyingKey::verify_strict`.

This is ordinary Ed25519 over the COSE-defined message. It is **not Ed25519ph** and must not be implemented by enabling a prehash feature and passing SHA-256 through it. Do not support both "sign the raw transition digest" and "sign a COSE Sig_structure" under the same profile/version. A non-COSE signing mode would require a separate profile/version and vectors.

The verifier must reject malformed and non-canonical public keys/signatures, unsupported algorithms, weak keys, duplicate key IDs and key-version mismatch. The exact public-key encoding rules must have independent positive/negative vectors; do not assume a generic key parser alone establishes FAS membership or key authorization. Cryptography cannot repair weak identity or operator-independence assumptions.

Do not invent a signing algorithm or implement elliptic-curve arithmetic in Symtropy. Use a reviewed library and pin exact versions/features after compatibility and supply-chain review. See [CRYPTO_LIBRARY_REVIEW.md](CRYPTO_LIBRARY_REVIEW.md) and [FAS-CRYPTO-01 / issue #8093](https://github.com/Luminous-Dynamics/symtropy/issues/8093).

## 5. Validator-set and membership manifests

A validator-set manifest must use a deterministic encoding and include network/shard, authority epoch, schema, ordered validator IDs, public keys/key versions, voting weights (v1 uniform only), activation height, predecessor manifest digest and an authorized membership proof/trust-anchor reference.

Requirements:
- Sort validators by a defined binary validator-ID order.
- Require unique validator IDs and public keys.
- A validator ID may contribute at most one vote, regardless of key aliases.
- Key rotation is an explicit manifest transition with unambiguous authority windows.
- The validator-set digest must match the envelope.
- The membership manifest must chain to an independently verifiable trust anchor.

Do not trust a manifest merely because it appeared on Holochain. Holochain may distribute provenance records, but FAS still verifies the authorized trust anchor and manifest authority. Holochain action signatures, DHT authorities or warrants do not count as FAS validator votes.

Operator/control-domain attestations are separate evidence. Do not publish private beneficial ownership or sensitive operator records in a public validator manifest merely to calculate diversity. Use scoped attestations or commitments and document limits.

## 6. Quorum certificate

The first reference profile is n=4, f=1, q=3. General reference model:
- (n \ge 3f+1);
- at least (2f+1) distinct validator identities sign the exact same transition digest;
- no validator identity or authorized key is counted twice;
- all signers belong to the active manifest for the envelope's shard and epoch;
- all signers sign the same digest, not just the same match ID or height.

### Signature container candidate: COSE_Sign

Use the constrained FAS COSE_Sign v1 container implemented in [`crypto-profile/`](crypto-profile/) for the research profile: one attached canonical digest payload, an exact protected body content-type header, per-signer protected EdDSA/kid headers and empty unprotected maps. The container follows [RFC 9052](https://www.rfc-editor.org/rfc/rfc9052.html); it is a deliberately restricted FAS subset, not a general COSE parser. EdDSA is identified as COSE algorithm `-8` in [RFC 9053](https://www.rfc-editor.org/rfc/rfc9053.html).

A FAS COSE profile must specify:
- payload is the exact deterministic FAS transition byte string;
- protected headers contain the required algorithm and FAS profile/version identifiers;
- signer identifier is bound to the active membership manifest and signature input;
- each signature covers the identical payload using COSE's signature structure;
- reject unsupported critical headers, unprotected algorithm selection, duplicate signer IDs/public keys, unknown signers, malformed signatures and missing quorum;
- no unprotected header can override a parameter that changes certificate meaning.

COSE is a standard container candidate, not an automatic drop-in. Protected-header labels, key-ID profile, critical-header rules and deterministic encoding need interoperability vectors.

### Avoid BLS aggregation in v1

Do not optimize signature size with BLS aggregation initially. For 4–13 validators, individual Ed25519 signatures are a sensible first baseline, subject to measurement. Aggregation introduces extra key-registration, rogue-key, proof-of-possession and implementation assumptions. Benchmark a mature aggregate-signature implementation only if bytes or verification costs prove material.

## 7. Independent verifier algorithm

A verifier must fail closed in this order:

1. Parse one envelope under the exact v1 restricted CBOR profile.
2. Require exact array length, field types and byte lengths; reject tags, maps, floats, indefinite items, overlong integers, trailing bytes and unknown versions.
3. Re-encode and require byte-for-byte equality.
4. Verify message kind, network ID, schema and fixed hash/signature profile.
5. Resolve validator-set and membership manifests from content-addressed references.
6. If a dependency is unavailable, return **indeterminate / missing dependency**, not accepted and not invalid.
7. Verify manifest digests, predecessor/epoch chain, trust anchor and activation height.
8. Verify the envelope's validator-set digest against the active manifest.
9. Verify prior certificate digest, state-root continuity, monotonic height and tick interval.
10. Verify ruleset, execution-profile, input-batch and disclosure-manifest digests.
11. Independently verify the transition under the named deterministic execution profile where required data exists.
12. Validate each signer against the active manifest and strict signature verifier.
13. Reject duplicate signer identities/public keys; require at least q=2f+1.
14. Return a typed result: `AcceptedCertified`, `RejectedInvalid`, or `IndeterminateMissingDependency`, with precise reason/evidence.

Do not use a boolean that conflates missing DHT data, failed replay, invalid signatures and insufficient quorum.

## 8. Replay, equivocation and handover

The conflict key is:

```text
(network_id, match_id, shard_id, authority_epoch, height)
```

Reject two different accepted transition digests for the same conflict key. A repeated identical certificate is an idempotent duplicate, not a new transition. Prior-certificate digest and prior-state root must link to the previously accepted checkpoint.

A new authority epoch requires a separate handover certificate:
- old committee certifies the exact last accepted checkpoint and successor manifest digest;
- successor committee verifies old checkpoint and membership transition;
- new epoch is strictly greater and fences late old-epoch messages;
- reconfiguration preserves quorum-intersection/safety under explicit old/new committee overlap assumptions.

A manifest update or Holochain publication is not a handover certificate. Cross-shard actions need a separate joint-certificate or escrow protocol.

## 9. Relationship to existing Symtropy data structures

- `symtropy-game-state::EventChain` remains useful as a deterministic, causal, SHA-256-linked journal.
- Its generic JSON serialization is not the v1 cross-language signed encoding.
- Its event hash does not prove authorized authorship or quorum finality.
- FNV-1a state divergence hashes remain diagnostic only.
- FAS transition roots/certificate digests have explicit types and domain prefixes.
- Holochain EntryHash, FAS state roots, prior-certificate digests and validator-set digests are distinct identifiers; never treat them as interchangeable.

## 10. Frozen test vectors and negative controls

Publish language-neutral fixtures for:
- canonical v1 envelope bytes and expected transition digest;
- validator-set and membership-manifest encodings/digests;
- RFC 8032 Ed25519 known-answer vectors;
- valid 3-of-4 certificate and verification result;
- wrong network, match, shard, epoch, height, parent certificate and state root;
- wrong ruleset, execution profile, input digest and disclosure manifest;
- duplicate validator ID, key alias, duplicate public key and stale key;
- invalid/non-canonical signatures, unknown algorithms and critical headers;
- non-shortest integer encodings, map substitutions, reordered array fields, indefinite arrays/strings, tags, floats, trailing data and wrong fixed lengths;
- two conflicting digests at one conflict key;
- repeated identical certificate;
- missing manifest or prior-certificate dependency;
- missing replay artifact and execution-profile mismatch;
- late old-epoch certificate during handover;
- signature from validator outside the active epoch.

Every negative fixture must prove it reaches the intended decoder/verifier branch. A malformed fixture that fails for an unrelated reason is not a useful negative control.

## 11. Performance and size

Benchmark separately:
- envelope encode/decode and canonical re-encode cost;
- manifest lookup and trust-anchor validation;
- per-signer and full q-of-n signature verification;
- certificate size for n=4/7/10/13;
- p50/p95/p99 proposal-to-certificate latency;
- content-addressed dependency fetch/cache-miss behavior;
- replay/transition verification cost;
- key rotation and authority handover latency.

Do not select BLS, a custom compact signature or a JSON shortcut before measurements show a material bottleneck.

## 12. Prototype status

A dependency-free Rust prototype is now present in
[`certificate-envelope-model/`](certificate-envelope-model/). It implements
the fixed v1 17-field array, shortest unsigned integer encoding, fixed byte
strings, strict parser and byte-for-byte canonical re-encoding check. It rejects
unknown schema, wrong major types, indefinite-length arrays, non-preferred
integers, incorrect field lengths, tags, floats, trailing bytes and tick
rollback. A 345-byte synthetic envelope is pinned as a language-neutral test
vector.

**11/11 unit tests passed** with rustfmt and strict Clippy in [CI run #49755508522](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49755508522). This qualifies the canonical byte encoder/decoder model only. The
prototype deliberately does not implement SHA-256 digests, Ed25519, COSE,
membership manifests, quorum verification, state replay or production BFT.
The signature/container profile remains a specification and must be qualified
separately; canonical encoding alone is not authentication.

## 13. Implementation sequence

1. Review and freeze v1 field order and canonical encoding subset.
2. Publish language-neutral byte/digest test vectors.
3. Select a deterministic CBOR implementation or implement the restricted encoder/decoder against those vectors; never assume a general serde serializer is canonical.
4. Evaluate COSE_Sign with the EdDSA protected-header and key-ID profile.
5. Implement an independent certificate verifier before wiring voting into the committee model.
6. Add signature and membership-manifest verification to the committee model.
7. Add verified certificate as an asynchronous Holochain checkpoint receipt.
8. Benchmark real consensus adapters and multi-process transport.

No cryptographic library or production protocol is selected by this specification alone.
