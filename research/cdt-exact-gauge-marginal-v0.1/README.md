# Exact gauge-marginal oracle for a finite fixed-profile 2D CDT torus

**Status:** research protocol and reference results; not a production CDT or lattice-QCD solver.  
**Scope owner:** Symtropy research.

## Purpose

This research lane defines a finite, rooted-labelled family of periodic two-dimensional causal triangulations and the exact compact U(1) and SU(2) gauge partition functions on their dual 2-complexes. Integrating the gauge variables analytically removes gauge-sampling noise from the geometry marginal. The result is an oracle for testing geometry samplers and their measure factors on a small, enumerable state space.

A second, exact strip-transfer formulation reduces the geometry sum from M^T explicit triangulations to a trace of an M×M transfer matrix, where M=binomial(2N,N) is the number of rooted strip words. At N=5,T=4 it represents 4,032,758,016 labelled triangulations with a 252×252 transfer matrix. At N=3,T=32 it stably represents approximately 4.295×10^41 triangulations with a 20×20 matrix.

This is intentionally narrower than a full CDT implementation. Candido et al. already implemented compact U(1)/SU(2) gauge fields on 2D CDT with heatbath and (2,2), (2,4), and (4,2) geometry moves; this lane does **not** claim to invent annealed gauge–geometry sampling.

## Finite geometry ensemble

Choose T≥2 and N≥3. There are T periodically identified spatial slices, each with N labelled vertices. Each strip is a rooted monotone E/N word of length 2N, with exactly N E steps and N N steps. E advances the lower slice; N advances the upper slice. Each step contributes one oriented triangle.

The ensemble is uniform over rooted labelled strip-word tuples. It does not quotient by unrooted automorphisms. Only fixed spatial profiles are admitted; adjacent E/N interchange supplies the fixed-profile (2,2) move. The (2,4) and (4,2) moves and variable spatial-volume profiles are outside this reference.

The validation contract checks primal f-vector V=NT, E=3NT, F=2NT; Euler characteristic zero; two oppositely oriented incident triangles per primal edge; connected 2-regular vertex links; and explicit timelike edge identities that preserve parallel links in the T=2 case.

## Gauge action and exact marginals

For a primal vertex v, let n_v be its triangle coordination, equivalently the number of dual plaquette incidences. The normalized-Haar Wilson action is

S_g = beta sum_v (1 - ReTr(U_v)/d_G) / n_v.

On a closed orientable torus, the U(1) and SU(2) character expansions are evaluated in log space. Their exact formulas, including normalized-Haar factors and torus representation multiplicities, are documented in the companion method note and implementation.

A separate finite-Z_M Fourier calculation checks the U(1) character expansion. The SU(2) coefficient formula is checked against direct numerical integration of normalized Haar class measure.

## Exact geometry transfer

For incoming strip a and outgoing strip b, the coordination of the shared slice is n_k(a,b)=arrivals_k(a)+departures_k(b). For each character sector lambda, define K_lambda(a,b)=product_k w_lambda(n_k(a,b)). Periodicity gives the sector partition Z_lambda(T,N)=Tr(K_lambda^T).

This computes the exact gauge-integrated geometry partition without explicitly enumerating all M^T strip tuples. The derivative of the transfer trace also gives exact expectations of additive slice observables. See TRANSFER_MATRIX_METHOD.md, TRANSFER_MATRIX_N5_T4.md and TRANSFER_MATRIX_T32_N3.md.

## Exact geometry-MH audit

For either gauge group, the exact target on this fixed-profile ensemble is proportional to Z_G(T). We enumerate all geometries for small sizes, compute the exact target marginal, build the sparse transition matrix for a symmetric adjacent-swap proposal with an explicit lazy component, and check row normalization, detailed balance, stationarity, support connectivity and aperiodicity.

This tests target-measure mathematics, not production sampler performance.

## Local reproduction

Python reference (standard library only):

    cd reference
    python3 -m unittest -v
    python3 -m compileall -q .

Standalone Rust reference (Rust 1.96):

    cargo fmt --manifest-path rust/Cargo.toml -- --check
    cargo test --offline --locked --manifest-path rust/Cargo.toml
    cargo clippy --offline --locked --manifest-path rust/Cargo.toml --all-targets -- -D warnings

The repository-level workflow is in ci/cdt-exact-gauge-marginal.yml. Rust qualification remains the remote pinned-toolchain gate.

## Current finite reference sizes

- T=2,N=3: 400 rooted-labelled geometries; complete U(1)/SU(2) transition matrix checked.
- T=2,N=4: 4,900 geometries.
- T=3,N=3: 8,000 geometries.
- T=4,N=5: exact transfer over 4,032,758,016 explicit strip tuples through a 252×252 matrix.
- T=32,N=3: exact transfer over 20^32≈4.295×10^41 tuples through a 20×20 matrix.

See reports/exact_marginal_audit.json and the transfer benchmark report files.

## Claim ceiling

This is a finite 2D CDT reference, with an explicit causal foliation. It does not derive causal structure or spacetime from a pre-geometric substrate. It does not establish equivalence to the full Candido et al. move schedule, topological-freezing improvement, continuum universality, 4D CDT, SU(3), dynamical fermions, emergent spacetime or QCD dark energy. It makes no claim of superiority to production lattice-QCD codes or enhanced-sampling methods.
