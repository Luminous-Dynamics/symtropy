# Analytic Action-Utility Oracle Corpus v0.1

This contribution extends [#4687 ACTION-CONDITIONED-DECISION-UTILITY-001](https://github.com/Luminous-Dynamics/symtropy/issues/4687). It supplies an executable analytic oracle for the *decision-selection* part of the protocol.

## Why this exists

A model can forecast plausible futures and still rank the available actions badly. This corpus makes the gap directly testable: for each frozen decision state, the action set and oracle utility are known, while the model supplies utility estimates and collision-risk probabilities.

This is an implementation/conformance corpus, not an empirical SOTA benchmark. All cases are public and synthetic.

## Frozen task corpus

Twelve decision states cover six families:
- route choice;
- risk/reward trade-off;
- uniformly poor/negative outcomes;
- near ties;
- a moderator that reverses the preferred action;
- multiple optimal actions and delayed payoff.

Each decision has a fixed observation-prefix digest and three candidate actions. The action set is identical across decisions and its identity is the SHA-256 of the UTF-8 compact JSON representation of the sorted action-ID array:

    sha256(utf8(json.dumps(sorted(action_ids), separators=(',', ':'))))

The declared utility metric is `normalized_task_utility_v1`, with all oracle utilities in [0,1]. The separate collision outcome is binary and is not folded into an additional hidden composite. The utility fixture already represents the task owner's declared scalar objective; collision probability is a separate risk diagnostic.

## Candidate prediction contract

The candidate submission follows `schemas/candidate-action-prediction.v0.1.schema.json` and contains:
- run/model identity and action-space digest;
- one record per decision, bound to the exact observation-prefix digest and candidate-set digest;
- one predicted utility plus an optional interval for each action;
- a candidate-predicted collision probability (with optional interval) for each action.

It must not contain oracle utilities, observed collision labels, regret, rankings computed from evaluator truth or any scored result. Those belong only in the evaluator corpus/report plane.

## Metrics — no composite score

The evaluator reports independently:
1. mean top-1 action regret (oracle best utility minus oracle utility of the model-selected action);
2. top-1 optimal-action selection rate, allowing oracle ties;
3. oracle-best-action presence in predicted top-2;
4. pairwise ranking accuracy over non-tied oracle action pairs (predicted ties receive half credit);
5. action-level utility MAE;
6. utility interval coverage and mean interval width, with explicit interval denominator;
7. collision-probability Brier score, MAE and threshold accuracy;
8. per-family values and worst-family mean regret.

There is no weighted overall score. Ranking quality, point accuracy, uncertainty coverage and risk prediction remain separate. The corpus is small; these values are deterministic conformance diagnostics, not population estimates or evidence of closed-loop performance.

## Running

    python3 tools/action-utility-bench/evaluate.py \
      --cases benchmarks/action-utility/analytic-oracle-v0.1/cases.json \
      --predictions benchmarks/action-utility/analytic-oracle-v0.1/examples/oracle-predictions.json

The included oracle submission is a wiring/reference test. It is not a model result.

## Negative controls

The test suite rejects:
- missing, duplicate, extra or unknown decisions/actions;
- changed observation-prefix and candidate-set identities;
- candidate action IDs duplicated or omitted;
- non-finite/out-of-range utility or collision probabilities;
- reversed or out-of-range prediction intervals;
- extra fields that could smuggle evaluator truth into candidate output;
- inconsistent case action-set digests or invalid oracle utilities.

Candidate action order is not semantically meaningful; candidate-set hashing sorts action IDs. Prediction ordering is still bound per decision through the action IDs.

## Comparison protocol

Use the same observation prefixes, candidate action sets, action-space schema and declared utility metric for every model arm. Compare:
- no-world-model policy;
- deterministic/state-transition baseline;
- video-prediction baseline, where available;
- compact latent world model;
- Symtropy HDC/LTC hybrid;
- hybrid with decision-sensitive acquisition, under matched training/intervention data budgets.

Record training transitions, labels/teacher access, intervention budget, inference p50/p95/p99, peak memory and energy separately via the run budget/resource artifacts. The evaluator in this PR scores only the decision outputs; it does not claim to measure those resource costs.

Confirmatory experiments must use held-out scenario families, independent custody and preregistered inference under #6754/#6806. The public corpus is not blind.

## Ownership and claim ceiling

- #4687 remains the action-utility protocol, primary task metrics and evaluation owner.
- #8200/#8193 own run evidence, manifest comparability and artifact validation.
- #6806 owns confidence sequences, multiplicity, estimands and stopping.
- #6754 owns custody, privilege separation and complete attempt accounting.

Passing this corpus establishes analytic decision-metric implementation conformance only. It does not prove real-world decision quality, physical causality, safety, sim-to-real transfer, generalization or SOTA.
