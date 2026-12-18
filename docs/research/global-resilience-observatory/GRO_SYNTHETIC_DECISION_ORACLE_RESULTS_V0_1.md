---
title: GRO-Bench Synthetic Decision Oracle Results
version: 0.1
status: synthetic-calculation-report
owner: research/resilience/simulation
evidence_class: synthetic
related:
  - GRO_DECISION_ROBUSTNESS_AND_ADAPTIVE_PATHWAYS_EXPERIMENT_V0_1.md
  - GRO_DECISION_ORACLE_SYNTHETIC_V0_1.json
---

# GRO-Bench Synthetic Decision Oracle Results V0.1

**Claim ceiling:** Synthetic contract consistency only.  
**Purpose:** Record the deterministic calculation and semantic checks for the initial decision oracle.  
**Not a field result, climate result, site assessment, validated Rust implementation or evidence of superiority over an external benchmark.**

## 1. Fixture evaluated

Input: GRO_DECISION_ORACLE_SYNTHETIC_V0_1.json

The fixture contains:
- 3 distinct synthetic causal model structures;
- 5 intervention portfolios;
- 15 model/action outcome pairs;
- 5 essential services;
- 3 population slices;
- explicit service availability floors and hard-feasibility dispositions.

The loss values are synthetic dimensionless units. They must not be interpreted as money, lives, physical service quantities or a real-world welfare function.

## 2. Semantic checks performed

The JSON was parsed successfully. The evaluation checked:
- exactly one outcome for every model/action pair (3 × 5 = 15);
- all expected model and action identifiers are present;
- the declared model-probability demonstration weights sum to one;
- every service-availability value is checked against the declared service floor for every population slice;
- hard-feasibility flags agree with the computed service-floor results;
- the declared violation list agrees with the service-floor failures;
- robust-feasible actions satisfy all service floors under all three model structures.

Result: 15/15 outcome pairs present; no service-floor/feasibility/violation mismatches.

These checks establish internal consistency of this synthetic fixture only. They do not establish physical validity, source truth, JSON Schema conformance of an external manifest, Rust compilation or operational performance.

## 3. Robust-feasible action set

Three actions meet all declared service floors under all three structures:

- distributed_reserve
- diversified_reserve
- adaptive_portfolio

The status quo fails service floors. The centralized_reserve option fails under the dependency-cascade and common-cause structures and therefore is not robust-feasible.

## 4. Decision-method results

### Expected-loss demonstration only

The fixture includes illustrative structure weights of 0.80 / 0.15 / 0.05 for capacity-limited / dependency-cascade / common-cause. These weights are intentionally marked unqualified and are used only to demonstrate sensitivity.

| Robust-feasible action | Weighted synthetic loss |
|---|---:|
| distributed_reserve | 38.00 |
| adaptive_portfolio | 43.25 |
| diversified_reserve | 57.20 |

Under these assumed weights, expected loss selects distributed_reserve.

This is not a qualified expected-loss recommendation. The model weights have no empirical or decision-theoretic justification.

### Minimax loss

| Robust-feasible action | Maximum loss across structures |
|---|---:|
| diversified_reserve | 59 |
| adaptive_portfolio | 60 |
| distributed_reserve | 70 |

Minimax loss selects diversified_reserve.

### Minimax regret

Regret is calculated against the best action feasible within each individual model structure. Robust-feasible candidates are then compared by their maximum regret across the three structures.

| Robust-feasible action | Maximum model-wise regret |
|---|---:|
| adaptive_portfolio | 15 |
| distributed_reserve | 20 |
| diversified_reserve | 34 |

Minimax regret selects adaptive_portfolio.

The three rules select three different portfolios. This is an intentional result of the constructed synthetic loss matrix, not a universal empirical result.

## 5. Weight-sensitivity demonstration

The expected-loss ranking changes when the illustrative weights change:

| Illustrative weights: capacity / cascade / common-cause | Lowest expected synthetic loss |
|---|---|
| 0.80 / 0.15 / 0.05 | distributed_reserve (38.00) |
| 1/3 / 1/3 / 1/3 | adaptive_portfolio (51.67) |
| 0.10 / 0.10 / 0.80 | diversified_reserve (50.90) |

This demonstrates why a model ensemble must not acquire implicit weights merely because an implementation needs a single number. A decision can reverse when the weighting assumption changes.

## 6. Matched lifecycle-cost envelopes

The oracle now declares three synthetic lifecycle-cost ceilings: 40, 50 and 65 cost units. Each method is evaluated against the same robust-feasible action set eligible under that ceiling.

| Cost ceiling | Eligible robust-feasible actions | Expected-loss demonstration only | Minimax loss | Minimax regret | Maximum regret of selected minimax-regret action |
|---:|---|---|---|---|---:|
| 40 | distributed_reserve | distributed_reserve | distributed_reserve | distributed_reserve | 5 |
| 50 | distributed_reserve; adaptive_portfolio | distributed_reserve | adaptive_portfolio | adaptive_portfolio | 15 |
| 65 | distributed_reserve; diversified_reserve; adaptive_portfolio | distributed_reserve | diversified_reserve | adaptive_portfolio | 15 |

Budgeted regret uses a **same-budget, per-model reference**: the comparator for model m is the lowest-loss action that is feasible in m and whose lifecycle cost is at most the same ceiling. The reference may differ by model, but the candidate policy must remain robust-feasible across all models. This avoids comparing a constrained option with an over-budget hindsight action.

This is a more defensible comparison than ranking options with different lifecycle costs and no common budget. The ceiling defines eligibility; it does not imply that every eligible action spends the full budget. Costs remain synthetic units, not currency.

The raw, unbudgeted method results earlier in this report are retained only to illustrate the decision criteria over the full robust-feasible set. For any comparative claim, use the matched-budget rows and report the selected action's actual lifecycle cost and the per-model regret references.

## 7. What this fixture does not yet evaluate

The current fixture is a static outcome matrix. It does not yet simulate:
- within-model aleatory distributions or CVaR;
- time-series service delivery or cumulative service deficit;
- trigger timing, delayed observations or actual adaptive pathway switching;
- observation selection or value of information;
- counterfactual intervention attribution;
- ecological effects, lifecycle maintenance dynamics or institutional authority state;
- physical or field observations.

These are explicit next implementation requirements, not implied successes.

## 8. Next executable increment

Implement a Rust decision evaluator that reads this fixture and independently reproduces:
1. hard-feasibility checks from service floors;
2. expected-loss results only when a declared probability vector is explicitly marked qualified;
3. minimax loss;
4. model-wise regret and minimax regret;
5. weight-sensitivity tables;
6. a canonical result receipt binding input digest, evaluator version, model-set completeness, exclusions and claim ceiling.

The Rust evaluator must reject unqualified probability weights for production expected-loss decisions. It must also reject incomplete model/action matrices rather than silently dropping an outcome.

**Current status:** fixture consistency and the calculations above have been checked; a Rust executable, CI run, external benchmark reproduction and real-world validation remain pending.
