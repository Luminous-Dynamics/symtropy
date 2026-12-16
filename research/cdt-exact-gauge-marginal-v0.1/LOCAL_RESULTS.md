# Local reference results

These results refer to the companion local archive, not to a run performed by GitHub Actions.

## Executed checks

- Python standard-library unit tests: **42/42 passed** (29 exact-marginal tests plus 13 transfer-matrix tests).
- Python source compilation: passed.
- Exact geometry state counts: 400 (T=2,N=3), 4,900 (T=2,N=4), and 8,000 (T=3,N=3).
- Each explicitly enumerated geometry passed the torus incidence, orientation, vertex-link and Euler checks.
- U(1) Bessel-character expansion agreed with an independent finite-Z_257 Fourier check.
- SU(2) character coefficients agreed with direct normalized-Haar class-angle Simpson integration at approximately machine precision.
- Exact lazy adjacent-swap transition matrices on the 400-state (T=2,N=3) space:
  - U(1): row-sum residual 4.44e-16, detailed-balance residual 9.49e-20, stationarity residual 1.73e-18.
  - SU(2): row-sum residual 4.44e-16, detailed-balance residual 1.36e-19, stationarity residual 1.30e-18.
- Transfer results agree with explicit geometry enumeration for U(1)/SU(2) at (T,N)=(2,3),(3,3),(2,4), and coupling-response checks at beta=0,0.5,4 on (2,3).
- At N=5,T=4, transfer represents 4,032,758,016 explicit geometries with a 252x252 matrix. At beta=2: U(1) log partition 15.632763178619483 and coordination variance 2.7521084546906964 (12.64 s); SU(2) log partition 15.298185980843304 and variance 2.7313931386343366 (12.52 s).
- At N=3,T=32, a 20x20 matrix represents 20^32≈4.295e41 explicit geometries. Both groups remain finite and complete in about 0.12 s per group.
- An exact beta sweep at T=3,N=3 shows the gauge-integrated marginal changes the mean coordination variance from 2.25 at beta=0 to 2.1306 (U(1)) and 2.0084 (SU(2)) at beta=8. Mean coordination remains six by incidence identity. This is a combinatorial heterogeneity observable, not physical curvature.

## What these results establish

They establish internal consistency of this finite rooted-labelled fixed-profile construction, its normalized-Haar character expansions, its strip-transfer factorization, and its finite transition-kernel audits. They do not establish topological-freezing improvement, physical continuum behavior, or a new QCD result. The transfer method is an exact reduction for this restricted strip ensemble, not a general new transfer-matrix formalism.

## Pending

- Rust 1.96 compilation, tests, formatting and Clippy for the companion standalone port.
- Independent implementation review of combinatorial and character-expansion conventions.
- Faithful reproduction of the full 2021 2D CDT algorithm, including (2,4)/(4,2) moves.
- Acquisition and reproduction of 2026 four-dimensional fixed-CDT SU(N) ensembles.
- Dynamical fermions and a four-dimensional geometry–gauge path integral.
