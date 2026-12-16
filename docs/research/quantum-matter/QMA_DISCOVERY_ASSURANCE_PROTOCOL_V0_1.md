# QMA Discovery and Assurance Benchmark Protocol v0.1

**Status:** Research protocol proposal  
**Version:** 0.1.0  
**Scope:** Autonomous quantum-phase discovery, phase-boundary mapping, mechanism inference, and evidence qualification  
**Implementation boundary:** This protocol is independent of Symtropy's rigid-body runtime. Solver implementations remain external.

## 1. Research objective

Evaluate whether an autonomous system can discover physically distinct regimes in an unknown Hamiltonian family, propose interpretable descriptors and mechanisms, and produce claims whose scope is supported by independent numerical or experimental evidence.

QMA separates four tasks that are often conflated:

1. **Search:** where should the next Hamiltonian point, measurement, or intervention be evaluated?
2. **Discovery:** what candidate regimes or boundaries are supported by the collected observations?
3. **Explanation:** which order parameters, topological descriptors, defects, or mechanisms distinguish the candidates?
4. **Qualification:** what independent checks justify the scope of each claim?

A high score on search coverage cannot compensate for an invalid certificate. A precise phase boundary cannot compensate for missing evidence of superfluid response. A readable explanation cannot compensate for label leakage.

## 2. State of the art and comparator families

The benchmark should include the strongest relevant public approaches, not only QMA's internal baselines.

| Comparator | Published approach | Required comparison |
|---|---|---|
| Fixed grid | Uniform parameter sweep | Reference coverage and boundary-resolution cost |
| Random / low-discrepancy | Random, Sobol, or stratified points | Search-efficiency baseline |
| Bayesian active learning | Uncertainty or expected-information-gain acquisition | Boundary discovery and measurement-cost efficiency |
| Gradient/latent autonomous search | Differentiable solver with learned latent representation and boundary-seeking trajectory | Equal solver-evaluation budget; gauge and degeneracy stress |
| QuantumMatterExplorer | Long-horizon LLM agent using DMRG with exact-diagonalization cross-checks | Agent/tool-call cost, finite-size analysis, human intervention |
| Phasonaut | Multi-agent LLM active measurement, analysis, and segmentation loop | Experimental query cost, phase-map accuracy, interpretation quality |
| QDisc | VAE representation plus symbolic regression of compact descriptors | Descriptor recovery, symmetry validity, held-out prediction |
| Certified gap-probe method | Frequency-filtered local probes detecting continuous gap closing under stated assumptions | Certificate soundness and assumption coverage |
| QMA hybrid | Search + symbolic/physics descriptors + adversarial challengers + evidence contract | Combined discovery and qualification performance |

Reference papers and repositories must be version-pinned in each benchmark release. Published headline numbers are contextual references, not directly comparable scores unless the Hamiltonian family, solver, query budget, and evaluator are matched.

Important published points:

- Zhou et al., *Autonomous phase discovery* (2026), use a differentiable ground-state solver and unsupervised latent-space trajectory. Their study reports up to 25 more phases than random search at the same ground-state-evaluation budget on a generalized cluster chain, and matching random search with 30 times its budget on that family. This is a comparator result, not a QMA result.
- Nys, Jreissaty and Carrasquilla, *QuantumMatterExplorer* (2026), describe an LLM agent using DMRG cross-checked against exact diagonalization, with adaptive observables and finite-size analysis.
- Amelung, Nägele and Marquardt, *Fully Automated Discovery of Phase Diagrams Using Agentic Large Language Models* (2026), describe Phasonaut's two-agent active-measurement loop.
- de Schoulepnikoff et al., *Discovering quantum phenomena with interpretable machine learning* (2026), describe QDisc, combining variational autoencoders with symbolic methods to produce interpretable descriptors from Rydberg snapshots, cluster-Ising classical shadows and fermionic data.
- Liu, Preskill and Huang, *Certified Discovery of Quantum Phase Diagrams* (2026), give provable transition detection under explicit assumptions about the Hamiltonian family and reference-state coverage. The benchmark must report those assumptions; it must not generalize a continuous gap-closing certificate to arbitrary first-order or dark transitions without proof.

## 3. Evaluation tracks

The benchmark is divided into tracks. A method may enter one or more tracks, but its score must remain track-specific.

### Track A — Analytically known small-system phase maps

Candidate families:
- Qi–Wu–Zhang two-band model with known Chern phases and gap closings.
- Transverse-field Ising and generalized cluster chains with analytic or independently established phase labels.
- Small spin/boson clusters with exact-diagonalization ground truth.

