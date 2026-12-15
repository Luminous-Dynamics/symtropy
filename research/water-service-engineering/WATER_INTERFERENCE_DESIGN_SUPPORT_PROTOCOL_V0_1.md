# Water interference design-support protocol v0.1

**Tracking issue:** [#8033 WATER-INTERFERENCE-DESIGN-SUPPORT-001](https://github.com/Luminous-Dynamics/symtropy/issues/8033)  
**Composes with:** [#4963 leak benchmark](https://github.com/Luminous-Dynamics/symtropy/issues/4963), [#5053 split guard](https://github.com/Luminous-Dynamics/symtropy/issues/5053), [#5075 matched-experiment contract](https://github.com/Luminous-Dynamics/symtropy/issues/5075), [#5951 verified intervention](https://github.com/Luminous-Dynamics/symtropy/issues/5951), [#5908 matched-service design](https://github.com/Luminous-Dynamics/symtropy/issues/5908), and [#5394 experiment design](https://github.com/Luminous-Dynamics/symtropy/issues/5394).

**Status:** documentation and synthetic contract proposal only. No trial is designed, powered, randomized, approved or launched by this protocol.

## 1. Problem

DMA boundaries do not imply independent clusters. A policy applied in one DMA can affect another through hydraulic connections, shared sources/pumps, pressure management, emergency interconnections, shared repair crews, contractors or dispatch capacity. Those channels are distinct and may change over time.

A narrative instruction to “assess spillover” is insufficient. The design must demonstrate that the proposed assignment and observed graph create same-period support for the estimands before outcomes are analyzed.

## 2. Exposure mapping

For channel `c`, target cluster `i` and calendar period `t`, define a prespecified assignment-exposure proxy:

`G[i,t,c] = sum_j(w[c,j->i,t] * Z[j,t]) / sum_j(w[c,j->i,t])`

where `Z[j,t]` is the assigned treatment / randomized rollout state for the primary intention-to-treat design, and `w` is an evidence-backed, pre-outcome edge weight. The mapping, direction, denominator rule and exposure cut points must be frozen before outcome access. Actual intervention receipt/adoption (`D[j,t]`) is a separate post-assignment variable. Do not substitute `D` for `Z` in the primary assignment-exposure mapping. A received-treatment exposure mapping requires a separately declared estimand and compliance/identification analysis; v0.1 does not implement it.

`G` is a **neighbor treatment-assignment saturation proxy**. It is not a measured hydraulic transfer, pressure/flow response, crew workload or causal effect. Mechanism measurements (e.g. pressure, flow, valve state, crew hours and crew capacity) remain separate and must be collected under their own metrology contracts.

Keep separate versioned graphs for at least:
- `hydraulic`: cross-boundary pipes, shared sources, reservoirs, pumps and verified valve states;
- `shared_crew`: shared maintenance crews, contractors, dispatch pools or operational capacity.

Other channels may be added where justified. Geographic proximity alone is not a hydraulic edge. Do not collapse channels into one opaque graph.

## 3. Time-varying graph and provenance

Every graph and edge must bind to:
- channel and graph identity/revision/digest;
- source and evidence references;
- edge direction and weight basis;
- valid-from / valid-through periods or an explicit all-period declaration;
- topology/operational state source;
- completeness disposition and external attestation.

A graph-completeness declaration is an external evidence claim. A structural checker can verify that the declaration and references are present; it cannot authenticate the author, prove the underlying GIS/valve/crew data complete, or infer missing edges.

For a partial, unknown, stale or unattested graph, complete exposure is **unknown**, not zero. A verified-complete graph with no cross-cluster edges makes the spillover estimand not applicable for that channel; it does not prove a zero spillover effect.

## 4. Design-support checks

Evaluate every calendar period separately. Never pool periods to manufacture common support.

For each channel and period, count unique DMA IDs in each prespecified (own treatment, neighbor exposure bin) cell. Repeated DMA-period rows, windows or sensor readings do not create additional independent clusters.

At minimum, report:

1. **Controlled direct-effect support:** treated and untreated clusters at the same neighbor-exposure bin in the same period.
2. **Spillover/indirect-effect support:** untreated clusters represented in at least two neighbor-exposure bins in the same period.
3. Empty/unsupported cells, unique-cluster counts, graph completeness, active-edge coverage and the exact time-valid exposure mapping.
4. Whether support holds under every pre-registered plausible graph/weight/cut-point scenario.

A minimum unique-cluster count is a structural screen only. It is not a power threshold, effective sample size, positivity proof under all possible graphs, or statistical identification theorem. Cluster count, number of periods, randomization, intracluster correlation, time trends, outcome dispersion, missingness and graph error require a separate design-specific analysis.

## 5. Estimands and design choice

Prespecify distinct targets:
- controlled direct effect at fixed neighbor exposure;
- spillover/indirect effect among clusters with fixed own-treatment status;
- direct-by-exposure interaction where scientifically justified;
- overall policy effect under the actual rollout allocation.

The overall policy effect need not equal a simple sum of direct and spillover effects when there is interaction, nonlinearity or heterogeneous exposure.

For a nested two-stage randomized-saturation design, within-DMA exposure (treatment saturation among units/assets inside a DMA) and between-DMA exposure (treatment saturation in connected neighboring DMAs) are distinct mappings and distinct estimands. The v0.1 adapter only audits DMA-level between-DMA exposure; it must return `unsupported/not_assessable` for a design whose target estimands require nested within-DMA exposure until a separately specified mapping and oracle exist. The 2026 randomized-saturation literature explicitly distinguishes within-cluster from between-cluster spillovers (Lu, Shi & Ding, 2026, DOI 10.1016/j.socnet.2026.04.015).

Do not default to a stepped-wedge design. Compare feasible options using the actual number of clusters, time periods, network structure, treatment persistence, operational constraints, standard of care and urgency:
- parallel cluster-randomized design;
- stepped-wedge cluster-randomized design;
- two-stage randomized saturation design;
- randomized encouragement / rollout timing;
- where randomization is infeasible, a separately specified controlled interrupted time-series or other quasi-experimental design, with its own identification assumptions.

This protocol does not implement allocation, estimators, power calculations or design selection. The candidate design matrix remains a planning aid pending partner-specific simulation and independent review.

## 6. Safety and operational protections

Usual care remains in every arm. Urgent leak repairs, contamination response, fire-flow protection and statutory actions must never be delayed for research allocation. No trial arm may reduce a declared hard service floor. This protocol emits no work order, crew dispatch, valve command, SCADA write or trial authorization.

Post-assignment hydraulic states and crew workload can be mediators. They must not be inserted into the primary intention-to-treat adjustment set without a prespecified causal rationale; doing so can block part of the treatment pathway or introduce bias.

## 7. Robustness over graph uncertainty

Pre-register a finite set of plausible graph scenarios, including alternative edge boundaries, weights, dynamic edge validity and exposure cut points. Do not assign scenario probabilities unless defensible source-based probabilities exist and a separate probabilistic model is specified.

A robustness claim is universal over the **declared** scenario set only:
- every complete scenario supports an estimand -> `robust_over_registered_scenarios`;
- any complete scenario lacks support -> `not_robust_over_registered_scenarios`;
- any required scenario is incomplete/unknown/stale -> `not_assessable`;
- every complete scenario has no edges for a channel -> spillover `not_applicable` for that channel.

Descriptive scenario counts/fractions are not probabilities and cannot override a worst-case failure.

## 8. Synthetic counterexample

An eight-DMA ring uses alternating treatment assignment. Under the stipulated teaching outcome `Y = 100 - 10*Z - 4*G`, the controlled direct effect is `-10`, while the naive treated-minus-control contrast is `-6` because untreated clusters have spillover exposure. The allocation has no same-period common-exposure support to separate the two components.

This is a deterministic design counterexample, not a real-utility outcome, a causal effect estimate or a trial recommendation.

## 9. Frozen challenge cases

The accompanying machine-readable register lists 15 minimum cases: balanced ring support; treatment/exposure aliasing; cross-period pooling trap; repeated-row cluster inflation; time-varying hydraulic edge; separate shared-crew graph; incomplete graph; complete no-edge graph; graph-weight sensitivity; robust support under all registered scenarios; duplicate/contradictory edge evidence; preservation of standard-of-care/urgent repairs; rejection of received-treatment substitution for assignment; explicit unsupported disposition for nested two-stage saturation; and rejection of post-assignment crew hours as an assignment-exposure weight.

Acceptance requires exact known-answer replay, zero unknown-to-zero coercions, zero duplicate-cluster inflation, zero cross-period support pooling and explicit false values for causal-effect estimation, randomization creation, power calculation and launch authorization.

## 10. Ownership and claim ceiling

Symtropy remains the canonical owner of the water benchmark, dataset split, matched-input contract, active observability and verified intervention. This document proposes only a downstream design-support qualification adapter. It creates no second graph registry, hydraulic solver, randomization engine, causal estimator, power calculator or operational authority.

A passing synthetic design-support audit proves only that the software applied the declared structural checks to the supplied graph/assignment fixtures. It does not prove graph completeness, causal identification, power, safety, utility approval, ethics approval, field efficacy or improved water service.
