# Research plan: QCD topology, emergent geometry and dark-energy falsification

## 1. What the current papers actually claim

The 2026 proposal is not that the ordinary strong force is a repulsive fluid. It proposes that a **non-dispersive, topological contribution to the QCD vacuum energy** changes between Minkowski and an expanding background. Its headline scaling is

    rho_DE ~ c_H Lambda_QCD^3 H.

Van Waerbeke–Zhitnitsky derive a contribution in a special geometry involving a hyperbolic factor and a compact circle; the replacement of that geometry's inverse length/curvature scale by the FLRW Hubble parameter is the critical cosmological extrapolation. Their own paper and project Q&A say the corresponding first-principles computation on a realistic four-dimensional expanding/de Sitter geometry remains an open objective. The 2026 cosmology implementation adds a two-parameter logistic activation function beta(z) to suppress the contribution at early times.

Sources:
- https://arxiv.org/abs/2506.14182
- https://doi.org/10.1103/16mj-vjg9
- https://arxiv.org/abs/2606.20036
- https://doi.org/10.3847/1538-4357/aeb9cc
- https://www.qcd-cosmology.org/q-and-a/

## 2. Related work in Symtropy and what is still missing

There is meaningful adjacent work, but not yet a QCD-dark-energy derivation:

- Symtropy PR #8094 is an exact finite-volume oracle for restricted rooted-labelled 2D CDT strip ensembles. It integrates compact U(1)/SU(2) gauge variables by normalized-Haar character expansion, distinguishes rooted measure conventions, and shows how the pure-gauge marginal can depend only on the primal coordination multiset while a dual-graph scalar determinant can see adjacency.
- Symtropy PR #8104 is an exact combinatorial Kähler–Dirac incidence oracle on closed triangulated surfaces. It establishes orientation/topology identities and a same-coordination pair with distinct Kähler–Dirac spectral moments and a distinct finite combinatorial determinant. It also adds a fixed-profile causal-foliation audit, triangle-level background U(1) curvature/covariance tests, and a separate flat equilateral DEC scalar control.
- Neither project is four-dimensional SU(3) QCD. Neither computes the QCD topological susceptibility on an expanding spacetime, nor the renormalised QCD vacuum stress tensor, nor a continuum dark-energy response. The 2D gauge and cochain models are controlled analogues, not substitutes for QCD.

## 3. Paradigm shift: keep geometry relational until the observable map

Do not make a metric FLRW spacetime a foundational assumption of the Symtropy substrate. The cosmological paper uses FLRW as an effective model for observable expansion; that is a late-stage map, not a reason to build spacetime into the microscopic state space.

A geometry-first/relational research route can ask:

1. What is the QCD-like topological sector observable on a finite complex?
2. How does its susceptibility or vacuum free-energy difference respond to graph topology, spectral dimension, finite volume and causal foliation?
3. Does the infrared response scale as an inverse relational length (1/L_IR), a local-curvature scale (1/L_IR^2), or another exponent?
4. Is the response invariant under representation changes, Pachner moves that preserve the intended continuum geometry, and changes to microscopic triangulation at fixed coarse relational observables?
5. Only after a scaling law survives those tests should a continuum interpretation map 1/L_IR to an effective Hubble scale.

For finite complexes, candidate operational IR scales include the low spectrum of a Laplacian/Dirac operator, return-probability crossover scales, and volume-normalized diffusion observables. No one of these is automatically "the Hubble parameter"; their agreement or disagreement is part of the experiment.

## 4. Hard falsification gates

### Gate A — equation and conservation closure (implemented)

The Rust oracle implements the QCD-DE logistic switch, modified Friedmann root, effective pressure, equation of state, continuity residual and adiabatic ratio. It is not a fit and does not validate the QCD mechanism.

### Gate B — remove phenomenological freedom

The published switch is

    beta(z) = A_q / [1 + exp((z-z_q)/Delta_zq)]
    beta(-1) = 1, beta(z -> infinity) -> 0.

Derive beta from the non-adiabatic suppression factor rather than selecting two fitted shape parameters. Compare a one-parameter first-principles switch, the published two-parameter logistic, and a minimally flexible nonparametric alternative under identical priors and held-out data. Report prior sensitivity and the Occam penalty; do not infer fundamental support from a small AIC difference alone.

### Gate C — test the load-bearing linear-H term

Compute the same renormalised topological vacuum response in a controlled family where geometric scales are varied independently:

- the original hyperbolic-times-circle geometry, with curvature radius and circle circumference no longer locked;
- Euclidean de Sitter S^4 with radius H^{-1};
- if technically viable, a static-patch or Lorentzian continuation with stated state and boundary conditions.

