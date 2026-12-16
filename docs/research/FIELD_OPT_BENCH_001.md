---
title: Field Equipment Constrained Optimization Benchmark
identifier: FIELD-OPT-BENCH-001
version: 0.1
status: benchmark-specification-external-execution-pending
parent_issue: https://github.com/Luminous-Dynamics/symtropy/issues/8081
child_issue: https://github.com/Luminous-Dynamics/symtropy/issues/8085
---

# FIELD-OPT-BENCH-001 — Matched constrained-optimization benchmark for field-system design

## Objective

Define a fair, reproducible constrained-optimization benchmark for field-equipment design choices and resource/service configurations. Challenge established methods on actual engineering benchmark problems while preserving field-specific constraints, without creating another generic optimizer or experiment-selection system.

The question is:

> Under the same problem definition, information, initial design, evaluation budget, compute budget and stopping rule, does a candidate method produce better feasible and robust engineering trade-offs on applicable external and field-specific problems?

## Mandatory composition

| Existing owner | Consumed responsibility | This work does not duplicate |
|---|---|---|
| Symthaea SE-OPT #3686 | Generic optimization/UQ, OpenMDAO, Dakota, CasADi, Pyomo and result semantics | A second optimizer backend |
| Symthaea ORSE-14 #14429 | Safe active epistemology, EVSI/EIG, abstention and hard action constraints | A second experiment-selection engine |
| Symtropy ORSE-17 #8055 | ASB/FIRE-Bench/DeltaScience interoperability and full model+agent+harness evaluation | Another autonomous-science framework |
| Symtropy #8054 | Benchmark integrity, contamination and adaptive holdouts | A second benchmark-security system |
| Symtropy FIELD-CAPABILITY-001 #8081 | Functional units, field requirements, system boundaries and hard safety gates | A second field-system architecture |
| Symtropy GAUGE #8059 | Measurement-grounded physical-fidelity datasets and simulator comparisons | An optimizer benchmark or complete product qualification |

Mycelix remains the evidence/provenance owner where identity or custody is required. Do not create a duplicate optimizer result ledger.

## External benchmark tracks

### A. BOCoDe — engineering-centered Bayesian optimization

Maintain two separate snapshots:

1. **Paper snapshot:** Yu et al., BOCoDe, arXiv:2608.15073 (15 August 2026; listed as under review when checked). The paper describes 307 black-box optimization problems: 159 engineering, 80 hyperparameter-optimization and 68 synthetic, and evaluates 31 BO/evolutionary algorithms across constrained/unconstrained, single-/multiobjective and mixed-variable settings.
2. **Current registry snapshot:** BOCoDe documentation v1.0.2.dev2 displays 585 problems. This must not be substituted for the 307-problem paper snapshot. Pin the package version, repository commit, registry export, problem metadata and source revisions for every run.

Sources:
- Paper: https://arxiv.org/abs/2608.15073
- Code: https://github.com/rosenyu304/BOCoDe
- API: https://bocode.readthedocs.io/en/latest/api.html
- Registry table: https://bocode.readthedocs.io/en/latest/benchmark_table.html

BOCoDe's public API convention is objective maximization and inequality constraints (g(x) \leq 0). An adapter to minimization-oriented consumers must transform objective direction explicitly, preserve the original function/direction in the receipt, and must not reverse constraint feasibility.

Candidate relevant benchmark families may include truss sizing, gear train, car-side impact, robot-push, rover and water-resources problems. Review actual variables, units, physical assumptions, objective definitions, constraints, applicability and licenses before selecting any case. Do not cherry-pick favourable tasks.

### B. Autonomous Science Bench — closed-loop experiment selection

Use ASB 0.1 where the field design task can legitimately be represented as a budgeted closed-loop experiment campaign.

The current pilot describes six tasks across biology, chemistry and materials; the published pilot reports three trials per task and comparisons against random, Bayesian-optimization and lab-reference workflows. It scores both discovery and ranking of designs never measured and offers replay, digital-twin and future live-lab tiers.

ASB itself warns that three trials per task are insufficient to interpret small leaderboard gaps. Treat it as a useful pilot comparator and task-design source, not a statistically stable SOTA ranking.

Sources:
- Overview: https://asb.open-ssi.org/
- Run guide: https://asb.open-ssi.org/run
- Paper: https://arxiv.org/abs/2610.18449

ASB evaluates scientific-agent/workflow behaviour. It does not directly qualify a shelter, backpack, water purifier or power pack.

### C. GAUGE — simulator-to-physical fidelity

Use Symtropy #8059 and the GAUGE dataset only for physical-model fidelity tasks where its measured observables and model domains apply. Keep optimizer performance, physical model fidelity and complete field-product qualification as separate claims.

