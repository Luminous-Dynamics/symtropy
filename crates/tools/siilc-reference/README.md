# SIILC stochastic event reference

A dependency-free Rust reference model for issue #8100. It defines typed stochastic event addresses, structural capability checks, bounded reservations, event lifecycle transitions, coupling-plan reference checks, transactional RNG counter observations, receipt verification interfaces, and output-release verification interfaces.

## Isolation

This crate contains its own workspace declaration and is intentionally not a member of Symtropy's root Bevy/physics workspace. Run it directly:

    cargo fmt --manifest-path crates/tools/siilc-reference/Cargo.toml -- --check
    cargo test --manifest-path crates/tools/siilc-reference/Cargo.toml --locked
    cargo clippy --manifest-path crates/tools/siilc-reference/Cargo.toml --all-targets --locked -- -D warnings
    cargo run --manifest-path crates/tools/siilc-reference/Cargo.toml --locked --bin siilc-conformance

## Security and evidence boundary

- StructuralGrantVerifier checks declared scope only. It does not authenticate a principal, credential, signature, or policy decision.
- CouplingPlanAuthority, ReceiptVerifier, and OutputReleaseVerifier are dependency-injection boundaries. The reference crate does not implement cryptography or issue grants.
- BudgetTracker is an in-memory, single-process model. Its validate-before-mutate behavior is not a multi-process or distributed quota implementation.
- The event journal is an in-memory projection fixture, not a durable ledger.
- Counter observations do not prove that an engine reported truthful counters. Process epochs must be supplied by a qualified adapter.
- A committed output is represented by a caller-supplied digest. This crate does not intercept a detokenizer, network socket, or serving egress path.
- The crate defines no PRNG and makes no entropy-quality, cryptographic-security, physical-influence, or cross-platform determinism claim.

The next adapter must pin an engine commit and qualify the actual sampler boundary. In particular, a generated draw is not assumed to correspond one-to-one with a committed token unless the adapter supplies a qualified mapping profile.
