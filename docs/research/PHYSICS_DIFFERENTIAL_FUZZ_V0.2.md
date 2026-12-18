# PHYS-DIFF-FUZZ-001 — v0.2 analytic seed, mutation sensitivity and minimization

## Purpose

This increment extends the existing differential-fuzz seed without creating a
second benchmark, scenario identity, semantic-equivalence or evidence authority.
It adds the first bounded, executable counterexample loop inside the analytic
1D point-impact slice:

generate -> analytic oracle -> candidate observation -> typed discrepancy ->
mutation sensitivity -> failure-preserving minimization -> deterministic replay.

It does not yet connect external engine adapters.

## Comparison contract

The analytic oracle is the reference for first impact time, incoming normal velocity,
and post-impact mode: rebound for e > 0, resting contact for e = 0.

Candidate observations preserve missing outputs as absent values. Event count,
event time, pre-impact velocity, post-impact mode and post-impact velocity are
separate observables. The evaluator returns metric-level discrepancy classes;
it does not collapse them into a weighted score.

Each numeric observable uses declared absolute-plus-relative tolerance:
abs(actual - expected) <= atol + rtol * max(abs(actual), abs(expected)).
Tolerances must be finite and nonnegative. Non-finite candidate values are
discrepancies, not silently sanitized values.

## Mutation sensitivity

The first test-only mutants are:
1. multiply event time by 1.25;
2. reverse rebound normal-velocity sign;
3. duplicate the impact event count.

Each must be caught by its intended independent metric. These tests qualify the
sensitivity of this analytic harness to the declared mutations; they do not imply
that any production backend contains those faults.

## Failure-preserving minimization

The shrinker tries a fixed, deterministic set of one-coordinate simplifications:
canonical height/gravity scales, zero/halved initial velocity, and canonical
restitution values. It accepts only candidates that retain the complete original discrepancy vector
(all metric classes) and strictly reduce the declared scalar case-complexity measure.

LocallyMinimal means no candidate in this finite proposal set was accepted.
BudgetExhausted is explicit and carries no minimality claim. Final observation is
replayed before a result is returned.

This is not delta debugging over arbitrary simulation graphs and is not a global
minimum over the continuous physical case domain.

## Prospective acceptance targets

- 100% detection of all frozen declared mutation controls.
- 0 false-consistent results for missing, duplicated or non-finite mandatory outputs.
- 100% deterministic generation, discrepancy classification and shrink replay for
  identical seed/input/adapter identity.
- 100% preservation of the complete original discrepancy signature for accepted shrinks.
- 0 LocallyMinimal outcomes after budget exhaustion.
- All generated and minimized cases remain outside #460 until independent review.

These targets apply only to the declared analytic seed corpus. Cross-engine
falsification requires #4366 semantic admission, frozen backend profiles from
#443/#495, and independent oracles from #3749.

## SOTA comparison and limits

Property-based testing, differential testing and delta debugging are established
methods. This PR does not claim to invent them or outperform general fuzzing
frameworks. The research question is whether Symtropy can compose deterministic
physical generators, law-aware semantic admission, independent physics oracles,
discrepancy classification and minimization into an auditable engine qualification
workflow.

Next useful stages are: connect the 1D oracle to existing analytic/production
impact fixtures; add an independently checked articulated/free-body family; only
then admit a backend pair through #4366 and compare pinned executions; preserve
candidate, rejected, unobserved and minimized dispositions; promote reviewed
counterexamples to #460.
