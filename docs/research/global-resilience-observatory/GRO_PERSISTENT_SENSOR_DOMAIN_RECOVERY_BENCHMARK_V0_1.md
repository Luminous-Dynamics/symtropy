# Persistent sensor-domain failure and conservative recovery — v0.1

**Status:** synthetic reference result; Rust integration regression test authored, not executed.

## Research question

Can an infrastructure policy remain viable when its observation network has persistent component failures and shared power dependencies? More importantly, can a safe fallback/repair action substitute for unavailable information?

This experiment extends the preceding static sensor bit-fault benchmark. It reuses the existing partial-observation viability evaluator; no new probabilistic model or additional evaluator mode is introduced.

## Synthetic system

- Three sensor devices are represented through two power domains.
- **Domain A** supplies two sensors; these are correlated because they share the same power dependency.
- **Domain B** supplies one sensor and is modeled as an independent dependency.
- Plant conditions are healthy, strained and failed. Failed is outside the protected service safe set.
- Power-domain failures persist. Each time step can include service shock, independent A/B failure, common power failure, or combinations.
- When at least one domain remains powered, the surviving sensors report the plant condition exactly. When both are down, the only observation is `no_signal`, which cannot distinguish healthy from strained.
- Ordinary control has `healthy_mode` and `strained_mode`. The extended controller additionally has `repair_A_conservative` and `repair_B_conservative`. A repair consumes one decision step and moves the non-failed plant to a conservative strained state while restoring one selected power domain, unless the same-step disturbance re-fails it.

The state is the product of three plant conditions and four domain configurations: both up, A only, B only and neither. This gives 12 states, 384 complete transition rows, eight disturbance scenarios, four actions, one model structure and a three-step horizon.

## Independent reference result

An independent JavaScript replay of the finite-set dynamic program yields:

| Policy/action set | Initial observation groups viable | Reachable belief counts by step | Policy rules |
|---|---:|---|---:|
| Ordinary control only | 0 / 2 | 0 / 0 / 0 / 0 | 0 |
| Ordinary control + conservative domain repair | 2 / 2 | 2 / 7 / 8 / 8 | 17 |

The initial observations are exact: `healthy_A_B` and `strained_A_B`. The result is not due to poor initial sensor placement. It arises because the controller must account for all possible next-step disturbances. After a common power failure, it can receive `no_signal`, merging healthy and strained plant states.

Under ordinary control, neither operating mode is safe for every state in that merged belief under the service-shock possibilities. No initial group therefore admits a robust three-step policy.

With conservative recovery, the no-signal belief selects `repair_A_conservative`. The intervention deliberately sacrifices the higher-performance operating state and moves the plant to strained mode while restoring a sensor domain. This allows a common safe response without first learning whether the hidden plant was healthy or strained.

The Rust integration test asserts the full 2/7/8/8 policy-tree result and includes a negative control that removes the two repair actions and their transition rows. **The numbers above are from the independent JavaScript reference replay; Rust execution is not claimed.**

## Interpretation: information can be replaced by recoverability

This is a counterexample to the assumption that resilience must always come from better sensing. A controller can sometimes preserve viability by using a pre-authorized conservative action that is safe across the ambiguous belief set.

That creates a new GRO metric: **recoverability under information loss** — the fraction of initial beliefs for which an admissible recovery policy preserves protected service floors after observations become unavailable or ambiguous.

It should be reported separately from sensor accuracy, availability, detection lead time and expected value of information. The cost of the fallback matters: a policy that stays safe only by permanently operating at reduced service is not equivalent to one that restores full service cheaply and quickly.

## Limits

- This is a synthetic transition table, not a calibrated power or infrastructure model.
- Sensor readings are exact whenever a power domain is available. Drift, bias, stuck-at faults, noise, spoofing, stale values, timestamp skew and latency are excluded here; bounded bit errors are treated in the separate Hamming-distance fixture.
- The A/B partition captures only one common dependency. Shared communications, locations, calibration references, clocks, firmware, vendors, supply chains and cyber compromise are not represented.
- The repair actions are abstract, consume a decision step and force a conservative plant state. Monetary cost, spare-parts inventory, maintenance crew, access constraints, repair probability and repair duration distributions are not modeled.
- One model structure and a three-step horizon do not establish long-horizon resilience or physical performance.

## Comparison with current research and industry practice

