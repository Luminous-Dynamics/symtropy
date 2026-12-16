# Exact gauge-marginal and relational-matter oracles for bounded 2D CDT strips

**Status:** research reference; companion V0.3 archive reports 66/66 Python tests passing. Standalone Rust remains pending pinned Rust 1.96 qualification.

This lane defines finite rooted-labelled periodic 2D causal triangulation ensembles and exact compact U(1)/SU(2) gauge marginals on their dual 2-complexes. It supplies exact reference distributions for sampler and measure validation, not a production lattice-QCD solver.

## Prior-art boundary

Candido et al. (2021) already implemented annealed compact U(1)/SU(2) gauge fields on full 2D CDT with gauge heatbath and (2,2), (2,4), (4,2) geometry moves. This work does not claim to invent annealed gauge–geometry sampling or reproduce their full algorithm. It provides exact oracles for explicitly restricted rooted-labelled subensembles.

## Three rooting conventions

We keep three conventions separate:
- Both boundaries marked: all E/N words, count C(n+m,n).
- Lower boundary marked: first step E, count C(n+m-1,n-1).
- Both boundaries unmarked: lower-rooted representatives weighted by 1/n_lower, giving the symmetric transfer u(n,m)/n.

The latter two follow standard pure-CDT strip counting from Hernandez et al. (arXiv:1301.1483, Eqs. 2.3, 3.2, 3.4, 3.5). At beta=0 the symmetric unmarked T=3 bounded transfer matches an independent pure-CDT sum to 1.8e-15. Different conventions alter variable-volume weights and are never silently conflated.

## Exact transfer results

For fixed-profile strips, the gauge-integrated character-sector transfer gives Z_sector(T,N)=Tr(K^T). At N=5,T=4 it represents 4,032,758,016 geometries using a 252x252 matrix; at N=3,T=32 it represents about 4.295e41 configurations using a 20x20 matrix.

For bounded variable profiles:
- T=2, sizes {3,4}, both-marked: 7,750 configurations; all pass full torus manifold validation.
- T=2, sizes {3,4}, lower-rooted: 1,925 representatives; all pass full torus manifold validation.
- T=2, sizes {3,4}, unmarked: lower-rooted representatives with the exact 1/n factor; transfer matches direct enumeration.
- T=2, sizes {3,4,5}, wide direct character sums match transfer for 109,278 both-marked configurations and 27,111 lower-rooted representatives. Full simplicial manifold validation was not run on every wide-range representative; those checks use strip-incidence coordination formulas.
- T=3, sizes {3,4}: exact transfer sums the bounded configuration set; this is a transfer result, not exhaustive geometry-by-geometry validation.

## Adjacency-sensitive relational matter controls

The pure 2D gauge character expansion depends only on the multiset of primal vertex coordinations; it cannot distinguish adjacency arrangements with the same histogram. We add exact massless and massive Gaussian scalars on the dual graph:
- Massless, with constant mode pinned: Z_phi = tau(G*)^(-1/2).
- Massive: Z_phi,m = det(L_G* + m^2 I)^(-1/2), with rational m^2 evaluated by exact integer Bareiss determinants.

In the fully manifold-audited T=2 lower-rooted {3,4} ensemble, 52 of 114 coordination histograms occur with multiple dual spanning-tree counts. Same-histogram geometries remain distinguishable by the massive determinant at m^2=1/4, 1 and 4. These are dimensionless graph-matter diagnostics, not relativistic scalar QFTs, QCD fermion determinants, curvature observables or continuum results.

## Verification

The companion V0.3 archive reports 66/66 Python tests across five isolated modules, Python compileall success, and a verified 73-entry SHA-256 manifest. Rust 1.96 formatting, compilation, tests and Clippy remain pending. This PR is the research specification; executable reference source and tests are supplied in the companion archive.

## Claim ceiling

The model retains an explicit discrete causal foliation. It does not derive causal structure or spacetime from a pre-geometric substrate. It is not the full Candido et al. CDT update chain, not 4D CDT, not SU(3), has no dynamical fermions or continuum extrapolation, and makes no claim of superiority to production lattice-QCD or enhanced-sampling systems.
