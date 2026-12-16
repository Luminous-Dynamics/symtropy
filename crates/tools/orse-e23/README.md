# ORSE E23 — Decision-sufficient predictive-state compilation

A deterministic, dependency-free Rust benchmark for evaluating compact predictive state compiled from long episode histories.

This evaluator belongs in Symtropy. It does not implement a production memory engine. Any live compiler remains a Symthaea responsibility; provenance authority and dependency lineage remain Mycelix responsibilities.

## Paradigm shift

E04 asks which individual episodes should survive a bounded memory budget. E23 asks whether the history can be compiled into a smaller *predictive state* that preserves the outcomes of declared future tests and actions. This is task-conditional sufficiency, not a universal representation of the world and not a transcript-reconstruction task.

## v0.1 implemented conditions

- No-memory and full-history replay reference.
- Budget-derived sliding window and salience-only top-k event retention. The latter is deliberately **not** the production E04 survival-value formula.
- Latest-value semantic map that ignores action-conditioned transitions.
- Fixed tabular PSR basis over a small training query contract; it abstains outside stored queries.
- Candidate action-conditioned predictive-state compiler.
- Evidence-free summary as a provenance/pointer-loss control.
- Evaluator-only hidden-state oracle, serialized separately and never passed into compilation.
- Deterministic paired update-interference measurement per policy.

The synthetic world includes five state cells (four Boolean factors plus a regime bit), 64 history events, 32 seeds, 128 held-out forecast queries and 64 two-action decision queries per seed. It includes replayed evidence IDs, untrusted/corrupted events that can change latent truth, XOR/parity queries, action-dependent transitions, horizons 1/2/4/8, same-version conflict abstention, and a regime-dependent action whose output may depend on multiple source cells.

## Canonical byte accounting

Every candidate is measured through a deterministic v0.1 byte encoder:
- event records use a fixed 12-byte schema;
- predictive state includes schema header, presence/value, version, sequence, conflict flag, pointer count and all evidence IDs;
- PSR entries include query key, full f64 probability, abstention bit and evidence IDs;
- evidence-free state excludes evidence pointers;
- history, state, PSR and oracle payloads use their actual encoded vector lengths.

Every bounded policy must fit the declared budget. Full history is explicitly an unbounded storage upper reference. The evaluator-only oracle is separately labelled; it is not a deployable policy and cannot be selected by the compiler.

## Metrics implemented in v0.1

Brier, log loss, coverage, divergence from full-history replay, long-horizon Brier (horizon ≥4), held-out action-shift Brier, simple binary decision regret, actual serialized bytes, distinct evidence IDs per answer, evidence-pointer coverage, and per-policy unrelated-update interference.

Distinct evidence IDs do not prove independent sources. The full-history reference and predictive-state compiler use the same explicit frozen transition law: their parity is a correctness check for the task-specific sufficient-state representation, not an independent physical or learned world model.

## Reproduction

From this directory:

```bash
cargo fmt --manifest-path Cargo.toml -- --check
cargo test --manifest-path Cargo.toml
cargo run --release --manifest-path Cargo.toml
```

The crate has an isolated Cargo workspace so it can run without pulling the main Bevy/physics workspace.

## Deferred to v0.2 / external evaluations

- ECE/reliability diagrams and calibration bins.
- Per-family × action × horizon × regime CSV cuts (v0.1 reports aggregate, long-horizon and action-shift slices).
- Explicit delayed-observation and recovery-after-drift episodes; v0.1 has long-horizon and regime-dependent transitions but no recovery-time metric.
- Hidden common-cause evidence DAG and dependence-aware corroboration.
- Selective-disclosure authorization and revocation protocol.
- Quantized/bit-packed state, retrieval-only and learned evidence-linked-summary comparators.
- Update/query latency, compute, energy and write/read amplification.
- External MemoryArena, MemoryBench, Memora/FAMA, CL-Bench, MemContract, and held-out Symthaea task comparisons.

No SOTA, real-world transfer, universal sufficiency or algorithmic-idealism claim follows from this synthetic evaluator.
