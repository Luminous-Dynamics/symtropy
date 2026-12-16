# Exact gauge-marginal oracle for a finite fixed-profile 2D CDT torus

**Status:** research protocol and reference results; not a production CDT or lattice-QCD solver.  
**Scope owner:** Symtropy research.

## Purpose

This research lane defines a finite, rooted-labelled family of periodic two-dimensional causal triangulations and the exact compact U(1) and SU(2) gauge partition functions on their dual 2-complexes. Integrating the gauge variables analytically removes gauge-sampling noise from the geometry marginal. The result is an oracle for testing geometry samplers and their measure factors on a small, enumerable state space.

This is intentionally narrower than a full CDT implementation. A previous study already implemented compact U(1)/SU(2) gauge fields on 2D CDT with gauge heatbath and (2,2), (2,4), and (4,2) geometry moves; this lane does **not** claim to invent annealed gauge–geometry sampling.

## Finite geometry ensemble

Choose integers (T\ge2) and (N\ge3). There are (T) periodically identified spatial slices, each with (N) labelled vertices. Each strip is a rooted monotone E/N word of length (2N), with exactly (N) E steps and (N) N steps. E advances the lower slice; N advances the upper slice. Each step contributes one oriented triangle.

The ensemble is uniform over rooted labelled strip-word tuples. It does not quotient by unrooted automorphisms. Only fixed spatial profiles are admitted; adjacent E/N interchange supplies the fixed-profile (2,2) move. The (2,4) and (4,2) moves and variable spatial-volume profiles are outside this reference.

The validation contract checks:
- primal (f)-vector (V=NT, E=3NT, F=2NT);
- Euler characteristic zero;
- exactly two oppositely oriented incident triangles per primal edge;
- each vertex link is one connected 2-regular cycle;
- explicit timelike edge identities preserve parallel links in the (T=2) case.

## Gauge action and exact marginals

For a primal vertex (v), let (n_v) be its triangle coordination, equivalently the number of dual plaquette incidences. The normalized-Haar Wilson action is

[
S_g=\beta\sum_v\frac{1-\mathrm{ReTr}(U_v)/d_G}{n_v}.
]

On a closed orientable torus, the compact U(1) character expansion is

[
Z_{U(1)}(T)=
\exp\!\left[-\beta\sum_v\frac1{n_v}\right]
\sum_{m\in\mathbb Z}\prod_v I_m(\beta/n_v).
]

For SU(2), writing (d=2j+1\) for representation dimension and (\kappa_v=\beta/n_v\),

[
Z_{SU(2)}(T)=
\sum_{d=1}^{\infty}\prod_v
\left[e^{-\kappa_v}\frac{2d I_d(\kappa_v)}{\kappa_v}\right].
]

The torus representation-dimension factor is (d^{2-2g}=1). The exact geometry marginal is (\pi(T)\propto Z_G(T)) for the stated rooted-labelled measure.

A finite \(\mathbb Z_M\) Fourier calculation independently checks the U(1) Bessel-character result. The SU(2) character coefficients are compared with direct normalized-Haar class-angle integration.

## Reproduction and qualification

The accompanying local reference archive contains a standard-library Python implementation, tests, an exact 400-state transition-matrix audit, a standalone Rust port and execution receipts. The Python reference suite passed 29/29 tests in the recorded run. The Rust port is **not yet compiler-qualified**; it requires the repository's pinned Rust 1.96.0 workflow before promotion.

Do not treat this reference as equivalent to the full Candido et al. Markov chain. In particular, it does not implement variable-profile (2,4)/(4,2) moves, their complete proposal schedule, an automorphism quotient, four-dimensional CDT, SU(3), dynamical fermions, a continuum limit, or QCD dark-energy dynamics.

## Prior art

- A. Candido, G. Clemente, M. D'Elia, F. Rottoli, “Compact gauge fields on Causal Dynamical Triangulations: a 2D case study,” *JHEP* 04 (2021) 184, DOI: [10.1007/JHEP04(2021)184](https://doi.org/10.1007/JHEP04(2021)184).
- G. Clemente, M. D'Elia, D. Németh, G. Simonetti, “Yang-Mills topology on four-dimensional triangulations,” *Phys. Rev. D* 113, 034511 (2026), DOI: [10.1103/ljx7-qpqp](https://doi.org/10.1103/ljx7-qpqp).
- C. Bonanno et al., “Scaling flow-based approaches for topology sampling in SU(3) gauge theory,” *JHEP* 04 (2026) 051, DOI: [10.1007/JHEP04(2026)051](https://doi.org/10.1007/JHEP04(2026)051).

## Promotion rule

Promote only after exact small-state agreement, Rust 1.96 formatting/tests/Clippy, and independent review of the geometry measure and normalized-Haar character formulas. The next scientific milestone is a faithful reproduction of the full 2D CDT algorithm (including (2,4)/(4,2) moves) before attempting a four-dimensional coupled geometry–SU(3) extension.
