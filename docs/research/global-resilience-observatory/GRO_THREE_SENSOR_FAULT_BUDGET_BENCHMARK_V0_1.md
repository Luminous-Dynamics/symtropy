# Three-sensor fault-budget benchmark — v0.1

**Status:** synthetic reference experiment; Rust regression test authored, execution pending toolchain/CI recovery.

## Question

Does redundant sensing preserve a non-anticipative robust policy when measurements can be wrong, and where does the policy fail as the sensor fault set expands?

This extends the existing set-valued information-state viability evaluator. It does not change the evaluator's semantics or introduce probabilities. A reading is treated as *possible* whenever it is permitted by the declared fault relation. The controller must remain viable for every possible reading and every registered system disturbance.

## Synthetic construction

The fixture retains the parent GRO problem: three model structures, three latent service states, two actions, two system disturbances per model, six initial model/state pairs and a two-step horizon.

Three binary sensors each report a synthetic classification:

- codeword `000`: healthy;
- codeword `111`: strained.

For a true codeword (c), an observed vector (y) is admissible when its Hamming distance (d_H(c,y)) is within the mode's fault budget.

| Observation mode | Allowed readings | Intended stress |
|---|---|---|
| Passive aggregate | Healthy and strained share one signal | No useful state separation |
| Ideal diagnostic | Perfect healthy/strained labels | Upper-bound reference |
| Three sensors, ≤1 fault | (d_H(c,y)\leq 1) | One arbitrary bit may be wrong per reading |
| Three sensors, ≤2 faults | (d_H(c,y)\leq 2) | Two arbitrary bits may be wrong |
| Three-sensor common mode | Healthy and strained may both emit `000` or `111` | Correlated unanimous inversion |
| Five sensors, ≤2 faults | \(d_H(c,y)\leq 2\), with 5-bit codewords | Two arbitrary bits may be wrong |

The failed state emits `failure_alarm` in all five modes. This is intentionally a clean alarm assumption, not a demonstrated detection capability.

## Reference results

The checked-in fixture was replayed with an independent JavaScript implementation of the finite-set dynamic program. The Rust integration test asserts the same core outcomes but has not yet been executed.

| Mode | Distinct initial readings | Viable initial readings | Support fraction* | Reachable belief counts by step | Reachable policy rules |
|---|---:|---:|---:|---|---:|
| Passive aggregate | 1 | 0 | 0% | 0 / 0 / 0 | 0 |
| Ideal diagnostic | 2 | 2 | 100% | 2 / 3 / 4 | 5 |
| Three sensors, ≤1 fault | 8 | 8 | 100% | 2 / 3 / 4 | 5 |
| Three sensors, ≤2 faults | 8 | 0 | 0% | 0 / 0 / 0 | 0 |
| Three-sensor common mode | 2 | 0 | 0% | 0 / 0 / 0 | 0 |
| Five sensors, ≤2 faults | 32 | 32 | 100% | 2 / 3 / 4 | 5 |

*Support fraction is the count of distinct initial reading tokens whose induced belief admits a policy viable over the *entire declared horizon*, divided by the number of distinct initial reading tokens. It is **not** a probability, frequency, sensor accuracy estimate, or population coverage statistic.

The three-sensor one-fault code and five-sensor two-fault code preserve the same reachable robust policy-tree size as the ideal diagnostic in this fixture. For a repetition code of odd length \(n=2t+1\), the two codewords have Hamming distance \(n\), so the Hamming balls of radius \(t\) do not overlap. The benchmark confirms \(n=3,t=1\) and \(n=5,t=2\): every permitted reading maps to one safe latent-state family and selects its corresponding action.

The result is deliberately adversarial: allowing two bit errors causes overlap between healthy and strained observation sets. Although some initial reading tokens are unambiguous, subsequent observation branches cannot all be kept viable over the complete horizon. A common-mode inversion creates overlap immediately. The evaluator therefore rejects both as fully viable policies instead of reporting average accuracy that could hide the decisive failure branch.

## What this establishes — and does not