- **POMDP/value-of-information maintenance:** Memarzadeh & Pozzi (2016) show how inspection and permanent monitoring can be valued in sequential partially observable infrastructure decisions ([DOI](https://doi.org/10.1016/j.ress.2016.05.014)). A 2026 imperfect-condition-monitoring paper compares continuous imperfect monitoring with costly perfect inspections in a POMDP, explicitly showing inspection/monitoring substitution ([article](https://www.sciencedirect.com/science/article/abs/pii/S095183202601478X)). GRO should compare against these formulations where calibrated probabilities and cost data are available; the present fixture instead tests an adversarial set-valued guarantee.
- **Sensor placement:** the 2026 CAAF framework clusters correlated candidate locations before feature attribution ([paper](https://www.nature.com/articles/s44488-026-00011-1)). GRO's extension asks whether the resulting placement also survives persistent shared-domain failures and preserves a viable policy.
- **Reliability modeling:** a 2026 dynamic Bayesian network study explicitly examines multi-state wireless sensor reliability with functional dependencies ([article](https://www.sciencedirect.com/science/article/pii/S1570870525003737)). This is a relevant probabilistic comparator. GRO should test common-cause and functional dependency cases in both set-valued and probability-calibrated tracks rather than replacing dynamic Bayesian networks.
- **Fault lifecycle:** an IEEE 2025 review surveys bias, drift, signal loss, diagnosis and mitigation across the sensor lifecycle ([DOI](https://doi.org/10.1109/SR.2025.3601092)); a 2026 industrial review connects sensor degradation to spare-part logistics and resilience under supply disruptions ([DOI](https://doi.org/10.1109/ACCESS.2026.3733538)).
- **Metrology:** NIST defines metrological traceability as a documented unbroken chain of calibrations, each contributing to measurement uncertainty, and stresses that traceability belongs to the measurement result rather than simply to the instrument ([NIST policy/FAQ](https://www.nist.gov/metrology/metrological-traceability)).
- **Interoperability:** NIST's smart-grid sensor work emphasizes sensing, timing, intelligence, communications and standardized interfaces; this motivates keeping interoperability and clock/communications failures as separate test dimensions ([NIST overview](https://www.nist.gov/publications/smart-sensors-and-standard-based-interoperability-smart-grids)).

## Benchmark ladder and targets

1. **Domain dependency:** independent vs shared power, comms, time, calibration, firmware, network gateway and physical location; single and multiple common-cause failures.
2. **Persistent sensor health:** operational, biased, drifting, stuck-at, intermittent, silent, stale and malicious/spoofed states with explicit recovery transitions.
3. **Measurement integrity:** timestamp age, clock uncertainty, calibration lineage, uncertainty bounds, source identity and provenance freshness. A calibrated device must not automatically make every later result traceable.
4. **Recovery policies:** no-recovery baseline, conservative safe mode, targeted inspection, targeted repair, scheduled maintenance, predictive maintenance and joint active-sensing/recovery.
5. **Matched-budget optimization:** equal lifecycle cost, sensor count, energy, communication and compute; include crew, repair time, spare inventory and service loss during intervention.
6. **Held-out stress testing:** unseen dependency graphs, common-cause hazards, multi-step repair delays, correlated sensor failures and simultaneous plant/network disruptions.
7. **Historical/field validation:** replay time-stamped operational data and independently audited failures; begin in shadow mode before any operational actuation.

Targets for the later qualification programme:
- zero false-safe acceptances on frozen common-cause, ambiguous-observation and repair-failure hard negatives;
- at least +10 percentage points robust viability over the strongest matched-cost baseline;
- at least 20% lower maximum model-wise regret under the same lifecycle budget;
- 100% explicit provenance, calibration/traceability status, observation timestamp and freshness policy for measurements used in qualified decisions;
- report conservative-recovery service penalty, repair latency, resource burden and distributional impact alongside viability.

These are research targets. The current synthetic 2/2 vs 0/2 contrast over a three-step horizon is not a field result and does not establish superiority over POMDP or dynamic Bayesian network methods.

## Reproducibility

Fixture: [GRO_PERSISTENT_SENSOR_DOMAIN_RECOVERY_SYNTHETIC_V0_1.json](GRO_PERSISTENT_SENSOR_DOMAIN_RECOVERY_SYNTHETIC_V0_1.json)

Regression test: `crates/tools/gro-decision-evaluator/tests/sensor_fault_tolerance.rs`

Run from the repository root:

    cargo test -p gro-decision-evaluator --test sensor_fault_tolerance

The integration test contains the negative-control comparison that removes both repair actions. Rust compilation, formatting and test execution remain unverified in this pass.
