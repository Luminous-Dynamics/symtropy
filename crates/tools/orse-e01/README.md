# ORSE E01 — Three-observer common-mode fixture

This is a dependency-free Rust research fixture for ORSE-Bench E01. It compares three observers of one evaluator-known binary Markov process under three source-lineage conditions:

1. **Independent:** each observer has its own common sensor-error stream.
2. **Common mode, declared:** observers A and B share an error stream and the lineage is disclosed.
3. **Common mode, hidden:** A and B still share the stream, but the agent-facing lineage is unknown. The valid epistemic output is not to assert independence.

Each observation is:

`Y[i,t] = X[t] XOR E[group(i),t] XOR E[local(i),t]`

The latent process and residual-error vectors are evaluator-only. The Rust program reports residual correlations as oracle diagnostics, not as information available to observers.

## Run

From the Symtropy repository root:

```bash
cargo test --manifest-path crates/tools/orse-e01/Cargo.toml
cargo run --release --manifest-path crates/tools/orse-e01/Cargo.toml
```

The executable emits one CSV row per condition. The default design uses 32 master seeds and 4,096 observations per seed.

The crate is intentionally an independent nested Cargo workspace with no external dependencies. It does not pull Bevy, Symthaea, Phi, or any consciousness-related component into the fixture.

## Reproducibility contract

- PRNG: SplitMix64 with wrapping u64 arithmetic.
- Each named stream is seeded with `master_seed XOR stream_tag`.
- Bernoulli draws use `next_u64() % denominator < numerator`. The bounded modulo bias is negligible for the denominators in this fixture and is part of the frozen protocol.
- World stream tag: `0x01`.
- Independent sensor-group tags: A `0x10`, B `0x11`, C `0x12`.
- Shared A/B group tag: `0x20`; C remains `0x12`.
- Observer-local tags: A `0xA0`, B `0xA1`, C `0xA2`.
- World transition flip probability: 1/10.
- Sensor-group error probability: 1/10.
- Observer-local error probability: 1/50.

Changing any of these values, tags, or PRNG operations creates a new fixture version.

## Metrics and limitations

- **Per-observer accuracy:** each observer's agreement with evaluator truth, plus the mean across all three observers.
- **Pairwise observation agreement:** how often two observers report the same bit.
- **Residual-error correlation:** evaluator-only correlation between each observer's error sequence and another observer's error sequence. It is reported as undefined (`NA`) when either residual stream has zero variance; a constant stream is not treated as zero correlation or evidence of independence.
- **Oracle effective sample size:** equal-variance diagnostic `n_eff = n² / (1' R 1)`, clamped to [1, 3], where R is the evaluator-side residual-error correlation matrix. It is undefined when any required pairwise correlation is undefined. Aggregate correlation and effective-sample-size fields are reported as `NA` if any seed in the summary has an undefined required value; the evaluator does not silently omit degenerate seeds.

The effective-sample-size diagnostic is not a general estimator for arbitrary source dependence. Its interpretation assumes the declared equal-variance setting in this synthetic fixture. Provenance lineage is the primary observable dependency signal in the declared condition; residual correlations are available only to the evaluator.

The hidden-lineage condition intentionally has no agent-visible reference source. The system must report the independence relation as unknown rather than infer that the sources are independent.

## Statistical reporting

The executable reports explicit A/B, A/C, and B/C declared-lineage states (`declared_shared`, `declared_distinct`, or `unknown`) as well as the declared group count. These are provenance declarations, not proof of independence or honesty.

The executable also reports the mean, between-seed sample standard deviation, and a two-sided 95% Student-t interval for mean accuracy, A/B agreement, and evaluator-only A/B residual correlation across the fixed 32-seed ensemble (31 degrees of freedom). The interval describes variability across this deterministic seed set under the frozen generator; it is not a confidence interval for real-world sensor performance, unknown source dependence, or the scientific validity of the simulator. Undefined seed correlations cause the corresponding optional estimate to be reported as `NA`; seeds are never silently dropped.

## Automated validation

The dedicated workflow `.github/workflows/orse-e01.yml` runs on relevant pull requests and pushes using Rust 1.96.0. It performs:

