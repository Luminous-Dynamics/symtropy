# Superconducting conductor benchmark protocol v0.1

Status: proposal. Scope: MgB2 PIT/IMD conductors, fine-filament cables, joints and complete cryogenic service. Specialized electromagnetic, microstructure, quantum-many-body, cryogenic-flow and quench solvers remain external.

## 1. Research thesis

Optimize the complete chain:

precursor → reaction trajectory → final chemistry/microstructure → strand → cable → joint/coil → cryogenic service.

Graphene-derived additives are hypotheses about pinning, carbon substitution, texturing or reaction interfaces. Starting additive identity is not evidence that intact graphene survives synthesis. The final chemical state must be measured. System comparisons must be made at equal delivered service, not equal strand count or isolated strand volume.

## 2. Evidence classes and claim ceilings

- synthetic_fixture: software known-answer only.
- simulation: model evidence with solver, discretization, convergence and validity domain.
- literature_extraction: faithful transcription, not independent replication.
- physical_measurement: identified specimen plus method, instrument, calibration, raw-data digest and uncertainty.
- production_record: traceable lot, process/equipment identity and sampling plan.

Permitted automated dispositions are CANDIDATE, QUALIFIED_FOR_REVIEW, REJECTED and DEFER. No automatic confirmed-discovery state.

## 3. Comparator anchors

| Reference | Reported result | Evidence class | Comparability limit |
|---|---|---|---|
| Kovač et al. (2026), square 19-filament IMD MgB2/Nb/CuNi, DOI 10.1016/j.supcon.2026.100238 | Jet = 10^4 A/cm² at 4.2 K / 6.5 T; MgB2 fill factor 14.2%; non-insulated wind-and-react coils | Published experiment | Recover exact criterion, geometry/denominator, field angle and strain before leaderboard use |
| Qiao et al. (2026), 114-filament MgB2, DOI 10.1109/TASC.2026.3659823 | H-formulation simulation; 0.22–7.48 W/cm³ over the stated 20 K / 200 Hz envelope | Simulation | Not calorimetry or measured whole-cable loss |
| MgB2 fabrication review (2026), DOI 10.1088/1361-6668/aeb3bb | Fabrication routes and commercialization review | Review | Secondary context; use primary studies for ranking |
| Transportation roadmap (2026), DOI 10.1088/1361-6668/ae8b31 | 10–30 μm effective filaments; restacks up to 192/342 filaments; twist pitches to 5 mm | Roadmap | Some loss values are estimates, not whole-cable measurements |
| Guo et al. (2026), DOI 10.1038/s41567-026-03457-3 | Dual flat-band surface states and superconducting states in rhombohedral graphene | Quantum-material experiment | Separate QMA track; not a wire Jc benchmark |

Every source row retains evidence class, available conditions, denominator and unresolved omissions. Reviews and roadmaps identify candidate comparators but cannot silently supply missing primary-paper conditions.

## 4. Matched transport comparisons

A direct Jc/Je comparison must specify and match: route family, geometry, test method, electric-field criterion, temperature, field magnitude and angle reference, axial strain, voltage-tap length and denominator. Tolerances are declared per comparison; no hidden defaults.

Jc = Ic / superconducting cross-section. Je = Ic / full engineering cross-section. Jet remains paper-defined and requires its source definition and denominator. A result at 4.2 K / 6.5 T is not ranked against one at 20 K / 2 T. Jc is not ranked against Je.

## 5. AC loss and equal-service accounting

Keep strand measurement, component measurement, whole-cable calorimetry, analytical estimate and electromagnetic simulation separate. A whole-cable claim requires total calorimetry at the declared cable boundary with current/field waveforms, frequency, orientation, temperature, geometry, delivered current and duty cycle recorded.

Compare total loss per delivered kA and kA·h at equal service. Report strand/cable loss, joint/termination dissipation, static heat leak, measured stage-specific COP and auxiliary power separately. Do not replace measured COP with a Carnot factor except as a labeled bound.

The 2026 Qiao result is simulation only. The transportation roadmap's fine-filament total and printed components disagree: the printed components sum to 0.8847 W/cm³ while the displayed total is 1.01 W/cm³. Preserve both and quarantine the discrepancy; do not silently repair it.

## 6. Joints and persistent circuits

There is no universal acceptable joint resistance. Derive the resistance budget from circuit inductance, hold time and allowed fractional current/field decay. Record resistance, uncertainty, critical-current ratio, temperature, field, current, geometry, method and joint count. Separate single-joint resistance from full-circuit resistance.

## 7. Process-to-performance design

Test separately whether precursor chemistry changes reaction trajectory; whether final carbon/oxygen phases differ from the starting additive; whether interfaces improve pinning; whether transport and strain performance survive; and whether a strand improvement survives cabling, winding, joints and cooling.

