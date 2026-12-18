# Research plan: from incidence algebra to a CDT fermion measure

## Current role

The exact combinatorial oracle is a prerequisite test layer, not a complete fermion discretisation. It ensures that the simplicial incidence data used by a future Kähler–Dirac implementation are oriented, chain-consistent and topologically faithful.

## Prior art and gap

- Catterall, Laiho and Unmuth-Yockey (2018) already studied Kähler–Dirac fermions on Euclidean dynamical triangulations in the quenched approximation and discussed fourfold continuum degeneracy in 4D.
- Berenstein and Catterall (2026) give a Hamiltonian Kähler–Dirac construction on arbitrary curved triangulations and describe a background-gauge coupling. They explicitly note that this construction does not produce a gauge-field kinetic term, so it is not a dynamical-QCD algorithm.
- Dabetić and Hiptmair (2026) prove convergence for a DEC Hodge–Dirac discretisation under their finite-element/mesh hypotheses. That result is a mathematical comparator; its hypotheses must be checked rather than assumed for CDT ensembles.

The opportunity is therefore not “invent Kähler–Dirac fermions on triangulations.” It is to build a reproducible bridge between (i) the exact rooted-CDT gauge marginal in #8094, (ii) an orientation- and topology-correct Kähler–Dirac operator, (iii) gauge-covariant fermion determinants and index observables on the *same* 2D/4D triangulations, and (iv) the backreaction of those determinants on geometry.

## Paradigm-shift hypotheses to test

1. **Matter sees more than coordination histograms.** Two 4x4 periodic torus triangulations with the same `{6:16}` coordination histogram have the same `Tr(H^2)` and `Tr(H^3)` but different `Tr(H^4)` (93312 vs 93440). Their exact unit-mass combinatorial determinants also differ: `det(I+K)` is 2885878837362896208160400390625 versus 2861439477163147315864617890625. This demonstrates adjacency sensitivity at both spectral and determinant level for the *unweighted combinatorial Kähler–Dirac operator*. It is not yet a physical fermion determinant.
2. **Topology before metric.** Cohomology and the Kähler–Dirac zero-mode/index structure can be validated before assigning metric Hodge stars. This separates topological correctness from metric discretisation error. The current square-strip fixtures also pass a fixed-profile causal foliation audit, but do not yet sample variable spatial volume.
3. **Quenched-to-annealed bridge.** Compare the same fermion determinant on fixed geometry, then include its log determinant in the geometry marginal. This quantifies matter backreaction without conflating it with sampler dynamics.
4. **Gauge and geometry covariance together.** Construct a covariant differential with explicit edge holonomies and test local gauge covariance, orientation reversal, and the appropriate modified identities before production sampling.
5. **Curvature is not a failed chain identity.** For a background U(1) triangle connection, the gauge-covariant differential is locally gauge-covariant but its square equals (plaquette holonomy − identity) acting on the vertex field. Only the flat-holonomy limit is nilpotent. The new triangle fixture tests this before any full gauge-covariant Kähler–Dirac operator is defined.
6. **Continuum proof obligations.** The flat equilateral scalar DEC eigenmode now has a fourth-order absolute eigenvalue-error control. Full Hodge–Dirac convergence, shape regularity, dual-star positivity and mesh refinement still need to be established for curved Riemannian families and then assessed on Euclideanized CDT ensembles. A combinatorial identity or a flat scalar fixture is not a continuum-limit proof.

## Benchmark ladder

