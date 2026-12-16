# Exact gauge-marginal and relational-matter oracles for bounded 2D CDT strips

**Status:** research reference; companion archive reports 65/65 Python tests passing. The standalone Rust port still awaits pinned Rust 1.96 qualification.

This lane defines finite rooted-labelled periodic 2D causal triangulation ensembles and exact compact U(1)/SU(2) gauge marginals on their dual 2-complexes. It supplies exact reference distributions for sampler and measure validation, not a production lattice-QCD solver.

## Prior-art boundary

Candido et al. (2021) already implemented annealed compact U(1)/SU(2) gauge fields on full 2D CDT with gauge heatbath and (2,2), (2,4), (4,2) geometry moves. This work does not claim to invent annealed gauge–geometry sampling or reproduce their full algorithm. It provides exact oracles for explicitly restricted rooted-labelled subensembles.

## Three rooting conventions

We keep three conventions separate:
- Both boundaries marked: all E/N words, count C(n+m,n).
- Lower boundary marked: first step E, count C(n+m-1,n-1).
- Both boundaries unmarked: lower-rooted representatives weighted by 1/n_lower, giving the symmetric transfer u(n,m)/n.

The last two conventions reproduce the standard pure-CDT strip counting formulas of Hernandez et al. (arXiv:1301.1483, Eqs. 2.3, 3.2, 3.4, 3.5). At beta=0, the symmetric unmarked T=3 bounded transfer agrees with an independent pure-CDT sum to 1.8e-15. Different conventions change variable-volume weights and are never silently conflated.

## Exact transfer results

For fixed-profile strips, the gauge-integrated character-sector transfer gives Z_sector(T,N)=Tr(K^T). At N=5,T=4 it represents 4,032,758,016 geometries using a 252x252 matrix; at N=3,T=32 it represents about 4.295e41 configurations using a 20x20 matrix.

For bounded variable profiles:
- T=2, sizes {3,4}, both-marked: 7,750 configurations; all pass full torus manifold validation.
- T=2, sizes {3,4}, lower-rooted: 1,925 representatives; all pass full torus manifold validation.
- T=2, sizes {3,4}, unmarked: lower-rooted representatives with the exact 1/n factor; transfer matches direct enumeration.
- T=2, sizes {3,4,5}, wide direct character sums match transfer for 109,278 both-marked configurations and 27,111 lower-rooted representatives. The full simplicial manifold validator was not run on every wide-range representative; those checks use strip-incidence coordination formulas.
- T=3, sizes {3,4}: exact transfer sums the bounded configuration set; this is a transfer result, not exhaustive geometry-by-geometry validation.

## Adjacency-sensitive relational matter control

The pure 2D gauge character expansion depends only on the multiset of primal vertex coordinations; it cannot distinguish adjacency arrangements with the same histogram. A separate exact massless Gaussian scalar is now defined on the dual graph, with one scalar per primal triangle and action 1/2 sum_edges (phi_u-phi_v)^2. After pinning the constant mode and using normalized measure per remaining variable, its factor is tau(G*)^(-1/2), where tau is the exact dual-graph spanning-tree count.

On the fully manifold-audited T=2 lower-rooted {3,4} ensemble, 52 of 114 coordination histograms occur with multiple spanning-tree counts, so graph matter distinguishes some configurations that pure 2D gauge integration cannot. This is a coordinate-free graph-matter diagnostic, not a relativistic scalar QFT, QCD fermion determinant, curvature observable or continuum result.

## Verification

The companion V0.2 archive reports 65/65 Python tests across five isolated modules, Python compileall success, and a 72-entry verified SHA-256 manifest. The standalone Rust reference remains pending pinned Rust 1.96 formatting, compilation, tests and Clippy. This PR is documentation/research specification; executable reference source and tests are supplied in the companion archive.

## Claim ceiling

The model retains an explicit discrete causal foliation. It does not derive causal structure or spacetime from a pre-geometric substrate. It is not the full Candido et al. CDT update chain, not 4D CDT, not SU(3), has no dynamical fermions or continuum extrapolation, and makes no claim of superiority to production lattice-QCD or enhanced-sampling systems.

## Primary references

- A. Candido, G. Clemente, M. D'Elia, F. Rottoli, “Compact gauge fields on Causal Dynamical Triangulations: a 2D case study,” JHEP 04 (2021) 184, DOI: 10.1007/JHEP04(2021)184.
- J. C. Hernandez, Y. Suhov, A. Yambartsev, S. Zohren, “Bounds on the critical line via transfer matrix methods for an Ising model coupled to causal dynamical triangulations,” arXiv:1301.1483 (2013).
- G. Clemente, M. D'Elia, D. Németh, G. Simonetti, “Yang-Mills topology on four-dimensional triangulations,” Phys. Rev. D 113, 034511 (2026), DOI: 10.1103/ljx7-qpqp.
- C. Bonanno et al., “Scaling flow-based approaches for topology sampling in SU(3) gauge theory,” JHEP 04 (2026) 051, DOI: 10.1007/JHEP04(2026)051.
