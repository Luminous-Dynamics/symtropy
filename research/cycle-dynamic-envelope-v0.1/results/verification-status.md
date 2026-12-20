# Programme Status — Cycle Dynamic Envelope v0.1

**Snapshot:** 20 December 2026

## Current branch contents

- Dependency-free Rust analytic crate.
- Integer mass/first-moment aggregation and payload headroom.
- Longitudinal static/dynamic axle normal-load equations with positive-downhill convention.
- Separate front/rear friction-capacity screen.
- Reaction and ideal kinematic braking-distance decomposition.
- Downhill potential-energy allocation.
- Mission energy per successfully completed task, retaining all attempt energy.
- Deterministic finite scenario aggregator with separate evidence metadata, worst-margin scenario IDs and all-scenarios hard gate.
- 32 Rust unit tests authored: 20 original analytic-core tests, 3 mass-point-to-braking integration tests, and 9 finite-scenario-envelope tests.
- Frozen synthetic known-answer CSV and independent Python calculation verifier.
- Benchmark protocol, standards/industry map and scenario stress methodology.

## Independently checked

- Three frozen analytic braking vectors were reproduced with a separate Python calculation.
- Downhill/uphill static load-transfer directions were checked.
- Rear-contact zero-load boundary was checked.
- Input-order invariance, per-segment CG recomputation, evidence references and failure-retention contracts are covered by authored Rust tests; their execution still depends on Cargo CI.

## Not established

- Rust compile, rustfmt, Clippy or unit-test pass: unavailable locally because rustc/Cargo are not installed.
- Physical brake, tyre, handling, structural, fatigue or battery performance.
- Continuous robust safety across all interior parameter combinations.
- Probability of failure.
- EN 17860 conformity, certification, roadworthiness or South African legal classification.
- Any competitor superiority claim.

## Exact-head CI

The existing repository CI workflow has been extended to format, test and lint this standalone manifest, and to run the Python known-answer verifier on Linux. The exact PR-head run must pass before claiming software verification. Any unrelated workflow failure must remain distinct from this package's checks.
