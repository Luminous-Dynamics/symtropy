# Analytic Mechanism-Consistency Micro-Corpus v0.1

This fixture extends the existing [ACTION-CONDITIONED-DECISION-UTILITY-001 (#4687)](https://github.com/Luminous-Dynamics/symtropy/issues/4687). It is a small analytic conformance corpus, not a new benchmark owner or causal-inference subsystem.

## Why it exists

A 2026 study of time-series world models found that prediction error and mechanism consistency can diverge: the lowest-error configuration was at or below chance on mechanism consistency in four of five datasets with declared mechanisms. The study defines mechanism consistency around declared action-to-state response directions, and shows that directional supervision can improve this diagnostic without changing MAE. See https://arxiv.org/abs/2610.01842.

This corpus makes the evaluator contract executable before learned models, public datasets or expensive simulations enter the loop.

## Cases

The public synthetic corpus has 13 paired probes:

- positive and negative continuous linear effects;
- a true null effect;
- a discrete mode transition;
- an event-triggered response;
- a threshold that is not crossed and a threshold that is crossed;
- a delayed effect probed before and after its lag;
- a saturating positive response;
- the same action under positive and negative moderator regimes;
- a confounded observational association with no action effect under intervention.

Each case freezes low/high action values, context, horizon, oracle outcomes, expected directional sign and a null-effect tolerance. These are analytic truths, not empirical or clinical claims.

## Prediction contract

A model submits exactly one result per case:

- case_id;
- predicted outcome under the low action;
- predicted outcome under the high action;
- a two-sided interval for the predicted action contrast.

The evaluator rejects missing, duplicate, extra, non-finite and malformed predictions. It never silently drops difficult cases.

## Metrics — no composite score

Report separately:

1. Directional accuracy on non-null cases.
2. Null false-assertion rate: fraction of true-null cases where the predicted contrast exceeds the predeclared null tolerance.
3. Absolute effect-size error.
4. Contrast interval coverage against the analytic true delta.
5. Mean contrast interval width.
6. Per-mechanism-family breakdown and complete denominators.

A high directional score does not imply accurate effect size, calibrated uncertainty, causal identification or downstream decision utility. The evaluator reports those dimensions separately. It deliberately does **not** pool effect-size MAE or interval width across heterogeneous outcome scales; those remain per mechanism family and per case. The global direction and null rates are descriptive summaries of this small disclosed corpus, not inferential estimates.

The directional probe is an adapted high-versus-low action contrast. It is motivated by the 2026 mechanism-consistency work, but it is not a reproduction of that paper's datasets, exact estimator or experimental protocol.

The pilot corpus is public and small. It is suitable for software conformance, not for a statistical SOTA claim. Later editions should add held-out functions, randomized thresholds, mixed continuous/mode/event actions, nuisance dynamics, partially observed moderators, out-of-domain regimes and sealed negative controls. The statistical design and stopping rules remain with #6806.

## Running

    python3 tools/mechanism-consistency-bench/evaluate.py \
      --cases benchmarks/action-utility/mechanism-consistency-v0.1/cases.json \
      --predictions benchmarks/action-utility/mechanism-consistency-v0.1/examples/oracle-predictions.json

Replace the example submission with a model's own prediction file when scoring it. The included oracle submission is a wiring test and must not be treated as a model benchmark result.

The evaluator uses only the Python standard library. Its output is a per-metric report with no aggregate leaderboard score.

## Ownership

- #4687 owns the action-conditioned model comparison, paired intervention protocol and decision-utility outcome.
- This micro-corpus contributes public analytic mechanism fixtures and a reference scoring implementation.
- #6806 owns statistical inference, confidence sequences, multiplicity and stopping.
- #6754 owns evaluation custody, privilege boundaries and attempt accounting.

The corpus does not prove real-world causal validity, physical fidelity, sim-to-real transfer or safety.