Fit the leading response to competing templates:

    Delta rho_top = a1 Lambda_QCD^3 / L_IR
                  + a2 Lambda_QCD^2 / L_IR^2
                  + a3 / L_IR^4 + ...

The 1/L_IR coefficient must be stable under changes of geometry family, boundary conditions, volume, regulator and subtraction convention. If the linear term vanishes on S^4, changes sign, or only appears when curvature and a compact-cycle scale are locked, the simple FLRW rho_DE proportional to H extrapolation fails.

### Gate D — vacuum subtraction and gravity

Explicitly track both rho_FLRW and rho_Minkowski, their counterterms and their renormalisation conditions. Demonstrate why the geometry-independent QCD vacuum term cancels in the gravitational observable without simply assuming that Minkowski vacuum energy does not gravitate. This is a separate cosmological-constant problem, not solved by matching the residual's magnitude.

### Gate E — topological-sector response on Symtropy complexes

A first topological control is now implemented in this branch: a smooth unit-flux U(1) bundle on a closed triangulated 2-torus, with Chern number computed as the sum of principal plaquette phases divided by 2 pi. It passes charge quantization, local gauge invariance, orientation-reversal and trivial-sector tests. This is a geometric-free topological control, not yet a sampled topological susceptibility.

Start with the exact 2D U(1) CDT oracle as a toy laboratory:
- extend the implemented integer first-Chern-number oracle from fixed flux fixtures to an ensemble of closed oriented 2D gauge configurations;
- compute charge-sector weights and susceptibility with exact finite-volume normalisation;
- compare fixed and fluctuating causal profiles;
- test sensitivity to coordination histogram, adjacency and spectral geometry;
- keep 2D U(1) conclusions separate from 4D SU(3) claims.

Then move to 4D SU(3) only with a gauge-covariant topological-charge definition, continuum/flow-time control, susceptibility scaling, and independent validation against established lattice-QCD references.

### Gate F — cosmological inference beyond background fitting

The 2026 implementation uses CMB, DESI DR2 BAO and supernova data, and compares against Lambda-CDM and CPL. The paper reports a full-combination best-fit H0 of 67.74 ± 0.52 versus 68.14 ± 0.24 for Lambda-CDM and an effective phantom crossing near z ~ 0.67. Those are model-conditional results, not evidence that the microscopic QCD derivation is correct.

The model-comparison table is mixed across data splits: for CMB-only, the reported QCD-DE evidence is disfavoured relative to Lambda-CDM (ln Bayes factor about -0.72); for Pantheon+ plus DESI it is approximately neutral (0.00); for DES-Dovekie plus DESI it is mildly positive (0.28); for the full CMB+Pantheon++DESI combination it is more positive (1.72). The QCD-DE parameterization is not nested inside Lambda-CDM, so Bayesian evidence depends materially on the chosen prior volume and parameterization. The correct next benchmark is leave-one-probe-out prediction and posterior predictive closure for distance, growth and lensing observables—not just the best-fit background H(z).

Freeze a public benchmark bundle containing:
- CMB primary and lensing likelihood versions;
- DESI DR2 BAO measurements/covariance;
- at least two independently calibrated SN compilations;
- growth/RSD and weak-lensing data;
- nuisance/prior definitions, likelihood code version, chains and evidence estimator;
- held-out redshift bins / probes declared before fitting.

## 5. SOTA and industry comparison

There are two different competitions:

**Cosmological inference.** Compare against Lambda-CDM, CPL/w0waCDM, physically motivated interacting/modified-gravity models, and model-independent reconstructions. Match dataset versions, nuisance assumptions, priors, and compute budgets. Score held-out log predictive density, posterior predictive coverage, cross-probe residuals, Bayesian evidence stability under prior changes, and parameter recovery on simulated data. A better training-set chi-square is not enough.

**Non-perturbative QCD.** Compare the microscopic calculation with lattice-QCD topological susceptibility, gradient-flow topological charge, finite-volume scaling, and established lattice actions/algorithms. The current code is not comparable with QUDA/openQCD or production lattice solvers: it contains no SU(3) gauge field, Dirac determinant or Monte Carlo simulation.

Future target (not achieved): on a matched physical target measure, reproduce established finite-volume/topological observables first; then demonstrate a new geometry-sensitive observable with independent-code agreement and lower uncertainty per accelerator-hour, without changing the sampled measure.

## 6. Current decision

The QCD-topological dark-energy proposal is scientifically interesting and dimensionally motivated, but not established. The highest-value near-term research is not cosmological curve-fitting; it is to test the Lambda_QCD^3 H scaling and the Minkowski subtraction from first principles, while developing relational finite-complex controls that do not assume spacetime at the substrate level.
