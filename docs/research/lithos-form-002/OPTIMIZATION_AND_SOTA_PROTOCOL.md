# LITHOS — Multi-Fidelity Optimization and State-of-Practice Protocol

**Programme:** OPT-001  
**Version:** 0.1.0  
**Status:** proposed benchmark protocol, not a performance result

## 1. Why this work package matters

The literature has moved beyond simple evolutionary optimization. Sequential and surrogate-assisted multi-objective design methods are now strong comparators. LITHOS must not claim that its grammar is better merely because it generates more alternatives or uses a different optimizer.

Two useful published comparators:

- Talami, Wright and Howard (2025), *Evaluating the effectiveness, reliability and efficiency of a multi-objective sequential optimization approach for building performance design*, Energy and Buildings 329, 115242. Their two-stage sequential process matched the full-factorial Pareto-optimal solutions across their four tested scales/formulations, using 100,700 function evaluations and reducing evaluations by 91.2%; under the same evaluation budget NSGA-II found 73.5% of global optima in their case study. These are study-specific results, not universal guarantees. https://doi.org/10.1016/j.enbuild.2024.115242
- Talami, Costa and Stouffs (2026), *A fast, interpretable and uncertainty-informed design-support framework for multi-objective building performance optimization*, Energy and Buildings 118417, available online 20 October 2026. Its reported surrogate-assisted search used 93.8% fewer simulations than exhaustive runs and included uncertainty-informed and interpretable design pathways. This is a current direct comparator, not proof that the same gains transfer to LITHOS. https://doi.org/10.1016/j.enbuild.2026.118417

A 2025 systematic review of 153 performance-driven generative-design studies also identifies fragmented metrics, limited cross-case/field validation and reproducibility weaknesses. https://doi.org/10.3390/buildings15244556

## 2. Research proposition

LITHOS should combine architectural grammar with **stage-adaptive, multi-fidelity, uncertainty-aware search**.

The grammar narrows the search space to semantically valid architectural transformations. Specialist solvers evaluate physical and operational performance. Optimization proposes which candidate to evaluate next. The evidence layer records whether the result is a verified solver output, a surrogate estimate, a measured prototype result or unknown.

No surrogate estimate can satisfy a hard safety, structural or code requirement. Finalists must be re-evaluated by the applicable high-fidelity method and professional reviewer.

## 2A. 2026 three-tier comparator: MOBO-Envelope

Emekci, Abbas and Emekci (Building and Environment 306, article 115340; online 1 December 2026) describe **MOBO-Envelope**, a physics-informed three-tier workflow:
- Path A: NSGA-III accelerated by an ARD Matérn-5/2 Gaussian-process surrogate.
- Path B: standards-grade Python analyses, including structural, thermal, daylight and solar calculations.
- Path C: cross-checking the complete Pareto front with external EnergyPlus 26.1 and Radiance 6.0 simulator binaries.

Across three climate cases, the paper reports 5-fold cross-validated R² from 0.93 to 0.996 and five search seeds, with a bootstrap 95% hypervolume interval no wider than 7% of the mean. Proxy-to-Path-C rank correlations differed by objective: structural at or above 0.999, thermal 0.62–0.73 (up to 0.84 with realistic auto-sizing), and daylight 0.76–0.87. Its early daylight proxy tracked ASE over-exposure better than sDA; the reported correlation with sDA was only 0.38–0.52. Its ablation reported a 29–33% hypervolume advantage over vanilla NSGA-II/III at the matched analytical-space evaluation budget. The study also cross-checked 789 Pareto candidates at Path C.

These results are specific to the paper's test models, climates, objective definitions and toolchain. They are not universal SOTA limits and not LITHOS results. The most important takeaway is methodological: **an accelerated search must be paired with objective-specific fidelity checks, calibrated proxy rankings and external verification of the final design front**. A surrogate that predicts over-exposure is not necessarily a reliable daylight-availability proxy.

Reference: https://doi.org/10.1016/j.buildenv.2026.115340  
Open record: https://uel-repository.worktribe.com/output/690324

### LITHOS implementation consequence

Use a three-tier comparison inside the existing F0–F5 ladder:

