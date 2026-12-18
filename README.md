# Decision Input Certificate v0.1 — research reference

This increment extends the actor-exposure frontier into a proof-carrying decision-input contract. It provides a small reference verifier and explicitly synthetic fixtures. It is not production PKI, a database adapter, a SCITT implementation, or evidence of human comprehension.

## The distinction this makes executable

| State | Meaning | What it does not prove |
|---|---|---|
| `ELIGIBLE_BY_TIME` | Origin, collector-observed, and durable-commit times are no later than the declared decision time. | That the row was in a particular read snapshot. |
| `PRESENT_IN_DECISION_SNAPSHOT` | A trusted snapshot provider signed a manifest containing the exact row digest under a pinned snapshot token. | That the policy consumed the row. |
| `CONSUMED_BY_POLICY` | A trusted policy runner signed the ordered input row IDs and root for a specific run, build and snapshot. | That the policy was correct, appropriate or truthful. |
| `LATER_CORROBORATED` | The event is asserted to have occurred by decision time but collector observation or durable commit happened after it. | Historical online availability. |
| `EXCLUDED` | The event is after the decision time. | Any inference about what an actor otherwise knew. |
| `UNRESOLVED` | Required timing evidence is absent or ambiguous. | Positive eligibility. |

The verifier only upgrades to `PRESENT_IN_DECISION_SNAPSHOT` and `CONSUMED_BY_POLICY` after validating the relevant trusted Ed25519 signatures. `ELIGIBLE_BY_TIME` is not labelled “known”.

## Quick verification

```bash
python -m pip install -r requirements.lock
python tools/decision_input_certificate.py \
  --certificate fixtures/synthetic-decision-input-certificate.json \
  --trust-store fixtures/synthetic-trust-store.json
python -m unittest discover -s tests -p 'test_*.py' -v
```

The deterministic signing keys used by `build_synthetic_fixture.py` are test-only public material. Never use them for real evidence. The verifier pins the exact trust-store version and canonical digest inside the certificate and rejects silent substitution. The trust store remains an out-of-band root of trust: this prototype does not authenticate its distribution or provision keys.

## Certificate boundaries

The certificate binds:

- decision ID/time and policy build digest;
- query, transformation and schema digests;
- backend, snapshot token, database clock time, read time, projection digest and record manifest root;
- Ed25519 snapshot-provider attestation over the exact manifest metadata;
- evidence candidate records, with occurrence / collector observation / durable commit times;
- ordered policy input record IDs and digest root;
- Ed25519 policy-run receipt over decision, policy build, query/schema, snapshot token, run ID, execution time and input root;
- canonical certificate digest and independently recomputed per-record assessments;
- the exact trust-store version and canonical digest used by the verifier.

The snapshot clock time must equal the decision time for this fixture profile; the snapshot must have been read no later than policy execution; and the policy execution time must equal the decision time. A future backend adapter may define different clock semantics, but it must specify and test them rather than silently relaxing these gates.

## Canonicalization profile

`canonical_bytes` implements a deliberately restricted Symtropy JSON profile: ASCII object keys, NFC strings, safe-range integers (±(2^53−1))/booleans/null only, strict RFC 3339 timestamps, sorted object keys, UTF-8, no insignificant whitespace, duplicate JSON keys rejected at load time. This is **not a full RFC 8785 JCS implementation**. The profile is versioned and hashed as part of the certificate semantics. Cross-language interoperability must wait for a full RFC 8785 implementation or another formally standardized canonical encoding and published test vectors.

## Verification claim ceiling

A `verified=true` result means:

1. certificate digest matches its canonical body;
2. snapshot manifest root recomputes;
3. snapshot-provider signature validates against the supplied trust store and its role/time policy;
4. policy input root recomputes from the ordered records;
5. policy-run signature validates and binds the same decision, policy build, schema, snapshot token, solver run and input root;
6. the per-record assessments match the independently recomputed dispositions.

It does **not** independently query XTDB, prove a token's semantics, prove a signing time with a trusted timestamp authority, authenticate the trust-store source, enforce key rotation/recovery policy, implement SCITT receipt validation, prove execution in a trusted runtime, establish the truth of the underlying claims, or establish human cognition. Those require backend-specific adapters, external trust anchors, trusted timestamp/transparency infrastructure, operational controls and independent deployment evidence.

## Local results — 18 December 2026

- 46 adversarial unit tests pass.
- Synthetic certificate CLI verification passes.
- Ed25519 invalid signature, unknown key, wrong role, expired key and revoked-key cases reject.
- Snapshot-token, manifest, row payload, policy-input root and assessment tampering reject.
- Merkle inclusion proofs cross-check across small trees.
- 100 warm runs on a four-record synthetic certificate: p50 1.345 ms, p95 2.923 ms, p99 4.782 ms.
- Component scale-path single pass: 100 records 5.616 ms; 1,000 60.390 ms; 10,000 547.992 ms; 100,000 5,103.256 ms.

The 100-sample latency distribution is only for the four-record end-to-end synthetic certificate. Scale figures are one-pass canonical record hashing, sorting, Merkle-root construction and a capped 100-record policy-root sample. A separate generated-leaf test measured 100,000 Merkle leaves in 4,858 ms with 2,934 bytes traced peak allocation for the fold primitive alone. The complete verifier still parses/retains its input document and is not O(log n) memory. These are not end-to-end p95 measurements and are not compared against a live database or commercial platform. See `benchmarks/LOCAL_BENCHMARK_2026-12-18.json`.

## Next qualification work

1. Implement an XTDB adapter that captures and reuses an actual `SNAPSHOT_TOKEN` plus `CLOCK_TIME`, exports the exact projection manifest and independently re-runs it from the same basis.
2. Add a Datomic `as-of` comparator and a relational SQL transaction-time/valid-time comparator.
3. Replace the restricted canonicalization profile with a full RFC 8785 implementation and cross-language vectors.
4. Integrate signed statements and SCITT-style transparency receipts; independently verify service identity, receipt structure and inclusion proof.
5. Bind the certificate to a real solver invocation and output decision receipt.
6. Port the stable semantics to Rust and run million-record adversarial scale benchmarks.

Issue tracking: Symtropy #8225 (certificate architecture) and the new XTDB adapter issue created for this follow-on.
