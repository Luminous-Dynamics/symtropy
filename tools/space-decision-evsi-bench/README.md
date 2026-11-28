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

# Robust ambiguity-set EVSI companion

The binary `space-robust-evsi-bench` is a companion to the nominal evaluator. It evaluates a frozen evaluator-owned ambiguity set rather than one point prior/likelihood/loss model.

## Robust selection rule

A proposal is a robust candidate only when it is within capability, scope, deadline and energy limits in **every** evaluator scenario and its net EVSI is strictly positive in **every** scenario. The primary robust score is minimum scenario net EVSI. The evaluator also reports scenario-weighted mean net EVSI, lower-tail 5% CVaR, negative-net scenario count and probability mass, gross EVSI, worst-case latency/energy and worst-case independent-evidence net EVSI.

This is intentionally stricter than maximizing expected net EVSI. A positive average cannot compensate for a pre-registered plausible scenario in which the observation has negative net value or arrives too late.

## Scenario contract

Each episode has one frozen scenario set. Every scenario contains the same hypothesis, action and proposal identity sets, while priors, action losses, likelihoods, latency, energy and decision costs may vary. Scenario weights, each prior vector, and each hypothesis's full observation-outcome likelihood vector must sum exactly to one million PPM. Candidate model IDs, digests and dependency declarations are joined against evaluator truth in every scenario.

## Metrics

The report includes per-scenario receipts, worst-case gross/net EVSI, weighted mean gross/net EVSI, lower-tail CVaR over the worst 5% of scenario probability mass (partial scenario weights are used at the tail boundary), negative-net scenario count and PPM mass, robust feasibility, worst-case latency/energy, independent-evidence net EVSI, robust oracle-best proposal and regret.

Decision cost uses the same milli-loss utility units as action losses. Latency and energy remain separate feasibility/resource axes; they are not silently converted into utility.

## Frozen ambiguity suite

Eight synthetic episodes with three scenarios each cover rare high-consequence faults, zero-EVSI entropy-only observations, symmetric pose aliases, shared evidence dependencies, deadline violations, positive gross but negative net value, unavailable capability and insufficient current evidence. The rare-fault stress scenario also varies the downstream action-loss table, not just priors/likelihoods. These fixtures are synthetic, not flight data or calibrated real sensor behavior.

Run:

    cargo run --quiet --manifest-path tools/space-decision-evsi-bench/Cargo.toml --bin space-robust-evsi-bench -- --candidate research/spacecraft/decision-evsi-candidate-known-answer-v0.1.json --evaluator research/spacecraft/decision-evsi-robust-evaluator-key-known-answer-v0.1.json
    python3 scripts/space-robust-evsi-challenger.py --candidate research/spacecraft/decision-evsi-candidate-known-answer-v0.1.json --evaluator research/spacecraft/decision-evsi-robust-evaluator-key-known-answer-v0.1.json

The Python challenger is a test-only independent implementation, not a production dependency.

## Claim boundary

Worst-case and CVaR values are conditional on the pre-registered scenario set; they do not guarantee coverage of the real data-generating process. Scenario weights are not empirical frequencies unless independently calibrated. Dependency overlap is a lineage proxy, not physical independence. No runtime sensor controller, sensor command, pose qualification or maneuver authority is added.
