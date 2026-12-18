# QMA Comparative Methods Audit v0.1

**Audit date:** 2026-12-16  
**Purpose:** Translate recent autonomous phase-discovery research into a fair QMA evaluation plan.  
**Boundary:** This is a source/literature audit, not a head-to-head performance result.

## 1. Summary

Recent work has established several distinct capabilities:

- Gradient-driven exploration of Hamiltonian space.
- Long-horizon LLM agents operating DMRG/ED workflows.
- LLM-driven active measurement of black-box models.
- Interpretable latent representations with symbolic descriptor discovery.
- Formal certificates for phase boundaries under explicit mathematical assumptions.

These methods solve overlapping but non-identical problems. QMA should benchmark them as separate baselines, then test whether a hybrid search-plus-assurance layer adds measurable value.

## 2. Public implementation audit: diff_phase

Repository: https://github.com/shiyu-zhou-7/diff_phase

Files inspected on 2026-12-16:
- `spt/scripts/main_active_phase.py`
- `spt/scripts/workflows/active_phase_discovery.py`
- `spt/scripts/models/autoencoder.py`
- `spt/scripts/hamiltonians/cluster.py`
- `spt/scripts/hamiltonians/observables.py`
- `spt/scripts/optim_t.py`
- `spt/scripts/benchmark.py`
- `spt/scripts/analytic/cluster_exact.py`

Observed method:
1. Build a differentiable exact-diagonalization model for a generalized cluster chain.
2. Bootstrap a dataset of states around a starting Hamiltonian.
3. Train an autoencoder and calculate the latent centroid of explored points.
4. Optimize Hamiltonian parameters to maximize latent distance from the current centroid.
5. Treat gradient divergence/non-finite values as a boundary signal and jump; retrain when progress stalls.
6. Score the final discovery trajectory against an analytic winding-number grader.

Strengths:
- The Hamiltonian remains the object being explored; the method is not merely a classifier over a fixed sweep.
- Ground-state solver queries are counted.
- The benchmark exposes analytic phase labels for evaluation.
- The exact cluster-chain model provides a tractable known-answer test bed.

Scope limitations and QMA test opportunities:
- The inspected active workflow currently sends sign-fixed real full-space wavefunctions to the autoencoder. The largest-amplitude sign convention is appropriate for the real non-degenerate benchmark but is not a U(1)-invariant descriptor for general complex rays and is not a U(r)-invariant descriptor for degenerate subspaces.
- The analytic winding evaluator is appropriate for post-run scoring. The `STOP_FULL` option in the entry point is explicitly label-aware; disable it in blind discovery runs. The default is off.
- A non-finite gradient is a useful boundary heuristic in this model, not a universal phase-boundary certificate. Numerical instability, solver failure, or an ill-conditioned eigensystem can also produce non-finite gradients.
- The benchmark's cost ledger must include bootstrap calls, gradient/eigensolver calls, restarts, AE retraining and every other solver evaluation.
- The current evaluator is particularly strong on a model with analytic winding. Blind tests should include interacting, finite-temperature, first-order and driven-dissipative families where no equivalent analytic label is supplied to the search.

QMA research hypothesis:
- Gauge-invariant ray and projector/subspace representations may improve transfer to complex and degenerate systems. This must be tested with held-out gauge rotations, degeneracy, avoided crossings and exact reference labels hidden from the search.

## 3. QuantumMatterExplorer

Paper: https://arxiv.org/abs/2610.32001

Reported architecture:
- Long-horizon LLM agent with a persistent written plan and physics tool skills.
- DMRG calculations challenged by independent exact diagonalization.
- Adaptive selection of observables and refinement of parameter scans.
- Finite-size analysis during the discovery process.
- A frustrated spin-1 bilinear-biquadratic chain is used as an out-of-training-corpus challenge, with a reported eight-hour compute budget.

QMA comparison requirements:
- Count every DMRG sweep, bond-dimension expansion, ED solve, observable calculation, agent tool call and human correction.
- Compare using both a matched solver-evaluation budget and a matched compute budget.
- Freeze a new Hamiltonian family after model selection; do not use the published phase map as agent context.
- Evaluate observable selection, finite-size reasoning and whether the agent notices unresolved/incommensurate correlations.
- Require exact source/model digests and preserve the full agent plan/action trace.

No claim is made here that QMA currently exceeds QuantumMatterExplorer.

## 4. Phasonaut

Paper: https://arxiv.org/abs/2611.26749

Reported architecture:
- Two-agent LLM workflow for black-box phase-diagram exploration.
- Active selection of measurements, tool-based data analysis and iterative segmentation.
- Evaluation on classical and quantum spin systems.
- Reported accuracy varies substantially across model families; a single aggregate score would hide that variance.

QMA comparison requirements:
- Use the same black-box measurement API and measurement budget.
- Score boundary geometry separately from pointwise classification accuracy.
- Include missing measurements, measurement noise, drift, nuisance variables and intervention cross-talk.
- Retain phase mixtures and abstentions.
- Record segmentation consistency and connected-boundary quality, not just raw pixel accuracy.