| Search tier | LITHOS role | Promotion rule |
|---|---|---|
| A — fast search | Grammar-constrained parameter exploration, reduced-order models and surrogate estimates | Estimates are explicitly marked as estimates; never satisfy a high-consequence hard gate alone |
| B — standards-grade analysis | Specialist solvers with frozen candidate, weather, schedules, material inputs and settings | Every claim records scope, tool/build, calibration, inputs, uncertainty and diagnostics |
| C — independent reference verification | External reference solver or second implementation on all finalists shown as Pareto candidates | 100% of presented Pareto finalists receive the declared high-fidelity checks; discrepancies remain visible |

For each objective, publish proxy-to-reference rank correlation and calibration separately. Proposed promotion policy: target Spearman ≥0.90 on the held-out finalist set for a proxy used to rank/promote candidates; below 0.80, do not use that proxy to order final candidates without an independent check. These are LITHOS research thresholds, not values reported by MOBO-Envelope.

At least five independent search seeds should be used for stochastic optimizers. Publish hypervolume distributions and a bootstrap 95% interval, rather than a single best-seed result. The full front, not only the top weighted-score candidate, must be checked at the declared high-fidelity tier.

## 2B. Decision-focused value of information

The acquisition problem should be widened from “which design to evaluate?” to “which candidate, claim and fidelity should be evaluated next?” This lets the optimizer choose a standalone hard-constraint analysis when it is cheaper than a full objective simulation, and avoids spending a high-fidelity budget on a metric that cannot change the decision.

Two relevant 2026 research directions:
- Matsumoto, Ishikura and Karasuyama formulate constrained multi-fidelity multi-objective BO around information gain about the highest-fidelity feasible Pareto frontier, jointly selecting design point and fidelity: https://arxiv.org/abs/2610.10174
- Ungredda et al. propose decoupled constrained Knowledge Gradient for cases where objectives and individual constraints have heterogeneous costs and can be evaluated separately: https://arxiv.org/abs/2612.21232

LITHOS should compare these with random/space-filling, constrained EHVI, standard and decoupled Knowledge Gradient, knowledge-guided evolutionary multi-objective methods and exact enumeration. The decision policy must preserve hard constraints, cost accounting, and morphological diversity. It must not rely on one opaque weighted scalar combining safety, aesthetic preferences and economic objectives.

See [DECISION-001 — Value-of-Information Architectural Search](DECISION-001_VALUE_OF_INFORMATION.md) for the query schema, acquisition stages, benchmarks, proposed targets and human/cultural boundaries.

## 3. Benchmark arms

Compare at least:

1. Exhaustive enumeration on small, exactly enumerable reference problems.
2. Latin hypercube or space-filling sampling.
3. NSGA-II (and NSGA-III where objective dimensionality warrants).
4. Sequential multi-objective optimization.
5. Surrogate-assisted Bayesian / active-learning optimization.
6. LITHOS grammar-constrained, multi-fidelity search.

Use the same input space, objective definitions, simulation engines, constraint definitions and high-fidelity evaluation budget. Record the compute/hardware environment, wall-clock time, energy use where measurable, solver calls, failed runs and human review effort.

## 4. Fidelity ladder

| Level | Evaluation | Role | Can qualify hard constraint? |
|---|---|---|---|
| F0 | Type, rule, units, provenance and programme checks | Reject malformed or semantically invalid candidates | Only formal data requirements in declared scope |
| F1 | Geometric predicates, topology, adjacency, route graph, coarse quantities | Cheap geometric/programme screening | Only the precise checks independently validated at this level |
| F2 | Reduced-order or simplified environmental/structural estimates | Explore broad candidate space | No, not as sole evidence for high-consequence claims |
| F3 | Full specialist simulations (e.g. annual daylight, energy, airflow, structural) | Compare shortlisted candidates | Supports scoped model-based claims, not physical measurement |
| F4 | Physical fragment, material tests, mock-up or measured prototype | Falsify critical material/detail assumptions | Supports only the tested specimen and conditions |
| F5 | As-built commissioning and post-occupancy data | Validate actual asset operation | Supports measured operational claims over the observed period |

Fidelity transitions are explicit. Do not label a F2 estimate as F3 evidence. Failed solver runs remain in the dataset and are not silently replaced.

## 5. Metrics

