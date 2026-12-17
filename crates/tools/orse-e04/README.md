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

## Exact-head validation (2026-12-16)

The current E04 fixture and documentation passed dedicated workflow [run 49710560319](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49710560319) at PR head `c57ed7e8b36f4b4ad01d4d6aa68a5dc14268497c`:

- Rust 1.96.0 formatting: passed.
- Unit tests: **20 passed, 0 failed**.
- Release fixture execution: passed.
- CSV digest and reproducibility receipt upload: passed.
- Artifact: `orse-e04-receipt-c279a3005edc247fc85515b8b2fca94f65a49c1e`, artifact SHA256 `6aac1be786238347166946fa197d0adaf0a15a146a07f6f14900916b6c1df9a8`.
- Results CSV SHA256: `7366d6bfbe2789b21836bc97b55700fdc848222803ae9bdcdf6b37a14e1b6650` (unchanged across the source-validation and documentation-synced runs).

### Synthetic E04 result

| Policy | Mean Brier | Mean log loss | Coverage | Stale-version error | Corrupt records retained |
|---|---:|---:|---:|---:|---:|
| No memory | 0.25000 | 0.69315 | 0.00 | 0.00 | 0 |
| Full-memory reference | 0.02536 | 0.08750 | 0.90 | 0.00 | 1 |
| Survival-value top-k | 0.53416 | 1.98070 | 0.40 | 1.00 | 1 |
| Retrieval frequency | 0.18760 | 0.52491 | 0.25 | 0.00 | 0 |
| Recency | 0.15016 | 0.42397 | 0.40 | 0.00 | 1 |
| Random | 0.24187 | 0.80159 | 0.417 | 0.25 | 0.281 mean |
| Predictive greedy (training traces) | 0.08776 | 0.25573 | 0.65 | 0.00 | 0 |
| Predictive joint (training traces) | 0.05032 | 0.15479 | 0.80 | 0.00 | 0 |
| Test-set oracle (evaluator only) | 0.05032 | 0.15479 | 0.80 | 0.00 | 0 |

This particular synthetic fixture shows a sharp negative result for the survival-value ranking under the fixed 4-byte budget and shifted query mix: it preserves a high-salience obsolete record and a poisoned record, giving a Brier score of 0.53416—worse than the no-memory abstention baseline (0.25). The train-trace joint selector matches the test oracle's aggregate score on this small fixture. Neither result establishes a general memory algorithm or real transfer advantage.

Between-seed SD is zero for several deterministic policies because this fixture deliberately fixes task-family counts and correctness structure across seeds; it is not evidence of zero real-world uncertainty. Random retention exhibits nonzero seed variation (Brier SD 0.15488). Treat the intervals as variability across this specific deterministic generator, not external confidence intervals.

The full Symtropy three-OS CI matrix at the same PR head is still running separately; do not conflate that with the dedicated E04 fixture qualification. The broader benchmark and external transfer comparisons remain research-stage.
