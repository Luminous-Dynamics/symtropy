# Execution status — Decision Input Certificate v0.1

- Reference verifier: implemented (Python, Ed25519 signed snapshot + policy-run attestations).
- Synthetic fixture generation: implemented; private test seeds are public test-only material.
- Ed25519 role, validity-window and revocation checks: implemented.
- Snapshot manifest root: implemented with RFC 9162-style domain-separated Merkle tree hashing.
- Merkle inclusion proof builder/verifier: implemented and cross-checked against an independent recursive tree-hash oracle for 1–32 leaves.
- Policy input root: computed over ordered post-projection policy_input payloads, separate from full evidence record digests.
- Trust context: exact version + canonical digest bound in certificate; out-of-band root authenticity not implemented.
- Canonical profile: restricted ASCII-key/NFC/safe-integer/RFC3339 profile; full RFC 8785 JCS not implemented.
- Malformed-input handling: safe integer overflow, malformed timestamps, manifest rows, trust entries and unhashable input IDs rejected fail-closed.
- Snapshot token / clock / read-time checks: implemented in the certificate profile.
- Adversarial tests: 46/46 pass locally.
- Python byte-compilation: pass.
- Draft 2020-12 certificate and trust store schema validation: pass.
- Synthetic CLI verification: pass.
- Benchmark: 100 warm full-verifier samples on a 4-record synthetic certificate; component scaling to 100,000 records; 100,000-leaf streaming Merkle fold traced at 2,934 bytes peak for that primitive; results in benchmarks/LOCAL_BENCHMARK_2026-12-18.json.
- Live XTDB adapter: not implemented.
- Full RFC 8785 JCS implementation: not implemented (current profile is deliberately restricted).
- SCITT receipt / transparency-service verification: not implemented.
- Trusted timestamp service, PKI, key rollover ceremony and trust-store distribution: not implemented.
- Rust port: not started.
- Live policy-runner integration: not performed.
- Real actor exposure data / Gauteng application: none; no actor-level knowledge claim.
- SOTA or vendor performance win: not established.

No production guarantee or cognition claim is made.
