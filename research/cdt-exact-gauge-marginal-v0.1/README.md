# Exact gauge-marginal oracle for a finite fixed-profile 2D CDT torus

**Status:** research protocol and reference results; not a production CDT or lattice-QCD solver.  
**Scope owner:** Symtropy research.

## Purpose

This package defines a finite rooted-labelled family of periodic 2D causal triangulations and exact compact U(1)/SU(2) gauge partition functions on their dual 2-complexes. Gauge links are analytically integrated by character expansion, giving an exact geometry-marginal oracle.

A strip-transfer formulation reduces the geometry sum from M^T explicit triangulations to Tr(K^T), with M=binomial(2N,N) strip states. At N=5,T=4 it represents 4,032,758,016 geometries with a 252x252 transfer matrix. At N=3,T=32 it stably represents about 4.295x10^41 geometries with a 20x20 matrix.

## Prior-art boundary

Candido et al. already implemented annealed compact U(1)/SU(2) gauge fields on 2D CDT, including heatbath and (2,2), (2,4), and (4,2) moves. This package does not claim to invent annealed gauge–geometry sampling or reproduce their complete algorithm. It supplies an exact oracle for a restricted rooted-labelled, fixed-profile subensemble with (2,2) strip swaps.

## Gauge and geometry model

Each of T>=2 periodic slices has N>=3 labelled vertices. Each strip is a rooted E/N word of length 2N with N of each step. The ensemble is uniform over rooted-labelled strip tuples and does not divide by automorphisms. Torus checks include V=NT, E=3NT, F=2NT, Euler characteristic zero, opposite coorientation per edge, connected cyclic vertex links, and explicit identities for parallel time-like edges at T=2.

The geometry-weighted Wilson action is S_g=beta sum_v (1-ReTr(U_v)/d_G)/n_v, with n_v the incident-triangle coordination. Character expansions use normalized Haar measure. See docs/CHARACTER_EXPANSION.md and docs/TRANSFER_MATRIX_METHOD.md.

## Exact strip transfer

For incoming strip a and outgoing strip b, n_k(a,b)=arrivals_k(a)+departures_k(b). For character sector lambda, K_lambda(a,b)=product_k w_lambda(n_k(a,b)); periodicity gives Z_lambda(T,N)=Tr(K_lambda^T). Transfer-matrix insertions yield additive geometry observables.

## Gauge-induced geometry bias

At T=3,N=3, the exact transfer response over beta=0..8 shows a group-dependent shift in mean coordination variance: from 2.25 at beta=0 to about 2.1306 for U(1) and 2.0084 for SU(2) at beta=8. Mean coordination is fixed at six, so this reports local coordination heterogeneity, not physical curvature. It is a finite model result, not evidence for a continuum geometry or QCD-dark-energy mechanism. See INDUCED_GEOMETRY_BIAS.md.

## Verification

The companion Python reference reports 42/42 passing tests, explicit-enumeration comparisons, exact finite-state row-sum/detailed-balance/stationarity audits, and transfer-matrix scaling tests. See LOCAL_RESULTS.md.

The standalone Rust port remains pending pinned Rust 1.96 formatting, compilation, tests and Clippy. The PR itself is documentation-only; executable source is in the companion archive.

## Claim ceiling

This uses a discrete causal foliation. It does not derive causal structure or spacetime from a pre-geometric quantum substrate. It is not full variable-profile CDT, not 4D CDT, not SU(3), has no dynamical fermions or continuum extrapolation, and makes no claim of superiority to production lattice-QCD or enhanced-sampling systems.
