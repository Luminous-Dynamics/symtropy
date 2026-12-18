---
title: Pareto Optimizer Benchmarks
version: 0.1
status: proposed-targets
date: 2026-12-18
---

# Pareto Optimizer Benchmarks v0.1

These are acceptance targets, not achieved performance. They validate a selector, not the scientific quality of upstream objective evidence.

## Correctness and safety targets

| Benchmark | Design | Target |
|---|---|---:|
| False dominance | Independently labeled interval portfolios | 0 / 10,000 |
| False frontier exclusion | Exact reference frontier comparison | 0 / 10,000 |
| Hard-gate leakage | Give Ineligible/Unassessed candidates extreme objective values | 0 candidates re-enter the frontier |
| Schema integrity | Missing objectives, unit mismatch, direction mismatch, duplicate names | 100% rejected |
| Determinism | Permute candidates and per-candidate objective order | 100% identical result |
| Boundary semantics | Touching intervals, zero-width intervals, equal bounds | Exact declared comparison rules |
| Overlap safety | Overlapping uncertainty ranges | Never falsely dominate |
| Result completeness | Every eligible candidate appears in frontier or dominated; every excluded candidate has reason | 100% |
| Scalability | 1,000 eligible candidates × 8 objectives on recorded runner | p95 <100 ms provisional target |
| Memory | Same benchmark | Record first; budget after measurement |

The zero false-dominance target is a release blocker. It is more important than a high aggregate accuracy score.

## Independent reference design

A Python oracle should implement the interval-dominance inequalities independently from the Rust implementation. Generate deterministic portfolios with:
- 2–8 objectives, mix of minimize and maximize;
- intervals that overlap, touch, contain one another or are strictly separated;
- zero-width exact values;
- equivalent profiles in shuffled objective order;
- eligible, ineligible and unassessed status;
- extreme attractive values on excluded candidates;
- duplicated IDs, names and schema errors in separate contract tests;
- empty eligible sets;
- ties and fully identical profiles.

Persist the seed and expected outputs in frozen fixtures. The Rust integration tests must consume the generated expected output, not ask Rust to label its own oracle. Minimize and freeze every discovered failure.

## Fair baselines

Compare:
1. weighted-sum selector with preregistered weights and normalization;
2. nominal-value Pareto selector;
3. conservative interval-aware Pareto selector;
4. exact independent Python reference.

Weighted sums may be included as a decision-analytic baseline, but not considered a truth oracle. Report how often weighted sums choose a candidate outside the robust frontier, how choices change under unit rescaling, and sensitivity to weights.

## Multi-objective planning metrics

Candidate objectives should be distinct, unit-bearing and scoped:
- L supplemental irrigation/kg edible harvest;
- kg edible harvest/m²/crop-cycle;
- water stress / plant survival;
- labour hours/crop-cycle;
- cost over a stated lifecycle horizon;
- biodiversity indicators under an explicit survey protocol;
- thermal exposure and shade;
- soil quality indicators measured with appropriate sampling.

Not all metrics must be maximized/minimized. Some belong as hard constraints, thresholds, or descriptive indicators. A preference for cheapness cannot compensate for prohibited species or an unsafe site.

## Reporting

Every result reports:
- code SHA and environment;
- corpus seed and fixture digest;
- candidate count, eligible count, objective count;
- frontier and dominated counts;
- excluded candidates by reason;
- false-dominance and false-exclusion counts;
- runtime distribution and machine details;
- confidence semantics for objective intervals.

Do not claim an ecological improvement because a plan has a Pareto frontier. The selector only preserves trade-offs among the values it was given.
