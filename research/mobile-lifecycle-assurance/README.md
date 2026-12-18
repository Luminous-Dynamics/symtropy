# Mobile Lifecycle Assurance — Rust reference evaluator

**Status:** isolated research crate; synthetic policy semantics only.

This crate is deliberately outside the main Symtropy workspace so its focused tests do not require resolving or building the full Bevy/physics application graph.

## Run

```bash
cargo fmt --manifest-path research/mobile-lifecycle-assurance/Cargo.toml -- --check
cargo test --manifest-path research/mobile-lifecycle-assurance/Cargo.toml
cargo clippy --manifest-path research/mobile-lifecycle-assurance/Cargo.toml --all-targets -- -D warnings
```

## Scope

- Critical-component inventory matching against an independently frozen expected-ID list.
- Support commitment/evidence checks and earliest critical dependency horizon.
- Dependency closure and cycle detection.
- Repair ledger denominator and duplicate-attempt checks.
- Functional vs secure restoration disposition.
- Attempted-task and accepted-task energy accounting.

The crate does **not** authenticate source signatures, prove that the frozen inventory contains every real component, validate supplier contracts, test physical devices, verify IP ratings, authorize repairs, or certify a product. The expected inventory freeze and per-component post-repair obligation matrix require external authority and independent evidence.

All fixtures are synthetic.
