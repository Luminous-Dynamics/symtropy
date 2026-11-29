# Magnetic disassembly evaluator v0.1

**Parent:** Symtropy #7951 — design-for-disassembly and salvage integrity  
**Status:** synthetic process-trace evaluator; draft  
**Implementation:** Rust 2024; pinned toolchain in focused CI

## Decision question

For a declared motor configuration, operator protocol, tool budget and component universe, did the observed disassembly process follow a feasible precedence graph, preserve evidence at irreversible decisions, account for every registered component, and obtain a verifiable downstream destination for every claimed reuse, remanufacture or recycling-feedstock transfer?

This is deliberately not a teardown planner, robotic controller, safety procedure, magnetic-property evaluator, recovery chemistry model, or lifecycle assessment.

## Paradigm shift: evidence-gated value retention

The evaluator treats each irreversible operation as a decision that must be preceded by a completed inspection ancestor and carry that exact inspection receipt into the operation receipt. It does not permit a plan author to label a component "reusable" and receive credit: direct reuse and remanufacture require a distinct downstream acceptance receipt. "Recycling feedstock transferred" requires a recycler intake/transfer receipt and is not counted as recovered elemental material or recycling yield.

All registered components remain in the denominator. Failed, censored, missing, damaged, rejected and indeterminate outcomes stay visible. Retry costs are included. Actual execution timestamps must respect the operation graph. The evaluator reports wall elapsed time separately from precedence critical path, active labour, machine occupancy and energy.

## Ownership and composition

- #7951 owns the comparative disassembly measurement programme.
- #7791 owns detailed recovery route eligibility, modification/service genealogy, stage mass closure, output form and material quality.
- #7940 owns service-normalized lifecycle impacts and virgin critical-element intensity.
- #7774 owns manufacturing build/lot cohorts and denominator/generalization rules.
- #7792 owns evidence-derived manufacturing qualification maturity.
- #7794/#7798 own matched experiment-selection policy trace evaluation.
- The repair-task-graph work under #1773 is a related upstream serviceability substrate. This magnetic evaluator uses its own narrowly scoped operation and receipt contract; it does not assume an unmerged branch or create a second generic repair graph.

## Evaluated semantics

1. Unique operation and component identities; known dependency endpoints; acyclic graph; required-operation closure.
2. Selected operation set must include every required operation and all of its direct predecessors.
3. One declared monotonic clock domain; timestamps per operation attempt; exact execution order checked against predecessors.
4. Multiple attempts are allowed and costed for reversible operations. An irreversible operation may not be retried in v0.1: a failed attempt may have changed the component, and its pre-attempt inspection cannot qualify a later attempt. Attempt indices must be contiguous, same-operation retries may not overlap, and an operation cannot be retried after completion.
5. A final failed operation is FAIL; a censored operation is INDETERMINATE. Neither is a pass. Any second attempt of an irreversible operation is FAIL in v0.1 because the current static DAG cannot express a post-failure re-inspection cycle.
6. Every irreversible operation must declare its component scope, have an upstream inspection ancestor that covers every operated component, and bind each attempt to that completed inspection receipt and digest.
7. Every component in the frozen component universe has exactly one outcome and a completed inspection receipt.
8. Direct reuse and remanufacture require downstream acceptance. Recycling requires downstream recycler intake/transfer. These are distinct destinations.
9. Reuse/remanufacture cannot be credited against function-affecting, destructive or unknown damage.
10. Scope-aligned comparisons use robust interval Pareto dimensions; no weighted scalar is emitted.

The plan and trace digests are exact declared joins; this crate validates digest format and reference equality. Issuer authentication, canonical serialization, signature verification and custody are outside this crate and must be supplied by the upstream evidence layer.

## Metrics

Report separately: elapsed wall time, operation-graph critical path, active labour seconds, machine seconds, energy, completed operations, failed attempts, censored operations, accepted direct reuse, accepted remanufacture, recycler feedstock transfers, rejected components, indeterminate components, function-affecting damage, destructive damage and unknown damage.

A component count is not a mass yield. A recycler intake is not proof of elemental recovery. Residual economic value must be sourced from downstream acceptance, dated transaction/quote or declared valuation evidence in a future extension; it is not inferred from mass or reuse intent here.

## Benchmark protocol

### Matched policy arms

- Current documented manual teardown procedure with the declared shop/tool envelope.
- Manual value-retention sequence with inspection before irreversible operations.
- Specialist-tool manual route with the same component universe and acceptance criteria.
- Automated/robotic teardown using the exact robot, gripper, fixture, sensing and tool configuration.
- Material-yield-first route as a diagnostic comparator, never as the sole winner.
- Condition-adaptive route selection after inspection, with the inspection/action policy declared before outcome reveal.
- Simulator/planner oracle as an explicitly non-deployable upper-bound diagnostic.

Manual and automated execution are separate strata. Do not compare a manual timing sample to a simulated robotic duration as though both were observed production data.

### Experimental controls

