# Local reference results

These results refer to the companion local archive, not to a run performed by GitHub Actions.

## Executed checks

- Python standard-library unit tests: **51/51 passed**.
- Python source compilation: passed.
- Fixed-profile explicit geometry counts: 400 (T=2,N=3), 4,900 (T=2,N=4), 8,000 (T=3,N=3).
- Every explicitly enumerated fixed-profile geometry passed torus incidence, orientation, vertex-link and Euler checks.
- U(1) Bessel-character expansion agreed with an independent finite-Z_257 Fourier check.
- SU(2) character coefficients agreed with direct normalized-Haar class-angle Simpson integration at approximately machine precision.
- Exact 400-state U(1)/SU(2) transition matrices have row-sum, detailed-balance and stationarity residuals at floating-point scale; support is connected.
- Fixed-profile transfer results agree with explicit enumeration for U(1)/SU(2) at (T,N)=(2,3),(3,3),(2,4), with coupling-response checks.
- Fixed-profile N=5,T=4 transfer represents 4,032,758,016 explicit geometries with a 252x252 matrix.
- Fixed-profile N=3,T=32 transfer represents 20^32≈4.295e41 explicit geometries with a 20x20 matrix.
- Variable-profile T=2, slice sizes in {3,4}: 160 directed strip states and **7,750** rooted-labelled triangulations. Every triangulation passes edge-incidence, orientation, vertex-link and Euler checks. Direct enumeration agrees with transfer for U(1) and SU(2) at beta=2, lambda_g=0.5 for log partition, expected triangle count, expected vertex count and total coordination deviation.
- Variable-profile T=3, slice sizes in {3,4}: the 160-state operator sums 656,750 rooted-labelled strip tuples. Transfer outputs are finite and recorded; the T=2 case is the direct-enumeration cross-check.
- A beta/lambda_g response surface was evaluated for T=3, slice sizes {3,4}, both gauge groups, beta={0,2,4}, lambda_g={0.25,0.5,0.75}. At beta=0 the two groups coincide with the pure geometry measure. At fixed lambda_g=0.5, raising beta from 0 to 4 lowers mean slice size from 3.5671 to 3.4099 (U(1)) and 3.3927 (SU(2)); coordination-deviation-per-expected-vertex also decreases.

## What these results establish

They establish internal consistency of the stated finite rooted-labelled models, normalized-Haar character expansions, fixed- and bounded-variable-profile transfer factorizations, and finite transition-kernel audits. They do not establish a continuum result, topological-freezing improvement, or a new QCD result. The transfer formulas are exact reductions for the stated strip ensembles, not a general new transfer-matrix formalism.

## Pending

- Rust 1.96 formatting, compilation, tests and Clippy for the companion standalone port.
- Independent review of combinatorial and character-expansion conventions.
- Faithful reproduction of the complete 2021 2D CDT measure and update schedule, including (2,4)/(4,2) moves and its rooting/symmetry conventions.
- Acquisition and reproduction of the 2026 four-dimensional fixed-CDT SU(N) ensembles.
- Dynamical fermions, a four-dimensional geometry–gauge path integral and continuum scaling.
