# Relational Gaussian scalar control on the CDT dual graph

## Model

Define a scalar phi_f on dual vertices (primal triangles), coupled across shared primal edges:

S[phi;G*] = 1/2 sum_(f,g in E*(G)) (phi_f - phi_g)^2
          = 1/2 phi^T L_(G*) phi.

The constant shift mode is removed by pinning one scalar value. With normalized measure dphi/sqrt(2*pi) for each remaining degree of freedom, the exact Gaussian factor is

Z_phi(G*) = det(L_(G*)^cofactor)^(-1/2) = tau(G*)^(-1/2),

where tau is the exact number of dual-graph spanning trees, by the matrix-tree theorem. The companion implementation computes this integer exactly with fraction-free Bareiss elimination and retains parallel dual edges.

This uses only incidence and adjacency: no coordinates, metric, edge lengths, scale factor or external time. It is **not** a relativistic scalar QFT, a QCD fermion determinant, or a derivation of spacetime; the underlying triangulations still have an explicit CDT foliation.

## Executed result

For the fully manifold-audited, lower-boundary-rooted T=2 ensemble with slice sizes {3,4}:
- 1,925 triangulations validated;
- every dual graph is 3-regular;
- 114 distinct sorted primal coordination histograms occur;
- 52 histograms occur with more than one spanning-tree count;
- 118 distinct spanning-tree counts occur.

Example histogram (5,5,5,5,8,8) occurs with dual spanning-tree counts 9,000 and 9,568. The pure U(1)/SU(2) gauge-integrated factor is identical for these geometries, but their scalar factors differ by

Delta log Z_phi = -1/2 log(9568/9000) = -0.030599809936028274.

Thus a graph-matter contribution distinguishes some triangulations that the pure 2D gauge marginal cannot distinguish.

## Finite-ensemble response

At beta=2, lambda_g=0.5 and unit scalar exponent eta=1:

| Group | eta | log Z | E[N2] | E[N0] | E[sum (n-6)^2] |
|---|---:|---:|---:|---:|---:|
| U(1) | 0 | -2.0802456864 | 13.9182300 | 6.9591150 | 15.9270693 |
| U(1) | 1 | -7.2292951634 | 13.1421951 | 6.5710975 | 14.4944009 |
| SU(2) | 0 | -2.1939053743 | 13.8993961 | 6.9496980 | 15.7971113 |
| SU(2) | 1 | -7.3361769281 | 13.1264609 | 6.5632305 | 14.3723766 |

These are finite-model sums under the explicit graph-scalar measure, not physical predictions.

## Next research

Compare massive graph scalars via det(L+m^2 I), multiple fields, gauge-covariant matter, and eventually a mathematically justified fermion operator on irregular simplicial geometry. An arbitrary graph Dirac matrix is not sufficient.
