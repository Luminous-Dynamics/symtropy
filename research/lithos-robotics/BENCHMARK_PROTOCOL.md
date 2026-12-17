
# LITHOS-ARC — Benchmark Protocol v0.1

**Status:** proposed protocol; no benchmark runs or results are claimed.  
**Parent programme:** LITHOS Robotics (README.md)

## 1. Purpose

LITHOS-ARC evaluates robotic construction as a long-horizon, multi-agent, safety-constrained lifecycle process. It complements rather than replaces RAMP, LABIT, and platform-specific industrial benchmarks.

The benchmark must report task success, physical quality, recovery, human intervention, energy/material cost, and evidence completeness. A single aggregate score must never conceal a safety failure.

## 2. Experimental rules

1. Publish task fixtures, CAD, coordinate frames, tolerances, seeds, robot configurations, calibration data, and scoring code.
2. Use fixed and recorded simulation timesteps; record software versions and configuration hashes.
3. Separate simulation, hardware-in-the-loop, laboratory hardware, and field trials.
4. Report all attempted runs, including aborted, failed, and excluded runs with reasons.
5. Report median, p95, worst case, sample count, and confidence intervals where appropriate.
6. Compare against at least: (a) scripted deterministic baseline, (b) conventional teleoperation or industrial baseline where available, and (c) proposed autonomous system.
7. Use identical hardware, payload, task, and environmental conditions for fair comparisons.
8. Include negative controls and injected faults. A benchmark without failure cases is incomplete.
9. Do not combine incomparable platforms into one leaderboard without stratification.
10. Never use a benchmark score as a substitute for a safety case or certification.

## 3. Benchmark tracks

### ARC-01 — Assembly correctness

**Task:** assemble a structural bay from standardized beams, panels, and reversible joints.

Measure:
- first-pass installation yield;
- final geometric deviation;
- connection-state acceptance;
- component damage;
- rework time;
- independent inspection agreement.

Proposed gate: every safety-critical connection must be independently inspected and accepted before dependent construction proceeds. Report first-pass yield separately from final accepted yield.

### ARC-02 — Long-horizon planning

**Task:** plan and execute a multi-stage assembly with precedence constraints, shared equipment, limited staging area, and component delivery windows.

Measure:
- completed valid task graph;
- precedence violations;
- makespan;
- resource idle time;
- plan revisions;
- intervention count;
- recovery after an upstream task fails.

Proposed gate: no dependent task may proceed on an unverified predecessor.

### ARC-03 — Multi-robot coordination

**Task:** heterogeneous carrier, crane, manipulator, and inspection agents share a constrained worksite.

Measure:
- throughput as fleet size grows;
- coordination overhead;
- deadlocks and near misses;
- localization disagreement;
- communication loss behavior;
- safe separation violations.

Proposed gate: loss of a peer or communications must not produce uncontrolled motion or release of a suspended load.

### ARC-04 — Precision manipulation and joining

**Task:** pick, place, align, insert, screw, latch, and release components across nominal and degraded tolerance conditions.

Measure:
- insertion / fastening success;
- pose and force error;
- tool changes;
- retries;
- damage;
- sensitivity to compliance, backlash, and calibration drift.

Use RAMP-like beam-and-peg tasks and LABIT-like sequential screw / insert / snap-fit primitives as external comparators. Add construction-specific large-part handling only after the primitive fixtures are reproducible.

### ARC-05 — Independent inspection

**Task:** inspect known-good assemblies and blind defect sets.

Defect families:
- missing or incomplete fastener;
- incorrect component identity;
- geometric misalignment;
- damaged sealing surface;
- cracked or deformed component;
- sensor disagreement;
- hidden defect not observable by the executing robot's sensors.

Measure:
- defect-level recall and precision;
- false-negative rate by defect class;
- false-acceptance rate;
- inspection coverage;
- verifier independence;
- calibration validity.

Proposed gate: zero acceptance when required evidence is missing, stale, out of calibration, or contradictory. Numerical NDE detection thresholds must be set with qualified methods and representative defect specimens, not guessed.

### ARC-06 — Fault injection and recovery

Inject:
- localization jumps and drift;
- stale, missing, or contradictory sensors;
- actuator saturation and loss;
- power brownout;
- network partition and delayed messages;
- tool failure;
- component slip;
- unexpected obstruction;
- wind or load disturbance;
- corrupted task metadata.

Measure:
- unsafe command count;
- time to safe state;
- load retention;
- recovery success;
- human intervention;
- state-estimation error after recovery.

Proposed gate: every defined safety-relevant fault must lead to a documented safe state or a controlled recovery mode. A zero-failure result in a finite test set is not proof of zero risk.

### ARC-07 — Simulation-to-real transfer

**Task:** run identical assembly tasks in simulation and on physical hardware.

Measure:
- pose error gap;
- force / torque error gap;
- task success gap;
- timing gap;
- calibration sensitivity;
- robustness to unmodelled friction, compliance, backlash, and sensor noise.

Proposed gate: publish the sim-to-real gap by task and failure mode. Do not report only the best matched run.

### ARC-08 — Harsh-environment endurance

**Task:** repeat navigation, manipulation, docking, and inspection in a controlled environmental test matrix.

Variables:
- ambient and component temperature;
- wind speed and gust profile;
- blowing snow / dust;
- icing and condensation;
- illumination and visibility;
- communication availability;
- battery state and thermal conditioning.

Measure:
- mission completion;
- component temperature;
- energy per accepted task;
- sensor degradation;
- fault rate;
- maintenance interval;
- recovery and de-icing time.