## Algorithm baselines

Select methods according to the actual problem class. Candidate baselines include:
- random valid sampling;
- Latin-hypercube and Sobol designs;
- exact enumeration on small discrete instances;
- MILP/CP-SAT when formulation assumptions fit;
- constrained expected improvement / noisy constrained EI;
- multiobjective BO such as qNEHVI or qNParEGO where assumptions fit;
- the evolutionary methods included in the pinned benchmark snapshot;
- SE-OPT backends where their variable, model and solver semantics match;
- ORSE-14 decision-focused selection, with EIG and random valid selection reported separately.

Do not force one optimizer onto all problems. Document applicability and exclusion reasons.

## Fairness protocol

Freeze for every run:
- benchmark snapshot, package/source commit and problem metadata digest;
- exact objective/constraint implementation, units and direction;
- variable types, bounds, units and fixed parameters;
- initial design and shared seed schedule;
- objective and constraint call budgets;
- wall-clock/compute budget, hardware and parallelism;
- batch size, stopping rules and failure policy;
- model/agent/tool/harness identity when applicable;
- holdout and contamination policy;
- every infeasible, failed, non-converged, timed-out, invalidated and skipped evaluation.

Keep four lanes separate:
1. paper-reproduction;
2. current-release;
3. field-specific prototype;
4. replay / digital-twin / live-lab evidence tier.

Never combine their scores into one leaderboard.

## Metrics

Report a vector, not only aggregate rank:
- feasibility probability across independent runs;
- evaluations and wall time to first feasible candidate;
- best feasible objective under matched budgets;
- constrained hypervolume and uncertainty for multiobjective problems;
- Pareto set coverage and diversity;
- constraint violation magnitude and frequency;
- predictive uncertainty calibration/coverage where applicable;
- duplicates and wasted evaluations;
- objective/constraint calls, compute cost and human intervention;
- performance by dimension, variable type and constraint difficulty;
- robust feasibility over a declared uncertainty set/profile;
- correct abstention when evidence or feasibility is insufficient.

Use paired problem/seed comparisons, uncertainty intervals and multiplicity-aware analysis. Preserve ASB's three-trial pilot limitation.

## Field-specific problem candidates

Only instantiate these after requirements and evidence boundaries are frozen:

1. **Shelter connector:** geometry, material and retention; objectives may include mass, insertion/removal force, repair burden and performance retention; hard structural and material constraints remain non-compensatory.
2. **Adaptive apparel panel:** material-layer construction, actuation threshold, opening geometry and placement; evaluate mass, response, water-vapour/evaporative outcomes and durability, with material/skin-contact constraints.
3. **Team loadout and sustainment:** discrete item choice and assignment, location-separated stock, time-dependent consumption/resupply, failure domains and person-carried limits; exact small cases plus MILP/CP-SAT/heuristic comparisons.
4. **Integrated field power:** battery, conversion, cable, panel and load selection; optimize usable delivered energy per complete-system burden under thermal/electrical and mission constraints.

Synthetic instances are for software/oracle testing only. They do not establish physical validity. Physical optimization campaigns must consume observations and receipts from the relevant child work packages.

## Initial work sequence

1. Pin BOCoDe paper and current registry snapshots separately; create digested metadata manifests.
2. Test objective-maximize and (g(x) \leq 0) conventions with positive and negative controls.
3. Build a problem applicability matrix with reasons for inclusion/exclusion.
4. Reproduce a small subset of published baselines before introducing a Luminous candidate.
5. Add exact/hand-calculated oracles on small instances.
6. Add paired-seed execution, budget and failure accounting.
7. Only then compare SE-OPT and ORSE methods and add field-specific problem instances.
8. Keep physical design-space campaigns blocked until controls, test methods, acceptance limits, uncertainty and authorization are approved.

## Acceptance

- [ ] Parent #8081 and composition owners linked.
- [ ] BOCoDe paper snapshot and current registry pinned separately and digested.
- [ ] Objective-maximization and (g(x) \leq 0) semantics tested with positive/negative controls.
- [ ] Problem applicability matrix reviewed.
- [ ] Random, DOE, constrained BO and exact/MILP baselines matched where applicable.
- [ ] Seeds, budgets, hardware, stopping and failure semantics frozen.
- [ ] Failed, infeasible, timed-out, invalid and skipped outcomes retained.
- [ ] ASB pilot trial-count limitations stated.
- [ ] No SOTA or field-superiority claim before actual benchmark execution and review.

## Claim ceiling

An adapter, metadata snapshot or synthetic benchmark does not establish an optimizer result. Running BOCoDe does not establish physical field-equipment performance. No SOTA superiority, product safety, manufacturability or deployment claim is made by this specification.
