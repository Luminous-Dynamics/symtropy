# Verification Status — Cycle Dynamic Envelope v0.1

**Snapshot:** 20 December 2026

## Authored

- Standalone dependency-free Rust crate.
- 18 Rust unit tests covering exact mass aggregation, payload headroom, static and dynamic axle-load relationships, downhill/uphill grade effects, rear-lift boundary, axle-specific friction screening, stopping-distance decomposition, descent-energy allocation, mission normalization and negative controls.
- Three frozen synthetic braking vectors.
- Independent Python arithmetic verifier.
- Dedicated GitHub Actions workflow for formatting, Cargo tests, Clippy and independent vector verification.
- Benchmark protocol, standards/industry map and explicit ownership boundaries.

## Verified in this environment

- Three frozen synthetic braking vectors independently reproduced using a separate Python calculation.
- Downhill/uphill static load-transfer direction checked independently.
- Rear-contact zero-load boundary independently checked.
- Exact branch files and commit are available in the public repository.

## Not verified

- Rust compilation, rustfmt, clippy and Cargo unit-test execution: neither `rustc` nor `cargo` is installed in this environment.
- GitHub Actions workflow execution: pending after PR creation.
- Physical braking, axle reactions, frame/fork/wheel/rack strength, fatigue or tire friction.
- Any conformity to EN 17860 or another standard.
- Any product superiority claim.
- South African public-road approval.

## Correction record

An independent moment-balance review corrected the downhill grade sign in the front normal-load equation before PR creation. Under the declared convention (positive x points toward the front contact patch and positive grade means the front is downhill), gravity's along-slope component shifts static normal load toward the front. The rear-wheel-lift deceleration limit was corrected consistently. Three tests were added for downhill/uphill monotonicity and the rear-lift boundary. The frozen downhill vector was recomputed and the independent verifier cross-check passed.

## Promotion rules

A queued CI run, missing toolchain or unavailable runner is not a pass. Do not weaken gates to obtain a green result. The exact PR head must pass Rust formatting, unit tests and Clippy before this package is described as software-verified.

Physical promotion requires a separate approved test plan, calibrated instruments, exact test-article identities and independent safety review. Synthetic vectors remain synthetic permanently.
