# Mars repair-capacity benchmark v0.1

Standalone, dependency-free Rust reference contract for [Symtropy #8172](https://github.com/Luminous-Dynamics/symtropy/issues/8172).

The evaluator admits a declared restoration *candidate* only when:
- the exact installed asset/component revisions match the repair plan;
- the spare or local manufacturing route has its required current evidence;
- the required machine, process, material, tools, inspection, inventory, energy and time are available;
- the repair receipt and independent post-repair system test bind to the exact after-repair revision.

Outcomes are deliberately separate:
- `QualifiedLocalRestorationCandidate`
- `QualifiedImportedSpareCandidate`
- `UnqualifiedRoute`
- `ResourceInfeasible`
- `InsufficientEvidence`

Run:

```bash
cargo fmt --manifest-path tools/mars-repair-capacity-bench/Cargo.toml -- --check
cargo clippy --locked --manifest-path tools/mars-repair-capacity-bench/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path tools/mars-repair-capacity-bench/Cargo.toml --all-targets
```

The evaluator is read-only and does not consume inventory, dispatch equipment, execute a repair, or authorize an action. The result is a synthetic route-admission candidate, not proof that a real process can make a part or that a repaired service is safe for use.
