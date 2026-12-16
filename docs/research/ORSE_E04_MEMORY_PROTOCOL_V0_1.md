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

The train task mixture and test task mixture differ. The selector receives memory records and past training queries with observed outcomes; it does not receive held-out test queries or labels.

## Policies

- No persistent memory.
- Full-memory storage upper-bound reference.
- Symthaea `Episode::survival_value` ranking under a byte-matched top-k policy.
- Recency-only.
- Random byte-matched.
- Greedy predictive selection from training traces.
- Joint/exhaustive predictive selection from training traces (privileged combinatorial search, but no test leakage).
- Evaluator-only test-set oracle under the same budget.

The survival-value baseline reproduces the formula from the current Symthaea implementation but uses budget-matched top-k selection. It is not identical to the production threshold-based `EpisodicMemory::prune` call. This distinction must remain visible in reporting.

## Metrics

- Brier score and log loss.
- Paired predictive-sufficiency gap against full memory, by seed.
- Brier score by task family: direct, redundant, XOR synergy, latest version, and unknown.
- Coverage and abstention.
- Retained bytes.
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
- The training selector must not receive held-out outcomes.
- The test oracle must remain evaluator-only.

## Reproduction

```bash
cargo fmt --manifest-path crates/tools/orse-e04/Cargo.toml -- --check
cargo test --manifest-path crates/tools/orse-e04/Cargo.toml
cargo run --release --manifest-path crates/tools/orse-e04/Cargo.toml
```

Rust 1.96.0 exact-head workflow is defined in `.github/workflows/orse-e04.yml`. No test pass is claimed until that workflow succeeds and its result receipt is inspected.
