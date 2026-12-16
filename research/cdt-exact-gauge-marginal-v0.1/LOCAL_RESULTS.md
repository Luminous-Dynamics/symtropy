# Local reference results

These results refer to the companion V0.3 archive, not to GitHub Actions.

## Executed checks

- Python standard-library tests: **66/66 passed**, run in five isolated processes.
- Python compileall: passed.
- Module counts: 31 gauge marginal; 13 fixed-profile transfer; 15 bounded variable-profile transfer; 2 wide direct profile checks; 5 relational scalar controls.
- Fixed-profile state counts: 400 (T=2,N=3), 4,900 (T=2,N=4), 8,000 (T=3,N=3).
- U(1) Bessel character expansion agrees with independent finite-Z_257 Fourier checks.
- SU(2) character coefficients agree with independent normalized-Haar class-angle integration.
- Exact 400-state U(1)/SU(2) transition matrices have row sums, detailed balance and stationarity residuals at floating-point scale.
- Fixed-profile transfer agrees with explicit enumeration for U(1)/SU(2) on multiple small sizes; N=5,T=4 represents 4,032,758,016 tuples with a 252x252 matrix, and N=3,T=32 represents about 4.295e41 tuples with a 20x20 matrix.
- Variable-profile T=2 sizes {3,4}, both-marked: 7,750 geometries; all pass the full torus manifold audit.
- Variable-profile T=2 sizes {3,4}, lower-rooted: 1,925 representatives; all pass the full torus manifold audit. U(1)/SU(2) transfer agrees with direct enumeration.
- Symmetric unmarked beta-zero T=3 transfer agrees with an independent pure-CDT sum to 1.776e-15.
- Wide variable profile T=2 sizes {3,4,5}: 109,278 both-marked configurations and 27,111 lower-rooted representatives. Direct coordination-histogram sums agree with transfer; full manifold validation was not run on every wide-range geometry.
- Pure-gauge 2D effective weight is permutation invariant in the primal coordination multiset.
- Exact dual-graph scalar control: 1,925 lower-rooted {3,4} geometries fully validated; 114 coordination histograms; 52 with multiple spanning-tree counts; 118 distinct spanning-tree counts.
- Both massless and massive graph scalars distinguish same-coordination-histogram triangulations. Massive rational determinants at m^2=1/4, 1 and 4 pass independent exact-integer tests.

## Adjacency-sensitive scalar response

For the repeated coordination histogram (5,5,5,5,8,8), the dual graph has spanning-tree counts 9,000 and 9,568. The pure gauge factor is identical; the massless graph scalar differs by -0.030599809936028274 in log weight.

At beta=2, lambda_g=0.5, unit massless scalar exponent, the finite-ensemble means shift:
- U(1): E[N2] 13.9182300 -> 13.1421951; E[N0] 6.9591150 -> 6.5710975.
- SU(2): E[N2] 13.8993961 -> 13.1264609; E[N0] 6.9496980 -> 6.5632305.

For massive scalar m^2=1/4,1,4, the same pair retains adjacency sensitivity; the log-weight difference decreases from about 0.01978 to 0.00056 across that selected mass range. The full response values are in the companion relational-scalar JSON report.

These are exact finite-model sums under the declared graph-scalar measure, not physical predictions.

## Qualification and limitations

- Rust 1.96 formatting, compilation, tests and Clippy: pending pinned CI.
- Not the complete Candido et al. 2D CDT Markov-chain reproduction, 4D CDT, SU(3), dynamical fermions, continuum extrapolation, emergent-spacetime derivation or QCD-dark-energy calculation.
- Graph scalars are dimensionless Laplacian diagnostics, not relativistic matter discretizations.
