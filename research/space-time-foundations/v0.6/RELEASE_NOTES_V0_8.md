# SSRB v0.8.0 release notes

- CR-015 reproduces the published 2D maximal-chain distribution at N=50 and N=100 using 300 and 100 fixed-N binomial sprinklings.
- Adds 30 order-only path features covering exact path spectrum, shared path events, path participation and interval-conditioned summaries.
- Constructs an exact full-path-histogram counterexample: a 231-event disjoint-chain poset mimics the spectrum of a 20-event sprinkling, while path sharing and interval abundance differ.
- Same-split ablation: CR-014 baseline 179/192 positives, path-only 178/192, joint 182/192; all reject 576/576 instances from four known negative families. Not leave-one-family-out.
- RFC 0008 prioritizes sealed generator-family validation, 500+ calibration examples, multi-scale flow and PyCauset differential comparison.
- Local validation: 42 Python tests and byte-compilation pass; N=128 and N=256 ablation batches replay byte-identically. Rust toolchain unavailable; no Rust result is claimed.
