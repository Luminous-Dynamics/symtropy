# Exact adjacency response at fixed coordination: a Kähler–Dirac control

## Question

The exact pure-gauge 2D CDT marginal in the companion oracle PR [#8094](https://github.com/Luminous-Dynamics/symtropy/pull/8094) is invariant under permutations of the primal coordination multiset. Can a matter operator on the same simplicial complexes distinguish geometries that the integrated pure-gauge factor treats identically?

## Frozen pair

Both complexes are fixed-profile 2D causal torus geometries with four periodic time slices and four spatial vertices per slice. Each strip cell is split into two oriented triangles.

| Quantity | Uniform diagonal pattern | First-row diagonal stripe |
|---|---:|---:|
| Vertices | 16 | 16 |
| Edges | 48 | 48 |
| Triangles | 32 | 32 |
| Euler characteristic | 0 | 0 |
| Betti numbers | (1,2,1) | (1,2,1) |
| Coordination histogram | {6: 16} | {6: 16} |

The first triangulation uses the ascending diagonal in every square. In the second, the four squares in the first periodic row use the other diagonal and all remaining squares retain the ascending diagonal. Both are closed, oriented simplicial 2-manifolds with the same f-vector and every vertex incident to six triangles. The code's causal-foliation validator confirms every triangle spans adjacent time slices with 2+1 incidence, every spatial slice is a four-edge cycle, and each strip contains eight triangles.

Therefore the restricted pure-gauge 2D marginal in #8094 assigns them the same gauge-induced factor for the same couplings and rooting convention: it depends on the coordination multiset, not on adjacency arrangement.

## Operator and results

Use the unweighted combinatorial cochain inner product. Let B1 and B2 be the signed boundary-incidence matrices, and let D be the direct-sum cochain differential built from their transposes:

    K = D - D^T
    H = D^T D + D D^T = K^T K = -K^2

The exact spectral moment comparison is:

| Diagnostic | Uniform | Stripe |
|---|---:|---:|
| Tr(H^2) | 2112 | 2112 |
| Tr(H^3) | 13440 | 13440 |
| Tr(H^4) | 93312 | 93440 |

The first three reported even spectral moments do not separate this pair; the fourth does. This is a stronger control than comparing arbitrary triangulations with different coordination histograms.

For positive integer mass m=1, the exact determinant of the finite combinatorial operator I+K is:

- Uniform: 2885878837362896208160400390625
- Stripe: 2861439477163147315864617890625

The ratio is approximately 0.9915313976860922; the log ratio is approximately -0.008504664669317208. With the convention S_f = -log det(I+K), the stripe has a finite-model action difference of approximately +0.0085046647 in these dimensionless units.

These are exact integer determinants; the logarithmic difference is only a presentation of their ratio.

## Exact determinant factorisation

A direct Bareiss elimination of the full 96x96 matrix has intermediates larger than signed 128-bit range, even though the final determinant fits. The implementation therefore uses the Hodge decomposition.

Let

    H0 = B1 B1^T       (acting on C^0)
    H2 = B2^T B2       (acting on C^2)

The nonzero singular values of d0 and d1 produce the two-by-two skew blocks of K; harmonic cochains contribute powers of m. With Betti numbers b0,b1,b2:

    det(m I + K)
      = m^(b0+b1+b2)
        * det(m^2 I + H0) / m^(2 b0)
        * det(m^2 I + H2) / m^(2 b2)

For m=1, this is simply det(I+H0) det(I+H2). The two smaller positive-definite integer matrices are handled with fraction-free Bareiss elimination and checked i128 arithmetic. The Rust test asserts the exact known values.

## Background U(1) triangle connection control

A separate exact-shape floating-point fixture in the Rust reference checks a U(1) connection on one oriented triangle. With oriented links a→b, b→c and c→a, the covariant 0-to-1 cochain map is

    (D_A^0 ψ)_ab = U_ab ψ_b - ψ_a

and the face map transports every edge cochain to the common base vertex a. The tests verify local gauge covariance under independent phases at a, b and c, and verify

    (D_A^1 D_A^0 ψ)_abc = (U_ab U_bc U_ca - 1) ψ_a.

Thus a non-flat connection does not satisfy the ordinary chain-complex nilpotency condition; the obstruction is exactly the plaquette holonomy. Setting the holonomy to one restores D_A²=0. This is a triangle-level U(1) algebra control only: not a full cochain complex with a connection, not SU(3), and not yet the gauge-covariant Kähler–Dirac operator or determinant.

## Interpretation

This demonstrates that an adjacency-sensitive Kähler–Dirac matter factor can break the coordination-histogram degeneracy of the restricted 2D pure-gauge marginal. It is a concrete information-theoretic distinction between the two finite models.

It does not establish a physical matter backreaction result for CDT or QCD. The operator uses a combinatorial, unweighted cochain inner product. There are no edge holonomies, gauge covariance, metric Hodge stars, Dirac taste reduction, dynamical fermions, continuum extrapolation, or renormalised stress-energy.

The result motivates a carefully ordered next step:

1. Add a metric Hodge star and establish DEC/FEEC convergence on controlled Riemannian meshes.
2. Add background gauge parallel transport and test local gauge covariance.
3. Validate the determinant against direct full-matrix exact calculations on smaller complexes.
4. Only then insert the gauge-covariant fermion determinant into the exact rooted-CDT geometry marginal in #8094.

## Prior-art boundaries

- Kähler–Dirac fermions on Euclidean dynamical triangulations were already studied in the quenched approximation by Catterall, Laiho and Unmuth-Yockey (2018): [arXiv:1810.10626](https://arxiv.org/abs/1810.10626). That work discusses fourfold continuum degeneracy in four dimensions and does not include matter backreaction.
- Berenstein and Catterall (2026) formulate Hamiltonian Kähler–Dirac lattice theories on arbitrary curved triangulations and background-gauge couplings: [arXiv:2509.08885](https://arxiv.org/abs/2509.08885), [Phys. Rev. D 113, 054513](https://doi.org/10.1103/z3qg-nlxc). They explicitly note that their background-gauge construction does not create a gauge-field kinetic term.
- Catterall and Hubisz (2026) find a non-unitarity issue for the Lorentz-invariant tensor/form interpretation of Lorentzian Kähler–Dirac fields with the naive inner product; their modified positive inner product is not compatible with Lorentz boosts: [arXiv:2608.19400](https://arxiv.org/abs/2608.19400), [JHEP 11 (2026) 200](https://doi.org/10.1007/JHEP11(2026)200).
- DEC convergence has been proved for Hodge–Dirac problems under specific Euclidean/Riemannian hypotheses, including Dabetić–Hiptmair (2026) and Wasserman (arXiv:2611.21960). Those hypotheses are not assumed to hold on Lorentzian or fluctuating CDT ensembles.

## Reproduction

The regression is implemented in src/lib.rs as:
- periodic_torus_with_diagonals;
- spectral_moments through fourth order;
- massive_kahler_dirac_determinant;
- coordination_histogram_does_not_determine_kahler_dirac_spectrum.

The dedicated CI workflow runs cargo fmt, cargo fmt --check, cargo test --locked, and cargo clippy --locked on Rust 1.96.

Scope boundary: these are fixed-profile causal strip geometries. They do not implement the variable-volume rooted CDT ensemble, the full (2,2)/(2,4)/(4,2) gauge-coupled move chain, or the transfer measure in #8094.
