# Exact gauge-marginal oracle for bounded 2D CDT strip ensembles

**Status:** research reference; 54/54 Python tests pass. The standalone Rust port is included but still awaits pinned Rust 1.96 qualification.

This package analytically integrates compact U(1)/SU(2) gauge variables by normalized-Haar character expansion on finite rooted-labelled two-dimensional causal triangulation ensembles. It is an exact geometry-marginal oracle, not a production lattice-QCD solver.

## Prior-art boundary

Candido et al. (2021) already implemented annealed compact U(1)/SU(2) gauge fields on 2D CDT, including heatbath and (2,2), (2,4), and (4,2) geometry moves. This package does not claim to invent annealed gauge–geometry sampling or reproduce the complete published algorithm. It adds exact references for explicitly restricted rooted-labelled strip ensembles.

## Fixed-profile transfer

For fixed slice size N, there are M=binomial(2N,N) rooted strip states and a character-sector transfer matrix K with Z_sector(T,N)=Tr(K^T). At N=5,T=4, it represents 4,032,758,016 explicit configurations with a 252x252 matrix. At N=3,T=32, it represents 20^32≈4.295e41 configurations with a 20x20 matrix.

## Bounded variable-profile transfer

Strip states connect lower and upper slice sizes in a bounded range. For T=2 and sizes {3,4}, 160 strip states represent 7,750 rooted-labelled triangulations; all passed the full manifold audit, and U(1)/SU(2) transfer matches direct enumeration. At T=3 the same strip state space sums 656,750 configurations.

A wider T=2 cross-check with slice sizes {3,4,5} uses 776 strip states and directly enumerates 109,278 rooted-labelled strip-pair configurations. An independent direct character sum grouped by coordination multiset agrees with transfer for U(1) and SU(2). The full simplicial manifold audit was not run on all 109,278 wide-range configurations; this limitation is recorded in LOCAL_RESULTS.md.

The bounded variable-profile measure is custom and rooted-labelled, with an explicit bare area term. It does not implement the full published (2,4)/(4,2) proposal schedule, detailed-balance factors or automorphism conventions. See VARIABLE_PROFILE_TRANSFER.md and VARIABLE_PROFILE_T2_N3_N5.md.

## Gauge-induced geometry response and its information limit

Integrating out the pure 2D gauge sector changes the geometry marginal and hence the distribution of slice volumes and coordination heterogeneity. An exact character-expansion identity also shows that, on the torus for this action, the integrated gauge weight depends on the **multiset of vertex coordinations**, not their adjacency arrangement. The common global representation sum couples the coordination values, but does not retain arrangement data. This is an information boundary of this 2D pure-gauge model—not a physical curvature result. See COORDINATION_HISTOGRAM_EFFECTIVE_ACTION.md.

## Verification and claim ceiling

The companion Python suite reports 54/54 passing tests, Python compilation, direct-enumeration comparisons, exact finite-state transition-matrix audits and SHA-256 manifest checks. The standalone Rust port remains pending pinned Rust 1.96 formatting, compilation, tests and Clippy.

The model assumes an explicit discrete causal foliation. It does not derive causal structure or spacetime from a pre-geometric substrate. It is not 4D CDT, not SU(3), has no dynamical fermions or continuum extrapolation, and makes no claim of superiority over production lattice-QCD or enhanced-sampling systems.
