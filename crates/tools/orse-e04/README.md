# ORSE E04 — Memory consolidation and predictive sufficiency

A deterministic, dependency-free Rust benchmark for evaluating memory-retention policies by their effect on held-out future predictions.

This is a **benchmark harness**, not a replacement for Symthaea's episodic memory subsystem. The incumbent retention score is copied from the current Symthaea `Episode::survival_value` contract for controlled comparison (source blob: `4ef37508e2c527bb23658f7bf4cd0478c794f76a`); a closed-form test pins the formula. Production integration belongs to Symthaea issue [#14440](https://github.com/Luminous-Dynamics/symthaea/issues/14440).

## Challenges represented

- A low-salience memory that uniquely supports a future query.
- High-salience distractors.
- Redundant copies of the same fact.
- Complementary memory whose joint value is visible only when two records are retained (XOR).
- A high-salience obsolete record and a low-salience later correction.
- A query family with no retained evidence, where abstention is correct.
- A high-salience corrupted/poisoned record that must not be used as evidence.
- A replayed duplicate that shares the original evidence ID and must not inflate source count.
- A train/test shift in future query frequencies.

## Policies compared

- No persistent memory.
- Full memory (upper-bound storage reference).
- Symthaea-style `survival_value_top_k` retention, using the production survival-value formula with a matched byte budget.
- Retrieval-frequency/replay-count top-k retention.
- Recency-only top-k retention.
- Random byte-matched retention.
- Greedy train-trace predictive retention.
- Joint/exhaustive train-trace predictive retention (uses training traces only; can overfit them).
- Evaluator-only oracle subset chosen against the held-out test tasks (strict upper bound; never agent-accessible).

All bounded policies are constrained by the same byte budget. The full-memory and evaluator-oracle rows are labeled separately and must not be represented as deployable memory systems. Survival-value ranking uses the incumbent Symthaea formula but selects top-k under a matched byte budget; it is not identical to the production threshold-based prune call.

## Protocol

See [ORSE E04 Memory Protocol v0.1](../../../docs/research/ORSE_E04_MEMORY_PROTOCOL_V0_1.md) and the frozen [fixture manifest](../../../docs/research/ORSE_E04_MEMORY_FIXTURE_V0_1.json).

## Run

From the Symtropy repository root:

```bash
cargo fmt --manifest-path crates/tools/orse-e04/Cargo.toml -- --check
cargo test --manifest-path crates/tools/orse-e04/Cargo.toml
cargo run --release --manifest-path crates/tools/orse-e04/Cargo.toml
```

The executable emits a CSV row per policy. It uses fixed master seeds and records between-seed variability for overall Brier score and the paired predictive-sufficiency gap versus full memory. It reports Brier scores by task family and explicit poison/replay/staleness diagnostics. Replayed records retain an evidence ID shared with the original observation; the predictor deduplicates those IDs. Corrupted records are excluded from trusted retrieval and therefore force abstention unless independent verified evidence is available. All trusted records at the highest version are considered together; replay evidence IDs are deduplicated, distinct redundant-source IDs are retained, and conflicts at the same version force abstention.

## Scoring and limits

- Predictions are evaluated with Brier and log loss.
- Unknown/missing information produces a 0.5 prediction and an explicit abstention flag.
- Redundant items are tested as substitutes; XOR items are tested as a complementary pair.
- Replayed copies share an evidence ID; the reported unique-source count must not increase when only a replayed duplicate is added.
- Corrupted records are marked untrusted and are not eligible for predictive retrieval.
- Latest-version error rate measures confident stale answers when only the obsolete item is retained.
- A correction uses a higher version and must supersede an obsolete lower-version record when retained.
- The synthetic future-task distribution is known to the evaluator but not exposed to the retention selector. The selector receives prior training traces, not held-out test outcomes.
- The exhaustive train-trace selector is privileged with respect to combinatorial search over the observed training traces. The test-set oracle is evaluator-only.
- This small synthetic benchmark does not establish real-world memory quality or transfer. External transfer must be checked separately against MemoryBench, Memora/FAMA, CL-Bench, and held-out Symthaea tasks.

## Reproducibility

- SplitMix64 with explicit wrapping u64 arithmetic.
- Master seed and independent stream tags are fixed in source.
- 32 master seeds, 100 training queries and 100 held-out queries per seed.
- No third-party dependencies.
- The CI receipt must include Rust toolchain, commit, source/manifest hashes, output CSV, and CSV digest.

## Validation status

Source and tests are staged for review. Do not claim success until the dedicated workflow passes exact-head formatting, tests, release execution, and receipt upload. A queued, skipped, stale, or missing run is not a pass.
