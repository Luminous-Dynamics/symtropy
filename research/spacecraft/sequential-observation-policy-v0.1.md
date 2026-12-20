# Adaptive sequential spacecraft observation policy benchmark v0.1

Status: offline two-stage policy evaluator, synthetic known-answer fixtures and an independent challenger; no HIL/physical/flight qualification.

Related:
- [#7996 — sequential EVSI](https://github.com/Luminous-Dynamics/symtropy/issues/7996)
- [#7988 — nominal EVSI](https://github.com/Luminous-Dynamics/symtropy/pull/7988)
- [#7991 — robust EVSI](https://github.com/Luminous-Dynamics/symtropy/pull/7991)
- [#7957 — falsification-oriented observation](https://github.com/Luminous-Dynamics/symtropy/pull/7957)

## Why the decision tree matters

One observation has a value conditional on the current evidence. A second observation has a different value depending on the first outcome. Summing two isolated EVSI values double-counts information when observations are redundant and misses policies that should stop early on already-decisive branches.

The v0.1 evaluator scores a finite two-stage policy:

1. Acquire one root observation.
2. For each root outcome, either stop or acquire one selected follow-up.
3. For every terminal leaf, choose a downstream action.

The follow-up likelihood is conditional on both the hidden hypothesis and the observed root outcome. It is not treated as an unconditional sensor likelihood.

## Candidate/evaluator separation

The candidate provides:
- root proposal ID;
- optional follow-up proposal ID for each root outcome;
- terminal action ID for every root-only or root-plus-follow-up leaf;
- capability, operating-scope, deadline and energy declarations;
- model revision/digest and dependency declarations;
- a digest binding the current evidence cut.

The evaluator provides hidden priors, action losses, root likelihoods, conditional follow-up likelihoods, acquisition costs, latencies, energy and authoritative dependency lineage. Candidate model IDs, digests and dependencies must match evaluator truth for every selected model and every branch on which it is used.

Leaf keys are deterministic:
- `ROOT_OUTCOME::STOP` when the policy stops after the root observation;
- `ROOT_OUTCOME::FOLLOW_UP_OUTCOME` when a second observation is acquired.

The reserved token `STOP` and delimiter `::` are prohibited in observation outcome IDs.

## Joint path risk

For root outcome (o_1) and follow-up outcome (o_2):

[
P(H_i,o_1,o_2)=P(H_i)P(o_1|H_i)P(o_2|H_i,o_1)
]

For a stop leaf:

[
P(H_i,o_1,mathrm{STOP})=P(H_i)P(o_1|H_i)
]

The terminal policy loss is computed over joint path mass. This gives expected terminal risk on one common denominator (10^{18}). The baseline is the Bayes-optimal action with current evidence only. The root-only oracle independently computes the best terminal action after each root outcome. The sequential oracle chooses the best terminal action at each final leaf of the selected sensing tree.

## Reported values

- Baseline Bayes risk and optimal baseline action.
- Candidate's expected terminal risk and leaf-wise oracle terminal risk.
- Root-only optimal risk, showing what the first observation achieves without follow-up.
- Sequential gross EVSI (baseline risk minus candidate terminal risk).
- Oracle sequential gross EVSI for the selected observation tree.
- Incremental second-stage oracle value over root-only sensing.
- Terminal-action regret at leaves.
- Root and expected follow-up decision costs; expected total costs; net sequential EVSI.
- Probability-weighted follow-up count, expected/worst-path latency and expected/worst-path energy.
- Resource feasibility on every positive-probability path.
- Per-root-outcome probability, selected follow-up, leaf actions and independence lineage flags.

Observation costs are already expressed in the same predeclared milli-loss utility units as the action-loss table. Latency and energy are separately reported and used as hard path constraints. They are not silently converted into utility.

## Dependency lineage

For each follow-up the evaluator reports whether it shares declared dependencies with current evidence or with the root observation. This is a conservative provenance overlap check, not proof of independent physical sensing. Different software modules or sensor names do not establish independent clocks, optics, power, calibration or common-cause exposure.

## Frozen five-policy challenge suite

1. **Adaptive uncertain-branch follow-up:** take a camera observation; stop after a clear result; acquire an independent range measurement only after an uncertain result.
2. **Root-only stopping:** do not acquire any follow-up; emit a terminal action after each root outcome.
3. **Path-specific deadline miss:** the follow-up path exceeds the deadline even though the root-only path fits.
4. **Shared dependency:** follow-up uses the same camera/clock dependencies as the root, so it cannot be described as independent corroboration.
5. **Suboptimal leaf action:** the observation tree is unchanged, but one terminal action is deliberately wrong; the evaluator reports regret against the leaf-wise oracle.

All priors, likelihoods, costs, paths, actions and identities in the fixture are synthetic, not flight data or measured sensor behavior.

## Run

```sh
cargo fmt --manifest-path tools/space-decision-evsi-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-decision-evsi-bench/Cargo.toml
cargo clippy --manifest-path tools/space-decision-evsi-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-decision-evsi-bench/Cargo.toml --bin space-sequential-evsi-bench -- \
  --candidate research/spacecraft/sequential-evsi-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/sequential-evsi-evaluator-key-known-answer-v0.1.json
python3 scripts/space-sequential-evsi-challenger.py \
  --candidate research/spacecraft/sequential-evsi-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/sequential-evsi-evaluator-key-known-answer-v0.1.json
```

The Python challenger is test-only and is not a production dependency.

## Limitations and next steps

- v0.1 covers two observation stages. Longer trees require bounded policy spaces and protection against combinatorial explosion.
- Likelihoods are evaluator point models; real HIL calibration and model uncertainty remain necessary.
- The terminal oracle is optimal only for the selected sensing tree, not an exhaustive optimal sensor-selection policy.
- Follow-up value is conditional on root outcomes and hidden priors; it is not an intrinsic hardware sensor value.
- Physical independence requires HIL common-cause fault injection and architecture evidence.
- No sensor command, runtime policy selector, FEP action selection, guidance/control path or maneuver authority is added.
