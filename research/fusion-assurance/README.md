# Symtropy Fusion Assurance

A small, dependency-free Rust research crate for auditable screening calculations.

## Scope

This crate provides:
- Explicit-boundary annual energy accounting for pulsed fusion concepts.
- Weighted scenario summaries including P05/P50/P95, positive-export probability, and lower-tail CVaR.
- A restricted two-channel beta-factor mission-reliability calculation without repair.
- Exact finite-state, one-experiment EVSI with posterior action recommendations.
- Golden tests for units, failed-attempt accounting, nonpositive export, probability boundaries, and invalid inputs.

It does **not** provide plasma physics, neutronics, radiation transport, tritium breeding, thermal-hydraulics, reactor safety analysis, component qualification, licensing evidence, or a complete LCOE model.

## Build and test

From the repository root:

~~~bash
cargo fmt --manifest-path research/fusion-assurance/Cargo.toml -- --check
cargo test --locked --manifest-path research/fusion-assurance/Cargo.toml
cargo clippy --locked --manifest-path research/fusion-assurance/Cargo.toml --all-targets -- -D warnings
~~~

The crate is deliberately an isolated Cargo workspace, so it does not modify the main Symtropy workspace member list or dependency graph.

## Energy boundary

The model reports successful-event target gain, expected target gain per attempted shot, gross fusion energy, gross electric generation, grid-delivered generation after export losses, driver electricity, target-factory electricity, other process electricity, online and offline auxiliary electricity, and net grid export.

All per-shot inputs and failed attempts are charged consistently. Negative net export is preserved. A cost-per-net-MWh quotient is withheld for zero or negative export.

Callers must explicitly include omitted loads. This is a screening ledger, not a claim that the model contains every load in a particular fusion concept.

## Reliability boundary

The beta-factor function is limited to two identical, non-repairable redundant channels. It is not a repairable availability model and must not be generalized to higher-order redundancy without an appropriate CCF method.

## Uncertainty boundary

The ensemble accepts weighted joint scenarios. Callers should preserve known dependencies by supplying joint scenarios; independently sampled inputs can produce physically incoherent uncertainty distributions.

## EVSI boundary

The EVSI model is exact for small finite-state decision problems with mutually exclusive states and normalized outcome likelihoods. It is not a continuous Bayesian inference engine or a sequential scheduling optimizer.

## Evidence discipline

A passing test establishes only that the implementation reproduces its declared synthetic mathematical cases. It does not validate a fusion device, establish commercial feasibility, or qualify a power plant.