### Search quality
- Pareto recall on exact enumerable cases.
- Hypervolume with declared normalization/reference point.
- Inverted generational distance (IGD+) and epsilon indicator.
- Feasible-solution discovery rate.
- Number of distinct non-dominated morphology/tectonic clusters.
- Stability of Pareto set under input perturbation.

### Efficiency
- High-fidelity simulation count.
- Total solver calls by fidelity.
- Wall-clock and CPU/GPU time.
- Surrogate training and inference overhead.
- Energy/compute cost where measurable.
- Human modelling, specialist review and correction hours.

### Surrogate trustworthiness
- Error distribution, not only mean error.
- Prediction error in near-Pareto regions.
- Constraint classification accuracy near feasibility boundaries.
- Calibration of prediction intervals and empirical coverage.
- Generalization to withheld site/climate/programme families.
- High-fidelity verification error for every finalist.
- False acceptance of a known hard-constraint violation: target zero.

### Interpretability
- Traceable grammar rule path for every candidate.
- Human-readable explanation of why a candidate was selected for the next evaluation.
- Cluster descriptions based on actual morphology/tectonics, not labels alone.
- Counterfactual trade-offs: which input or requirement changes the ranking?
- Rank reversals across stakeholder weight sets.

## 6. Proposed challenge targets

The following are research ambitions, not established results:

### Exact small/medium reference problems
- At least 99% epsilon-Pareto recall relative to exhaustive reference enumeration.
- At least 95% fewer high-fidelity evaluations than exhaustive search on selected exact fixtures, reported as a separate efficiency metric—not a replacement for Pareto quality or high-fidelity verification.
- Zero false acceptance of fixture-defined hard-constraint violations.
- Empirical 90% prediction intervals achieve a declared, measured coverage range on held-out samples; publish calibration curves.
- Proxy-to-reference Spearman ≥0.90 on held-out promoted finalists as a proposed ranking threshold; below 0.80, the proxy cannot rank final candidates alone.
- Use at least five seeds for stochastic searches and publish bootstrap 95% hypervolume intervals.
- Reproduce results on a second independent machine/toolchain using frozen inputs.

### Realistic Great Archive study
- Aim to reduce high-fidelity simulation evaluations by at least 90% relative to a fair exhaustive/space-filling baseline where that baseline can be computed.
- Pursue >95% reductions only if Pareto recall, uncertainty calibration, subgroup performance and independent finalist verification are preserved.
- Retain at least three viable, morphologically distinct Pareto families where the design space supports them.
- Report training/inference overhead and total workflow time; do not count only solver calls.
- No surrogate-only hard-gate pass.

The 95% reduction challenge is deliberately beyond the reported 93.8% comparator, but it is not a guaranteed target and must not be achieved by weakening constraints, shrinking the search space after seeing results, or excluding difficult cases.

## 7. Data-splitting and anti-leakage protocol

Do not randomly split near-identical parametric variations across training and test sets and then claim cross-case generalization. Hold out one or more meaningful groups:

- whole geometry families;
- one climate region or weather file family;
- one programme/occupancy variant;
- one tectonic family;
- one material stock scenario.

Publish all seed values, search bounds, solver settings, feature transformations, training data, excluded points and model versions. Keep a separate frozen test set that is not used for optimizer tuning.

## 8. Robust design under uncertainty

Use scenario sets for:
- present and future weather files;
- occupancy and opening-hour variation;
- material quantity/availability and lead time;
- price escalation and maintenance intervals;
- service interruptions;
- operational control schedules.

Report expected and tail performance, feasibility across scenarios and worst-case or robust envelopes. Never replace jurisdictional life-safety or structural review with a probability of compliance. Those are hard gates requiring competent review.

## 9. What would count as a LITHOS breakthrough?

A useful result would show that the grammar meaningfully reduces search complexity while preserving or increasing architectural diversity and evidence completeness. It should also explain why different families were explored and why candidates were promoted to more expensive evaluation.

A benchmark win on energy alone is insufficient. A strong result must include programme, access, comfort, lifecycle impacts, cost uncertainty, repairability and cultural/user review.

## 10. Decision rule

Do not select a single optimizer before the reference suite exists. Implement the benchmark harness first, compare established approaches, then select methods per problem class. The architecture grammar should remain independent of the optimizer so the research can replace the search algorithm without rewriting design semantics.
