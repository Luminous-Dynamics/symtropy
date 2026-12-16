# Local reference results

These results refer to the companion local archive, not to a run performed by GitHub Actions.

## Executed checks

- Python standard-library unit tests: **54/54 passed**; Python source compilation passed.
- Fixed-profile explicit geometry counts: 400 (T=2,N=3), 4,900 (T=2,N=4), 8,000 (T=3,N=3); all passed the fixed-profile torus incidence, orientation, vertex-link and Euler checks.
- U(1) Bessel-character expansion agreed with an independent finite-Z_257 Fourier check.
- SU(2) character coefficients agreed with direct normalized-Haar class-angle Simpson integration at approximately machine precision.
- Exact lazy adjacent-swap transition matrices on the 400-state (T=2,N=3) ensemble:
  - U(1): row-sum residual 4.44e-16, detailed-balance residual 9.49e-20, stationarity residual 1.73e-18.
  - SU(2): row-sum residual 4.44e-16, detailed-balance residual 1.36e-19, stationarity residual 1.30e-18.
- Fixed-profile transfer agrees with explicit enumeration for U(1)/SU(2) at (T,N)=(2,3),(3,3),(2,4), plus coupling-response checks.
- Fixed-profile N=5,T=4 transfer represents 4,032,758,016 explicit geometries with a 252x252 matrix.
- Fixed-profile N=3,T=32 transfer represents 20^32≈4.295e41 explicit geometries with a 20x20 matrix.
- Bounded variable-profile T=2, slice sizes {3,4}: 160 strip states and 7,750 rooted-labelled triangulations. All 7,750 passed the full torus incidence, orientation, vertex-link and Euler audit. U(1)/SU(2) transfer agrees with direct enumeration for the partition and additive geometry observables.
- Bounded variable-profile T=3, slice sizes {3,4}: 656,750 rooted-labelled configurations summed by a 160-state transfer; this is a transfer result, not exhaustive direct enumeration.
- Wider bounded variable-profile T=2, slice sizes {3,4,5}: 776 strip states and 109,278 rooted-labelled strip-pair configurations. An independent direct character sum, aggregated by identical sorted coordination multisets, agrees with transfer for U(1) and SU(2) to 10 decimal places for log Z and additive geometry moments. The 109,278 configurations were not each passed through the full simplicial manifold validator; the independent calculation uses the strip-incidence coordination formula.
- Exact response surface for T=3, slice sizes {3,4}, beta={0,2,4}, lambda_g={0.25,0.5,0.75} shows a gauge-group-dependent shift of expected slice volume and coordination heterogeneity.
- U(1) and SU(2) permutation tests establish that the integrated pure-gauge 2D torus weight depends on the coordination multiset, not its vertex ordering/adjacency arrangement.

## What these results establish

They establish internal consistency of the stated finite rooted-labelled models, normalized-Haar character expansions, fixed- and bounded-variable-profile transfer factorizations, finite transition-kernel audits, and a wider direct-enumeration cross-check. They do not establish topological-freezing improvement, adjacency-sensitive curvature backreaction, physical continuum behavior, or a new QCD result. The exact transfer formulas apply only to the explicitly stated strip ensembles.

## Pending

- Rust 1.96 formatting, compilation, tests and Clippy for the companion standalone port.
- Independent review of combinatorial and character-expansion conventions.
- Faithful reproduction of the complete 2021 2D CDT measure and update schedule, including (2,4)/(4,2) moves and rooting/symmetry conventions.
- Acquisition and reproduction of the 2026 four-dimensional fixed-CDT SU(N) ensembles.
- Dynamical fermions, a four-dimensional geometry–gauge path integral and continuum scaling.