| Gate | Benchmark | Required evidence |
|---|---|---|
| 0 | Incidence integrity | ∂²=0, orientability, vertex links, exact f-vector |
| 1 | Hodge–Dirac algebra | skew/adjoint identity, chirality anticommutator, K²/Hodge Laplacian |
| 2 | Topological index | Betti numbers, harmonic zero modes, Euler/index relation |
| 3 | Pachner invariance | topological invariants preserved under legal moves |
| 4 | Adjacency sensitivity | same coordination histogram, unequal exact Kähler–Dirac spectral moment and unit-mass combinatorial determinant (passed); next: metric-weighted, gauge-covariant determinant response |
| 5 | Metric discretisation | positive equilateral DEC stars and fourth-order absolute eigenvalue-error convergence for the tested (1,0) Fourier mode (new control); next: full metric Hodge–Dirac and curved-mesh convergence |
| 6 | Background gauge field | triangle-level U(1) covariance and D_A²=holonomy−1 (now passed); next: full simplex transport, SU(3), orientation/path ordering |
| 7 | Fermion determinant | direct small-matrix determinant vs independent factorisation; zero-mode handling |
| 8 | 2D CDT backreaction | exact finite rooted ensemble plus determinant-weighted geometry marginal |
| 9 | 4D CDT/physical QCD | original ensembles, SU(3), fermion-index cross-check, continuum line of constant physics |

## Lorentzian, metric and gauge-field obligations

- Catterall and Hubisz (2026), *Lorentzian Kähler-Dirac fermions*, show that the Lorentz-invariant tensor/form interpretation is non-unitary with the naive inner product. A modified positive inner product can restore positive norms, but their operator is incompatible with Lorentz boosts; in flat space the unitarised formulation corresponds to four Dirac fermions. Consequently, this Euclidean combinatorial oracle cannot simply be relabelled Lorentzian. A Lorentzian CDT implementation needs an explicit transfer-matrix/inner-product and unitarity analysis.
- Berenstein and Catterall (2026), *Supersymmetric lattice theories on curved space*, give Kähler–Dirac incidence operators on arbitrary triangulations and background-gauge couplings. They explicitly note that the construction does not generate a gauge-field kinetic term, so it is not a nonperturbative dynamical-gauge/QCD algorithm. Our contribution is a small exact regression/control suite and its same-coordination determinant pair, not the invention of Kähler–Dirac fermions on triangulations.
- Catterall, Laiho and Unmuth-Yockey (2018) studied Kähler–Dirac fermions on Euclidean dynamical triangulations in the quenched approximation and observed fourfold continuum degeneracy. EDT is not CDT, and quenched geometry does not include fermion backreaction.
- DEC/FEEC convergence results are now available for Hodge–Dirac problems on Euclidean domains and closed oriented Riemannian surfaces (Dabetić–Hiptmair 2026; Wasserman, arXiv:2611.21960, November 2026). Their geometric and mesh hypotheses cannot be assumed for Lorentzian CDT ensembles with fluctuating, potentially non-uniform simplices. We must establish the applicable hypotheses or derive a new stability/convergence result.

## SOTA comparison

Do not compare this oracle's runtime with production lattice codes. Its success metric is correctness and independent agreement. Once a gauge-covariant determinant exists, compare matched observables, exact small-volume references, determinant cost, spectral conditioning, and effective independent geometry/gauge samples per CPU/GPU-hour against the 2D CDT references and established lattice-fermion methods.

Proposed future performance target: at least 2x effective independent samples of the geometry-sensitive fermion observable per compute-hour at identical target measure, on three volumes and two held-out geometry families, without degrading determinant or index correctness. This is an aspiration, not a result.

## Competitive baselines: what “better than SOTA” must mean

### Mature regular-lattice QCD infrastructure

QUDA is a relevant solver-performance baseline, not an aspirational feature checklist. Its documented action coverage includes Wilson, clover, twisted-mass, staggered/HISQ, domain-wall and Möbius fermions; it also provides Krylov solvers, mixed precision, adaptive multigrid, deflation and multi-GPU support. Its separate HMC utilities describe a supported but still reviewed/development status for specific actions and validation scope. We should not compare a tiny exact combinatorial matrix routine with QUDA's production GPU solvers.

