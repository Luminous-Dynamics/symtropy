# Service-cassette uncertainty and conformity decision layer

**Status:** synthetic-first mathematical reference, v0.1. Stacked on spatially verified service-cassette tolerance chain PR #8169.

## Why this exists

The tolerance-chain adapter in #8169 has a conservative linear standard-uncertainty guard. It does not distinguish unknown correlation from an owner-declared inter-stage correlation model, and its software disposition is not a metrology conformity decision.

This child adds a separate, reviewable decision model. It does not change #8169's tolerance-chain behavior.

## Paradigm shift

Do not choose between:
- assuming independent errors and using root-sum-square without evidence; or
- always using a maximally conservative sum, even where a defensible correlation model exists.

Instead:
- unknown correlation uses the Cauchy-Schwarz upper bound on the standard uncertainty of the sum;
- a declared correlation matrix is accepted only when it is symmetric, unit-diagonal, bounded and positive semidefinite, and carries an evidence reference and model revision;
- a scalar interval decision reports CONFIRMED_CONFORMING, INDETERMINATE or CONFIRMED_NONCONFORMING;
- reference multipliers are explicitly not coverage probabilities;
- every result remains decision support only and cannot authorize physical work.

The correlation evidence reference is a claim pointer. This reference validator does not authenticate or validate the referenced metrology evidence.

## Scope

Three ordered lifecycle contributors:
1. HOST_AS_BUILT
2. MODULE_FACTORY
3. INSTALLATION

Three translation axes:
- X
- Y
- Z

For each axis, the input contains stage deviations, standard uncertainties, a tolerance and a 3x3 inter-stage correlation model.

Rotational uncertainty, cross-axis covariance, nonlinear SE(3) propagation, measurement-model adequacy and physical calibration remain out of scope.

## Run

- python -m pip install jsonschema==4.26.0
- python -m unittest discover -s tools/service-cassette-uncertainty-bench/tests -v
- python tools/service-cassette-uncertainty-bench/validate_schema.py
- python tools/service-cassette-uncertainty-bench/benchmark.py

## Claim ceiling

This is an analytic and synthetic software reference. It does not establish calibrated standard uncertainties, correlation evidence validity, a coverage probability, traceability, physical conformity, fit/function, product safety, code compliance or certification.