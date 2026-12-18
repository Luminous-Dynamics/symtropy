# CDT Kähler–Dirac incidence oracle v0.1

A small, dependency-free Rust reference for the **combinatorial** Kähler–Dirac operator on closed oriented triangulated surfaces. It is a companion research lane to Symtropy PR [#8094](https://github.com/Luminous-Dynamics/symtropy/pull/8094), which defines exact finite-volume 2D CDT gauge marginals and relational graph-scalar controls.

## Why this lane exists

The exact gauge oracle in #8094 establishes an important limitation: the pure 2D gauge marginal is a function of the primal coordination histogram, whereas graph-scalar determinants can distinguish dual adjacency. A fermionic operator is the next physically relevant matter control, but it must be derived from a valid simplicial complex rather than guessed from a graph Laplacian.

Kähler–Dirac fermions are established prior art on random triangulations. Catterall, Laiho and Unmuth-Yockey studied them on Euclidean dynamical triangulations in 2018, including the quenched approximation and fourfold continuum degeneracy in four dimensions. Berenstein and Catterall (2026) formulate Kähler–Dirac operators on arbitrary triangulations using signed simplex-incidence matrices, with the square giving the discrete Hodge Laplacian and the chirality index tied to the Euler characteristic. This crate does **not** claim to invent that construction.

## Implemented contract

For an oriented simplicial complex, let D be the direct-sum cochain differential assembled from the transposed boundary-incidence matrices. This reference uses the unit combinatorial cochain inner product and defines

    K = D - D^T
    H = D^T D + D D^T = K^T K = -K^2
    Gamma|C^p = (-1)^p

The code constructs a periodic 4x4 fixed-profile 2D causal strip torus and the boundary of an oriented tetrahedron (S^2). The torus labels the first coordinate as discrete time and the second as periodic space. It checks:

- exact boundary-of-boundary: ∂1 ∂2 = 0;
- closed oriented 2-manifold edge incidence and connected circular vertex links;
- fixed-profile causal foliation: each spatial slice is a periodic cycle, each triangle spans adjacent slices with 2+1 incidence, and each strip has 2N triangles;
- a background U(1) triangle connection control: the covariant cochain differential transforms locally, and its square equals the oriented plaquette holonomy minus identity; flat holonomy restores nilpotency;
- skew-adjointness of K;
- K^T K = -K^2 = H;
- anticommutation {Gamma,K}=0;
- exact rational ranks and Betti numbers;
- harmonic zero-mode count sum_p b_p and chiral index b0 - b1 + b2 = χ;
- invariance under global orientation reversal and vertex relabelling;
- topological invariance under a legal 2-2 Pachner flip, alongside a change in nonzero spectral moments;
- a strict same-coordination-histogram comparison: two distinct 4x4 torus diagonal patterns both have coordination histogram `{6: 16}`, and identical second/third Hodge spectral moments, but different fourth moments (`93312` versus `93440`);
- exact unit-mass combinatorial Kähler–Dirac determinants for the same pair (`det(I+K) = 2885878837362896208160400390625` versus `2861439477163147315864617890625`), evaluated by Hodge-decomposition factorisation and fraction-free Bareiss elimination on smaller blocks.

The exact rank routine uses rational arithmetic over i128; matrix construction, spectral moments and the unit-mass determinant use checked integer arithmetic and fail closed on overflow. The diagonal-mask torus constructor checks mask length and side-squared allocation arithmetic.

## Executed reference fixture values

For the 4x4 periodic torus:

- f-vector (V,E,F) = (16,48,32);
- Betti numbers (b0,b1,b2) = (1,2,1);
- Euler/Kähler–Dirac chiral index 0;
- total harmonic zero modes 4;
- Tr(H^2)=2112, Tr(H^3)=13440.

After the legal flip across edge (0,4), the f-vector, Betti numbers and index remain unchanged, while Tr(H^2)=2120 and Tr(H^3)=13608.

A stricter adjacency-control pair is now implemented. Both 4x4 periodic square-torus triangulations have f-vector `(16,48,32)` and the identical coordination histogram `{6: 16}`. Their `Tr(H^2)` and `Tr(H^3)` agree exactly, while `Tr(H^4)` differs: `93312` for the uniform ascending-diagonal pattern and `93440` for a first-row descending-diagonal stripe. Thus the exact combinatorial Kähler–Dirac/Hodge spectrum distinguishes adjacency arrangements that the 2D pure-gauge coordination-histogram marginal cannot distinguish.

The exact `det(I+K)` comparison is a genuine determinant of the stated finite combinatorial operator with unit cochain inner product. It is **not** a metric DEC determinant, gauge-covariant QCD Dirac determinant, rooted/taste-reduced determinant, or dynamical-fermion path-integral weight.

For the tetrahedral sphere:

- f-vector (4,6,4);
- Betti numbers (1,0,1);
- Euler/Kähler–Dirac chiral index 2;
- total harmonic zero modes 2.

## Boundaries and non-claims

The Kähler–Dirac determinant remains the unweighted combinatorial finite-complex determinant. A separate flat equilateral DEC scalar Laplacian now has metric Hodge-star weights and a fourth-order specific-mode Fourier eigenvalue-error control, but the crate does not yet implement the full metric-weighted Hodge–Dirac operator or its determinant. The triangle-level background U(1) covariance/curvature control is not a full simplicial gauge-covariant Kähler–Dirac operator. Non-Abelian SU(3) fields, rooting/taste reduction, dynamical fermion backreaction and continuum extrapolation remain unimplemented. It is not a QCD Dirac operator validated against a physical index theorem on CDT ensembles.

In four dimensions, Kähler–Dirac fermions have a continuum flavour/taste multiplicity that must be handled explicitly; this reference does not convert its zero-mode count into a physical one-flavour QCD index. Background-gauge coupling in the literature is also not automatically a dynamical gauge action or a nonperturbative QCD simulation.

## Metric DEC scalar control

A separate periodic equilateral triangular torus fixture provides positive circumcentric diagonal Hodge stars:

- star0 = sqrt(3)/2 per vertex;
- star1 = 1/sqrt(3) per edge (dual-edge/primal-edge ratio);
- star2 = 4/sqrt(3) per face (inverse equilateral triangle area).

The scalar DEC Laplacian is implemented as star0^{-1} B1 star1 B1^T. A Fourier mode with wave numbers (1,0) is checked against the exact discrete eigenvalue 8/3 * (1 - cos(2*pi/N)) and the continuum flat-torus eigenvalue 16*pi^2/(3*N^2) on refinements N = 6, 12, 24, 48. The eigenmode residual is checked independently, and the absolute eigenvalue error for this specific smooth periodic mode must decrease with observed order greater than 3.7 (the analytic ratios are approximately 3.96, 3.99 and 4.00 under successive mesh doublings).

This is a flat Riemannian scalar-Laplacian control using a uniformly acute equilateral mesh. It is not yet a metric-weighted Hodge–Dirac convergence result on arbitrary curved triangulations, and it does not establish convergence on Lorentzian/fluctuating CDT.

## Exact adjacency-response note

The full frozen-pair comparison, exact determinant values, Hodge-decomposition factorisation, prior-art boundaries and interpretation limits are documented in [ADJACENCY_RESPONSE.md](ADJACENCY_RESPONSE.md). The key control is that both torus triangulations have coordination histogram `{6: 16}`, but `Tr(H^4)` and `det(I+K)` differ exactly.

## Run

    cargo +1.96.0 fmt --manifest-path research/cdt-kahler-dirac-oracle-v0.1/Cargo.toml -- --check
    cargo +1.96.0 test --locked --manifest-path research/cdt-kahler-dirac-oracle-v0.1/Cargo.toml
    cargo +1.96.0 clippy --locked --manifest-path research/cdt-kahler-dirac-oracle-v0.1/Cargo.toml --all-targets -- -D warnings

The package is an isolated Cargo workspace and has no third-party dependencies. The foliation validator does not implement variable spatial volumes, the complete CDT move proposal kernel or its statistical measure.
