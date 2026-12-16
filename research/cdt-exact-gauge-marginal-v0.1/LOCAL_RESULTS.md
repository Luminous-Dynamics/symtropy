# Local reference results

These results refer to the companion V0.2 archive, not to GitHub Actions.

## Executed checks

- Python standard-library tests: **65/65 passed**, run in five isolated processes.
- Python compileall: passed.
- Module counts: 31 gauge marginal; 13 fixed-profile transfer; 15 bounded variable-profile transfer; 2 wide direct profile checks; 4 relational scalar controls.
- Fixed-profile explicit geometry counts: 400 (T=2,N=3), 4,900 (T=2,N=4), 8,000 (T=3,N=3).
- U(1) Bessel character expansion agrees with independent finite-Z_257 Fourier checks.
- SU(2) character coefficients agree with independent normalized-Haar class-angle integration.
- Exact 400-state U(1)/SU(2) transition matrices have row sums, detailed balance and stationarity residuals at floating-point scale.
- Fixed-profile transfer agrees with explicit enumeration for U(1)/SU(2) on multiple small sizes; large exact reductions include N=5,T=4 (4,032,758,016 strip tuples through a 252x252 matrix) and N=3,T=32 (20^32 approximately 4.295e41 strip tuples through a 20x20 matrix).
- Variable-profile T=2 sizes {3,4}, both-marked: 7,750 configurations; all pass the full torus manifold audit.
- Variable-profile T=2 sizes {3,4}, lower-rooted: 1,925 representatives; all pass the full torus manifold audit. U(1)/SU(2) transfer agrees with direct enumeration.
- Symmetric unmarked convention: lower-rooted representatives with 1/n_lower per strip. At beta=0, T=3 sizes {3,4}, transfer agrees with an independent pure-CDT sum to 1.776e-15.
- Wide variable profile T=2 sizes {3,4,5}: 109,278 both-marked configurations and 27,111 lower-rooted representatives. Independent direct character sums grouped by coordination multiset agree with transfer; full simplicial manifold validation was not run on every wide-range configuration.
- The integrated pure 2D gauge marginal is permutation invariant in the primal coordination multiset.
- Exact graph-scalar control on the dual graph: 1,925 lower-rooted {3,4} geometries fully validated; 114 primal coordination histograms; 52 histograms contain more than one dual spanning-tree count; 118 distinct spanning-tree counts. Exact Bareiss/matrix-tree tests pass.

## Adjacency-sensitive scalar response

The dimensionless massless Gaussian graph scalar contributes tau(G*)^(-1/2). A concrete repeated coordination histogram (5,5,5,5,8,8) occurs with dual tree counts 9000 and 9568, giving distinct scalar weights while the pure gauge factor is identical.

At beta=2, lambda_g=0.5, scalar exponent eta=1, the finite ensemble means shift as follows:
- U(1): E[N2] 13.9182300 -> 13.1421951; E[N0] 6.9591150 -> 6.5710975.
- SU(2): E[N2] 13.8993961 -> 13.1264609; E[N0] 6.9496980 -> 6.5632305.

These are exact finite-model sums under the stated graph-scalar measure, not physical predictions.

## Qualification and limitations

- Rust 1.96 formatting, compilation, tests and Clippy: pending pinned CI.
- This is not a full Candido et al. 2D CDT Markov-chain reproduction, 4D CDT, SU(3), dynamical fermions, a continuum extrapolation, emergent spacetime derivation or QCD-dark-energy calculation.
- The relational scalar is a dimensionless Gaussian graph matter control, not a relativistic scalar field discretization.
