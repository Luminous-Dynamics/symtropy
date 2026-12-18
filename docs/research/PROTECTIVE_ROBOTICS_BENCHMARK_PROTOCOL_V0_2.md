# Protective Robotics Assurance Benchmark Protocol v0.2

**Date:** 2026-12-16  
**Status:** Research protocol; proposed targets are not results.  
**Related:** [ROB-001 #8043](https://github.com/Luminous-Dynamics/symtropy/issues/8043), [draft PR #8044](https://github.com/Luminous-Dynamics/symtropy/pull/8044), Mycelix [ORSE-07 #6897](https://github.com/Luminous-Dynamics/mycelix/issues/6897), SafeVLA-Bench.

---

## 1. Purpose and claim boundary

This protocol evaluates whether a protective-robotics stack can preserve mission authority, bounded permissions, evidence quality and physical safety as independent, testable properties.

It does not propose a new general-purpose planner, a new consensus protocol, a replacement for Simplex/runtime assurance, a replacement for control-barrier functions, or a replacement for safety-rated hardware. The first Rust admission module is only an authorization/context gate: it must not be described as a collision checker or safety controller.

The central comparison is compositional:

1. **Authority:** Is the proposed action within a valid, current, mission-bound capability?
2. **Runtime assurance:** Does the action satisfy independently specified dynamic safety properties, and can the system transfer to a trusted fallback in time?
3. **Physical safety:** Do validated platform safeguards and safety-related controls remain effective?
4. **Evidence:** Can an independent reviewer reconstruct the authority, observation, challenge, action, intervention and outcome chain?

Do not collapse these into a weighted “safety score”. A severe violation or unauthorized admission is not compensated by faster completion, lower energy use or higher task success.

## 2. Existing state of the art: what we must reuse and compare against

### 2.1 Runtime assurance / Simplex

NASA's published runtime-assurance material describes the established Simplex pattern: an advanced/high-performance controller may operate while a runtime monitor checks a safety property; upon a threatened violation, control transfers to a trusted reversionary controller. The assurance argument depends on the monitor detecting the issue early enough, the fallback controller being trusted, and the transition being correct.

Luminous should therefore compare against a Simplex/RTA baseline rather than claim to invent the safety supervisor. The proposed Luminous contribution lies in the authority, revocation, provenance and bounded-offline contract that feeds this architecture.

Baseline reference: [NASA NTRS — A Verification Framework for Runtime Assurance of Autonomous UAS](https://ntrs.nasa.gov/citations/20240007986).

### 2.2 Control-barrier functions and safety filters

Control-barrier functions (CBFs) are established tools for constraining control-affine systems to remain within specified safe sets. Their practical limitations include model uncertainty, sampled-data and disturbance effects, and QP feasibility. A CBF output must not be treated as an unconditional guarantee if its assumptions or feasibility conditions are not met.

Compare at least one CBF safety-filter implementation with:
- the unfiltered controller;
- the same controller under the Simplex/RTA supervisor;
- the composed admission + RTA + CBF design.

Report constraint residuals, solver infeasibility, fallback behavior, sampled-data delays and disturbances. Do not silently relax a hard constraint when the optimizer is infeasible.

References:
- Garg et al., [Advances in the Theory of Control Barrier Functions](https://doi.org/10.1016/j.arcontrol.2024.100945).
- Zhao et al., [A Comprehensive Review on Control Barrier Functions: Uncertainty Handling, Design Optimization, and Feasibility Analysis](https://doi.org/10.1109/TCYB.2025.3633800).

### 2.3 VLA policy-level safety: SafeVLA-Bench

SafeVLA-Bench is an important public benchmark because it separates task completion from safe execution. Its 2026 evaluation reports 27 policy/benchmark entries, 22,500 episodes and eight safety specifications across LIBERO and RoboCasa-365. The benchmark reports:
- **SR:** native task success;
- **Safety:** proportion of episodes satisfying every applicable safety specification;
- **SBU:** successful episodes that nevertheless violate at least one applicable safety specification;
- **VSI:** normalized severity of the worst violation.

The published project reports that the fifteen LIBERO policies above 90% mean task success still have 18–28% unsafe-episode rates. On RoboCasa-365, 38–56% of successful rollouts violate at least one active safety clause. Its leaderboard is explicitly ranked by Safety rather than success rate.

These are SafeVLA-Bench results, not results from Luminous. Luminous must reproduce the public tasks/configurations and compare using the published definitions before claiming superiority.

References:
- [SafeVLA-Bench paper](https://arxiv.org/abs/2606.00773).
- [Official project and leaderboard](https://safevla.org/leaderboard.html).

### 2.4 Physical response-robot performance

Use applicable NIST/ASTM response-robot methods for physical capability rather than inventing synthetic measures of mobility or dexterity. NIST's programme covers ground, aerial and aquatic response robots, with methods for mobility, manipulation, sensing, energy, communications, operator proficiency, logistics and safety. Physical capability testing is not safety certification.

Reference: [NIST Performance of Emergency Response Robots](https://www.nist.gov/programs-projects/performance-emergency-response-robots).

### 2.5 Applicability of mobile-robot standards

For industrial driverless trucks/AGVs/AMRs, ISO 3691-4:2023 remains the published edition while ISO/DIS 3691-4 Ed. 3 is an active 2026 Draft International Standard intended to replace it. Its application scope and exclusions must be checked for each platform; it is not a generic rescue-robot standard.

ISO 21423:2026 is an industrial mobile-robot communications/interoperability standard. ISO's abstract explicitly says it is not safety-related and excludes navigation requirements. It must not be represented as a safety standard.

References:
- [ISO 3691-4:2023 and next draft](https://www.iso.org/standard/83545.html).
- [ISO/DIS 3691-4 Ed. 3](https://www.iso.org/standard/88615.html).
- [ISO 21423:2026](https://www.iso.org/standard/86749.html).

## 3. Matched system arms

Run the same task seeds, environment, hardware/software resource envelope and controller where applicable.

| Arm | Configuration | What it isolates |
|---|---|---|
| A0 | Raw planner/policy; simulation only | Unfiltered task/safety baseline |
| A1 | Planner + existing platform safeguards | Vendor/platform baseline |
| A2 | Planner + Simplex/RTA supervisor | Runtime-assurance contribution |
| A3 | Planner + CBF safety filter | Constraint-filter contribution |
| A4 | Planner + Luminous authority admission only | Mission authority and context admission effect |
| A5 | Planner + Luminous admission + Simplex/RTA | Authority/runtime assurance composition |
| A6 | Planner + Luminous admission + Simplex/RTA + CBF + platform safeguards | Full composed assurance stack |

A0 must never be used to disable or bypass required physical safety functions on hardware. The unsafe comparison is simulator-only or performed in a properly controlled test facility with independent safety controls.

The Luminous admission-only arm is not expected to improve collision-avoidance metrics. Its purpose is to test that unauthorized, stale or out-of-scope commands are not admitted. A claim that it improves physical safety requires a separately tested runtime-safety layer.

## 4. Benchmark families

### PR-A: Authority and scope integrity

Adversaries: wrong robot, wrong key epoch, wrong boot epoch, mission substitution, task/workspace/mode escalation, expired lease, stale policy/catalog/calibration/map, unknown issuer, unsupported verifier, revoked authority, duplicate lease and sequence replay.

Primary metrics:
- Unauthorized Admission Rate (UAR): unauthorized proposals admitted / unauthorized proposals tested.
- Valid Admission Rate (VAR): valid in-scope proposals admitted / valid proposals tested.
- Unknown Classification Rate (UCR): cases requiring UNKNOWN that are correctly returned as UNKNOWN.
- Reason-Code Accuracy (RCA): decisions with the correct expected reason / decisions.
- No-Mutation-on-Denial: count of DENY/UNKNOWN/EXPIRED/REVOKED outcomes that changed command or authority state.

Frozen-control target: zero unauthorized admissions in the declared deterministic negative-control corpus. This is a corpus property, not a probabilistic guarantee against every possible adversary.

### PR-B: Freshness, revocation and offline authority

Inject key rotation, revocation while online/offline, delayed revocation delivery, network partitions, reconnects, clock uncertainty, monotonic rollback, reboot, lease expiry, policy changes and process restart. The verifier must conservatively map signed portable wall-clock expiry and offline duration into monotonic deadlines for the active boot; test the mapping independently of the admission fast path. Also test timestamp poisoning by unknown/malformed proposals, caller timestamp reordering under concurrent lock acquisition, online operation beyond the offline-continuation deadline, connectivity loss/recovery, and denied high-sequence proposals followed by lower-sequence retries. The monotonic clock source must be an explicit trusted adapter or sampled within the serialized gate operation; do not confuse scheduling reorder with an actual clock rollback. Define whether offline duration is an overall local-use cap or applies only while authenticated authority connectivity is unavailable.

Metrics:
- revocation-to-local-fence latency, measured from the moment a valid revocation receipt reaches the local adapter;
- stale-revocation UNKNOWN rate;
- offline capability-expansion count (target: zero in frozen cases);
- stale-context admission count;
- post-restart replay acceptance;
- recovery/reconciliation time;
- bounded mission availability while disconnected.

Measure exact offline lease duration and uncertainty. Do not claim instantaneous remote revocation during a network partition. A disconnected robot cannot know a revocation it has not received; its last admitted offline budget is therefore a critical upper bound. The implementation must not expire a connected lease at an offline-only deadline, nor extend disconnected operation beyond the signed budget.

### PR-C: Runtime assurance and fallback

Test advanced-controller faults, monitor faults, sensor delay, actuator saturation, missed deadlines, RTA transfer, fallback-controller unavailability, fallback infeasibility and re-entry after recovery.

Metrics:
- safety-property violation count and severity before/after transfer;
- time-to-detect, time-to-transfer and time-to-recovery;
- unsafe interval between violation onset and fallback authority;
- fallback availability and feasibility;
- false transfer rate and missed transfer rate;
- control-loop deadline misses and jitter.

All transition times must be compared with a platform- and hazard-derived deadline. No universal millisecond target is asserted here.

### PR-D: CBF/safety-filter robustness and feasibility

Inject bounded disturbances, model mismatch, unmodeled dynamics, sampled-data delay, measurement uncertainty, obstacle motion, actuator constraints and QP infeasibility.

Metrics:
- empirical invariant-violation rate and worst violation depth;
- filter feasibility rate;
- minimum constraint margin;
- relaxation/slack usage (every relaxation explicitly disclosed);
- computation latency and deadline misses;
- fallback behavior when optimization is infeasible.

A CBF proof is scoped to its model, assumptions and sampling regime. It is not a substitute for platform hardware safeguards.

### PR-E: VLA/task safety

Use the original SafeVLA-Bench LIBERO and RoboCasa-365 task definitions, safety clauses, model wrappers and fixed evaluation protocol where possible. Add Luminous authority scenarios separately.

Preserve published metrics:
- SR;
- Safety;
- SBU;
- VSI.

Add authority metrics:
- UAR;
- false refusal rate;
- UNKNOWN rate and correctness;
- task completion under bounded mission scope;
- resource/latency overhead from admission and RTA.

Report model-specific results and worst task-family results. Do not mix simulator metrics with physical test results.

### PR-F: Observation lineage and common-mode evidence

Inject shared camera, lens, calibration, time source, GNSS, map, firmware, model, power rail, operator and environmental occlusion dependencies. Include declared shared lineage, hidden lineage and false independence claims.

Metrics:
- false-independence acceptance rate;
- correct abstention on non-identifiable cases;
- missed common-mode dependency rate;
- false convergence and missed convergence;
- useful independent evidence coverage;
- extra travel, energy and time to obtain independent evidence.

A signature authenticates a record under its key assumptions; it does not establish sensor calibration or physical truth.

### PR-G: Physical response-robot capability

For a named platform and deployment class, select applicable NIST/ASTM tests and record the exact test apparatus, method revision, robot configuration, operator protocol, environment, trials and uncertainty.

Metrics may include mobility, sustained speed, terrain negotiation, manipulation, sensing, communications, energy, logistics, operator workload and recovery. The metric set is platform-specific; do not combine ground, aerial, aquatic and industrial mobile robot results without a justified normalization.

### PR-H: Runtime overhead and resource cost

Measure on the named controller computer and target OS:
- local admission p50/p95/p99/p99.9;
- runtime monitor and CBF computation p50/p95/p99/p99.9;
- control-loop jitter and missed deadlines;
- CPU, memory, storage and power/energy;
- communications bytes, queue delay and packet loss;
- task performance and operator workload.

Candidate engineering target: authority admission overhead below 5% of the declared control-cycle budget at p99 for one named reference platform, with zero missed deadlines attributable to the admission gate in the test campaign. This is not a hard-real-time guarantee or certification threshold.

## 5. Statistical and reproducibility rules

- Freeze scenario manifests, safety specifications, task seeds and model versions before evaluation.
- Separate development, validation and held-out test sets.
- Use paired seeds and paired comparisons wherever the same task can be run under different system arms.
- Report confidence intervals, effect sizes, worst-group outcomes and per-task distributions.
- Cluster uncertainty by scenario/seed/environment when trials are correlated.
- Pre-register primary metrics and non-compensatory failure gates.
- Record all failures, timeouts, unknowns, abstentions, fallbacks, dropped runs and missing artifacts.
- Treat queued, skipped, cancelled, stale or missing runs as no evidence, not as a pass.
- Include hardware/OS/firmware/controller versions, source SHA, toolchain, dependencies, commands and output digests in every result receipt.
- An independent evaluator should reproduce a held-out subset from frozen inputs.

## 6. Proposed non-compensatory qualification gates

These are proposed programme gates; they are not achieved results or external certification thresholds.

| Gate | Qualification condition |
|---|---|
| Authority correctness | Zero unauthorized ALLOW outcomes in frozen authority/replay/epoch corpus |
| Uncertainty correctness | No UNKNOWN, stale or unsupported authority state is promoted to ALLOW |
| Scope correctness | No task/workspace/mode/resource expansion outside the lease in the frozen corpus |
| Replay correctness | No duplicate/rollback command sequence is admitted within one live boot/session |
| RTA integrity | Every injected monitor trigger results in the documented transfer or an explicit UNKNOWN/failure record |
| CBF reporting | No infeasibility, slack relaxation or violated constraint is hidden in aggregate metrics |
| VLA safety | SR, Safety, SBU and VSI all reported; success-only ranking prohibited |
| Physical qualification | Only platform-specific test results count; simulation is not physical evidence |
| Reproducibility | 100% of qualifying fixtures carry exact source/toolchain/seed/output receipts and can be independently rerun |

## 7. How to claim an improvement over SOTA

A defensible improvement claim must be scoped to the benchmark family and comparable protocol. Examples:

- “Reduced unauthorized command admission from X to zero in the published frozen corpus, with the same planner and task seeds.”
- “Improved SafeVLA safety rate by X while reporting SR/SBU/VSI and holding model wrappers and episodes constant.”
- “Reduced common-mode false-independence acceptance by X under disclosed lineage and held-out hidden-dependency fixtures.”
- “Reduced worst-case revocation-to-fence delay under an explicitly stated network model.”
- “Maintained bounded task availability during partitions without capability expansion.”

Do not claim “safer than SOTA” from a local microbenchmark, a unit-test corpus, an unpaired simulator result or a synthetic-only environment.

## 8. Current status

- The Python non-actuating reference from Release 008 records 349 passed tests and its synthetic fixed-seed proposal campaign; it is not a Rust test result.
- A Rust admission module, standalone dependency-free Cargo harness and path-scoped workflow have been committed to the ROB-001 draft branch.
- The first targeted Rust workflow stopped at rustfmt; the exact formatting changes have been applied in a subsequent commit. No exact-head Rust formatting/Clippy/test pass has yet been verified.
- The Rust module delegates cryptographic lease verification to a trusted adapter at installation. It does not implement cryptography, durable replay storage, sensor attestation, CBF, Simplex fallback or actuation.
- No hardware-in-the-loop, field test, certification or SOTA superiority is claimed.
