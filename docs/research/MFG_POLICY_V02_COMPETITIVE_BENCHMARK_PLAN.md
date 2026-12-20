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

Matched dynamic tournament:
- Eight executable dispatch rules: SPT, EDD, least slack, most work remaining, critical ratio, scarcity-first, setup-aware, and value density.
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

- v0.2's current 120 cases (six families × 20 paired seeds; 80 development / 40 held-out) is a baseline smoke corpus. It is not a mature blind benchmark.
- Keep all hyperparameter and model selection on development families only.
- Increase to at least 100 paired seeds per family for competitive evaluation; add independent whole-family held-out regimes with externally controlled entropy.
- The public generator seed is disclosed. Current holdout is structural, not secret. A blind claim requires evaluator-held entropy or an independent evaluator-generated holdout with withheld seed, labels and digest until test completion.
- Pre-register primary outcomes and multiplicity treatment. Report paired per-instance differences, family-stratified confidence intervals, effect sizes, worst-family regret, timeouts, abstentions and failures.
- Use common random numbers and identical observation prefixes, compute budgets, hardware, solver versions and decision-time cutoffs.
- Re-run exact results from raw inputs, binary versions, commit SHAs and content digests.

## Immediate implementation sequence

1. Finish eight-rule candidate ranking, ensuring every emitted top proposal is accepted by the independent verifier.
2. Implement an event-driven simulator harness using the scenario-stream plane, with replay as independent checker and evaluator labels withheld.
3. Implement exact tiny dynamic programming and calculate EVPI, VSS, price of non-anticipativity, and value of inspection/observation.
4. Add rolling-horizon, full CP-SAT, and selective-repair baselines under matched budgets.
5. Add DHH and bi-level RL comparators only after the simulator and metrics are frozen.
6. Run FJSPLib static reproduction and NIST-style integration/context ablations as separate tracks.

## Current limitations

The dispatch ranker only emits candidate proposals; it is not an episode simulator. The corpus generator's public seed makes the holdout reproducible, not secret. The current four-epoch, single-lane model omits continuous-time intervals, multi-lane capacity, rework/lot splitting, transport/crew constraints and physical-source authentication. No result in this programme currently establishes real factory savings, accepted physical output, ISO conformance, or superiority over SOTA/industry.
