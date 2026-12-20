# Verification Status — Cycle Whipple Reference v0.1

**Snapshot:** 20 December 2026

## Authored

- Standalone dependency-free Rust crate.
- Canonical 2x2 coefficient matrices and 4x4 A / 4x2 B state-space conversion.
- Characteristic quartic from the canonical matrix pencil.
- Whipple 24-field physical-parameter conversion to M, C1, K0 and K2.
- 13 authored Rust unit tests: 9 canonical-model tests and 4 physical-parameter tests.
- Published eigenvalue fixture at 0, 2, 5 and 8 m/s.
- Independent standard-library Python verification of both characteristic roots and the 24-parameter physical mapping.
- Exact-scope GitHub Actions workflow for Rust 1.96.0 formatting, tests, Clippy and both Python verifiers.

## Independently checked during authoring

- Quartic roots reproduce the public eigenvalue sets at 0, 2, 5 and 8 m/s within the declared 0.03 s^-1 root tolerance, reflecting public values rounded to 3 decimals.
- 24-field physical parameter mapping independently produces maximum matrix-entry errors versus the rounded canonical matrix table of M 0.0005, C1 0.0018, K0 0.0010 and K2 0.0044.
- Derived physical-parameter state-space values were calculated independently and frozen in Rust known-answer tests.

## Exact-head CI

The Rust source was formatted by the repository's pinned Rust 1.96.0 rustfmt workflow. The dedicated PR workflow must still pass formatting, 13 Rust tests, Clippy and both independent Python verification scripts before the crate is described as software-qualified.

## Not established

- A cargo-cycle model with cargo, battery, rider, passenger or trailer bodies.
- Nonlinear tire/contact, roll/yaw, steering and rider-control validation.
- Brake/thermal or obstacle dynamics.
- Physical bicycle/cargo-cycle tests.
- Standards conformity, safety case, roadworthiness or certification.
- Product superiority or any measured rider-population result.

The canonical Whipple model is a mathematical benchmark anchor, not proof that a cargo-cycle design is safe or dynamically superior.
