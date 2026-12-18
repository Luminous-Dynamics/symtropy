# AERO Source Receipt Content Commitment v0.1

**Status:** draft research hardening increment, stacked on source-universe attestation PR #7994. Synthetic fixtures only. Not an approved aerospace assurance method.

## Purpose

The source-universe adapter already checked inventory, exclusion, page and Merkle commitments. It also carried `OwnerReceipt.receipt_sha256` and `Reconciliation.receipt_sha256`, but the original evaluator only checked that those values were 64 lowercase hexadecimal characters. It did not recompute either digest from the corresponding receipt body.

That left security-relevant fields outside the advertised receipt commitment. A mutation to owner status, authority effectivity or chronology, or to observer identity, status or reconciliation counts could retain the old digest. Other semantic checks might catch selected changes; they did not make the receipt digest a content binding.

This increment makes the receipt digests actual content commitments.

## Canonical bodies

Each body is a JSON serialization of an explicit Rust struct. Its fields appear in this exact order:

1. `schema`: a receipt-body-specific version identifier;
2. `canonicalization_profile`: `rust-serde-json-struct-order-v1`;
3. every field of the relevant receipt in Rust struct declaration order;
4. no `receipt_sha256` field (to avoid self-reference).

The owner body schema is `AeroSourceUniverseOwnerReceiptV0_1`. Its content fields are:

- status, owner namespace, source-system reference, scope ID, claim ID;
- subject and configuration references;
- query, projection-profile and exclusion-policy commitments;
- snapshot reference;
- page-manifest, inventory-manifest, inventory-root and exclusion-manifest digests;
- inventory and exclusion counts;
- sequence start and end;
- receiver first-seen time;
- authority effective-from and effective-until times.

The observer body schema is `AeroSourceUniverseReconciliationV0_1`. Its content fields are:

- status, observer namespace, source-system reference and snapshot reference;
- query, projection-profile and exclusion-policy commitments;
- page-manifest, inventory-manifest and exclusion-manifest digests;
- matched, owner-only and observer-only counts;
- receiver first-seen time.

The Rust reference functions `owner_receipt_sha256` and `reconciliation_sha256` serialize those typed bodies with `serde_json` and hash their UTF-8 bytes with SHA-256. The Python CI oracle independently constructs ordered dictionaries and serializes them with compact UTF-8 JSON. It does not invoke the Rust code or deserialize Rust-produced body bytes.

## Known-answer vectors

For the committed synthetic fixture, the expected values are:

| Receipt | SHA-256 |
|---|---|
| Owner receipt | `49211ce06357e10eab2986f9ab52a8ac7a5ebf1b05a53539c283097e7273979c` |
| Observer reconciliation | `59e75efb611cec5c867b0f91a2b043b5d5618816b7e8cabddb3dbf1ea82e6d69` |

These are deterministic fixture vectors, not field performance results.

## Admission semantics

The evaluator recomputes each digest before using receipt semantics. A stale or malformed content commitment is `REJECTED`. This takes precedence over otherwise plausible receipt status, authority interval, first-seen chronology or reconciliation values.

A legitimate semantic change must produce a new digest. The test suite therefore distinguishes:
- change a body field but retain its old digest → `REJECTED`;
- change a first-seen time, recompute the digest, and make it later than the historical cutoff → `UNVERIFIED`;
- change the owner status to `UNVERIFIED`, recompute the digest → `UNVERIFIED`.

This distinction prevents integrity failures from being misclassified as ordinary missing/late evidence.

## Content integrity is not authenticity

A digest proves only that the declared digest matches the supplied body under this serialization profile. Anyone able to rewrite the body can also recompute an unkeyed SHA-256 digest.

This increment does **not** authenticate an issuer, verify a signature, establish a trust anchor, authorize a role, establish delegation, check historical revocation, or prove that owner and observer are operationally independent. Those are separate admission properties and remain owned by #8017 and the independent failure-domain work. A content-valid receipt must not be treated as an authenticated or authorized receipt unless the separate trust-admission boundary qualifies it.

It also does not prove the source inventory is complete in the real world, that a source owner is truthful, that the declared query is semantically complete, or that any physical condition exists.

## Adversarial controls

The Rust tests and Python oracle add stale-body controls for every owner and observer receipt field, including status, identities, commitments, counts, chronology and authority effectivity. The prior page, inventory, exclusion, Merkle, cursor, sequence and independent-reconciliation cases remain in scope.

The Python mutation corpus also includes:
- changing the digest field itself;
- a late owner receipt with a freshly computed digest;
- a late observer receipt with a freshly computed digest;
- a semantically unverified owner status with a freshly computed digest.

Generated per-field mutations are deterministic regression controls. They are **not** independent statistical episodes and must not inflate benchmark sample size.

## Benchmark contribution

Add a receipt-integrity arm to the additive IAB benchmark. Report, separately:
- stale-body mutation false acceptance rate;
- rejection rate for malformed/missing digest and unsupported schema/profile;
- valid-receipt false rejection rate;
- Rust/Python known-answer parity;
- mutation coverage by typed field;
- runtime and allocation overhead;
- behavior under legitimate recomputation and historical cutoff changes.

The holdout must include independently authored owner/observer receipt implementations and independently adjudicated episodes. Do not count multiple mutations of one generated fixture as independent trials. A target of zero accepted stale-body episodes over 2,995 independent negative episodes gives an approximate one-sided 95% upper bound of 0.1% (exact binomial bound should be reported); this is a proposed target, not an achieved result.

## Compatibility and versioning

The work is on an unpublished draft v0.1 branch. Before any external adoption or stable release, freeze the exact canonicalization profile, field order, body schema identifiers, integer and Unicode handling, and golden vectors. Any change to those rules requires a new profile/schema version rather than silently reinterpreting old digests.

## Reproduction

```bash
python tools/aero/validate_source_universe_attestation.py
cargo test --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual
cargo clippy --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual --all-targets -- -D warnings
```

No local Cargo result, exact-head hosted result, signature validation, source-system integration result, or physical verification is claimed by this document.