Purpose:
- Verify label isolation.
- Measure search coverage and boundary localization.
- Test gauge, symmetry, and degeneracy invariance.
- Establish exact finite-system correctness.

### Track B — Interacting many-body phase maps

Candidate families:
- XXZ and spin-1 bilinear-biquadratic chains.
- Extended Bose–Hubbard / dipolar lattice models.
- Dipolar-exciton lattice supersolids at fractional filling.
- Two-component electron–hole bilayer effective Hamiltonians.

Ground truth is not a single oracle number. It is an adjudicated reference set with independent solver results, finite-size trends, uncertainty, and explicit unresolved regions.

### Track C — Experimental-data discovery

Candidate data:
- Single-shot Rydberg-atom snapshots.
- Dipolar-exciton lattice images and coherence measurements.
- Exciton orbital spectroscopy.
- STM vortex/charge data where the raw data are available.

The evaluation must preserve shot-level data, detector response, preparation history, calibration, missingness, and data lineage. Literature-transcribed values are not substitutes for raw experimental records.

### Track D — Mechanism and intervention identification

Candidate mechanisms:
- Quantum-geometric defect condensation.
- Bulk spinodal nucleation.
- Interface-mode coupling.
- Externally pinned density modulation.
- Competing crystalline, condensate, and topological orders.

Passive observational equivalence must be included deliberately. Mechanisms must be distinguished by held-out interventions, not by synthetic class labels embedded in easy visual features.

### Track E — Finite-temperature and open-system phases

Equilibrium thermal states, driven-dissipative steady states, and trajectory ensembles are distinct model classes. They must not share a single undifferentiated 'superfluid fraction' or phase certificate.

## 3A. Superconductivity-specific phase profile

Use the companion [QMA Superconductivity Phase Profile v0.1](SUPERCONDUCTIVITY_PHASE_PROFILE_V0_1.md) for superconducting phases, anomalous metals and rhombohedral graphene. It defines distinct transport, magnetic-screening, phase-stiffness, critical-surface and symmetry-breaking witnesses; requires device/batch-level holdouts; and prevents finite-resistance anomalous-metal regions from being collapsed into zero-resistance superconductivity.

The profile reuses the existing evidence envelope and adds no automatic confirmation state. Zero-resistance thresholds, magnetic background, phase-stiffness interpretation, device identity, gate conventions and raw-data provenance must be explicit.

## 4. Blindness and evaluator separation

The evaluator owns:
- Reference phase labels and invariants.
- Known transition loci and uncertainty intervals.
- Hidden negative controls.
- Synthetic generator parameters.
- Held-out experimental labels, when available.

The discovery process may receive only:
- The Hamiltonian or experimental control interface.
- Declared parameter domains and physical constraints.
- Measured or computed observations returned by the interface.
- The public evidence/measurement schema.

The discovery process must not receive:
- Phase labels, winding numbers, Chern numbers, or hidden ground-truth IDs used as evaluator targets.
- Hidden generator parameters.
- Held-out certificate correctness.
- Evaluation-only early-stop signals.

For example, when evaluating the public `diff_phase` implementation, its analytic winding calculation may be used by the evaluator after a trace is frozen. Any label-based early-stop option must be disabled in the blind run. Full search cost must include bootstrap solver calls, gradient/eigensolver calls, retraining, restarts and all measurement requests.

The benchmark report must include an automated trace-leakage audit and a human review of the source path. A static audit cannot prove that hidden labels were not accessed through unlogged external state.

## 5. Cost accounting

No single cost unit is sufficient across exact diagonalization, DMRG, QMC, quantum hardware, and laboratory measurements. Report all applicable quantities:

- Hamiltonian/solver evaluations.
- ED matrix dimension and eigensolver work.
- DMRG sweeps, bond dimensions, truncation error, and discarded weight.
- QMC/PIMC samples, autocorrelation and effective sample size.
- Quantum hardware shots and calibration cycles.
- CPU core-seconds, GPU-seconds, peak memory and wall-clock time.
- Experimental preparation cycles, shots, hold time and instrument time.
- Human interventions and manual code/analysis edits.

Headline comparisons must be reported in at least two matched regimes:
1. Equal solver-evaluation or measurement-query budget.
2. Equal declared compute/time budget on matched hardware.

Do not convert one method's solver call into another method's cost using an undocumented constant.

## 6. Discovery metrics

Report each metric separately:

### Coverage
- Macro phase recall across evaluator-known phases.
- Rare-phase recall, with rare defined before evaluation (suggested prevalence thresholds: 1%, 2%, 5%).
- Weighted and unweighted phase coverage.
- Discovery cost per newly identified phase.

