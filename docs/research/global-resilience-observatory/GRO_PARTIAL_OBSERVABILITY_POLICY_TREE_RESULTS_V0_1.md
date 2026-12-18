---
title: GRO-Bench Partial-Observability Policy-Tree Results
version: 0.1
status: synthetic-reference-calculation
owner: research/resilience/simulation
evidence_class: synthetic
related:
  - GRO_PARTIAL_OBSERVABILITY_VIABILITY_ORACLE_SYNTHETIC_V0_1.json
  - GRO_DECISION_ROBUSTNESS_AND_ADAPTIVE_PATHWAYS_EXPERIMENT_V0_1.md
  - GRO_HISTORICAL_KNOWN_FUTURE_AND_COST_EFFICIENCY_BENCHMARK_V0_1.md
---

# GRO-Bench Partial-Observability Policy-Tree Results V0.1

**Claim ceiling:** Synthetic contract consistency only.  
**Status:** Independent JavaScript reference replay of the frozen transition/observation fixture. The Rust evaluator source and adversarial tests are committed, but Rust compilation and test execution are not claimed here.

## 1. Fixture

Input: GRO_PARTIAL_OBSERVABILITY_VIABILITY_ORACLE_SYNTHETIC_V0_1.json.

The fixture contains:
- 3 alternative model structures;
- 3 latent states: healthy, strained and failed;
- 2 actions;
- 2 disturbances per model;
- 6 initial model/state pairs;
- 2 observation modes;
- 2 decision steps;
- a shared five-token observation vocabulary.

The observation vocabulary fixes one controller-visible meaning for each observation identifier across model structures. Model identity is never a policy input. The fixture is finite, synthetic and idealized.

## 2. Reference calculation

The independent reference evaluator:
1. constructs each observation-consistent initial belief set from the six initial latent pairs;
2. performs finite-horizon backward viability over every possible model/state belief mask;
3. selects one action for each viable belief set and time;
4. applies every registered disturbance for every latent model/state pair;
5. partitions successor pairs by the observation that can actually be received;
6. requires every possible successor belief to be viable;
7. traverses forward from viable initial observation beliefs under the selected policy to produce reachable policy states and counts.

No probabilities are assigned to model structures, observation modes or disturbances.

## 3. Known-answer results

| Observation mode | Initial observation groups | Viable initial groups | Reachable belief counts by step | Reachable policy rules |
|---|---:|---:|---|---:|
| passive_aggregate | 1 | 0 | 0 / 0 / 0 | 0 |
| active_diagnostic | 2 | 2 | 2 / 3 / 4 | 5 |

The all-mask viability kernel counts are separate from reachability:

| Observation mode | Viable masks at step 0 | At step 1 | At terminal step |
|---|---:|---:|---:|
| passive_aggregate | 1 | 14 | 63 |
| active_diagnostic | 14 | 14 | 63 |

The difference matters. A large number of mathematically viable belief masks may never be reached from the initial information state under the selected policy. The receipt therefore now includes both:
- viable_belief_count_by_step, which counts viable masks in the finite universe;
- reachable_belief_count_by_step, which counts masks reachable from the initial observation partition under the selected policy.

The policy receipt includes all reachable belief/action rules, not merely the initial action. For active_diagnostic it includes two root rules and three second-step rules. The passive mode has no viable initial observation belief and therefore no authorized policy rule.

## 4. Interpretation

In this synthetic fixture, passive aggregation cannot distinguish healthy from strained service states and therefore cannot support a robust viable policy for both. The idealized diagnostic mode separates those two safe states and yields a non-anticipative policy across all three model hypotheses and all registered disturbances.

This is not a sensor performance result. The diagnostic observation profile is deliberately perfect. The fixture does not include:
- false positives or false negatives;
- noise, drift, stale measurements, latency or communication loss;
- observation acquisition cost or energy;
- sensor-placement constraints;
- active-sensing intervention side effects;
- real physical service quantities or validated safe thresholds.

The result establishes only that the finite set-valued transition and observation contracts produce the declared known-answer dispositions.

## 5. Implementation changes recorded

The Rust information-state evaluator now:
- shares one observation vocabulary across model structures;
- rejects observation IDs missing from that vocabulary;
- emits the reachable policy tree through all decision steps;
- emits reachable belief counts separately from all viable-mask counts;
- uses the same successor-belief routine for backward viability and forward policy-receipt replay;
- bounds action count, disturbance count per model and total transition count before allocating transition tables;
- retains no-probability semantics and the recommendation_authorized=false boundary.

Adversarial Rust tests are authored for the complete reachable policy receipt, the shared observation vocabulary and dimension limits. They remain unexecuted until a Rust toolchain or CI result is available.

## 6. Next experiment

Replace the idealized observation profile with a set of finite sensor observation relations including:
- false-positive and false-negative possibilities;
- missing observations and delayed observations;
- calibration drift and common-mode sensor failure;
- correlated measurements and shared communications gateways;
- temporary inspection and safe active probes;
- sensing cost, lead time and action side effects.

The next benchmark must compare passive sensing, random placement, observability-informed sensing and decision-focused active sensing at matched sensor and operational budgets. It must report coverage and robust viability together; conditional accuracy alone is insufficient.

**No field-safety, climate, infrastructure or external SOTA-superiority claim is authorized.**
