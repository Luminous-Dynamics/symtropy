# Protective Robotics Admission — Rust Reference Harness

This standalone Cargo package compiles and tests the exact source module imported by
`symtropy-robotics-bridge-core`. It has no external dependencies and is kept outside
the main Symtropy workspace so tests do not pull in Bevy or the physics stack.

## Run

From the Symtropy repository root:

```bash
cargo fmt --manifest-path crates/tools/protective-robotics-admission/Cargo.toml -- --check
cargo clippy --manifest-path crates/tools/protective-robotics-admission/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path crates/tools/protective-robotics-admission/Cargo.toml
```

## Boundary

- The module verifies mission scope, cached lease receipt/policy binding, identity,
  key/boot epoch, revocation freshness, monotonic deadlines, context digests,
  sensor freshness, localization uncertainty, interlock/watchdog states, command
  dimensions, finite numeric values, actuator-profile bounds and replay sequence.
- Cryptographic verification is delegated to `MissionLeaseVerifier` at lease
  installation. The verifier adapter is part of the trusted computing base and
  must verify the complete canonical lease; the module does not implement a
  signature algorithm or PKI.
- The signed lease uses portable issue/expiry wall-clock times and an offline
  duration. The trusted verifier converts those into conservative, local
  monotonic deadlines for the current boot, accounting for clock uncertainty.
  The generated monotonic deadlines are cached locally and are not part of the
  issuer-signed portable lease.
- The per-command admission path makes no I/O/network calls and does not verify
  signatures on every tick.
- The sequence guard, monotonic high-water mark and bounded revocation tombstones
  are process-local and non-durable. They do not survive process loss or coordinate
  across processes. The trusted runtime must change the bound runtime/boot epoch
  and obtain a fresh authority lease after restarting the gate. When the tombstone
  cache reaches its fixed capacity, the gate fails closed rather than evicting
  revocations.
- The module returns an unchanged command copy only for `AllowBounded`; it does
  not clip, plan, transmit or apply commands.
- It is not a collision checker, runtime safety controller, CBF, Simplex
  reversionary controller, emergency-stop implementation, safety PLC or
  certification artifact.

A platform-specific validated hardware safety system and a separately validated
runtime assurance/safety-control design remain necessary.

## Current source and validation status

The core module currently contains 26 Rust test functions and is checked against 45 frozen negative-control scenarios. Exact-head targeted workflow 49706322558 completed successfully on PR head `4e722ffb31a9333b9510fc249b4a6b1ae30dfe5f` with source blob `365f4d75cc359687de5027e3992d2e2da361847d` and pinned Rust 1.96.0:
- `cargo fmt -- --check`: passed
- strict `cargo clippy --all-targets -- -D warnings`: passed
- `cargo test`: workflow step passed

The broader PR CI run 49706322691 also completed successfully on this same PR head across Ubuntu, Windows and macOS. Platform-specific skipped steps remain skipped and are not claimed as executed. These runs qualify the standalone no-dependency harness and the shared admission module imported by the permissively licensed core. They do not qualify the Bevy/production adapter, the cryptographic verifier adapter, persistent multi-process replay, hardware, or physical safety certification.
The broader PR matrix is distinct: macOS and Windows completed successfully,
while Ubuntu was cancelled when a newer documentation head superseded the run.
This does not qualify the entire Symtropy workspace across all platforms, the
Bevy/production adapter, the cryptographic verifier adapter, persistent
multi-process replay, hardware, or physical safety certification.

Research has since expanded to
`docs/research/PROTECTIVE_ROBOTICS_BENCHMARK_PROTOCOL_V0_3.md`, which adds
evidence-aware, consentful human supervision and information acquisition while
preserving CommHG and degraded-communication MRTA as external baselines.
