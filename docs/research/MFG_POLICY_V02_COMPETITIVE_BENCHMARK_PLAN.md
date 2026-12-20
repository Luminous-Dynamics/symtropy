# MFG-POLICY v0.2 — competitive benchmark and target programme

**State:** proposed targets and protocol; not measured achievements.  
**Benchmark:** MFG-POLICY-V02-CHALLENGE-001.  
**Implementation:** [dispatch baseline ranker](https://github.com/Luminous-Dynamics/symtropy/tree/research/mfg-policy-v02-dispatch-baselines), [action admission PR #7331](https://github.com/Luminous-Dynamics/symtropy/pull/7331), [state replay PR #7328](https://github.com/Luminous-Dynamics/symtropy/pull/7328), [hardness issue #7189](https://github.com/Luminous-Dynamics/symtropy/issues/7189).

## Strategic position

Do not try to beat every commercial APS/solver at its strongest static scheduling task. Build the assurance and decision-intelligence layer that can improve or safely constrain existing APS/MES planners under dynamic, partially observed manufacturing conditions.

The differentiation hypothesis is the composition of:
1. **Optimizer-neutral admission:** precedence × capability/compliance × availability × qualification evidence × current commitment.
2. **Event-sourced state:** reconstruct decision state from visible event prefixes; snapshot only before the epoch's actions.
3. **Low-disturbance repair:** preserve valuable incumbent commitments and optimize only the changeable neighborhood.
4. **Value-of-information:** pay for observations/inspection only where they can alter a downstream action, disposition, or risk.
5. **Independent replay:** the policy cannot certify its own output or supply its own trusted terminal state.
6. **Human and twin assurance:** every recommendation is attributable, bounded, inspectable, and capable of abstaining.

This should wrap existing APS/MES execution rather than claim to replace it until compatible static and dynamic comparisons justify a narrower replacement claim.

## Four benchmark tracks — report separately

### A. Static flexible job shop

Use the public [FJSPLib](https://scheduleopt.github.io/benchmarks/fjsplib) instances and preserve its objective definitions, reference instances, upper/lower bounds, and 10-minute solver budget. The current FJSPLib catalogue lists 138 FJSP, 264 machine-independent FJSP, and 50 flexible-assembly instances. Reference engines include CP Optimizer, CP-SAT, CPLEX, and OptalCP. Report optimality proofs and bound gaps; do not substitute Symtropy's 120 synthetic dynamic cases for this track.

Target: reproduce published/static solver quality within the same objective, version, hardware, and time-budget protocol. First goal is clean, auditable comparability—not a declared win.

### B. Dynamic schedule quality and stability

Use [DynaSchedBench (ICML 2026)](https://proceedings.mlr.press/v306/cao26z.html) as the primary external dynamic flexible-job-shop benchmark rather than building a second simulator. It already provides calibrated instance/event generation, simulator rollouts, legal-action interfaces, trajectories, evaluation, visualization, and baseline/agent families. Pin the exact upstream repository commit and benchmark configuration for each run. The Symtropy bridge should sanitize policy input and verify action membership without modifying DynaSchedBench itself.

See the [upstream repository](https://github.com/dsbx7/DynaSchedBench) and official [concepts](https://dsbx.readthedocs.io/concepts.html), [agents](https://dsbx.readthedocs.io/agents.html), and [workflow](https://dsbx.readthedocs.io/workflows.html) documentation. DynaSchedBench's built-in PDR family supports operation rules SPT/LPT/MWKR/LWKR/MOPNR/LOPNR/FIFO/LIFO and machine rules LIT/LWL/SPT, alongside evolutionary/metaheuristic and LLM agents. Reproduce the native operation-rule × machine-rule grid first, then compare stronger agent families under identical event traces, budgets and observability profiles.

Preserve DynaSchedBench's event-generator calibration (including SESC/SSI configuration), generated instance digest, event stream, agent version, observability profile, seed and raw trajectory. The observability paradox is a hypothesis to measure, not a reason to withhold useful data by default. Test profile effects across heuristic, metaheuristic and LLM policy families; independently measure whether SSI's stress ranking is stable across policy classes.

The benchmark's trajectory metrics allow schedule outcomes to be separated from plan disturbance: makespan, flow time, tardiness/weighted tardiness, throughput, utilization, changed-operation ratio, start-time shifts, reschedule steps/frequency, and schedule-edit intensity. Retain raw trajectories and recompute metrics from them.

Add a **cross-variant generalization suite** using the 2026 [Job Shop Scheduling Benchmark: Environments and Instances for Learning and Non-Learning Methods](https://link.springer.com/article/10.1007/s10472-026-10007-3) and its [open-source artifacts](https://github.com/ai-for-decision-making-tue/Job_Shop_Scheduling_Benchmark_Environments_and_Instances). This platform includes JSP, FSP, FJSP and assembly job-shop families, as well as sequence-dependent setup times and online-arrival variants, with heuristic, metaheuristic, exact and DRL methods. Use it to test generalization beyond DynaSchedBench's calibrated DFJSP setting—especially SDST, online arrivals, assembly constraints, and routing flexibility. Keep it as a distinct suite with each task's original objective and constraints; do not pool raw scores across benchmark families.

Matched dynamic tournament:
- Native PDR rule × machine-rule grid from DynaSchedBench.
- Fixed-interval rolling horizon and event-triggered rolling horizon.
- Full re-optimization with an identical compute/time budget.
- Incumbent-aware selective repair (SLR2-style immutable/kept/released partition plus reduced-neighborhood CP-SAT).
- Multi-objective dual hyper-heuristic repair.
- Bi-level RL adaptive rescheduling trigger/search bundle.
- Nominal expected-cost and CVaR / finite ambiguity-set policies.
- Exact exhaustive/DP oracle on a separate tiny-instance subset.
- A clairvoyant wait-and-see policy only as an information upper bound, never as a deployable method.

Relevant recent comparator papers: [SLR2 selective repair, Nov 2026](https://doi.org/10.1016/j.cie.2026.112299); [multi-objective dual hyper-heuristic, Nov 2026](https://doi.org/10.1016/j.cor.2026.107622); [bi-level RL-driven adaptive GA, Nov 2026](https://doi.org/10.1016/j.swevo.2026.102576). Their results are paper-specific and author-reported; reproduce their protocols before comparing their published numbers to Symtropy.

### C. Evidence, feasibility and replay assurance

Separate qualification of:
- Hard feasibility (precedence, resource, capacity, setup, commitment, inspection).
- False-admission rate and false-hold rate.
- Unknown, stale, conflicting, late and revoked evidence handling.
- Event-time versus observation-time correctness.
- Snapshot lineage and deterministic replay.
- Product acceptance and terminal disposition from evaluator-only labels.

A policy's claimed feasibility is never evidence. Every selected proposal goes through the independent verifier; every execution trace goes through the separate replayer. Keep malformed inputs, abstentions and failures in the denominator.

### D. Industrial integration, digital twin and human teaming

Align the interoperability and measurement work with [NIST's Super Intelligence for Manufacturing programme](https://www.nist.gov/programs-projects/super-intelligence-si-manufacturing): it describes a TIDAL architecture layered across ISA-95, a shared operation test bench spanning discrete/additive/continuous processes, and benchmark dimensions including accuracy, latency, cost, and grounding, with digital-twin VVUQ and human-machine teaming as explicit research threads.

Measure protocol coverage and evidence grounding against real or simulator adapters (OPC UA, UNS/MQTT, I3X, ISA-95 semantic context) in shadow mode. This programme is an external alignment target, not a NIST endorsement, leaderboard, or conformance assessment.

## Proposed quantitative gates (aspirational)

| Dimension | Target gate | Qualification evidence |
|---|---:|---|
| False action admission | 0 false **ADMISSIBLE** across at least 10,000 hard-negative cases | Independent verifier, frozen negative corpus, per-class breakdown |
| False hold on valid actions | ≤1% on at least 1,000 valid positive cases | Ground-truth valid-action oracle and confidence interval |
| Replay correctness | 100% exact state match on all tiny enumerated traces | Separate state oracle; exact event and transition lineage |
| Tiny-instance optimality | 100% objective match to exhaustive/DP oracle | Independently implemented non-anticipative dynamic oracle |
| Dispatch latency | p95 ≤10 ms for deterministic rules on a declared 100-operation / 20-resource test frame | Fixed hardware, warm/cold runs, raw latency samples |
| Repair latency | p95 ≤1 s for the declared rolling/selective-repair subproblem; report timeout tails | Same compute budget and neighbourhood for all methods |
| Schedule value | ≥5% paired improvement over the strongest tuned deployable baseline on the preregistered primary dynamic loss | 95% paired CI excludes zero; report all families and regressions |
| Tail risk | ≥10% lower CVaR95 with expected-cost premium ≤1%, or a preregistered equivalent trade-off | Common random seeds and scenario-weight checks |
| Stability | ≥15% lower changed-operation ratio than full re-optimization with makespan/tardiness degradation ≤1% | Same disturbance, incumbent, and objective; also report changed-machine ratio |
| Event response | p95 event-to-verified-proposal ≤250 ms in software-in-the-loop | Timestamped end-to-end trace, excluding physical plant-specific actuator delay |

These are go/no-go research targets, not claims about current code. Where a threshold is inappropriate to the instance scale, preregister a justified alternative before opening the held-out set.

## Statistical design

- Treat DynaSchedBench as the primary dynamic scheduling and policy-performance suite. Pin its repository commit, input model, generated instance digest, event stream, observability profile, agent version, tie-breaking seed and raw trajectory for every run.
- Keep Symtropy's v0.2 120-case corpus (six families × 20 paired seeds; 80 development / 40 held-out) as a **separate assurance/adversarial extension** for qualification-state, evidence-cutoff, prefix-leakage and replay invariants. Do not substitute it for DynaSchedBench's calibrated dynamic benchmark or compare results across the two corpora as if they shared the same task distribution.
- The v0.2 generator seed is public, so its held-out families are structural holdouts, not a sealed blind test set.
- Keep all hyperparameter and model selection on development families only.
- Increase to at least 100 paired seeds per family for competitive evaluation; add independent whole-family held-out regimes with externally controlled entropy.
- The public generator seed is disclosed. Current holdout is structural, not secret. A blind claim requires evaluator-held entropy or an independent evaluator-generated holdout with withheld seed, labels and digest until test completion.
- Pre-register primary outcomes and multiplicity treatment. Report paired per-instance differences, family-stratified confidence intervals, effect sizes, worst-family regret, timeouts, abstentions and failures.
- Use common random numbers and identical observation prefixes, compute budgets, hardware, solver versions and decision-time cutoffs.
- Re-run exact results from raw inputs, binary versions, commit SHAs and content digests.

## Immediate implementation sequence

1. Complete the DynaSchedBench adapter and run full pinned benchmark episodes using the official event stream, simulator and evaluator.
2. Reproduce the native PDR operation-rule × machine-rule grid, then compare Symtropy's deterministic tie variant and L1/L2/L3 information ablations.
3. Run the benchmark's metaheuristic and LLM baselines under identical generated instances, event traces, time/compute budgets and observation cutoffs.
4. Pass selected proposals through Symtropy admission in shadow mode, and pass simulator trajectories through independent replay; keep this assurance scorecard separate from simulator schedule metrics.
5. Use Symtropy's v0.2 corpus for the evidence/admission adversarial supplement, then add exact tiny dynamic-programming oracles and value-of-information analyses.
6. Add SLR2 selective repair, dual hyper-heuristic and RL-triggered adaptive search only after event traces, baselines and outcome metrics are frozen; run FJSPLib static reproduction and NIST-style integration/context ablations as separate tracks.

## Current limitations

The Symtropy rankers and DynaSchedBench adapter are policy components, not a new scheduler or episode simulator. The initial DynaSchedBench bridge is a sanitized decision-envelope prototype and still needs a full pinned simulator rollout; its deterministic tie-breaking differs from the upstream PDR agent's random tie-breaking and must be reported. The 120-case Symtropy corpus is a synthetic assurance supplement with a public seed. The separate four-epoch, single-lane evidence prototype omits continuous-time intervals, multi-lane capacity, rework/lot splitting, transport/crew constraints and physical-source authentication. No result in this programme currently establishes real factory savings, accepted physical output, ISO conformance, or superiority over SOTA/industry.
