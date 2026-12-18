# Preservation Semantic Recovery Reference

Dependency-free Rust reference for comparing declared essential properties across independently identified reader implementations.

## Purpose

The crate evaluates a representation profile and a trial receipt. It compares every mandatory essential property with a frozen expected value, checks reader-to-reader agreement, and verifies that the declared shared-dependency set matches an external independence assessment.

## Explicit boundaries

- This crate does not parse, render, decode, or migrate files.
- The receipt binds profile/object SHA-256 references, reader receipt IDs/digests, build identities, dependency declarations, independence-assessment references, and per-property observation IDs/digests/values.
- It validates digest and identifier syntax but does not verify object bytes, observation bytes, signatures, provenance, issuer identity, or independence-assessment authenticity. Those remain external verification responsibilities.
- It does not establish that the profile's selected properties are sufficient for a particular Designated Community.
- A PASS is conditional on the profile, expected values, reader evidence, and external qualification inputs.
- Semantic PASS does not imply bitstream integrity, authenticity, format conformance, accessibility, or migration approval.
- Missing or not-evaluated evidence never becomes PASS.
- Source retention remains required; migration authorization is always false.

## Supported v0.1 comparators

- Exact text
- Exact non-negative integer
- Exact boolean
- SHA-256 value comparison
- Non-negative integer with declared absolute tolerance

The integer tolerance is intended for fixed-scale measurements (for example, millipoints). The scale and unit are part of the frozen profile. This is not an image, audio, layout, or perceptual similarity metric.

## Local checks

From this directory:

- `cargo fmt -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --all-targets`

The repository workflow separately validates the Draft 2020-12 schema, fixture and independent Python oracle. The Python script is a development/qualification oracle, not a production dependency.

## Related owners

- Symtropy #7571 / PR #7572: Recovery Capsule and reader-replacement protocol.
- Symtropy #7636 / PR #7638: offline trust roots, cold-start and runtime closure.
- Symtropy #7582 / PR #7584: end-to-end recovery workloads and service receipts.
- Symtropy #7654 / PR #7656: preservation watch and intervention proposals.
- Symtropy #7703 / PR #7706: robust intervention planning.
- Symtropy #7707: semantic recovery programme.
- PREMIS 3.0 remains the preservation event/environment metadata model; this crate does not define a competing event ledger.
