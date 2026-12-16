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
2. **Topology before metric.** Cohomology and the Kähler–Dirac zero-mode/index structure can be validated before assigning metric Hodge stars. This separates topological correctness from metric discretisation error.
3. **Quenched-to-annealed bridge.** Compare the same fermion determinant on fixed geometry, then include its log determinant in the geometry marginal. This quantifies matter backreaction without conflating it with sampler dynamics.
4. **Gauge and geometry covariance together.** Construct a covariant differential with explicit edge holonomies and test local gauge covariance, orientation reversal, and the appropriate modified identities before production sampling.
5. **Continuum proof obligations.** DEC/FEEC convergence assumptions, shape regularity, dual Hodge-star positivity and mesh refinement must be established for the chosen CDT ensembles. A combinatorial identity is not a continuum-limit proof.

## Benchmark ladder

| Gate | Benchmark | Required evidence |
|---|---|---|
| 0 | Incidence integrity | ∂²=0, orientability, vertex links, exact f-vector |
| 1 | Hodge–Dirac algebra | skew/adjoint identity, chirality anticommutator, K²/Hodge Laplacian |
| 2 | Topological index | Betti numbers, harmonic zero modes, Euler/index relation |
| 3 | Pachner invariance | topological invariants preserved under legal moves |
| 4 | Adjacency sensitivity | same coordination histogram, unequal exact Kähler–Dirac spectral moment (now passed); next: determinant and metric-weighted spectral response |
| 5 | Metric discretisation | positive Hodge stars, convergence rates on controlled refinement families |
| 6 | Background gauge field | local gauge covariance and orientation/path ordering |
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

## QCD-dark-energy claim ceiling

No result in this crate implies a QCD dark-energy mechanism. A physical response requires a correctly normalised fermion and gauge path integral, continuum control, renormalised stress-energy, quark-mass dependence, cosmological equation-of-state constraints and independent observational inference.