The test envelope must be declared before testing. A laboratory cold chamber is not an Antarctic field trial.

### ARC-09 — Circular lifecycle and reversibility

**Task:** build, inspect, disassemble, refurbish, and rebuild a module.

Measure:
- disassembly time;
- reusable component fraction by mass and value;
- damage during removal;
- inspection effort;
- replacement-part demand;
- material loss;
- embodied and operational energy where data are available.

Proposed gate: the component passport must preserve identity and condition history through reuse. Reuse claims require measured inspection and acceptance.

### ARC-10 — Evidence, authority, and cyber assurance

**Task:** exercise the full lifecycle from task proposal to physical acceptance under normal and adversarial conditions.

Measure:
- percentage of safety-critical actions with valid authorization;
- percentage of critical components with complete provenance;
- replay reproducibility;
- evidence tamper detection;
- stale-credential rejection;
- duplicate / replayed task rejection;
- unauthorized-command rejection;
- audit reconstruction time.

Proposed gate: 100% of safety-critical actions have a verifiable authorization chain and independent acceptance evidence. Missing or contradictory evidence blocks acceptance.

## 4. Proposed scorecard

Do not collapse these into one weighted score. Publish a vector:

| Dimension | Required report |
|---|---|
| Quality | First-pass yield, final acceptance, dimensional error |
| Productivity | Accepted modules per hour, makespan, rework |
| Autonomy | Human interventions per 100 tasks, teleoperation minutes |
| Safety | Fault outcomes, safe-state latency, near misses |
| Reliability | Mission completion, MTBF / MTTR where measured |
| Resilience | Performance under declared environment and injected faults |
| Circularity | Reuse fraction, component damage, material loss |
| Efficiency | Energy per accepted task, imported mass per accepted module |
| Transfer | Simulation-to-real performance delta |
| Evidence | Traceability, provenance completeness, independent verifier agreement |

## 5. Staged target setting

Do not choose headline thresholds before a baseline exists. Use three stages:

- **Stage A — Baseline:** reproduce deterministic, teleoperated, and existing benchmark baselines.
- **Stage B — Improvement:** demonstrate statistically supported improvement on one declared metric without regression in safety or quality.
- **Stage C — Qualification:** establish task-specific acceptance limits with engineering owners and independent reviewers.

A candidate research ambition is to reduce human interventions per accepted module by an order of magnitude relative to a matched teleoperated baseline while preserving or improving final quality. This is a proposed comparative target, not a current result.

For safety-critical work, the acceptance threshold is not negotiable for throughput: no unverified connection is accepted, no unsafe command is excused by productivity, and no task proceeds on stale evidence.

## 6. Baseline comparators

- RAMP: https://arxiv.org/abs/2305.09644
- LABIT (2026 preprint): https://arxiv.org/abs/2610.16398
- NASA ARMADAS: https://www.nasa.gov/automated-reconfigurable-mission-adaptive-digital-assembly-systems-armadas/
- NASA multi-agent construction planning: https://ntrs.nasa.gov/citations/20250002417
- SCALAR project: https://cordis.europa.eu/project/id/101306614

Benchmark versions and cited paper versions must be pinned in each run manifest. Preprints must be identified as preprints.


## 7. Commercial task comparators

Include function-specific industrial comparators rather than treating every construction robot as one category:

- **Layout:** Dusty FieldPrinter. Record model-to-site registration error, layout accuracy, coverage, setup time, operator time, and rework. Vendor-reported 1/16-inch accuracy and deployment scale are reference claims to verify independently.
- **Overhead drilling:** Hilti Jaibot. Record holes accepted per hour, positional/depth error, obstacle handling, dust control, battery endurance, and operator interventions.
- **Excavation / trenching:** Built Robotics Exosystem. Record volume or trench length per hour, grade and depth error, machine compatibility, safety events, fuel/energy, and operator supervision. Treat vendor maximums as vendor claims.
- **Piling:** compare with the Australian Renewable Energy Agency's report on the 2025 Built Robotics Gen 1 solar piling pilot, which reports 1,723 installed piles. Record ground conditions, pile type, crew composition, uptime, rework, and accepted piles per shift.

These systems do not perform identical tasks. Their figures must not be combined into a single leaderboard. They establish the industrial baseline for task-specific automation and demonstrate that useful construction autonomy is already commercially deployed in bounded workflows.

Sources:
- Dusty: https://www.dustyrobotics.com/discover/construction-robot
- Hilti: https://www.hilti.co.za/content/hilti/META/ZA/en/business/business/trends/jaibot-semi-autonomous-drilling-robot.html
- Built Robotics: https://www.builtrobotics.com/solutions/trenching
- ARENA report: https://arena.gov.au/assets/2025/06/Built-Robotics-Australian-Robotic-Piling-Deployment-for-Large-Scale-Solar%E2%80%AF-Lesson-Learnt-Report-1.pdf

## 8. Result manifest

Every result bundle should contain:

- benchmark ID and version;
- task fixture ID and hash;
- robot platform, payload, tool, and firmware identifiers;
- simulation engine / firmware / controller versions;
- environment and calibration record;
- random seed and fixed-step configuration where applicable;
- raw observations and event trace;
- acceptance criteria and verifier version;
- all run outcomes and exclusion reasons;
- evidence class: simulation, HIL, lab hardware, field;
- reviewer and timestamp.

## 8. Prohibited claims

- Simulation pass = physical pass.
- CI pass = hardware qualification.
- Robot self-report = independent inspection.
- Zero failures in a finite sample = zero risk.
- A single benchmark win = general SOTA superiority.
- A field trial in one polar station = capability across all Antarctic conditions.
