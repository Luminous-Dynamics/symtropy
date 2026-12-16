# Benchmark and research plan

## Exact-reference role

The purpose is correctness: provide finite exact gauge-integrated geometry marginals against which geometry samplers and measure conventions can be tested. Do not use one Monte Carlo implementation as the sole reference for another.

## Current exact oracle coverage

1. Fixed-profile 2D CDT, compact U(1)/SU(2), explicit enumeration and strip-transfer equality.
2. Bounded variable-profile 2D CDT, compact U(1)/SU(2), direct enumeration for T=2 with slice sizes 3/4 and exact transfer for T=3.
3. Exact finite-state row sums, detailed balance, stationarity, support connectivity and beta-zero controls.
4. Independent finite-group Fourier and normalized-Haar SU(2) coefficient checks.

## Benchmark ladder

| Stage | Comparison | Acceptance condition |
|---|---|---|
| 1. Geometry | Incidence, orientability, vertex links, Euler characteristic | Exact combinatorial agreement |
| 2. Gauge integral | U(1)/SU(2) character expansion | Independent Fourier/Haar agreement |
| 3. Transfer operator | Trace versus direct enumeration | Numerical agreement in all observables |
| 4. Variable profiles | Transfer versus explicit mixed-volume triangulations | Correct bounded measure and profile statistics |
| 5. Full 2D CDT | (2,2), (2,4), (4,2), gauge heatbath | Reproduce published measure, observables and topology histories |
| 6. 4D fixed CDT | SU(N) topology on original ensembles | Independent reproduction with frozen calibration and null controls |
| 7. Enhanced sampling | HMC, OBC, parallel tempering, stochastic normalizing flows | Effective independent Q^2 samples per accelerator-hour, exact target distribution |
| 8. QCD response | Dynamical fermions, cumulants, geometry response | Microscopic derivation and held-out predictions |

## Required sampler metrics

Report autocorrelation of Q and Q^2 separately, sector occupancy, round-trip times, ESS per CPU/GPU-hour, reweighting ESS, hot/cold start sensitivity, and continuum/volume scaling. Raw acceptance is not a measure of ergodicity.

## Novelty boundary

Candido et al. (2021) already demonstrated annealed compact U(1)/SU(2) on full 2D CDT with the standard move classes. The present package is an exact reference for two explicitly defined restricted rooted-labelled ensembles, not a replacement.

Clemente et al. (2026) studied SU(N) topology on fixed 4D CDT triangulations. Bonanno et al. (2026) studied OBC/non-equilibrium and stochastic-normalizing-flow topology sampling for regular-lattice SU(3). These are later comparators; they are not apples-to-apples benchmarks for this finite 2D oracle.

## Immediate milestones

1. Reproduce the full 2021 2D CDT measure and move chain, not merely a restricted strip ensemble.
2. Reproduce 2026 4D fixed-CDT SU(N) topological observables on original ensembles.
3. Cross-check gluonic and fermionic indices on identical gauge configurations.
4. Only then assess geometry-conditioned sampling against OBC/SNF and parallel tempering.
