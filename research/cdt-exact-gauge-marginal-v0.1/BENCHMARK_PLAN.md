# Benchmark and research plan

## Exact-reference role

Correctness first: finite exact gauge-integrated geometry marginals validate samplers, proposal measures and reweighting. Do not use one Monte Carlo implementation as the sole reference for another.

## Current oracle coverage

1. Fixed-profile 2D CDT, compact U(1)/SU(2), explicit enumeration and exact strip transfer.
2. Bounded variable-profile 2D CDT under three explicit rooting conventions: both-marked, lower-rooted, and symmetric both-unmarked.
3. Direct transfer/enumeration cross-checks for T=2 mixed profiles and independent beta-zero pure-CDT transfer validation.
4. Exact finite-state row sums, detailed balance, stationarity, connectivity and beta-zero controls.
5. Independent finite-group Fourier and normalized-Haar SU(2) coefficient checks.
6. Coordination-histogram permutation invariance of the pure-gauge 2D torus marginal.
7. Exact massless and massive Gaussian scalar factors on the dual graph, with Bareiss determinants and matrix-tree validation, testing adjacency-sensitive matter weights.

## Benchmark ladder

| Stage | Comparison | Acceptance condition |
|---|---|---|
| 1. Geometry | Incidence, orientability, vertex links, Euler characteristic | Exact combinatorial agreement |
| 2. Rooting/measure | Both-marked vs lower-rooted vs unmarked | Reproduce independent pure-CDT transfer factors |
| 3. Gauge integral | U(1)/SU(2) character expansion | Independent Fourier/Haar agreement |
| 4. Transfer operator | Trace versus direct enumeration | Agreement of partition and additive observables |
| 5. Variable profiles | Transfer versus direct mixed-volume triangulations | Correct explicitly declared rooted measure |
| 6. Relational matter | Dual Laplacian determinants for massless/massive scalars | Exact matrix-tree and Bareiss agreement; adjacency sensitivity |
| 7. Full 2D CDT | (2,2), (2,4), (4,2), gauge heatbath | Reproduce published measure, observables and topology histories |
| 8. 4D fixed CDT | SU(N) topology on original ensembles | Independent reproduction with frozen calibration and null controls |
| 9. Enhanced sampling | HMC, OBC, parallel tempering, stochastic normalizing flows | Effective independent Q^2 samples per accelerator-hour, exact target distribution |
| 10. QCD response | Dynamical fermions, cumulants, geometry response | Microscopic derivation and held-out predictions |

## Effective-action information diagnostic

For the pure-gauge 2D torus character expansion, the geometry marginal depends on the coordination multiset but not adjacency arrangement. The graph-scalar determinant depends on dual adjacency and provides a separate exact matter control. It must not be interpreted as a physical QCD fermion determinant.

## Sampler metrics

Report autocorrelation of Q and Q^2 separately, sector occupancy, round-trip times, effective samples per CPU/GPU-hour, reweighting ESS, hot/cold-start sensitivity, and continuum/volume scaling. Raw acceptance is not a measure of ergodicity.

## Prior-art and novelty boundary

Candido et al. (2021) already demonstrated annealed compact U(1)/SU(2) on full 2D CDT. This package is an exact reference for restricted rooted-labelled ensembles and rooting conventions, not a replacement.

Clemente et al. (2026) studied SU(N) topology on fixed 4D CDT triangulations. Bonanno et al. (2026) studied OBC/non-equilibrium and stochastic-normalizing-flow sampling for regular-lattice SU(3). Those are later comparators, not apples-to-apples benchmarks for this finite 2D oracle.

## Immediate milestones

1. Reproduce the complete 2021 2D CDT measure and move chain, with all rooting/symmetry factors.
2. Reproduce 2026 4D fixed-CDT SU(N) topological observables on original ensembles.
3. Cross-check gluonic and fermionic topological observables on identical configurations.
4. Compare massive relational scalars with other matter determinants, then derive a justified gauge-covariant fermion operator on irregular simplicial geometry.
5. Only then assess geometry-conditioned sampling against OBC/SNF and parallel tempering.
