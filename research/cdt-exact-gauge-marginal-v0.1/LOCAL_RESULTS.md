# Local reference results

These results refer to the companion local archive, not to a run performed by GitHub Actions.

## Executed checks

- Python standard-library unit tests: **41/41 passed** (29 exact-marginal tests plus 12 transfer-matrix tests).
- Python source compilation: passed.
- Exact geometry state counts:
  - (T=2,N=3): 400 rooted-labelled states.
  - (T=2,N=4): 4,900 rooted-labelled states.
  - (T=3,N=3): 8,000 rooted-labelled states.
- Each enumerated geometry passed the stated torus incidence, orientation, vertex-link and Euler checks.
- U(1) Bessel-character expansion agreed with an independent finite-Z_257 Fourier check to the reported numerical tolerance.
- SU(2) character coefficient checks agreed with direct normalized-Haar class-angle Simpson integration at approximately machine precision.
- Exact lazy adjacent-swap transition matrices on the 400-state (T=2,N=3) state space:
  - U(1): maximum row-sum residual 4.44e-16, detailed-balance residual 9.49e-20, stationarity residual 1.73e-18.
  - SU(2): maximum row-sum residual 4.44e-16, detailed-balance residual 1.36e-19, stationarity residual 1.30e-18.
- The 400-state adjacent-swap support graph is connected; the explicit lazy component gives positive self-transition probability.
- The strip-transfer result agrees with explicit geometry enumeration for U(1) and SU(2) at (T,N)=(2,3),(3,3),(2,4), to approximately 1e-11 or better.
- At N=5,T=4, the transfer calculation represents 4,032,758,016 explicit rooted-labelled triangulations with a 252x252 transfer matrix. At beta=2:
  - U(1): log joint partition 15.632763178619483; mean coordination variance 2.7521084546906964; 9 character sectors; 12.64 seconds.
  - SU(2): log joint partition 15.298185980843304; mean coordination variance 2.7313931386343366; 9 character sectors; 12.52 seconds.
- At N=3,T=32, a 20x20 transfer matrix represents 20^32≈4.295e41 explicit rooted-labelled triangulations. Both group results remain finite and complete in about 0.12 seconds per group. This is a fixed-width numerical-stability test, not a physical large-volume result.
- The beta-zero limit is checked analytically: only the trivial character contributes and the geometry partition is M^T.

## What these results establish

They establish internal consistency of this finite rooted-labelled fixed-profile construction, its exact character-expansion reference, and the transfer factorization within the tested numerical range. The transfer compression is an exact result for this restricted strip ensemble, not a general new transfer-matrix formalism. These results do not establish topological-freezing improvement, physical continuum behavior, or a new QCD result.

## Pending

- Rust 1.96 compilation, tests, formatting and Clippy for the companion standalone port.
- Independent implementation review of all combinatorial and character-expansion conventions.
- Faithful reproduction of the full 2021 2D CDT update schedule and measure, including (2,4)/(4,2) moves.
- Acquisition and reproduction of the 2026 four-dimensional fixed-CDT SU(N) ensembles.
- Dynamical fermions and a four-dimensional geometry–gauge path integral.
