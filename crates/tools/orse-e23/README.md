# ORSE E23 — Decision-sufficient predictive-state compilation

A deterministic, dependency-free Rust benchmark for evaluating compact predictive state compiled from long episode histories.

This evaluator belongs in Symtropy. It does not implement a production memory engine. Any live compiler remains a Symthaea responsibility; provenance authority and dependency lineage remain Mycelix responsibilities.

## Core hypothesis

A compact compiled state should preserve the predictions and decisions needed for a declared future task family, action set and horizon. It need not reconstruct the whole transcript. It must, however, retain evidence pointers for its claims and demonstrate bounded update interference and recovery after drift.

## v0.1 conditions

- Full history and no-memory controls.
- Sliding window and survival-salience top-k.
- Latest-value semantic map that ignores action transitions.
- Fixed tabular PSR basis that abstains outside its stored tests.
- Candidate action-conditioned predictive-state compiler.
- Evidence-free summary as a provenance-loss control.
- Evaluator-only state upper bound.

The generator includes direct factors, XOR/complementarity, replay duplicates, corrupt events, action-dependent transitions, long horizons and regime-sensitive behavior.

## Metrics

Brier, log loss, coverage, predictive divergence from full history, long-horizon and held-out-action Brier, decision regret, serialized bytes, distinct evidence IDs, pointer coverage, and unrelated-update interference.

Distinct evidence IDs are not treated as proof of independent sources. The v0.1 fixture includes an explicit conflict-abstention control.

## Reproduction

From this directory:

```bash
cargo fmt --manifest-path Cargo.toml -- --check
cargo test --manifest-path Cargo.toml
cargo run --release --manifest-path Cargo.toml
```

The crate has an isolated Cargo workspace so it can run without pulling the main Bevy/physics workspace.

## Limits

The v0.1 world is synthetic and uses an explicit transition model. The predictive-state compiler is a benchmark candidate, not a general learned state estimator. External validation must use MemoryArena, MemoryBench, Memora/FAMA, CL-Bench and task-specific held-out Symthaea episodes. No SOTA or transfer claim follows from this small deterministic fixture.
