# sodium-ion-cell-qualification

Standalone Rust-first research reference for strict admission and cell-terminal accounting of sodium-ion time-series runs.

## Run

```sh
cargo fmt --manifest-path tools/sodium-ion-cell-qualification/Cargo.toml -- --check
cargo test --manifest-path tools/sodium-ion-cell-qualification/Cargo.toml --all-targets
cargo clippy --manifest-path tools/sodium-ion-cell-qualification/Cargo.toml --all-targets -- -D warnings
cargo run --manifest-path tools/sodium-ion-cell-qualification/Cargo.toml -- --run fixtures/sodium-ion-cell-run-synthetic-v0.1.json
```

## Boundaries

The evaluator:
- validates source SHA-256, exact run/sample boundaries, calibration validity, time-alignment evidence and current/phase polarity;
- integrates charge/discharge capacity and energy using checked integer arithmetic and explicitly declared piecewise-linear voltage/current trajectories and exact quadratic power integration;
- reports remainders, efficiency ratios, sampled temperature extrema, sampled-endpoint power maxima and optional same-cell reference-capacity retention;
- does not authenticate issuers, fetch source bytes, fit electrochemical parameters, infer degradation mechanisms, estimate a safe operating envelope, control a cell or qualify safety.

The included run is synthetic. It is only a numerical known-answer fixture.