No claim is made here that QMA currently exceeds Phasonaut.

## 5. QDisc: interpretable representation plus symbolic descriptors

Published paper: https://doi.org/10.1038/s42005-026-02977-x  
Preprint: https://arxiv.org/abs/2604.16015

Reported approach:
- Variational autoencoder learns an unlabeled representation.
- Symbolic regression extracts compact analytic descriptors from latent structure.
- Demonstrations include experimental Rydberg snapshots, cluster-Ising classical shadows and hybrid fermionic data.
- The paper reports a corner-ordering pattern in Rydberg arrays and discusses an apparent algebraic feature in cluster-Ising data as attributable to finite-size and boundary effects.

QMA comparison requirements:
- Compare latent-only clustering against latent-plus-symbolic descriptors.
- Score descriptor sparsity, stability across seeds and predictive performance on held-out Hamiltonian points.
- Test invariance under symmetry operations, gauge changes and basis transformations.
- Require finite-size/boundary controls before treating a learned descriptor as a thermodynamic order parameter.
- Use independent physical derivation or counterexample search to qualify symbolic expressions.

QMA opportunity:
- Combine interpretable descriptors with claim-level provenance, finite-size diagnostics, independent witnesses and active intervention selection.

## 6. Certified Discovery of Quantum Phase Diagrams

Paper: https://arxiv.org/abs/2611.25064

The algorithm provides verifiable phase-transition certificates under explicit assumptions, including smooth geometrically local Hamiltonian families and at least one correct reference-state preparation in each gapped region. Its frequency-filtered local probe detects continuous gap closing under the stated conditions.

QMA comparison requirements:
- Preserve and report every assumption needed for the certificate.
- Separate continuous gap-closing transitions from first-order level crossings and dark transitions.
- Include degenerate ground-state manifolds and reference-state preparation errors.
- Report resolution, probe frequency window, locality assumptions and false-negative scope.
- Never re-label heuristic numerical boundary evidence as a formal certificate.

QMA opportunity:
- Treat formal certificates as one evidence class in a wider physical evidence ledger, not as universal proof for every transition type.

## 7. Matched benchmark design

Every comparator is evaluated on a frozen task bundle:

| Task | Hidden evaluator truth | Search observations | Independent challenger |
|---|---|---|---|
| QWZ lattice topology | Chern sector, gap closing | Band energies/projectors or declared local probes | Analytic Dirac-mass sign and refined Berry grid |
| Generalized cluster chain | Winding sector and boundary | Ground-state wavefunction/observables | Analytic polynomial winding |
| Spin-1 frustrated chain | Reference phases and correlation structure | DMRG/ED outputs | Higher bond-dimension DMRG and ED at small sizes |
| Dipolar lattice supersolid | Order, coherence, stiffness, phase boundaries | Correlations, one-body density matrix, twists, spectra | QMC/tensor network where applicable |
| Finite-temperature supersolid | Separate crystalline and superfluid scales | Thermal correlations and response | PIMC/sign-free reference or independent finite-size analysis |
| Blind challenge family | Adjudicated after model freeze | Only raw Hamiltonian/measurement interface | Independent researcher panel plus two solver paths |

Evaluation is stratified by model family. Results must not be pooled into one mean without per-family breakdown.

### Mandatory scorecard

1. Phase coverage, macro recall and rare-phase recall.
2. Boundary precision/recall and Hausdorff distance.
3. Solver evaluations, CPU/GPU time, memory and experiment shots.
4. Certificate precision, false certificate rate, recall and deferral.
5. Uncertainty calibration and coverage.
6. Descriptor sparsity, symmetry/gauge validity and held-out predictive value.
7. Robustness to finite size, noise, disorder, missing data and preparation history.
8. Reproducibility from exact source, model, input, environment and output digests.

## 8. QMA's potential differentiator

QMA should be evaluated as a **search + interpretation + assurance** system:

- Search methods may be swapped: gradient/latent, active Bayesian, agentic, symbolic, grid, random.
- Representation must respect physical equivalence: U(1) rays, U(r) subspaces, symmetry, topology and ensemble uncertainty.
- Mechanism explanations must survive targeted interventions and negative controls.
- Evidence records must distinguish simulation, analytical, literature-extracted, synthetic and experimental origins.
- Claims must remain candidates or deferred until their required independent witnesses pass.

The value proposition is not 'one model beats every solver'. It is a measured reduction in unsupported claims, a higher rate of rare-phase discovery per declared cost, and better reproducibility across methods and laboratories.

## 9. Audit limitations

- This audit inspected public source files and paper descriptions. It did not reproduce any external method.
- The QMA synthetic benchmarks are not head-to-head evidence against these systems.
- Public repository branch state and papers may change; comparator versions must be pinned at benchmark freeze.
