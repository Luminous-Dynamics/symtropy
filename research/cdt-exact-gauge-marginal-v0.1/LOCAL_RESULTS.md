# Local reference results

These results refer to the companion local archive, not to a run performed by GitHub Actions.

## Executed checks

- Python standard-library unit tests: **29/29 passed**.
- Python source compilation: passed.
- Exact geometry state counts:
  - (T=2,N=3): 400 rooted-labelled states.
  - (T=2,N=4): 4,900 rooted-labelled states.
  - (T=3,N=3): 8,000 rooted-labelled states.
- Each enumerated geometry passed the stated torus incidence, orientation, vertex-link and Euler checks.
- U(1) Bessel-character expansion agreed with an independent finite-(\mathbb Z_{257}\) Fourier check to the reported numerical tolerance.
- SU(2) character coefficient checks agreed with direct normalized-Haar class-angle Simpson integration at approximately machine precision.
- Exact lazy adjacent-swap transition matrices on the 400-state (T=2,N=3) state space:
  - U(1): maximum row-sum residual (4.44\times10^{-16}), detailed-balance residual (9.49\times10^{-20}), stationarity residual (1.73\times10^{-18}).
  - SU(2): maximum row-sum residual (4.44\times10^{-16}), detailed-balance residual (1.36\times10^{-19}), stationarity residual (1.30\times10^{-18}).
- The 400-state adjacent-swap support graph is connected; the explicit lazy component gives positive self-transition probability.

## What these results establish

They establish internal consistency of this finite rooted-labelled fixed-profile construction and its exact character-expansion reference, within the tested numerical range. They do not establish topological-freezing improvement, physical continuum behavior, or a new QCD result.

## Pending

- Rust 1.96 compilation, tests, formatting and Clippy.
- Independent implementation review of all combinatorial and character-expansion conventions.
- Faithful reproduction of the full 2021 2D CDT update schedule and measure, including (2,4)/(4,2) moves.
- Acquisition and reproduction of the 2026 four-dimensional fixed-CDT SU(N) ensembles.
- Dynamical fermions and a four-dimensional geometry–gauge path integral.
