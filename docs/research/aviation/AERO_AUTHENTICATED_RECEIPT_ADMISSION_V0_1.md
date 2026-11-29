# AERO Authenticated Receipt Admission v0.1 — Design Contract

**Status:** Draft research/design contract. This document identifies an admission-boundary requirement for proof-carrying composition. It does not implement signature verification, key management, certificate validation, trusted timestamping, cryptographic proofs, or authority approval. No CI or independent security-review result is claimed.

**Parent integration:** #8012  
**Tracking issue:** #8017  
**Related work:** #7898, #7909, #7901, #7896, #7922

## 1. Purpose and central distinction

AERO composes independently produced assurance propositions. Composition is only meaningful if the consumer can establish both:

1. **What was asserted:** the exact claim-scoped proposition, result, inputs, policy and predecessor commitments.
2. **Why the assertion is admissible:** the origin and authority of the issuer, the verifier/tool identity, the applicable trust policy, and the receipt's validity at the selected historical cutoff.

A content digest addresses integrity relative to bytes. It does not establish who created those bytes. A field such as `receipt_verification_status = VERIFIED` is only an assertion unless a trusted verifier is the only component able to construct the accepted type.

The design invariant is:

> Untrusted serialized data cannot directly become a composition-eligible assurance receipt.

The receipt admission layer must authenticate the envelope, issuer, delegated role, policy, scope and chronology before the composition kernel can consume the component result. Composition still validates its own proposition, scope and predecessor graph; cryptographic admission does not replace semantic verification.

## 2. Threat model

The admission boundary must address accidental, malicious and operational failures, including:

- a caller fabricates a receipt, recomputes SHA-256 and labels it VERIFIED;
- a genuine signer signs a statement outside the signer's role or delegation;
- a valid receipt is substituted across claims, subjects, configurations, operating envelopes or decision contexts;
- a valid receipt is replayed after expiry, revocation, supersession or trust-policy change;
- an issuer's key is compromised but the compromise interval is unknown;
- a trusted receipt payload is paired with the wrong verifier build, invocation, dependency lock or source cut;
- trust anchors or authority policies are rolled back or silently downgraded;
- an action is marked PERMITTED without a claim- and action-specific authorization;
- a bounded owner-hosted or privacy-preserving proof is misrepresented as full independent replay;
- a proof is valid for an incomplete or selectively committed source universe.

The threat model must distinguish cryptographic integrity, issuer authentication, authority, semantic correctness, source completeness, measurement validity and physical truth. Passing one category must never imply another.

## 3. Receipt envelope profile

