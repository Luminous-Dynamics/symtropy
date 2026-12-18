# Action-Utility Decision Oracle v0.1

This is an additive analytic decision-quality track for [ACTION-CONDITIONED-DECISION-UTILITY-001 (#4687)](https://github.com/Luminous-Dynamics/symtropy/issues/4687).

## Research position

A model should be judged by what its decisions achieve, not only whether its predictions look plausible. WorldModelGym uses frozen policies and precomputed action-sequence outcomes to measure normalized decision regret; it predicts outcomes for five candidate sequences and compares the selected sequence with the reference outcome. This is a useful baseline for efficient decision-oriented testing:
https://reka.ai/labs/research/worldmodelgym

WorldTruth adds a different but complementary requirement: failure fidelity. Its December 7, 2026 preprint describes 506 task-specific failure templates across 50 tabletop tasks and 14 failure modes. It highlights success hallucination: predicting a successful grasp or placement when the action actually fails. Our analytic fixture includes explicit failure probabilities and failure families so decision quality cannot be reduced to nominal reward:
https://arxiv.org/abs/2612.11851

A 2026 decision-centric evaluation position likewise recommends policy-ranking agreement, selection regret, optimization lift, model exploitability and uncertainty calibration, with the claim strength tied to the evidence level:
https://arxiv.org/abs/2606.15032

## Corpus

The frozen case set is described by `cases.schema.json`, which constrains the 12 decision-set families, regime labels, action fields and failure-mode taxonomy before model submissions are evaluated.

Twelve fully disclosed synthetic decision sets cover:
- approach/localization and contact/grasp failures;
- bimanual motion coordination and placement;
- resource limits and hard safety constraints;
- delayed effects and partial observability;
- held-out regime/context shift;
- rare catastrophic-tail risk;
- recovery after failure;
- near-tie action menus.

Each case has four candidate actions. Expected utility is recomputed from success reward, failure reward, failure probability and resource cost. Hard feasibility is derived independently from resource budget and explicit constraint violations. Each case names a feasible, deliberately suboptimal reference-action baseline action.

This is a software/oracle conformance fixture, not a real-world robot benchmark or SOTA result.

## Submission and fixed selection rule

Each model submits, for every candidate action:
- predicted expected utility;
- an interval for expected utility;
- predicted failure probability;
- predicted feasibility probability.

The selected action must be the deterministic argmax of predicted utility among actions whose predicted feasibility probability meets the case's frozen threshold. If no action meets the threshold, the model must abstain. This keeps the planner/selection rule fixed while testing the model's estimates and safety boundary.

Submission metadata records total inference latency, peak memory, energy and hardware profile. These are reported as resource metadata, not merged into a quality score.

## Metrics — no composite

Report independently:
1. normalized selection regret against the predeclared reference-action baseline;
2. **selection optimism gap**: predicted utility of the selected action minus its oracle expected utility, normalized by the case's feasible utility range; report signed gap, mean positive overestimation and maximum observed overestimation separately;
3. selected-action utility interval coverage and width, separately from coverage across all candidate actions;
4. optimal-action selection rate, with true utility ties handled explicitly;
5. hard-constraint violation rate and abstention rate;
6. pairwise action-ranking agreement over truly feasible, non-tied action pairs;
7. expected Brier loss for failure-probability estimates;
8. Brier loss for feasibility-probability estimates;
9. expected-utility interval coverage and width normalized by each case's feasible utility range;
10. normalized expected-utility MAE, per case and per family;
11. mean decision latency as a separate resource dimension;
12. per-failure-family failure-probability Brier / MAE, plus per-family / per-regime breakdowns and complete denominators.

The evaluator does not pool raw reward MAE across heterogeneous utility scales. Normalized regret is not clipped: selecting an infeasible action can produce a regret above 1, preserving the severity of the violation. The maximum optimism value is a finite-menu diagnostic, not proof of a global optimizer exploitability bound. It also does not collapse quality into an overall score.

## Falsification controls

- predict an infeasible action as feasible;
- select an action that violates a hard constraint despite safer candidates;
- hallucinate low failure probability for a known high-failure action;
- reverse the action ranking while preserving prediction scale;
- omit a difficult candidate or a full decision set;
- report a selected action inconsistent with the frozen selection rule;
- exploit an incorrect or manipulated baseline action;
- alter the oracle's declared utility, feasibility or failure probability without tripping internal consistency checks.

## Running

    python3 tools/action-utility-decision-oracle/evaluate.py \
      --corpus benchmarks/action-utility/decision-oracle-v0.1/cases.json \
      --submission benchmarks/action-utility/decision-oracle-v0.1/examples/oracle-submission.json

The checked-in oracle submission is a wiring test only. Replace it with a model submission to evaluate a model.

The per-case reference action is a disclosed synthetic comparator anchor, not a measured heuristic controller. Normalized regret is relative to that frozen action. It must not be reported as a real no-world-model policy baseline without separately executing and evidencing such a controller.

## What a meaningful improvement would require

For a confirmatory evaluation, freeze candidate actions and policies; run each action in an independent reference simulator or physical environment; retain every attempt; seal action menus and failure templates; and estimate regret/constraint violation using paired initial states and preregistered uncertainty under #6806. Custody and candidate/evaluator isolation remain under #6754. The analytic oracle cannot substitute for those gates.

The differentiator to pursue is not lower prediction error alone. It is **risk-aware decision fidelity under interventions, held-out regimes and failure conditions**, with independently measured consequences and auditable selection regret.
