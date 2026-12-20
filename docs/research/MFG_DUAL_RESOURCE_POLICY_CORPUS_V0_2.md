# Dual-resource multi-operation manufacturing policy corpus v0.2

**Owner:** Symtropy issue [#8322](https://github.com/Luminous-Dynamics/symtropy/issues/8322)  
**Parent:** [#7189 MFG-POLICY-HARDNESS-001](https://github.com/Luminous-Dynamics/symtropy/issues/7189)  
**Evidence class:** deterministic synthetic corpus  
**Claim ceiling:** generator and structural validation only; no physical workforce, machine, quality or production claim.

## Why this is a necessary paradigm shift

The v0.1 reference models machine-like capacities and one-operation jobs. It is useful for non-anticipativity and a small exact policy reference, but it cannot represent a real assembly/test environment where an operation may need a qualified person, a workstation or both concurrently.

A paper posted December 14, 2026 by Persson, Andreasson and Roselli, *Optimal and Suboptimal Scheduling of the Dual Resource Job Shop Problem with Multi-Skilled Workforce* (arXiv:2612.22585; MISTA 2027), formalizes machine-only, worker-only and joint machine-worker operations, worker qualifications, machine changeovers, worker setup and cleaning. Its experiment compares MILP, SMT, CP-SAT, seeded GA and greedy dispatch on 100 synthetic and 21 real production instances. It reports that the ranking depends on due-date structure: CP-SAT was strongest among the exact methods overall, while the GA did better in the end-of-day due-date regime. Its production sample had 7–68 jobs, 12–25 machines and 16–17 workers; the paper reports one-hour, single-thread comparisons. We do not assume its private ERP data is redistributable.

The implementation direction is supported by a second current thread: SLR2 combines a learned keep/release decision with reduced CP-SAT repair and reports lower repair burden and runtime than full-window reoptimization on its tested held-out suite. Our dynamic track must compare selective repair, not only static dispatch and full optimization. The reported results are author-reported and not independent replication.

## Corpus design

The manifest in `fixtures/manufacturing/mfg_dual_resource_policy_manifest_v0_2.json` freezes:
- six scenario families;
- 20 seeds per family (120 cases);
- three development families and three entire held-out families;
- a fixed master seed and generator version;
- balanced due-date regimes within each family: ten end-of-horizon due-date cases and ten distributed-due-date cases.

Families:
1. `machine_bottleneck` — machine capacity and uncertain repair.
2. `skill_bottleneck` — scarce cross-trained worker and shift windows.
3. `joint_bottleneck` — correlated machine and qualified-worker disruption.
4. `setup_cleaning_dominant` — sequence-dependent machine setup and worker pool cleaning.
5. `qualification_transition` — initially Unknown qualification and late admitted correction.
6. `inspection_rework_contention` — inspection capacity, hidden terminal quality and rework pressure.

The generator materializes the full 120-case corpus. Each case has three jobs, three machines, three workers, nine operations, four decision epochs and four scenario leaves. This is a controlled challenge corpus, not an industrial data sample.

## Model features

- Operations are a precedence DAG; the third job contains a multi-predecessor join.
- Every job has three operations and an explicit lot and product revision.
- Operation types distinguish `MACHINE_ONLY`, `WORKER_ONLY` and `MACHINE_AND_WORKER`.
- Feasible modes bind the appropriate machine and/or worker. Required capabilities and skills are checked against resource profiles.
- A machine and worker assigned jointly are intended to be occupied concurrently by the future schedule simulator.
- Machine setup is represented by a from/to setup-family matrix.
- Worker setup and cleaning are represented by from/to pool transition matrices.
- An in-process operation and initial machine reservation preserve committed work.
- A measurement action consumes both an inspection machine and a qualified worker.
- Scenario event receipts preserve effective epoch and observed epoch. The qualification correction is effective at epoch 0 but is not observed until epoch 2; it must not alter earlier decision histories.
- Hidden quality outcomes are evaluator-only fields separated from visible event receipts.

This PR implements the corpus generator and structural checks, not a scheduler or a policy optimizer. In particular, the current generator does not yet calculate a feasible schedule, prove resource non-overlap, execute an inspection, or establish that the synthetic event probabilities match a real plant.

## Baselines and the SOTA comparison plan

Separate offline/static and online/dynamic tracks.

**Static dual-resource track:** CP-SAT; MILP and SMT where available/licensed; seeded GA; greedy EDD, SPT/LPT and least-slack; exact enumeration only for tiny correctness cases. Match instance, due-date regime, objective, solver version, compute budget and hardware. Do not compare our short online budget directly with a paper's one-hour offline benchmark.

**Dynamic recourse track:** frozen incumbent; dispatching rules; event-triggered and fixed-interval rolling horizon; full CP-SAT reoptimization; SLR2-style selective repair; non-anticipative contingent policy; expected-cost and CVaR/ambiguity-set policies. Clairvoyant wait-and-see remains an evaluator-only upper bound.

Retain the full metric vector:
- makespan, tardiness and due-date service;
- time to first independently accepted output and time to accepted-output recovery target;
- machine and worker utilization, idle time, skill scarcity and overtime;
- setup/cleaning, machine/worker reassignment and repair scope;
- accepted, rejected, unresolved, reworked and unserved output;
- qualification, precedence, capacity, simultaneous resource and chronology violations;
- p50/p95/CVaR loss, worst-family regret, compute, memory and decision latency.

Hard gates must never be hidden by a weighted average. A result with an invalid skill assignment, capacity overlap, broken genealogy or false product acceptance is not a superior policy.

## Reproducibility

The Rust generator uses a pinned master seed and deterministic integer mixing; no ambient clock, network, external data or uncontrolled RNG is used. It serializes the canonical corpus and emits its SHA-256 digest in `--check` mode. CI validates both the manifest and generated-corpus schemas and exercises structural adversarial tests.

Structural validation includes: unique job/operation/mode/event identifiers; job-to-operation membership; acyclic within-job precedence and a multi-predecessor join; resource-bundle type correctness; machine capability and worker skill admission; complete machine setup and worker transition matrices; an in-process reservation bound to its operation; inspection station/operator/skill eligibility; temporal windows bound to direct precedence edges with non-inverted bounds; event receipt chronology and correction references; and scenario probability normalization.

The v0.1 12-case corpus stays frozen. The current generator is a v0.2 corpus smoke/reference generator; optimizer superiority remains untested. The 120 generated cases are a prerequisite for, not a substitute for, the later schedule simulator, exact tiny oracle, baseline tournament and paired statistical evaluation.

## External research

- Persson, Andreasson & Roselli (2026), *Optimal and Suboptimal Scheduling of the Dual Resource Job Shop Problem with Multi-Skilled Workforce*, arXiv:2612.22585; MISTA 2027. https://arxiv.org/abs/2612.22585
- Lin & Yang (2026), *An incumbent-aware selective-repair framework for dynamic flexible job shop scheduling*, Computers & Industrial Engineering 221, 112299. https://doi.org/10.1016/j.cie.2026.112299
- NIST, *Super Intelligence for Manufacturing*: TIDAL architecture, human-machine teaming, contextualized data, integration test bench and digital-twin VVUQ. https://www.nist.gov/programs-projects/super-intelligence-si-manufacturing

These papers motivate the corpus and comparison protocol; their reported results are not results of this project.