Independent synthesis batches are the experimental units. Coupons from one batch are nested technical replicates. Hold out complete batches, wire lots, devices and papers. Randomize within feasible furnace blocks, preregister exclusions and retain negative results. Do not confound Cu thickness with rod diameter, precursor with thermal schedule, or graphene loading with oxygen content.

## 8. Optimization benchmark

Compare fixed grid, random/low-discrepancy, Latin-hypercube/D-optimal, conventional Bayesian optimization, constrained multi-output optimization, route-aware multi-fidelity active learning and human/lab workflow. Match synthesis, measurement and compute budgets. Evaluate first independently verified feasible candidate, hard-gate violation rate, uncertainty calibration, route transfer, independent-batch cost and human intervention.

Bayesian optimization itself is not novel: 2026 MgB2 IMD heat-treatment optimization is already published. The proposed stretch target is at least 20% fewer independent batches to first verified feasible candidate than matched baselines, without worse hard-gate violations. This target is not demonstrated.

## 9. Proposed qualification targets

These are research targets, not standards or achieved results.

| Gate | Target | Qualification |
|---|---:|---|
| 19-filament IMD reproduction | Jet = 10^4 A/cm² at 4.2 K / 6.5 T | Recover exact source method and definition first |
| Transport improvement | ≥10% vs route-matched control | Independent batches; 95% CI excludes parity |
| Tc retention | Degradation ≤1 K | Same transition convention and method |
| Long-length variation | CV ≤2.8%; stretch ≤2% | Same sampling definition and conditions |
| Whole-cable AC loss | ≥20% lower W/kA | Whole-cable calorimetry at equal service |
| Cabling/winding retention | ≥95% of initial Ic | Matched samples and strain characterization |
| Persistent joint | CCR ≥85%; lower CI >80% | Circuit-specific resistance budget and independent reproduction |
| System electricity | ≥10% lower | Equal delivered service; measured COP, heat leak and auxiliaries |

A candidate fails if a hard gate fails. Do not collapse these measures into a compensatory scalar score.

## 10. Release gates

Schema and adversarial tests pass; source rows preserve evidence class and missing data; Jc, Je and Jet remain distinct; simulations, estimates, literature and physical measurements cannot be silently mixed; Rust tests pass on the exact PR head before merge. No software fixture qualifies a physical result.


## 11. Mechanism-specific and process-transfer hypotheses

Treat the following as separate causal links rather than one "graphene doping" treatment:

- **Graphene chemical fate:** starting GO/graphene label does not prove intact graphene survives reaction. Characterize final carbon/oxygen species, substitution, residues and spatial distribution using appropriate complementary methods; require matched precursor-only, graphite/carbon, GO and oxygen controls.
- **Reaction kinetics:** Cu coating/activation may shift Mg transport and phase-formation kinetics, but the best (J_c) is process- and geometry-dependent. A result without field, temperature, current-density denominator and test criterion is not rankable.
- **Density/connectivity:** quantify porosity, unreacted B, MgO/secondary phases and effective MgB2 fraction. Do not assume MgB2 grain boundaries have the severe weak-link behaviour characteristic of some cuprate systems; test the actual connectivity bottleneck.
- **Sheath/barrier as co-designed variables:** Mg vapour/liquid/solid-state transport, time-temperature exposure and deformation/winding strain can damage barriers or create reaction layers. Geometry, sheath and barrier must be matched before attributing a result to graphene.
- **Rhombohedral graphene device yield:** the Dec 14 2026 stacking study (DOI 10.1038/s43246-026-01456-8) reports ABC coverage varying with exfoliation/transfer and evolving over months. Treat mapped ABC coverage, domain distribution, active-area uniformity and device age as device-level covariates, not as a claimed superconductivity improvement.

A proposed mechanism is qualified only by discriminating controls or interventions and held-out validation. A complete characterization record is necessary but does not by itself prove causation.


## 12. Source-locked reference reproduction plan

See [19-Filament IMD MgB2 Reference Reproduction Plan v0.1](IMD_19FILAMENT_REPRODUCTION_PLAN_V0_1.md). The source-reported 1 µV cm−1 criterion, 70 mm current samples, 640 °C / 30 min critical-current optimum, 655 °C / 30 min (T_{c,on}) condition, strain/stress limits and 85% / 62% coil-transfer figures are separate endpoints. Missing field orientation and voltage-tap details stay unknown until sourced.

## 13. Graphene/Cu reaction-front design

See [Graphene/Cu Reaction-Front Study Design v0.1](GRAPHENE_CU_REACTION_FRONT_DESIGN_V0_1.md). Cu activation and graphene chemical fate are deliberately separated into staged experiments; a combined mechanism claim requires independent controls, post-reaction characterization and held-out batch prediction.