Reference: [QUDA project documentation](https://lattice.github.io/quda/) and [HMC utilities and validation status](https://github-wiki-see.page/m/lattice/quda/wiki/HMC-Utilities).

### Existing triangulated-fermion methods

| Comparator | Established capability | Our fair comparison |
|---|---|---|
| Catterall–Laiho–Unmuth-Yockey (2018), Kähler–Dirac on EDT | Quenched fermion formulation on Euclidean dynamical triangulations; fourfold continuum degeneracy discussed in 4D | Reproduce the appropriate quenched spectral/index controls before extending from EDT to CDT |
| Berenstein–Catterall (2026), arbitrary triangulations | Incidence-based Kähler–Dirac construction and background-gauge coupling | Independent algebra, covariance and determinant cross-check; do not claim the construction itself is novel |
| Wilson / clover / staggered / overlap / domain-wall lattice fermions | Established fermion discretisations with distinct chiral, locality, cost and flavour/taste trade-offs | Match physical target observables and state the discretisation/taste convention explicitly |
| QUDA | Production-oriented regular-lattice GPU operators/solvers, multigrid, mixed precision and multi-GPU | Use as a performance/solver comparator only after we have a physically matched gauge-covariant operator and target ensemble |
| OBC + nonequilibrium Monte Carlo / stochastic normalizing flows | 2026 SU(3) topology-sampling results down to 0.03 fm | Compare N_eff(Q²) and uncertainty per accelerator-hour only after our target marginal is proven identical |

### Gate-by-gate benchmark protocol

1. **Algebra and topology:** exact boundary-of-boundary, Betti numbers, harmonic modes and chirality/index on enumerable meshes. Negative controls must break at least one invariant and be rejected.
2. **Metric discretisation:** verify positive Hodge-star weights, discrete adjoint identities and eigenvalue/spectral convergence on a controlled flat torus and curved Riemannian refinement family. The flat equilateral scalar DEC eigenmode now has a fourth-order absolute eigenvalue-error control for the tested (1,0) mode; the full Hodge–Dirac and curved-mesh gates remain open. Report rates, not only a passing threshold.
3. **Gauge covariance:** draw independent local gauge transformations; report maximum and RMS covariance residuals for the operator, determinant, spectrum and index. Test orientation reversal, link inversion and path ordering separately.
4. **Fermion spectrum:** compare low eigenvalues, spectral density, exact/near-zero modes, chirality, condition number and determinant ratios against direct small-matrix references and an independent implementation.
5. **Physical flavour:** account for Kähler–Dirac taste/flavour multiplicity and specify rooting or an alternative physical-flavour construction, including locality and positivity risks. In 4D, a raw Kähler–Dirac determinant is not automatically a one-flavour QCD determinant.
6. **Continuum:** report errors against analytic/free-field fixtures and matched lattice/triangulation refinements; verify the required mesh hypotheses, volume scaling and renormalisation conventions. A smooth Riemannian FEEC theorem is not by itself a convergence theorem for Lorentzian or fluctuating CDT.
7. **Sampler:** report sector occupancy, round-trip time, integrated autocorrelation of Q and Q², reweighting ESS, rejection cost, determinant-solve cost and N_eff(Q²)/(CPU- or GPU-hour). Raw acceptance and raw configurations per second are insufficient.
8. **Reproducibility:** publish exact configuration/geometry digests, action and normalisation conventions, code/compiler/hardware, random seeds, uncertainty procedure, negative controls and machine-readable receipts.

### Proposed superiority threshold (future, not achieved)

Only after a gauge-covariant metric operator and physical target measure exist, target at least a 2× increase in effective independent samples of a preregistered geometry-sensitive fermionic observable per accelerator-hour against a matched baseline, across at least three volumes/couplings and two held-out geometry families. Require confidence intervals excluding no improvement, equivalent target measure, and no degradation in the index, spectral density, susceptibility or other frozen reference observables. Include training, rejected proposals, reweighting and determinant solves in total cost.

The near-term success is not “faster than QUDA.” It is: (a) prove a gauge-covariant fermion measure on fluctuating geometry, (b) reproduce published limits, and (c) demonstrate a new, target-preserving geometry-sensitive capability for which regular-lattice solvers are not designed.

## QCD-dark-energy claim ceiling

No result in this crate implies a QCD dark-energy mechanism. A physical response requires a correctly normalised fermion and gauge path integral, continuum control, renormalised stress-energy, quark-mass dependence, cosmological equation-of-state constraints and independent observational inference.
