# Spacecraft robust decision-value observation benchmark v0.1

Status: executable scenario-based EVSI evaluator and synthetic known-answer suite; no HIL/physical/flight qualification.

Related:
- [#7989 — robust EVSI under prior/likelihood ambiguity](https://github.com/Luminous-Dynamics/symtropy/issues/7989)
- [#7988 — nominal fixed-point EVSI](https://github.com/Luminous-Dynamics/symtropy/pull/7988)
- [#7957 — falsification-oriented observation](https://github.com/Luminous-Dynamics/symtropy/pull/7957)

## 1. Why nominal EVSI is not enough

Nominal EVSI is conditional on a single prior, action-loss table and observation-likelihood model. A sensor can have attractive value under one assumed sensitivity/false-alarm rate and lose that value under plausible lighting, calibration, target, timing or common-cause conditions. A proposal can also remain positive on average while becoming negative in a low-probability but admissible scenario.

The robust evaluator therefore freezes a finite ambiguity set before evaluation and reports both average and worst-case decision value.

## 2. Robust selection semantics

A proposal can be selected only if:
- capability and operating scope match;
- latency and energy fit the candidate envelope in every scenario;
- net EVSI is strictly positive in every scenario.

The primary robust objective is:

[
operatorname{RobustNetEVSI}(O)=min_{s\in\mathcal{S}} left(EVSI_s(O)-C_s(O)ight)
]

where (mathcal{S}) is the pre-registered evaluator ambiguity set and (C_s) is the decision cost in the same utility units as action loss.

The evaluator separately reports the scenario-weighted mean and the lower-tail CVaR over the worst 5% of scenario probability mass. A positive mean does not rescue a proposal with negative worst-case net EVSI.

## 3. Scenario semantics

An episode has one evaluator-owned scenario set. Scenario members can vary:
- hypothesis priors;
- action consequences/loss tables;
- sensor outcome likelihoods;
- latency and energy;
- decision/sampling costs.

The hypothesis, action and proposal identity sets remain stable across scenarios. This prevents the evaluator from quietly changing the underlying task while modeling uncertainty.

Scenario weights are used for expected-value and CVaR summaries. They are not candidate-visible. Every scenario must have positive weight and scenario weights must sum exactly to one million PPM. Within each scenario, prior and conditional likelihood vectors are normalized independently and exactly.

A robust recommendation must be feasible and positive in all scenarios, independent of scenario weight. This is a deliberate fail-closed choice: a low-weight but pre-registered admissible failure condition still blocks a robust recommendation.

## 4. Metrics

For every proposal:
- per-scenario gross EVSI and net EVSI;
- worst-case gross and net EVSI;
- scenario-weighted mean gross and net EVSI;
- lower-tail CVaR 5%, with partial scenario weight at the tail boundary;
- count and total PPM mass of scenarios with negative net value;
- robust feasibility, worst-case latency and energy;
- dependency-overlap independent-evidence EVSI;
- per-scenario baseline action and action changes;
- robust oracle-best proposal and regret.

The CVaR statistic answers: “How bad is the average net value in the worst 5% of pre-registered scenario mass?” It does not estimate probability outside that set.

## 5. Numeric and audit contract

The evaluator uses the nominal EVSI PPM/Q32/milli-loss fixed-point contract. Priors, each outcome-likelihood row and scenario weights must sum exactly to one million PPM. Action/loss matrices must be complete for every scenario. Products and sums are bounded and checked. Action tie-breaking is lexicographic and deterministic. Scenario receipts preserve evaluator scenario order; keys within a receipt are canonical.

Candidate model IDs, model digests and dependency declarations must match evaluator truth in every scenario. Any shared dependency removes independent-evidence value credit, while raw gross/net EVSI remains visible. This overlap rule is conservative but not a physical independence proof.

## 6. Frozen challenge suite

Eight synthetic episodes × three scenarios exercise:
1. **Rare high-consequence fault:** prior and observation likelihood shift; the third scenario also changes the downstream loss model.
2. **Entropy without decision change:** observations split hypotheses but never change the best action; EVSI remains exactly zero.
3. **Symmetric pose alias:** asymmetric viewpoint has positive value for a mirrored-pose decision under shifted priors and degraded correspondence quality.
4. **Correlated evidence:** shared RGB/event dependency leaves gross EVSI visible but receives zero independent-evidence credit.
5. **Deadline robustness:** observation is nominally fast but violates the deadline in another allowed scenario.
6. **Cost robustness:** observation has positive gross value but negative net value across cost stress scenarios.
7. **Capability gap:** a useful LiDAR proposal remains unavailable.
8. **Insufficient evidence:** the candidate cannot disguise missing current evidence as zero EVSI or no-value.

## 7. Limitations and required follow-on

1. The ambiguity set can be incomplete. Robustness is only as meaningful as its scenario coverage and elicitation governance.
2. Scenario weights and CVaR tails are evaluator assumptions, not empirical frequencies unless calibrated from held-out data.
3. Observation likelihoods need independent calibration on HIL and later operational sensor outcomes.
4. Correlated multi-sensor likelihoods require joint/conditional models; dependency overlap is only a conservative lineage proxy.
5. Parameter uncertainty should eventually be represented by a continuous/set-valued likelihood family or distributionally robust optimization, not only a finite scenario list.
6. Sequential EVSI should model changing deadlines, adaptive stopping, observations that change later sensor capabilities and information acquisition failures.
7. Decision-loss tables require independent review and consequence-analysis; otherwise a precise EVSI can merely optimize an unreviewed objective.

## Claim ceiling

A high robust EVSI is conditional on the declared ambiguity set, priors, action set, loss tables and likelihood models. It is not a universal guarantee over unmodeled reality. No runtime sensor controller, sensor command, pose qualification, FEP action-selection path, guidance/control authority, maneuver authority or flight-readiness claim is added.
