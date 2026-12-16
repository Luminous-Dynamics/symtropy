# Benchmark and research plan

## Why this oracle matters

The principal function is correctness, not speed. An exact finite geometry marginal lets us test implementations of gauge/geometry sampling without using one Monte Carlo sampler as the sole reference for another. It also gives a negative control for common measure errors: wrong Haar normalization, missing proposal factors, incorrect rooting or state multiplicity.

## Benchmark ladder

| Stage | Required comparison | Acceptance condition |
|---|---|---|
| 1. Finite geometry | Enumerated states, incidence, vertex links, Euler characteristic | Exact combinatorial agreement |
| 2. Gauge integral | U(1), SU(2) character expansions | Independent Fourier/Haar coefficient agreement |
| 3. Geometry marginal | Exact distribution versus sampler | Pre-registered distributional tolerance and coverage |
| 4. Transition kernel | Row sums, detailed balance, stationarity, connectivity | Residuals consistent with floating-point error; connected support checked |
| 5. Full 2D CDT | (2,2), (2,4), (4,2), gauge heatbath, geometry detailed balance | Reproduce published observables and topology histories |
| 6. 4D fixed CDT | SU(N) topological estimator on original ensembles | Independent reproduction with frozen calibration and null controls |
| 7. Enhanced sampling | Compare against HMC, OBC, parallel tempering and stochastic normalizing flows | Effective independent (Q^2) samples per accelerator-hour, with correct target distribution |
| 8. QCD response | Dynamical fermions, topology cumulants, geometry response | Derived microscopic response and held-out predictions |

## Topological sampler metrics

Report separately for (Q) and (Q^2):
- integrated autocorrelation time, including estimator and window choice;
- effective sample count and effective samples per CPU/GPU-hour;
- sector occupancy and forward/reverse round-trip times;
- replica/flow acceptance and reweighting effective sample size;
- sensitivity to cold starts, hot starts and initial topological sector.

Do not use raw acceptance rate as a proxy for ergodicity. A high-acceptance chain that remains frozen in one sector fails the scientific objective.

## Prior-art comparison and novelty boundary

Candido et al. already demonstrated annealed gauge fields on 2D CDT with compact U(1)/SU(2) and the three standard geometry move classes. The present work is an exact marginal oracle for a restricted fixed-profile subensemble, not a replacement.

Clemente et al. studied SU(N) topology on fixed 4D CDT triangulations. Bonanno et al. demonstrated OBC/non-equilibrium and stochastic-normalizing-flow methods for SU(3) topology sampling on regular four-dimensional lattices. These are the appropriate later-stage comparators; they are not direct apples-to-apples baselines for this finite 2D oracle.

## Immediate next milestones

1. Reproduce the full 2021 2D CDT geometry/gauge chain and its switch-off experiment.
2. Reproduce the 2026 4D fixed-CDT SU(N) topology estimator on the original ensembles.
3. Test gluonic and fermionic topological observables on identical configurations.
4. Only then evaluate whether geometry-conditioned sampling adds value beyond OBC/SNF and parallel tempering.
