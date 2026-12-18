# Validation record v0.1

## Local authoring checks

- Python standard-library importer tests: 14 passed in the local working copy.
- Five source-rendered NOAA records parsed; all five emitted records validated against the Draft 2020-12 raw-station schema.
- Each record preserves the exact 40-column ASCII row payload and stores its SHA-256 digest.
- The full-source digest remains null because the complete 14,559-record source file was not acquired.
- CGS grid/readme: not downloaded or audited.
- Local authoring environment lacks Cargo/rustc.

## Exact-head GitHub qualification

At exact PR head `e362f9162ed60d37ccef8bfca2b48294bd3f0c11`, dedicated workflow [run #49963801901](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49963801901) completed successfully:

- Python parser tests: 13 passed.
- `cargo fmt --check`: PASS.
- `cargo test --all-targets`: PASS (16 Rust tests: raw parser, exact-width/raw-row checks and vertical-resolution gate).
- `cargo clippy --all-targets -- -D warnings`: PASS.

The local test file has one additional deterministic serialization check compared with the branch's 13-test suite; the exact-head GitHub log is authoritative for the PR.

## Claim boundary

A parser pass does not establish source metadata correctness or full dataset completeness. The five-row fixture is not the complete 14,559-record source. The vertical sign/CRS conflict remains unresolved and all automatic conversion remains prohibited. No gravity correction, anomaly reduction, inversion, geological truth or physical field qualification is claimed.