### Boundary quality
- Boundary precision and recall within a declared tolerance.
- Hausdorff distance or another declared geometric boundary error.
- Confidence/credible interval coverage for boundary locations.
- Separate results for continuous, first-order, multicritical and crossover cases.

### Robustness
- Gauge/basis invariance.
- Symmetry-preserving and symmetry-breaking finite-size controls.
- Noisy, missing, translated and mixed single-shot observations.
- Preparation-history and detector-calibration shifts.
- Hamiltonian reparameterization and coordinate transformations.

### Interpretation
- Recovery of known symmetry/order/topological descriptors.
- Symbolic descriptor sparsity and stability across seeds.
- Predictive validity on held-out parameter points.
- Symmetry, gauge and dimensional consistency.
- Independent physical derivation or falsification of proposed descriptors.

## 7. Certificate and claim metrics

Search quality and certificate quality are independent axes.

Report:
- False certificate rate among accepted certificates.
- Certificate precision and recall.
- Deferral rate and coverage.
- Calibration of uncertainty intervals.
- Assumptions required by each certificate.
- External-gap, finite-size and convergence status.
- Independent challenger agreement.
- Claim-to-measurement traceability.

A candidate supersolid must keep separate witnesses for:
- Crystalline density order.
- Appropriate single-particle or pair coherence.
- Equilibrium superfluid response or the explicitly defined exciton counterflow response.
- Collective-mode consistency.
- Finite-size/temperature robustness.

A triangular image is not a vortex certificate without phase-winding and core-charge evidence. A density-modulated condensate is not automatically an equilibrium supersolid in a driven-dissipative system.

Automated disposition is limited to:
- `CANDIDATE`
- `QUALIFIED_FOR_REVIEW`
- `REJECTED`
- `DEFER`

No automated result in this protocol is called a confirmed discovery.

## 8. Adversarial suite

Every public release must include:
- Uniform superfluid with no crystalline order.
- Incoherent density-wave or droplet crystal.
- Externally pinned pattern.
- Finite-size symmetry-restored cat state.
- Crossover with no phase transition.
- First-order transition with weak or absent local-probe signal.
- Near-degenerate ground-state multiplet.
- Gauge-rotated complex state and U(r)-rotated degenerate subspace.
- Rare phase under class imbalance.
- Coexisting or mixed phases.
- Driven-dissipative density pattern.
- Incorrect nuisance-control calibration.
- Missing, censored, and threshold-dependent observations.

## 9. QMA-specific research hypotheses

QMA's differentiators should be tested, not assumed:

1. Gauge-invariant ray/subspace representations may reduce false novelty caused by arbitrary eigenvector phases or degenerate-basis rotations.
2. Defect-first features (formation energy, binding, dispersion, mobility) may reveal phase mechanisms missed by static density descriptors.
3. Active interventions plus negative controls may distinguish mechanisms that passive observations cannot.
4. Claim-level evidence envelopes may reduce unsupported phase declarations and improve external reproducibility.
5. Combining symbolic descriptors with independent physical witnesses may improve interpretability without sacrificing physical validity.

Each hypothesis needs a preregistered ablation and a negative result must be retained.

## 10. Release gates

A benchmark release is not qualified until:
- All fixtures validate against the pinned schema.
- Search/evaluator separation is demonstrated.
- Cost accounting is complete or explicitly marked incomplete.
- Baselines are run on matched Hamiltonians and budgets.
- Multiple seeds and uncertainty intervals are reported.
- Physical hard negatives are included.
- No aggregate score hides a failed witness.
- All source, model, input, environment and output digests are recorded.

The first QMA public benchmark should be a narrow known-answer suite, not a grand claim over all quantum matter. A credible first release is preferable to an expansive but unverified leaderboard.

## 11. Research references

- Zhou et al. (2026), *Autonomous phase discovery*, arXiv:2609.33802.
- Nys, Jreissaty & Carrasquilla (2026), *QuantumMatterExplorer*, arXiv:2610.32001.
- Amelung, Nägele & Marquardt (2026), *Fully Automated Discovery of Phase Diagrams Using Agentic Large Language Models*, arXiv:2611.26749.
- de Schoulepnikoff et al. (2026), *Discovering quantum phenomena with interpretable machine learning*, Communications Physics, DOI:10.1038/s42005-026-02977-x.
- Liu, Preskill & Huang (2026), *Certified Discovery of Quantum Phase Diagrams*, arXiv:2611.25064.

The references describe external methods and results. They do not imply QMA has reproduced them.
