# space-decision-evsi-bench

Fixed-point expected value of sample information (EVSI) for offline spacecraft observation-decision evaluation.

This is a distinct upgrade from pairwise hypothesis-separation scoring. It evaluates whether an observation is expected to improve a downstream decision under an evaluator-hidden prior distribution, action-loss matrix and observation likelihood model.

## Decision model

For hidden hypotheses (H_i), prior probabilities (p_i), downstream actions (a), and losses (L(a,H_i)), the current Bayes risk is:

[
R_0 = \min_a \sum_i p_i L(a,H_i)
]

For an observation outcome (o) with likelihood (P(o\mid H_i)), expected post-observation Bayes risk is:

[
R_1 = \sum_o \min_a \sum_i p_i P(o\mid H_i)L(a,H_i)
]

Then gross EVSI is (R_0-R_1). The outcome-likelihood form computes the predictive expectation directly without separately normalizing each posterior. It is algebraically equivalent and avoids floating-point posterior division.

## Fixed-point contract

- Priors and conditional observation likelihoods use integer parts per million (PPM); each prior vector and each hypothesis's full outcome-likelihood row must sum exactly to 1,000,000.
- Loss and decision cost use integer milli-loss units, bounded to 1,000,000.
- EVSI and resource ratios are emitted in Q32 fixed point.
- All probability-weighted loss products use checked wide integer arithmetic. The bounded input contract keeps serialized risk numerators within u64.
- Action ties are resolved lexicographically by action ID. Outcome rows and receipt keys use deterministic ordering.
- No floating-point arithmetic is used for the EVSI calculation.

The evaluator reports gross EVSI, declared decision cost, net EVSI, optimal action before observation, optimal action after each possible outcome, action-switch count and EVSI per millisecond / per millijoule.

## Evidence independence

The evaluator independently checks the candidate's declared current-evidence and proposal dependency sets against its hidden dependency ledger. If a proposed observation shares any dependency with current evidence, its independent-evidence EVSI credit is conservatively set to zero. Raw EVSI is still reported.

This is a dependency-graph overlap proxy only. It does not prove physical independence, absence of common-cause faults, independent power/clock/calibration, or separate sensing physics. Those require physical architecture evidence and fault-injection/HIL tests.

## Frozen eight-episode challenge

1. Rare catastrophic fault: a low-prior but high-loss fault can make an observation decision-relevant.
2. Entropy without decision change: a perfect label observation separates two hypotheses but never changes the optimal action, so EVSI is exactly zero.
3. Symmetric pose alias: an asymmetric viewpoint can distinguish mirrored spacecraft poses when that changes the downstream approach decision.
4. Shared dependency: an observation can have positive gross EVSI but receives no independent-evidence credit when it reuses the current camera/clock path.
5. Deadline violation: a useful observation arriving too late is inadmissible.
6. Excessive sampling cost: gross EVSI is positive but net EVSI is negative after declared decision cost.
7. Missing capability: an otherwise useful LiDAR proposal is inadmissible when the candidate capability profile lacks it.
8. Insufficient evidence: the candidate must explicitly report that it cannot responsibly rank observations.

All priors, outcomes, losses, identifiers and digests in the frozen fixture are synthetic. They are not flight data, measured sensor performance or a recommendation to command a real sensor.

## Run

```sh
cargo fmt --manifest-path tools/space-decision-evsi-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-decision-evsi-bench/Cargo.toml
cargo clippy --manifest-path tools/space-decision-evsi-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-decision-evsi-bench/Cargo.toml -- \
  --candidate research/spacecraft/decision-evsi-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/decision-evsi-evaluator-key-known-answer-v0.1.json
python3 scripts/space-decision-evsi-challenger.py \
  --candidate research/spacecraft/decision-evsi-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/decision-evsi-evaluator-key-known-answer-v0.1.json
```

The Python challenger is test-only and independently recomputes the evaluator receipt. It is not a production dependency.

## Claim boundary

EVSI is conditional on the evaluator's priors, action set, loss table and likelihood model. It is not an intrinsic sensor value, a calibrated real-world probability, or proof that the observation model is correct. The evaluator does not acquire or command sensors and grants no pose, guidance, control or maneuver authority.


---

# Sequential/adaptive EVSI companion

The `space-sequential-evsi-bench` binary evaluates a two-stage decision tree: a root observation, a follow-up (or stop) choice for each root outcome, then terminal actions for every leaf. Follow-up likelihoods are conditional on both the hidden hypothesis and the root outcome: (P(o_2\mid H_i,o_1)). This avoids treating correlated or conditionally useful sensing as two independent unconditional EVSI scores.

It computes baseline Bayes risk, candidate terminal risk, leaf-wise optimal terminal risk, root-only risk, sequential gross/net EVSI, incremental second-stage value, terminal-action regret, expected follow-up count/cost, and expected/worst-path latency/energy. Every positive-probability path must satisfy capability, scope, deadline and energy constraints. The evaluator validates exact leaf coverage and exact model/dependency joins.

Run:

    cargo run --quiet --manifest-path tools/space-decision-evsi-bench/Cargo.toml --bin space-sequential-evsi-bench -- --candidate research/spacecraft/sequential-evsi-candidate-known-answer-v0.1.json --evaluator research/spacecraft/sequential-evsi-evaluator-key-known-answer-v0.1.json
    python3 scripts/space-sequential-evsi-challenger.py --candidate research/spacecraft/sequential-evsi-candidate-known-answer-v0.1.json --evaluator research/spacecraft/sequential-evsi-evaluator-key-known-answer-v0.1.json

The five frozen cases cover conditional follow-up, stopping after a decisive root outcome, one-path deadline violation, shared dependency and terminal-action regret. Inputs are synthetic only. The Python challenger is test-only. No live sensor selection or command is added.
