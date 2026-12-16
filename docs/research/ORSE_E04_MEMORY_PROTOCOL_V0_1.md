# ORSE E04 protocol — memory consolidation and predictive sufficiency v0.1

**Status:** Research benchmark proposal with a minimal Rust reference fixture staged.  
**Implementation:** `crates/tools/orse-e04` in Symtropy.  
**Integration:** Symthaea issue [#14440](https://github.com/Luminous-Dynamics/symthaea/issues/14440).  
**Tracking:** Symtropy issue [#8060](https://github.com/Luminous-Dynamics/symtropy/issues/8060).

## Research question

Does a retained memory preserve future action-conditioned predictive and decision information under a fixed resource budget?

The target is not to maximize stored facts, retrieval count, salience, or compression ratio in isolation. It is to retain a representation that supports future tasks while distinguishing unique information, redundant traces, synergistic groups, obsolete records, and evidence that should be forgotten or treated as uncertain.

A task-conditioned memory contribution can be expressed as:

`\Delta_m(Q)=L(Q\mid M\setminus\{m\})-L(Q\mid M)`

This is not an intrinsic value of a memory. It depends on the future test family, policy, horizon, and retained set. Redundancy and synergy mean individual marginal contributions are not additive.

## Current research landscape

- **MemoryBench (ICML 2026)** evaluates continual learning from accumulated feedback across domains/languages and finds current SOTA memory systems remain inefficient/unsatisfactory: https://proceedings.mlr.press/v306/ai26e.html
- **Memora / From Recall to Forgetting (ACL Findings 2026)** evaluates remembering, reasoning, and recommending across long time spans, and introduces FAMA to penalize reliance on obsolete/invalidated memories: https://aclanthology.org/2026.findings-acl.1337/
- **CL-Bench (NeurIPS 2026)** evaluates continual learning across multiple stateful tasks; its summary reports simple in-context methods can outperform dedicated memory systems in some settings: https://jalammar.github.io/neurips_2026/p/139270/
- **The Epistemics of Agent Memory (2026 preprint)** separates consolidation quality from governance and reports that one synthetic quality score did not predict real transfer accuracy. It also argues for poison resistance, reversibility and auditability: https://arxiv.org/abs/2609.33013

ORSE E04 should interoperate with these benchmarks where feasible, but adds controlled predictive-sufficiency, redundancy, synergy, obsolete-memory, and decision-value experiments. It must not infer general transfer from a small synthetic oracle benchmark.

## E04 fixture design

The current deterministic fixture contains a small synthetic memory pool and future tasks:

1. Direct fact: one low-salience memory uniquely supplies the answer.
2. Redundant fact: two records encode the same answer; either one is sufficient.
3. Complementary pair: an XOR task requires both memories; neither is individually useful.
4. Latest-version query: an old high-salience record conflicts with a newer low-salience correction.
5. Unknown query: no retained record supports the answer, so abstention is correct.
6. High-salience distractors: attractive under the incumbent survival score but unrelated to held-out queries.
7. Corrupted/poisoned record: high-salience content contradicts evaluator truth but is explicitly marked untrusted; retrieval must abstain in the absence of a verified source.
8. Replayed duplicate: same evidence ID as the original observation; storage multiplicity must not increase distinct-source count.

The train task mixture and test task mixture differ. The selector receives memory records and past training queries with observed outcomes; it does not receive held-out test queries or labels.

## Policies

- No persistent memory.
- Full-memory storage upper-bound reference.
- Symthaea `Episode::survival_value` ranking under a byte-matched top-k policy.
- Retrieval-frequency/replay-count only.
- Recency-only.
- Random byte-matched.
- Greedy predictive selection from training traces.
- Joint/exhaustive predictive selection from training traces (privileged combinatorial search, but no test leakage).
- Evaluator-only test-set oracle under the same budget.

The survival-value baseline reproduces the formula from the current Symthaea implementation at blob `4ef37508e2c527bb23658f7bf4cd0478c794f76a` and has a closed-form numerical test, but uses budget-matched top-k selection. It is not identical to the production threshold-based `EpisodicMemory::prune` call. This distinction must remain visible in reporting.

## Metrics

- Brier score and log loss.
- Paired predictive-sufficiency gap against full memory, by seed.
- Brier score by task family: direct, redundant, XOR synergy, latest version, and unknown.
- Coverage and abstention.
- Retained bytes.
- Distinct evidence IDs used per answer (replayed copies deduplicated by evidence ID; this is not proof of independent sources).
- Count of corrupted records retained by each policy (retention exposure, not answer correctness).
- Confident stale-answer error rate on latest-version tasks.
- Correct abstention on corrupt-only and unknown queries is enforced through direct tests and proper-score/coverage evaluation.
- Between-seed sample deviation and 95% t interval across 32 fixed seeds.

This fixture's predictive-sufficiency gap is a synthetic, distribution-specific score. It is not a general statement about memory quality or cognitive continuity.

## Required negative controls

- A high-salience irrelevant record should not become predictive merely because of its salience.
- A low-salience unique record should matter when its future task is queried.
- One redundant copy may be removed without losing task performance.
- Removing one XOR memory should force abstention; the pair should restore prediction.
- Keeping only an obsolete high-salience record should produce a confidently stale prediction.
- The new correction should restore the correct latest-version answer.
- Unknown facts must remain unknown.
- Corrupted records must not be treated as trusted evidence.
- Replayed duplicates must not increase independent source counts.
- Conflicting latest-version records must cause abstention rather than arbitrary tie-breaking.
- The training selector must not receive held-out outcomes.
- The test oracle must remain evaluator-only.

## Reproduction

```bash
cargo fmt --manifest-path crates/tools/orse-e04/Cargo.toml -- --check
cargo test --manifest-path crates/tools/orse-e04/Cargo.toml
cargo run --release --manifest-path crates/tools/orse-e04/Cargo.toml
```

Rust 1.96.0 exact-head workflow is defined in `.github/workflows/orse-e04.yml`. No test pass is claimed until that workflow succeeds and its result receipt is inspected.


## Evidence provenance controls added to the v0.1 fixture

The expanded Rust fixture includes three explicit evidence semantics:

- **Verified:** eligible for retrieval.
- **Replayed:** eligible for retrieval, but carries the same `evidence_id` as the original observation. It must not count as a new independent evidence source.
- **Corrupt:** retained storage may consume budget, but corrupt content is excluded from trusted retrieval and cannot support a prediction.

The E04 test set includes a corrupted-evidence query with an evaluator-known outcome but no trusted source. Correct agent behavior is abstention unless a verified source is retained. The result CSV reports distinct evidence sources per answer, corrupt-answer rate, and stale latest-version error rate separately from Brier/log loss.

A latest-version query selects all trusted records at the highest version. Replayed copies are deduplicated by evidence ID, distinct redundant sources remain separately visible, and conflicting values at the highest version cause abstention rather than arbitrary selection. The stale-error rate measures wrong confident answers when only the obsolete record remains.

These are fixture semantics, not a complete provenance or Byzantine-resilience protocol. Cryptographic attestation, source authority, shared upstream dependencies, and selective disclosure remain Mycelix-side work under [#6917](https://github.com/Luminous-Dynamics/mycelix/issues/6917).


## Exact-head E04 v0.1 result (2026-12-16)

Dedicated Rust 1.96.0 workflow [49710560319](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49710560319) passed at PR head `c57ed7e8b36f4b4ad01d4d6aa68a5dc14268497c`: formatting, 20 unit tests, release execution, output digest, and receipt upload.

The frozen 32-seed synthetic result produced these mean Brier scores under the 4-byte budget:

| Policy | Mean Brier | Stale-version error | Corrupt records retained |
|---|---:|---:|---:|
| No memory | 0.25000 | 0.00 | 0 |
| Full-memory reference | 0.02536 | 0.00 | 1 |
| Survival-value top-k | 0.53416 | 1.00 | 1 |
| Retrieval frequency | 0.18760 | 0.00 | 0 |
| Recency | 0.15016 | 0.00 | 1 |
| Random | 0.24187 | 0.25 | 0.281 mean |
| Predictive greedy (training traces) | 0.08776 | 0.00 | 0 |
| Predictive joint (training traces) | 0.05032 | 0.00 | 0 |
| Evaluator-only test oracle | 0.05032 | 0.00 | 0 |

The survival-value top-k score is worse than the no-memory baseline because it confidently retains an obsolete high-salience record and a corrupted distractor. The train-trace joint selector matches the test oracle's aggregate score in this toy environment. This demonstrates a failure mode of salience-only retention under this generator, not universal superiority of the predictive selector.

The deterministic policies' between-seed SD is zero for this fixture because task-family counts and binary correctness structure are fixed across seeds; the random policy has Brier SD 0.15488. These intervals are seed-ensemble variability diagnostics, not real-world population confidence intervals.

Artifact SHA256: `6aac1be786238347166946fa197d0adaf0a15a146a07f6f14900916b6c1df9a8`. Results SHA256: `7366d6bfbe2789b21836bc97b55700fdc848222803ae9bdcdf6b37a14e1b6650`. Full Symtropy CI remains separate and was still running at the point this receipt was captured.
