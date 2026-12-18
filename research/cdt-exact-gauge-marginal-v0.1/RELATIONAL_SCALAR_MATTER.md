# Relational Gaussian scalar controls on the CDT dual graph

## Massless model

Define a scalar phi_f on dual vertices (primal triangles), coupled across shared primal edges:

S[phi;G*] = 1/2 sum_(f,g in E*(G)) (phi_f - phi_g)^2
          = 1/2 phi^T L_(G*) phi.

The constant shift mode is removed by pinning one scalar value. With normalized measure dphi/sqrt(2*pi) for each remaining degree of freedom, the exact Gaussian factor is

Z_phi(G*) = det(L_(G*)^cofactor)^(-1/2) = tau(G*)^(-1/2),

where tau is the exact number of dual-graph spanning trees by the matrix-tree theorem. The companion implementation computes this integer using fraction-free Bareiss elimination and retains parallel dual edges.

## Massive model

For rational m^2=p/q>0, define

Z_phi,m(G*) = det(L_(G*) + m^2 I)^(-1/2).

The implementation applies Bareiss to the integer matrix qL+pI, then removes q^F analytically in log space. This gives an exact determinant for rational graph-mass values without introducing coordinates or physical edge lengths.

The mass parameter is in graph-Laplacian units and is not physically calibrated.

## Geometry and matter result

On the fully manifold-audited lower-boundary-rooted T=2 ensemble with slice sizes {3,4}:
- 1,925 triangulations validated;
- each dual graph is 3-regular;
- 114 distinct primal coordination histograms occur;
- 52 histograms occur with multiple dual spanning-tree counts;
- 118 distinct tree counts occur.

Example coordination histogram (5,5,5,5,8,8) occurs with dual spanning-tree counts 9,000 and 9,568. Pure U(1)/SU(2) gauge integration gives the same factor to both geometries, while the massless scalar factors differ by Delta log Z=-0.030599809936028274.

For the same pair, massive scalar log factors are:
| m^2 | tau=9000 geometry | tau=9568 geometry | first-minus-second |
|---:|---:|---:|---:|
| 1/4 | -5.6265079623 | -5.6462843887 | 0.0197764264 |
| 1 | -7.5985609856 | -7.6055167274 | 0.0069557418 |
| 4 | -11.4799495549 | -11.4805049879 | 0.0005554331 |

Adjacency sensitivity persists, while this selected pair's difference decreases as graph mass increases.

## Finite ensemble response

At beta=2 and bare area coupling lambda_g=0.5, combining gauge and massive scalar factors produces the following finite-model response:

| Group | m^2 | log Z | E[N2] | E[N0] | E[sum (n-6)^2] |
|---|---:|---:|---:|---:|---:|
| U(1) | 1/4 | -8.4094852965 | 12.9703184650 | 6.4851592325 | 14.0856273500 |
| U(1) | 1 | -10.5026415363 | 12.7625296636 | 6.3812648318 | 13.5746135431 |
| U(1) | 4 | -14.5692875409 | 12.4304459412 | 6.2152229706 | 12.7387554996 |
| SU(2) | 1/4 | -8.5147802989 | 12.9561192238 | 6.4780596119 | 13.9686515881 |
| SU(2) | 1 | -10.6060065632 | 12.7506097322 | 6.3753048661 | 13.4648956804 |
| SU(2) | 4 | -14.6695686284 | 12.4230431978 | 6.2115215989 | 12.6430799704 |

These are finite exact Gaussian determinants and ensemble sums under the declared graph-scalar measure. They are not physical predictions.

## Limits and next work

These constructions use incidence and adjacency but retain an explicit causal CDT foliation. They are not relativistic scalar QFT discretizations, QCD fermion determinants, curvature measurements, continuum calculations or QCD-dark-energy mechanisms.

Next comparisons should include additional graph-matter operators, gauge-covariant matter and eventually a mathematically justified fermion operator on irregular simplicial geometry. An arbitrary graph Dirac matrix is not sufficient.
