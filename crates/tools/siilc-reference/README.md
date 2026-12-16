# SIILC Reference Contract

This isolated Rust tool provides a dependency-free reference model for stochastic
inference event identity, capability reservation, lifecycle transitions,
transactional draw observations, algorithm-claim declarations, and output
release verification.

It is intentionally **not**:
- a PRNG, DRBG, QRNG or entropy-source implementation;
- a production authorization service;
- a durable or distributed event ledger;
- an Ed25519, COSE, SHA-256 or other cryptographic implementation;
- an inference engine or llama.cpp/vLLM adapter;
- proof that physical processes influence AI output.

## Run

```sh
cargo fmt --manifest-path crates/tools/siilc-reference/Cargo.toml -- --check
cargo test --manifest-path crates/tools/siilc-reference/Cargo.toml --locked
cargo clippy --manifest-path crates/tools/siilc-reference/Cargo.toml --all-targets --locked -- -D warnings
cargo run --manifest-path crates/tools/siilc-reference/Cargo.toml --example contract_smoke --locked
```

The smoke example emits one JSON summary. Unit tests remain the authoritative
reference-contract checks.

## Design boundaries

- The broker is in-memory. It does not survive process restart or coordinate
  multiple hosts.
- Quotas are charged when a grant is issued and are not refunded on drop.
- The draw source is injected. The reference crate does not create random values.
- The draw word is transient sampler input and must not enter ordinary telemetry.
- Generated-draw and committed-draw counters are separate. No 1:1 mapping to
  output tokens is assumed.
- Receipt verification is an injected trait. The fixture verifier is not
  cryptographic.
- Address equality is not output reproducibility: logits, kernels, samplers,
  numeric precision and algorithm choices remain separate variables.

See `docs/tech/STOCHASTIC_INFERENCE_ASSURANCE.md` in the repository for the
research protocol, prior art, benchmark plan and next integration gates.