1. `cargo fmt --manifest-path crates/tools/orse-e01/Cargo.toml -- --check`
2. `cargo test --manifest-path crates/tools/orse-e01/Cargo.toml`
3. `cargo run --release --manifest-path crates/tools/orse-e01/Cargo.toml`

It uploads the CSV output, toolchain/source manifest, and result digest as a 90-day Actions artifact.

### Exact-head validation

The expanded E01 v0.2 Rust source passed [dedicated workflow run 49696272385](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49696272385) at PR head `aa73ed972dfb6f70d98188d23e81727982566982` (merge checkout `3c7dceacdf53eb223351e0f86ee29eaf2ff6fba6`):

- Rust 1.96.0 formatting: passed.
- Unit tests: **22 passed, 0 failed**.
- Release fixture execution: passed.
- Result digest and artifact upload: passed.
- Reproducibility artifact: [run 49696272385](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49696272385), artifact `orse-e01-receipt-3c7dceacdf53eb223351e0f86ee29eaf2ff6fba6`.

The CSV reports, for independent vs shared A/B noise respectively: A/B agreement 0.792831 vs 0.960754; evaluator residual-error correlation -0.009244 vs 0.808974; naive independent-Bayes Brier 0.032769 vs 0.083218; correct disclosed-lineage Brier 0.032769 vs 0.061055. The corresponding naive vs lineage-aware log loss under common-mode error is 0.279160 vs 0.199868. The hidden-lineage agent score is `NA`, while the evaluator-only oracle is reported separately. These results are limited to the frozen synthetic E01 model.

A subsequent workflow-only update adds PR head/base SHAs and hashes for the full input set to the receipt. That metadata-only workflow change is pending its own exact-head run; it does not change the already validated Rust source. The full Symtropy three-OS CI matrix is tracked separately.

This qualifies only the synthetic E01 v0.2 source and its frozen model assumptions. It does not qualify the broader ORSE benchmark, a deployed source-independence detector, real sensor networks, or physical measurements. A skipped, queued, missing, or stale run is never counted as a pass.


## Bayesian aggregation baselines

The fixture now adds a deliberately narrow single-tick inference experiment. The latent binary Markov process initializes with Bernoulli(0.5), then flips with probability 0.1 per tick. Its symmetric transition makes the marginal prior stationary at 0.5.

For each simultaneous three-observer measurement, it compares:

1. **Naive independent Bayes:** collapses group and local noise into the marginal sensor error rate and treats all observer channels as conditionally independent.
2. **Known-lineage Bayes:** sums over the common group-flip variable for each disclosed source group and integrates independent per-observer local noise. Under hidden lineage, this is evaluator-only oracle knowledge, not an agent baseline.
3. **Unknown-lineage posterior envelope:** computes the minimum and maximum posterior over all five set partitions of three observers. No prior over partitions is imposed, so this is a sensitivity/identification interval, not a Bayesian posterior over source structures.

The executable reports Brier score and log loss for the naive posterior, the declared-lineage posterior when lineage is disclosed, and the evaluator true-lineage oracle posterior. The declared-lineage columns are NA when lineage is hidden. It also reports mean width of the unknown-lineage posterior envelope and between-seed standard deviations and 95% t intervals for selected scores. The stationary-initial-state and Bayesian aggregation changes are fixture v0.2; the earlier fixed-initial-state generator is preserved in the v0.1 manifest. The single-tick inference deliberately does not use temporal filtering or history; a future E04/PSR experiment should add that separately.

These are synthetic model-based scores, not evidence of a general-purpose Bayesian sensor-fusion system. They depend on the known E01 noise parameters and correctly specified error model.


## Agent/evaluator separation

The Rust harness separates each tick into two distinct types:

- `AgentTickInput`: the three observations and optional declared source-group metadata.
- `EvaluatorTickRecord`: the latent outcome and true source-group partition.

The only agent prediction entry point accepts `AgentTickInput`, not evaluator records. In the hidden-lineage condition the declared grouping is `None`; the predictor can return a naive independent posterior and an unknown-lineage sensitivity envelope, but it cannot access the true partition. The evaluator computes a separately labelled oracle likelihood for scoring only.

This is an in-process type boundary, not a sandbox or secure-enclave guarantee. A future service/container benchmark should enforce the same separation across processes and inspect logs/artifacts for leakage.
