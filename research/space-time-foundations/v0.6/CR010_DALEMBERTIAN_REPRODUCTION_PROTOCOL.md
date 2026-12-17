# CR-010 — Local causal-set d'Alembertian reproduction protocol

**Status:** protocol ready; no operator implementation or reproduction result is claimed in SSRB v0.6.

Primary baseline: Boguñá and Krioukov, *Local d'Alembertian for causal sets*, Physical Review D 113, 024046 (2026), DOI 10.1103/np89-qzjp; arXiv:2506.18745.

## Reproduction order

1. Lock a paper-to-code specification: exact published coefficients, dimension dependence, scale selection, neighborhood definitions and boundary rules. Independently review every transcription.
2. Reproduce intrinsic timelike-distance estimates and their longest-chain calibration.
3. Reproduce the causal-overlap spacelike-distance estimator independently.
4. Implement the published local operator in a separate baseline module.
5. Compare against an analytic continuum d'Alembertian oracle using known fields.
6. Match the paper's dimensions, fields, density schedule, finite region and sampling procedure before adding new cases.

## Field fixtures

Constant fields, linear coordinate fields, quadratic polynomials, the source-paper smooth time-dependent profile, plane waves, and held-out smooth packet superpositions. Report signed bias, variance, RMSE, median and P95 absolute error, density scaling, uncertainty coverage, boundary-stratified error, boost discrepancy, runtime and peak memory.

## Metamorphic / adversarial controls

Lorentz boosts, time/spatial translations, independent Poisson resprinkling, independent thinning with consistent target density, multiple window shapes, boundary-distance strata, and fields held out from development.

## Acceptance gates

- Reproduce published curves within preregistered tolerances.
- Show convergence across the declared density sequence.
- Keep embedding coordinates inaccessible to reconstruction and operator code; allow them only in generator and final scorer.
- Quantify boundary effects separately.
- Reproduce selected results with an independent implementation.
- Bind source text, coefficients, fixtures, seeds, software versions and outputs in deterministic receipts.

Do not invent performance thresholds before reproducing the reference and its uncertainty. CR-010 does not derive GR or quantum gravity; it reproduces a specific operator's continuum behavior on controlled Minkowski causal sets.
