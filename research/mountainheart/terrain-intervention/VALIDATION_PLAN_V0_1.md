# Validation plan — terrain-intervention reference v0.1

## Current validation state

This document defines the required local and CI commands. A source commit or queued workflow is not a test pass. Record exact commit SHA, toolchain, command, exit status, and log digest when execution becomes available.

## Required checks

1. `cargo fmt --check` — formatting.
2. `cargo test` — analytical fixtures and invalid-input rejection.
3. `cargo clippy --all-targets -- -D warnings` — lint gate.
4. Execute the CLI and parse stdout with a strict JSON parser.
5. Repeat the CLI twice and compare output bytes in the same toolchain/runtime.
6. Confirm conservation residual is below a documented tolerance for all fixtures.

## Independent reference checks

- Hand-derived constants for flat, constant cut, constant fill, and matching plane.
- Exact clipping result for the mixed-sign triangle case.
- Later: independently implement the same fixtures in a second language or compare with a trusted civil/GIS tool. Do not use this Rust implementation as its own oracle.

## Negative controls

- nx or ny below 2.
- nx*ny overflow.
- elevation count mismatch.
- zero, negative, NaN, or infinite grid spacing.
- NaN or infinite elevation.
- NaN or infinite design-plane coefficient.

Every negative control must fail explicitly; no silent coercion, fallback-to-zero, or dropped cell is allowed.

## Performance protocol

Performance is not a v0.1 acceptance claim. When benchmarked, publish hardware, OS, rustc, build profile, grid dimensions, number of triangles, warm-up policy, repetitions, median, p95, and peak memory. Separate parsing, validation, and numerical integration. Never compare debug and release timings or different grid resolutions as if equivalent.

## Acceptance criteria

- All analytical tests pass.
- Invalid input returns a typed error.
- CLI output parses as JSON and is byte-stable across repeated runs on the same build/runtime.
- Conservation residual is within 1e-10 m3 for unit-scale fixtures; larger-scale fixtures need a scale-aware tolerance.
- No claim is made about real terrain until cross-validation and uncertainty work are complete.