It establishes a reproducible finite-state counterexample to the idea that sensor count alone implies observability or resilience. Under the declared independent-bit budgets, three sensors tolerate one bad reading and five sensors tolerate two; three sensors under a two-fault budget and the tested unanimous common-mode inversion do not support a robust policy over the horizon. The result depends on independent bounded bit errors, not merely on installing more devices.

It does **not** establish sensor hardware reliability, real-world fault independence, a recommended sensor count, operational safety, or economic value. In particular, the fixture does not model persistence of a failed sensor, failure of the alarm channel, missing readings, stale data, latency, calibration drift, adversarial spoofing, shared power/communications, or sensor procurement and lifecycle costs.

The most important follow-on is to move from a static observation relation to a sensor-state model: each sensor should have health, calibration, energy, communications and timestamp state; common-cause hazards should act on shared dependencies; inspections and sensing actions should consume explicit resource budgets. That will let us measure the value of *maintainable, independent, timely sensing*, rather than just idealized information.

## Proposed benchmark ladder

1. **Exact finite reference:** passive, oracle, three-sensor/one-fault, three-sensor/two-fault, five-sensor/two-fault, common-mode and no-signal modes. Keep set-valued guarantees separate from probabilistic estimates.
2. **Sensor dynamics:** persistent stuck-at faults, intermittent dropout, false alarms/misses, drift, delayed and stale observations, spoofing, and shared power/network failure.
3. **Matched-cost placement:** compare random placement, geometric coverage, correlation-aware placement, feature-attribution placement, entropy/information-gain selection, expected value-of-information, and decision-focused robust sensing under identical sensor, energy, bandwidth and compute budgets.
4. **Held-out stress testing:** train/tune on one family of model structures and disturbances; report performance on unseen dependency graphs, common-cause events, spatial clusters and sensor fault patterns.
5. **Real-world validation:** replay time-stamped water, electricity, telecommunications and transport data with ground-truth or independently audited event labels; begin in shadow mode before any operational use.

## Metrics to report

- robust initial-belief support and horizon viability, by model and hard-negative family;
- false-safe policy rate (target: zero on the frozen adversarial contract, not a claim of zero real-world risk);
- worst-model loss/regret and essential-service floor violations;
- detection lead time, false-alarm/miss rate and uncertainty-set calibration (probability metrics only when a calibrated probability model exists);
- sensor count, lifecycle cost, energy, bandwidth, compute, maintenance burden and failure-domain diversity;
- marginal decision value per sensor/resource unit, including cases where sensing does not change the selected action;
- robustness under held-out common-cause and correlated-failure scenarios.

A headline improvement target for later real-data trials is at least **+10 percentage points of robust viability coverage** over the strongest matched-cost baseline, with no increase in hard-negative false-safe acceptance. This is a research target, not a result from this synthetic fixture. The existing GRO regret target (at least 20% lower maximum model-wise regret at matched budgets) remains a separate outcome measure.

## Relation to current work

- Memarzadeh & Pozzi, *Value of information in sequential decision making: Component inspection, permanent monitoring and system-level scheduling* (2016), DOI: [10.1016/j.ress.2016.05.014](https://doi.org/10.1016/j.ress.2016.05.014), develops VoI for partially observable infrastructure inspection and monitoring.
- Leung, Zhou & Bae, *Data-driven sensor placement for predictive applications: a Correlation-Assisted Attribution Framework (CAAF)* (2026), [Communications AI & Computing](https://www.nature.com/articles/s44488-026-00011-1), addresses correlated candidate sensor locations for predictive tasks.
- *Optimal condition-based maintenance and inspection strategy under imperfect condition monitoring* (2026), [Reliability Engineering & System Safety](https://www.sciencedirect.com/science/article/pii/S095183202601478X), considers imperfect continuous monitoring and costly perfect inspections through a POMDP/value-of-information lens.

GRO's proposed distinction is to score these methods by their effect on **robust decision viability under bounded observation faults**, while separately reporting predictive quality, expected VoI and lifecycle cost. That makes a sensor placement benchmark decision-centric rather than coverage- or prediction-centric.
