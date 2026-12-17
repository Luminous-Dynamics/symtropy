# ORSE E23 — Decision-sufficient predictive-state compilation

A deterministic, dependency-free Rust benchmark for evaluating compact predictive state compiled from long episode histories.

This evaluator belongs in Symtropy. It does not implement a production memory engine. Any live compiler remains a Symthaea responsibility; provenance authority and dependency lineage remain Mycelix responsibilities.

## Paradigm shift

E04 asks which individual episodes should survive a bounded memory budget. E23 asks whether the history can be compiled into a smaller *predictive state* that preserves the outcomes of declared future tests and actions. This is task-conditional sufficiency, not a universal representation of the world and not a transcript-reconstruction task.

## Formal PSR boundary

The v0.1 `fixed_tabular_test_cache` is not a formal, learned PSR. It stores answers for 16 predeclared single-component tests and abstains outside that exact test set. The candidate predictive-state compiler is separate: it derives five latest trusted Boolean component values (four factors plus one regime bit), version/conflict metadata and evidence pointers, then forecasts by applying the known v0.1 transition law.

A formal predictive-state representation should encode predictions for tests (action/observation sequences) and update those predictions after new observations. A genuine comparator must learn or derive a predictive basis from past trajectories, support state updates, compose previously unseen tests and be evaluated against held-out dynamics. The v0.1 fixed cache is only a narrow lookup baseline.

## v0.1 implemented conditions

- No-memory and full-history replay reference.
- Budget-derived sliding window and salience-only top-k event retention. The latter is deliberately **not** the production E04 survival-value formula.
- Latest-value semantic map that ignores action-conditioned transitions.
- Fixed 16-entry predictive-test cache over a declared query contract. It is PSR-inspired, but it is not a learned or general predictive-state representation; it abstains outside cached queries.
- Candidate action-conditioned predictive-state compiler.
- Evidence-free summary as a provenance/pointer-loss control.
- Evaluator-only hidden-state oracle, serialized separately and never passed into compilation.
- Deterministic paired update-interference measurement per policy.

The synthetic world includes five state cells (four Boolean factors plus a regime bit), 64 history events, 32 seeds, 128 held-out forecast queries and 64 two-action decision queries per seed. It includes replayed evidence IDs, untrusted/corrupted events that can change latent truth, XOR/parity queries, action-dependent transitions, horizons 1/2/4/8, same-version conflict abstention, and a regime-dependent action whose output may depend on multiple source cells.

## What the fixed test cache is—and is not

The v0.1 `fixed_tabular_test_cache` comparator precomputes answers for 16 declared single-component queries (four masks × two actions × two horizons). It abstains for any query not represented in that table. This is a compact lookup baseline inspired by the idea of representing state through predictions, not a learned PSR, not an updateable general predictive-state representation, and not a result about the quality of PSR methods.

A formal PSR represents state through predictions of tests (action/observation sequences) and updates those predictions as new observations arrive. A genuine comparison requires learning or deriving a predictive basis from past trajectories, then testing composition, state updates, and unseen tests under held-out dynamics. That is a separate v0.2 experiment.

The v0.1 candidate compiler is also deliberately narrow: it derives five latest trusted Boolean component values (four factors plus one regime bit), version/conflict metadata and evidence pointers, then predicts with the explicit synthetic transition law. The full-history replay reference uses that same transition law. Their equality establishes finite task-sufficiency for this generator, not independent model discovery.

## Canonical byte accounting

Every candidate is measured through a deterministic v0.1 byte encoder:
- event records use a fixed 12-byte schema;
- predictive state includes schema header, presence/value, version, sequence, conflict flag, pointer count and all evidence IDs;
- Fixed test-cache entries include query key, full f64 probability, abstention bit and evidence IDs;
- evidence-free state excludes evidence pointers;
- history, state, fixed test-cache and oracle payloads use their actual encoded vector lengths.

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


## Exact-head validation and v0.1 results (2026-12-16)

Dedicated Rust 1.96.0 workflow [49754018179](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49754018179) passed at PR head `81742e693b8c09fb51d3f96e2f3539080d0da284`:

- Formatting: passed.
- Unit tests: **17 passed, 0 failed**.
- Release benchmark execution: passed.
- Results digest and receipt upload: passed.
- Artifact: `orse-e23-receipt-69718659c56dbfbd4fbdebc8cc4681c4e4a17109` (ID `16978550040`).
- Artifact archive SHA256: `353cd1cc971fa6ea00e5b9b06b5710acb3cb6d4f1b2f4079f5e3be5afce02b3e`.
- Results CSV SHA256: `6137df8c84f5990c1781b756d728b38a6bfb86cdf18db8d3696946c27b8785da`.
- Workflow checkout merge commit: `69718659c56dbfbd4fbdebc8cc4681c4e4a17109`.

### 64-byte budget reference results

Means over 32 deterministic seeds:

| Policy | Serialized bytes | Brier | Coverage | Full-history divergence | Decision regret | Pointer coverage |
|---|---:|---:|---:|---:|---:|---:|
| Predictive-state compiler | 62 | 0.014931 | 1.000 | 0.000000 | 0.000488 | 1.000 |
| Full-history replay | 770 | 0.014931 | 1.000 | 0.000000 | 0.000488 | 1.000 |
| Evidence-free summary | 32 | 0.014931 | 1.000 | 0.000000 | 0.000488 | 0.000 |
| Latest-value semantic map | 62 | 0.083603 | 1.000 | 0.069141 | 0.048340 | 1.000 |
| Sliding window | 62 | 0.159142 | 0.364 | 0.305273 | 0.025391 | 1.000 |
| Salience-only top-k | 62 | 0.272383 | 0.348 | 0.422227 | 0.042969 | 1.000 |
| Fixed tabular test cache | 56 | 0.245795 | 0.017 | 0.471914 | 0.048340 | 0.844 |
| No memory | 0 | 0.250000 | 0.000 | 0.480000 | 0.048340 | 0.000 |

The predictive-state representation is about 12.4× smaller than the 770-byte full-history replay reference (62 versus 770 bytes) while preserving the same predictions on this explicit transition law. This exact parity is a task-sufficiency check, not independent model discovery: the full-history replay reference uses the same transition function.

The most important negative control is the evidence-free summary: at 32 bytes it retains the same predictive score and coverage while its pointer coverage falls to zero. Proper predictive scores therefore cannot, by themselves, enforce evidence integrity. Any deployment acceptance rule must keep source lineage, dependency authority and pointer coverage as separate hard gates.

The salience-only comparator scores worse than the no-memory baseline at 64 bytes, showing that selected high-salience events can be less useful than abstaining. The fixed test cache has very low held-out coverage because its 16 stored tests are narrow (single-bit masks, actions 0/1 and horizons 1/2) while evaluation includes composed masks, actions 2/3 and horizons through 8. This measures the scope of this predeclared answer cache, not formal predictive-state representations (PSRs) in general.
