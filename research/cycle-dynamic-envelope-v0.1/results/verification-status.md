# Verification Status — Cycle Dynamic Envelope v0.1

**Snapshot:** 20 December 2026

## Authored

- Standalone dependency-free Rust crate.
- 18 Rust unit tests covering the analytic function families and negative controls.
- Three frozen synthetic braking vectors, including downhill axle-load and rear-contact controls.
- Independent Python arithmetic verifier.
- Benchmark protocol, standards/industry map and explicit ownership boundaries.

## Verified in this environment

- Python independent arithmetic verifier: expected to be run locally in the container before the commit is promoted.
- Formula calculations cross-checked with a separate numerical notebook during authoring.
- Source is designed with no external Rust dependencies and no root workspace changes.

## Not verified

- Rust compilation, rustfmt, clippy and Cargo unit-test execution: Rust toolchain is not installed in this environment.
- Physical braking, axle reactions, frame/fork/wheel/rack strength, fatigue or tire friction.
- Any conformity to EN 17860 or another standard.
- Any product superiority claim.
- South African public-road approval.

## Promotion rules

A queued CI run, missing toolchain or unavailable runner is not a pass. Do not weaken gates to obtain a green result. The exact branch head must pass Rust formatting, unit tests and clippy before this package is described as software-verified.

Physical promotion requires a separate approved test plan, calibrated instruments, exact test-article identities and independent safety review. Synthetic vectors remain synthetic permanently.


## Formula correction before PR

An independent moment-balance review found and corrected the downhill grade sign in the front normal-load equation. Under the declared convention (positive x points toward the front contact patch and positive grade means the front is downhill), gravity's along-slope component shifts static normal load toward the front. The rear-wheel-lift deceleration limit was corrected consistently. Added downhill/uphill metamorphic checks and a zero-rear-load boundary test. The frozen downhill vector was recomputed and the independent Python verifier was updated.

This correction is recorded before any review/merge. The initial commit remains in branch history; the current branch head contains the correction.