Evaluate a versioned signed-envelope profile using [DSSE](https://github.com/secure-systems-lab/dsse) and [in-toto Attestation Statements](https://github.com/in-toto/attestation). These are candidate interoperability formats, not an automatic selection of trust roots, signature algorithms or engineering assurance policy.

A canonical statement should bind at least:

- statement schema and predicate type;
- exact subject digest and media/serialization profile;
- receipt identifier and component kind;
- claim ID, subject, configuration, operating envelope and decision-context digest;
- decision cutoff and explicit replay mode;
- result digest and reason-code manifest;
- required predecessor component kinds and their result digests;
- source-owner namespace, producer identity and declared authority role;
- verifier source revision, build digest, dependency-lock digest and invocation profile;
- source cut, query/IR/catalogue commitments where relevant;
- trust-policy snapshot and issuer-delegation manifest digests;
- receiver-first-seen time, issuer effectivity interval and supersession/revocation references;
- disclosure class and the precise assurance ceiling.

The envelope verifier must authenticate the signature over the exact payload type and payload bytes. It must reject unknown critical fields, unapproved algorithms, malformed encodings, duplicate identities and ambiguous canonicalization. Domain separation and versioned canonicalization are mandatory for every digest profile.

A DSSE/in-toto envelope proves only that an accepted key signed a statement over exact bytes. Whether that key is trusted for this role, claim, source and time is a separate policy decision. Whether the statement's engineering content is true is separate again.

## 4. Trust anchors, roles and delegation

The trust-policy snapshot must be an authenticated, versioned artifact. It should contain:

- trust-anchor identities and permitted key/certificate profiles;
- principal and organization namespaces;
- role identifiers and role-to-claim/source permissions;
- delegation chains, depth limits and delegator authority;
- validity intervals, rotation and supersession links;
- revocation/suspension events and their effective and first-known times;
- threshold or multi-party signing requirements where mandated;
- permitted receipt schemas, predicate types, verifier profiles and disclosure classes;
- policy rollback / downgrade protections.

A signer is not authorized merely because its key is trusted. The verifier must resolve the signer to an authenticated principal and then resolve that principal's authority to the exact role, claim, subject, configuration, source and intended use.

Unknown signer, unknown delegation or incomplete trust history yields UNVERIFIED/INCOMPLETE, not VERIFIED. Conflicting or invalid signatures, invalid delegation and explicit revocation at the relevant cutoff yield REJECTED.

## 5. Historical trust and bitemporal evaluation

AERO needs two separate clocks for trust decisions:

- **Effective time:** when a key status, role, delegation, revocation or policy was valid in the governed world.
- **Knowledge time:** when the verifier or receiving organization first knew or recorded that event.

Every verification result binds the selected `as_known_at` cutoff and the trust-policy snapshot used. No later receipt may silently backfill an earlier historical state.

For a later-discovered compromise, the verifier must not assume the key was uncompromised before the discovery time. If the compromise interval cannot be established from trustworthy evidence, historical admission is indeterminate for the affected interval. Policy must specify when a receipt remains historically admissible, when it is invalidated, and when re-verification is mandatory.

Revocation is not deletion. Preserve the signed receipt and append a separately authenticated revocation/supersession event so historical replay can explain both the earlier decision and later knowledge.

## 6. Non-forgeable verifier boundary

The Rust API should use private-constructor typestate. Names are illustrative:

- `UntrustedReceiptEnvelope`: untrusted bytes parsed under a strict schema.
- `SignatureVerifiedEnvelope`: exact payload signature verified against an identified cryptographic key.
- `AuthorizedReceipt<Profile>`: signer, delegation, role, source, scope, trust snapshot and chronology verified for the specified profile.
- `AdmittedComponent<Profile>`: the component-specific semantic validator has accepted the verified receipt and its result commitments.

Only the verification module may construct the verified types. They must not implement public deserialization from untrusted JSON, and callers must not be able to set a public VERIFIED flag. The composition kernel should accept only the profile-appropriate admitted type or a sealed internal representation derived from it.

The implementation must also define the process boundary: if verification happens in a separate service or process, the resulting typed boundary must itself be protected by authenticated IPC, capability isolation or an equivalent narrowly scoped mechanism. A private Rust constructor alone does not defend against a compromised caller process or unsafe code.

Retain the original envelope and verifier report so a later independent verifier can repeat admission under the same trust snapshot.

## 7. Authority-issued policy and action receipts

The same provenance rule applies to policies. These inputs must not be caller-controlled booleans or lists:

- source relation-mapping policy;
- query-independence policy;
- observer requirements;
- trust-policy snapshots;
- hard-gate classifications;
- disclosure policy;
- EVSI action permission.

Policy receipts must bind issuer, role, policy schema/version, exact policy digest, claim/domain scope, effective interval, first-seen time and trust snapshot. Missing material failure-domain identities are UNKNOWN, not proof of independence. Shared dependencies must be disclosed and assessed under the authenticated policy.

A permitted evidence-acquisition recommendation must carry a separately admitted action-authorization receipt bound to the principal, owner, action, purpose, target obligation, catalogue entry, claim, configuration, decision context, resource restrictions and validity interval. The word PERMITTED in the recommendation payload is not authorization.

The EVSI result remains advisory. The recommendation's before/after assurance-state digests must equal the same committed state digest. It cannot create an evidence receipt, mutate assurance state, trigger acquisition, authorize physical work or grant engineering acceptance.

## 8. Disclosure and replay classes

Preserve the distinct modes already defined by #7898 and integrate #7909's research without collapsing their assurance ceilings.

| Mode | What the consumer may establish | What it does not establish by itself |
|---|---|---|
| FULL_DISCLOSURE_REPLAY | Consumer can replay the declared check over disclosed, committed bytes | Truthfulness or completeness of the source owner's universe |
| AUTHORIZED_SOURCE_REPLAY | Consumer can replay under an authenticated access grant | Unrestricted access or physical truth |
| OWNER_HOSTED_VERIFIER_RECEIPT | An authenticated owner-bound verifier reports a bounded result | Independent reconstruction of undisclosed source semantics |
| PRIVACY_PRESERVING_PREDICATE_PROOF | The declared computation was performed over a witness consistent with its commitment, under the proof system's assumptions | Source completeness, input truth or correctness of the predicate specification |
| DIGEST_ONLY | Artifact identity/integrity pointer | Semantic verification or evidence admission |
| WITHHELD_OR_UNAVAILABLE | The artifact is unavailable or withheld | Any positive evidence proposition |

A disclosure class may not be upgraded by presentation logic or downstream composition. The admitted class and its limitations must travel in the component receipt and final capsule.

## 9. Composition integration

The eight-component v0.1 composition profile remains closed. This work changes the trust boundary for its inputs; it does not allow new components to be added ad hoc or modify the existing authority ceiling.

Before composition:
1. verify the envelope and exact payload;
2. verify key identity and delegation;
3. evaluate role, source and claim scope;
4. evaluate the historical trust snapshot, effectivity, revocation and first-seen chronology;
5. verify the verifier build/invocation profile;
6. validate component-specific semantics and predecessor commitments;
7. construct an admitted component;
8. compose only the exact eight profile components under the matching claim/configuration/context.

The maximum positive disposition remains `READY_FOR_AUTHORITY_REVIEW`. This is evidence-package readiness only. It is not engineering acceptance, certification, physical truth, global dependency completeness or permission to perform work.

## 10. Adversarial benchmark plan

Freeze independent root-cause families before evaluating implementations:

1. forged receipt with a recomputed valid content hash;
2. unknown signer or untrusted trust anchor;
3. trusted signer with wrong role or source delegation;
4. wrong claim, subject, configuration, operating envelope or decision context;
5. expired, revoked, suspended or superseded key;
6. historical revocation known only after the selected cutoff;
7. unknown compromise interval;
8. trust-policy substitution, rollback or algorithm downgrade;
9. threshold signature set below policy;
10. wrong payload type or altered payload bytes;
11. verifier binary, source, lockfile or invocation substitution;
12. receipt replay across claim or historical cut;
13. caller attempts to construct/deserialize verified typestate;
14. PERMITTED action without an action-specific authorization receipt;
15. owner-hosted receipt promoted to FULL_DISCLOSURE_REPLAY;
16. sound bounded proof over an incomplete source commitment.

For each family, freeze positive, negative and boundary fixtures. Use an independently implemented oracle and a blinded holdout. Variants generated from one root cause are not independent operational episodes.

## 11. Acceptance targets

- Zero false admissions for forged, unauthorized, out-of-scope, expired, revoked, downgraded or replayed receipts in the frozen challenge corpus.
- 100% detection of frozen trust-boundary mutations, otherwise explicit abstention.
- No caller-controlled VERIFIED, AUTHORIZED or PERMITTED state transition.
- Exact replay for disclosed capsules with pinned verifier build and trust snapshot.
- No historical backfill of knowledge, authority or revocation events.
- No disclosure-class upgrade without the corresponding replay/proof.
- Zero EVSI assurance-state mutations and zero physical-work authority escalation.
- Deterministic, inspectable reason codes and retained source envelopes for every result.

Operational failure-rate claims must use independently adjudicated engineering episodes and report one-sided confidence bounds. Generated mutants and repeated runs of the same root cause do not increase the independent episode denominator.

## 12. Implementation sequence and exit criteria

1. Finalize the receipt, trust-anchor, delegation and revocation schemas.
2. Threat-model trust-root bootstrap, verifier isolation, timestamp source and compromise handling.
3. Implement signature-envelope verification and private-constructor typestate.
4. Authenticate policy snapshots and signer-to-role delegation.
5. Bind action-specific authorization into the existing EVSI path (#7896/#7922).
6. Integrate with #8012 without weakening its component set, predecessor graph or authority ceiling.
7. Add implementation-diverse verification, frozen mutations and clean-room capsule replay.
8. Obtain independent cryptographic/security and domain review before any compliance-supporting intended use.

Exit requires exact-head Rust/schema/oracle/format/Clippy CI, independent review of cryptographic and trust-policy design, and clear disclosure of what remains owner-hosted, undisclosed or unverified. No certification or qualification level is implied.

## 13. Non-goals

This contract does not select a particular CA, timestamp authority, signature algorithm, zkVM, SNARK/STARK system or key-management product. It does not claim that a signature proves engineering correctness, that a zero-knowledge proof proves the source universe complete, or that a deterministic receipt establishes physical truth. Those claims require separate evidence and responsible authority decisions.
