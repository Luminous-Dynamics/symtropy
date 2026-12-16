# FAS-CONF-02 cumulative query-leakage model

## Status

**Finite-grid benchmark oracle only — ten tests passed in exact-head CI run [#49761656005](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49761656005), with formatting and strict Clippy.**

A dependency-free Rust benchmark model for **information gained over a sequence
of individually authorized hidden-state queries**.

## Status and claim ceiling

This is an exact finite-grid oracle, not differential privacy, MPC, ZK, a TEE,
or a production game policy. It assumes:
- a uniform prior over the declared finite grid;
- the observer knows their own query origin/radius and receives only hit/miss;
- observations are accurate and independent of timing/traffic side channels.

It measures the posterior candidate set and idealized information gain under
those assumptions. It does not establish a realistic game prior, attacker
optimality, or absence of other leakage.

## Frozen triangulation fixture

A hidden entity is at `(2, 3)` on a 9×9 grid `[-4,4]²`. The scanner makes four
circular queries:

| Query | Origin | Radius | Response | Remaining grid candidates |
|---:|---:|---:|---|---:|
| 1 | (0, 0) | 4 | hit | 49 |
| 2 | (4, 0) | 4 | hit | 19 |
| 3 | (0, 4) | 4 | hit | 7 |
| 4 | (4, 4) | 3 | hit | 3 |

The final candidates are `(2,2)`, `(2,3)`, and `(3,2)`. Four individually
correct hit/miss answers reduce the candidate set from 81 to 3, an idealized
information gain of `log2(81/3) = log2(27) ≈ 4.755 bits`.

This is a known-answer regression fixture. It shows why “no unauthorized field
was serialized” is not enough: permitted answers can compose into location
inference.

## Query-budget semantics

The model separates:
- `authority_epoch`: validator committee/authority handover;
- `visibility_budget_epoch`: policy scope for query allowance.

A committee handover advances only the authority epoch and preserves the
remaining visibility-query budget. A policy-authorized reset must advance the
visibility-budget epoch and explicitly replenish the allowance. A query
consumes quota whether it hits or misses.

The posterior oracle can combine observations from multiple visibility-budget
epochs. A reset or cooldown does not erase the attacker's previously learned
information.

## Metrics

- initial and remaining candidate counts;
- posterior fraction and information gain in bits under a uniform prior;
- query count and visibility-budget epoch;
- budget rejections and attempted resets.

A future simulator should add non-uniform priors, query-cost/adaptive strategies,
noisy observations, moving targets, multiple recipients and side-channel
measurements while keeping exact known-answer cases.

## Run

```sh
cargo fmt -- --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
