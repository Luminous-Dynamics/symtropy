# Exact gauge-marginal oracle for bounded 2D CDT strip ensembles

**Status:** research reference; not a production CDT or lattice-QCD solver.

This package analytically integrates compact U(1)/SU(2) gauge links by character expansion on finite rooted-labelled 2D causal triangulation ensembles.

## Fixed-profile oracle

For a fixed slice size N, a rooted E/N strip has M=binomial(2N,N) words. A character-sector transfer matrix K gives Z_sector(T,N)=Tr(K^T). At N=5,T=4 this represents 4,032,758,016 strip tuples using a 252x252 matrix; at N=3,T=32 it represents about 4.295e41 tuples using a 20x20 matrix.

## Bounded variable-profile oracle

Strip states now connect a lower slice of size n to an upper slice of size m, with n,m bounded. Consecutive states are compatible when the upper size of one equals the lower size of the next. The local gauge character weight is computed from the sum of incoming and outgoing incidences on the shared slice. A bare 2D cosmological weight exp(-lambda_g*N2) is assigned once per strip.

For T=2 with slice sizes in {3,4}, the 160-state transfer exactly agrees with direct enumeration of all 7,750 rooted-labelled triangulations for U(1) and SU(2). All 7,750 geometries pass the torus manifold/orientation audit. For T=3 the same strip state space sums 656,750 configurations.

This is a bounded rooted-labelled reference measure without an automorphism quotient. It includes variable-volume configurations but does not reproduce the full published CDT measure, all geometry move proposals or their detailed-balance factors.

## Prior-art boundary

Candido et al. already implemented annealed compact U(1)/SU(2) gauge fields on 2D CDT, including (2,2), (2,4), and (4,2) moves. This package does not claim to invent annealed gauge–geometry sampling or reproduce their full algorithm. It adds exact character-integrated marginal oracles for explicitly defined restricted ensembles.

## Gauge-induced geometry response

The exact bounded variable-profile response surface shows that integrating out gauge variables changes the distribution over slice volumes and coordination statistics. This is a finite-model result, not physical curvature or continuum backreaction.

## Verification and qualification

The companion Python reference reports 51/51 passing tests, including direct enumeration cross-checks. Python compilation, the exact fixed-profile audit and archive SHA-256 manifest pass. The standalone Rust port still requires the pinned Rust 1.96 formatting, compilation, test and Clippy gate.

## Scientific limits

The model has an explicit discrete causal foliation and does not derive causal order or spacetime from a pre-geometric quantum substrate. It is not 4D CDT, not SU(3), has no dynamical fermions or continuum extrapolation, and makes no claim of superiority to production lattice-QCD or enhanced-sampling systems.
