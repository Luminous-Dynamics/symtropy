# Benchmark and research plan

## Exact-reference role

The objective is correctness first: exact finite gauge-integrated geometry marginals provide a reference against which samplers, proposal measures and reweighting implementations can be tested. Do not use one Monte Carlo implementation as the sole reference for another.

## Current oracle coverage

1. Fixed-profile 2D CDT, compact U(1)/SU(2), explicit enumeration and exact strip transfer.
2. Bounded variable-profile 2D CDT, compact U(1)/SU(2), full T=2 explicit manifold audit for sizes {3,4}, direct character-sum comparison for 109,278 T=2 configurations with sizes {3,4,5}, and exact transfer at T=3.
3. Finite-state row sums, detailed balance, stationarity, connectivity and beta-zero controls.
4. Independent finite-group Fourier and normalized-Haar SU(2) coefficient checks.
5. Coordination-histogram permutation invariance for the integrated pure-gauge 2D torus weight.

## Benchmark ladder

| Stage | Comparison | Acceptance condition |
|---|---|---|
| 1. Geometry | Incidence, orientability, vertex links, Euler characteristic | Exact combinatorial agreement |
| 2. Gauge integral | U(1)/SU(2) character expansion | Independent Fourier/Haar agreement |
| 3. Transfer operator | Trace versus direct enumeration | Agreement of partition and additive observables |
| 4. Variable profiles | Transfer versus direct mixed-volume triangulations | Correct explicitly declared rooted measure |
| 5. Full 2D CDT | (2,2), (2,4), (4,2), gauge heatbath | Reproduce published measure, observables and topology histories |
| 6. 4D fixed CDT | SU(N) topology on original ensembles | Independent reproduction with frozen calibration and null controls |
| 7. Enhanced sampling | HMC, OBC, parallel tempering, stochastic normalizing flows | Effective independent Q^2 samples per accelerator-hour, exact target distribution |
| 8. QCD response | Dynamical fermions, cumulants, geometry response | Microscopic derivation and held-out predictions |

## Effective-action information diagnostic

The pure-gauge 2D torus character expansion is a sum over a shared global representation label of products of local coordination-dependent coefficients. Therefore the gauge-integrated weight is permutation invariant in the vertex coordination list. It can bias coordination histograms but cannot distinguish adjacency arrangements with identical histograms. This is a limitation of the toy model and a guide to which additional physics must be introduced for richer geometry sensitivity.

## Topological sampler metrics

Report autocorrelation of Q and Q^2 separately, sector occupancy, round-trip times, effective sample count per CPU/GPU-hour, reweighting ESS, hot/cold start sensitivity, and continuum/volume scaling. Raw acceptance is not a measure of ergodicity.

## Prior-art and novelty boundary

Candido et al. (2021) already demonstrated annealed compact U(1)/SU(2) on full 2D CDT with standard move classes. The present package is an exact reference for restricted rooted-labelled ensembles, not a replacement.

Clemente et al. (2026) studied SU(N) topology on fixed 4D CDT triangulations. Bonanno et al. (2026) studied OBC/non-equilibrium and stochastic-normalizing-flow sampling for regular-lattice SU(3). Those are later comparators, not apples-to-apples benchmarks for this finite 2D oracle.

## Immediate milestones

1. Reproduce the complete 2021 2D CDT measure and move chain, not just the restricted strip ensembles.
2. Reproduce 2026 4D fixed-CDT SU(N) topological observables on original ensembles.
3. Cross-check gluonic and fermionic topological observables on identical gauge configurations.
4. Only then assess geometry-conditioned sampling against OBC/SNF and parallel tempering.
