# Physics differential fuzzing — v0.2 analytic seed and shrinker

This standalone, dependency-free Rust crate is the first executable vertical slice
for PHYS-DIFF-FUZZ-001 #4446.

## Implemented

- Deterministic SplitMix64 generation with explicit seed/ordinal provenance.
- Bounded, physically valid 1D point-impact cases in SI units.
- Analytic first-impact time, pre-impact velocity and restitution/resting-mode oracle.
- Coherent length/time unit-rescaling metamorphic relation.
- Typed candidate observation and metric-level discrepancy classifier.
- Explicit missing/duplicate-event, missing-observation and non-finite-output dispositions.
- Test-only fault injection for event-time scaling, rebound-sign reversal and duplicated events.
- Deterministic coordinate-wise failure-preserving minimizer that retains the complete original discrepancy signature.
- Explicit minimization budget exhaustion; no minimality claim is made after budget exhaustion.
- Positive controls, mutation-sensitivity tests and deterministic minimizer replay.

## Ownership boundaries

This crate does not execute Symtropy, Rapier, MuJoCo or Chrono. It does not decide
cross-engine semantic equivalence, create portable scenario identities, or publish
qualification cases.

- #4366 owns semantic-equivalence admission.
- #1172/#3060/#2985 own execution identity, canonical portable identity and typed scenario compilation.
- #443/#495 own pinned backend execution and version profiles.
- #3749 owns analytic/manufactured physics oracles and numerical verification.
- #4446 owns generation, mutation sensitivity, discrepancy classification and failure-preserving minimization.
- #460 remains the sole qualification evidence corpus.

Generated/minimized cases remain search artifacts until independently classified,
reviewed and promoted by the #460 owner. A backend disagreement is not a defect
verdict without an independent oracle or decisive metamorphic property.

## Claim ceiling

The current implementation qualifies only this analytic 1D point-impact slice and
its test-only mutations. It does not establish cross-backend agreement, contact
solver fidelity, physical-world validation, production robustness or SOTA advantage.
The shrinker is deterministic and coordinate-wise; LocallyMinimal means only that
no proposal in its declared finite proposal set preserves the complete discrepancy signature.
It is not a globally minimal physical counterexample.

## Run

~~~bash
cargo +1.96.0 fmt --manifest-path research/physics-differential-fuzz-001/Cargo.toml -- --check
cargo +1.96.0 test --manifest-path research/physics-differential-fuzz-001/Cargo.toml --locked
cargo +1.96.0 clippy --manifest-path research/physics-differential-fuzz-001/Cargo.toml --all-targets --locked -- -D warnings
~~~
