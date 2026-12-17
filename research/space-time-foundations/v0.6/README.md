# Symtropy Space-Time Foundations — Research package v0.8.0

CR-015 extends the causal-order research line with maximal-chain path spectra, path-sharing observables, interval-conditioned path profiles, a published 2D baseline reproduction, and an executable exact-spectrum adversary. It retains the v0.5–v0.7 evidence, including finite-window link-profile controls (CR-011/012), coordinate-firewalled link identity parity (CR-013), a local d'Alembertian source audit (CR-010), and calibrated order-only inference (CR-014).

## Executed CR-015

- Reproduced the Aghili–Bombelli–Pilgrim 2D path-length expectation using fixed-cardinality binomial Minkowski sprinklings: 300 instances at N=50 and 100 at N=100.
- Peak positions match at 9 and 12. Simulated mean-curve FWHM is 4 vs analytic 5 at N=50, and 6 vs 6 at N=100. Relative L1 curve errors are 14.09% and 4.38%.
- Added 30 order-only path features: exact boundary path-spectrum dynamic programming, path sharing/participation and interval-conditioned path profiles.
- Constructed a non-manifoldlike disjoint-chain poset with an exact full maximal-path histogram match to a 20-event sprinkling: 50 paths in both, but 231 vs 20 events and expected shared interior path nodes 0.0924 vs 1.386.
- On a same-split, four-known-family challenge, CR-014's 21 features cover 179/192 positives; path-only covers 178/192; combined 51 features cover 182/192. All three reject 576/576 tested negatives.

## Interpretation and limits

This is an order-only model-adequacy screen under fixed-cardinality, flat-Minkowski binomial references. The four negative generator definitions are known; only challenge instance seeds are new. It is not leave-one-generator-family-out validation. The analytic path recursion is evaluated with exact rational arithmetic, but its derivation uses a leading-order small-neighbourhood approximation. A compatible candidate is not proof of manifold-likeness. No curved-spacetime or quantum-gravity claim is made.

## Research strategy

RFC 0008 specifies the next paradigm: move from a single scalar manifold-likeness score to a cross-observable consistency system; use sealed, independently implemented adversaries; test stability across nested scales; distinguish Poisson and fixed-N binomial sampling; and compare identical relation matrices against PyCauset and an independent oracle. These are proposed validation gates, not achieved claims.

## Validation

42 local Python tests pass and byte-compilation passes. CR-015 N=128 and N=256 ablation batches were independently replayed byte-identically. The full source and per-instance evidence are in the local release; GitHub CI remains a separate check. Rust/Cargo/rustfmt/Clippy were not run because the authoring environment lacks the Rust toolchain.

See CR015_PATH_SPECTRUM_AND_INTERVAL_PROFILES.md, CR014_JOINT_ORDER_ONLY_INFERENCE.md and RFC_0008.md.