Freeze configuration/BOM, joining technology, service history, initial condition, component universe, operator skill tier, safety procedure, tools, consumables, work instructions, measurement clock and endpoint definitions. Randomize/counterbalance order where feasible. Record every initiated specimen, failed attempt, retry, censored operation, broken fastener, destructive step and missing inspection. Keep operator, build and material-lot clustering visible. A repeated teardown attempt is not a new independent build or material lot.

Pilot sample size is for method calibration only. Confirmatory sample size must follow a preregistered precision/power calculation using pilot variance and the chosen primary outcome. At minimum, publish exact n, median, P90/P95, interval estimates, failure/censoring rate and denominator counts by operator/configuration/lot. Do not infer production capability from a small exploratory pilot.

### Benchmark ladder

- D0: schema, identity, digest-join and known-answer controls.
- D1: DAG, cycle, predecessor, retry, censoring, timestamp and component-denominator adversarial controls.
- D2: replay of independently captured manual disassembly traces.
- D3: matched physical baseline/candidate trials with calibrated time, mass, energy and inspection methods.
- D4: repeated independent builds and material lots; cluster-aware uncertainty and complete failed-build accounting.
- D5: external replication and independently accepted downstream reuse/remanufacture/recycler outputs.
- D6: closed loop into #7791/#7940 with passport-bound material quality and service-normalized lifecycle results.

### Prospective acceptance targets

- 100% exact agreement with independently authored finite DAG/receipt known-answer cases.
- Zero acceptance of a selected operation whose predecessor is missing or not complete.
- Zero irreversible operation accepted without an upstream completed inspection receipt.
- Zero failed/censored/missing operation or component silently promoted to a pass.
- 100% denominator closure for registered components.
- Zero direct-reuse/remanufacture credit without a downstream acceptance receipt.
- Zero recycling-yield claims from a recycler-intake receipt alone.
- Zero candidate-dominance result when a required metric interval overlaps or another metric clearly favours the baseline.

These are software evaluator targets, not measured physical outcomes or safety guarantees.

## Industry/SOTA comparison and opportunity

IEC 60034-2-3:2024 is a relevant converter-fed motor loss/efficiency measurement anchor across standardized operating points and interpolation; it does not cover teardown sequencing, salvage damage, recovery destinations or lifecycle circular value. IEC 60404-5:2015 and IEC 60404-18:2025 provide hard-magnet property measurement methods; post-recovery magnetic-property acceptance belongs in the recovery/output qualification path, not in a disassembly-time metric.

NIST's 2025 traction-motor circularity work already connects disassembly planning to reuse, remanufacturing, recycling and landfill inventory pathways and combines life-cycle and techno-economic analysis. Klein et al. (2026), *Development of a Decision Tool for Assessing the Circularity of Electric Traction Motors* (DOI 10.1016/j.procir.2026.05.108), explicitly emphasizes mechanical precedence and the possibility that disassembly/preparation/diagnostics costs exceed residual component value. Klein, Henschel and Fleischer (2026), *A Data-Driven Decision Framework for Value Retention Strategy Selection in Electric Traction Motor Remanufacturing* (DOI 10.1016/j.procir.2026.03.193), frames strategy choice around motor condition and diagnosis. Hamidi et al. (2026) examine manual motor disassembly and robot-automation potential; the reported time reduction is study-specific potential, not an industrial deployment result. Symtropy should not claim to invent disassembly planning or circular LCA. The defensible opportunity is an executable evidence contract that joins observed execution, irreversible-action gates, damage, downstream acceptance and complete denominators to those existing methods. The source details and method-specific transfer limits are recorded in [source-register.json](source-register.json).

## Regulatory-readiness seam: permanent-magnet recovery information

[Issue #7982](https://github.com/Luminous-Dynamics/symtropy/issues/7982) tracks the Article 28/29 field-to-evidence crosswalk. Article 28(5) contains a motor-contained-product alternative that can allow motor location and motor safe-removal information rather than individual magnet-level fields. Article 28(6) requires the information to be included in another Union-required product passport where applicable; Article 28(7) specifies model/batch/unit handling, authorized audiences and availability for typical lifetime plus ten years. The corrigendum moved the Article 28(2) implementing-act deadline to 24 November 2025, but that corrected deadline alone does not establish adoption or application dates. Commission Implementing Regulation (EU) 2026/1116 is an Article 26(7) recovery-potential list, not the Article 28 label-format act. See the source register and #7982 for exact claim boundaries.

## Next research seam: condition-adaptive recovery policy

[#7981](https://github.com/Luminous-Dynamics/symtropy/issues/7981) now owns the separate question of whether another diagnostic is worth performing before choosing reuse, remanufacture, material recovery or hold. It will compare matched fixed, cost-minimizing, mass-yield-first, calibrated EVSI and prior-free robust policies. It consumes this PR's execution and salvage receipts rather than duplicating the operation evaluator.

## Claim boundary

The v0.1 implementation is synthetic software conformance only. It does not establish safe teardown, a valid physical sequence for any motor, actual salvage rates, recycler yield, component resale value, environmental superiority, production throughput, industrial cost savings, certification or standards conformity.
