
---
title: LITHOS Robotics — Robotic Construction and Lifelong Infrastructure
version: 0.1.0
status: research-proposal
date: 2026-12-17
scope: architecture, research programme, interfaces, benchmarks
evidence_status: proposed; no new simulation, CI, or physical validation claimed
---

# LITHOS Robotics — Robotic Construction and Lifelong Infrastructure

> Design infrastructure so that it can be assembled, inspected, repaired, upgraded, and disassembled by a verifiable human–robot workforce.

## 1. Executive thesis

ANTARCTICA 22K is the motivating extreme-environment design case, not the only intended application. LITHOS Robotics is a transferable construction and infrastructure-maintenance programme for remote, hazardous, resource-constrained environments.

The central design proposition is that **the building, the robot fleet, the construction process, the maintenance process, and the evidence system must be co-designed**. Retrofitting robots into conventional construction workflows leaves avoidable problems in reachability, tolerances, access, sequencing, inspection, and repair.

The programme does not assume that a fully autonomous city can be built with today's robots. It seeks a sequence of falsifiable demonstrations, beginning with a repeatable structural bay and progressing toward integrated workcells and field deployments.

### Status discipline

- **Existing implementation:** code or documentation observed in the public Symtropy repository at the recorded base commit.
- **External demonstration:** a capability reported by a cited external source; scope is limited to that source.
- **Proposed:** a design or target that has not yet been implemented or validated.
- **Simulation-pending:** requires a reproducible simulation experiment.
- **Hardware-pending:** requires physical test evidence.
- **Field-pending:** requires representative outdoor or polar field evidence.

No proposed target in this document should be represented as achieved performance.

## 2. Paradigm shifts

### 2.1 Architecture becomes a robotic manufacturing grammar

Instead of treating a building as a collection of drawings, define it as a grammar of components, interfaces, permissible assembly states, and verified transformations.

A component is useful only if its geometry, mass, center of gravity, grasp points, transport envelope, joining method, inspection surfaces, and removal path are known. A building module must be reachable and serviceable by the intended machines throughout its lifecycle.

**Research question:** Can a building be optimized simultaneously for human experience, structural performance, robotic assembly, inspection coverage, and future disassembly?

### 2.2 Reversible construction replaces one-way construction

Design for assembly is insufficient. LITHOS should be designed for assembly *and disassembly*.

Use reversible mechanical connections where structurally and environmentally appropriate. Avoid irreversible joining where it prevents inspection or repair. Track component condition and reuse history. A removed component should have a known disposition: reuse, refurbishment, recycling, quarantine, or disposal.

### 2.3 Verified work replaces activity-based autonomy

A robot completing a motion is not proof that a construction task succeeded.

The accepted work product is a verified state transition:
- the correct component was installed;
- the required geometry and connection state were measured;
- independent inspection met the acceptance rule;
- the evidence is bound to the component and task identity;
- unresolved defects block dependent work.

### 2.4 Heterogeneous fleets replace the humanoid-first assumption

Use the simplest machine that safely performs each task:
- tracked carriers for rough terrain and heavy logistics;
- cranes and gantries for high-payload positioning;
- mobile manipulators for local alignment and fastening;
- fixed workcells for repeatable fabrication;
- drones for permitted inspection and survey;
- climbing or rail-guided robots for selected surfaces;
- humanoids only where human-shaped access or tool compatibility provides a demonstrated advantage.

Fleet diversity is useful only when interfaces, task contracts, spares, communications, and recovery procedures are interoperable.

### 2.5 Maintenance-first design replaces construction-only optimization

The lifetime cost of infrastructure is dominated by more than the first assembly. LITHOS should optimize inspection access, component replacement, repair time, spare-part commonality, and the ability to continue operating during partial failures.

### 2.6 Digital twins become evidence-linked engineering models

Maintain distinct records for:
1. design intent;
2. simulated behavior;
3. commanded operation;
4. observed physical state;
5. independent verification;
6. accepted as-built state.

Never silently substitute a simulated result for a physical measurement. Model updates must preserve provenance and uncertainty.

### 2.7 Graceful degradation replaces autonomy at all costs

Loss of localization, communications, sensor agreement, power margin, or actuator health must reduce the permitted task envelope. Robots must be able to stop, secure a load, retreat to a known safe location, or request human intervention.

Autonomy is valuable only when it remains bounded under uncertainty.

## 3. System architecture

| Layer | Responsibility | Candidate Luminous home |
|---|---|---|
| Spatial world model | Terrain, geology, structures, component pose, localization, spatial uncertainty | Sol Atlas |
| Physical simulation | Rigid-body dynamics, contact, loads, assembly sequence, reachability, replay | Symtropy |
| Cognitive planning | Task decomposition, scheduling, perception, diagnosis, operator interaction | Symthaea |
| Authority and provenance | Identity, task permissions, component history, approvals, signed receipts | Mycelix |
| Deterministic safety | Independent limits, interlocks, emergency stops, load-holding, safe-state logic | Certified robot / machine safety layer |
| Physical execution | Carrier, crane, manipulator, inspection and fabrication fleets | Hardware-specific adapters |

The deterministic safety layer is not replaced by a cognitive model, ledger, digital twin, or blockchain. Symthaea may propose plans; a separately engineered and validated safety system constrains physical execution.

### 3.1 Construction task lifecycle

The normative task lifecycle is specified in TASK_CONTRACT_V0_1.md.

The key rule is that a task cannot become accepted merely because the executing robot reports success. Acceptance requires independently collected evidence and a defined verifier.

### 3.2 Component interface

The initial reversible interface concept is RIM-1. It is a research interface specification, not a structural design or certified connector. See RIM-1_INTERFACE_SPEC.md.

### 3.3 Robot platform families

The construction reference fleet should cover:
- site survey and geotechnical sensing;
- tracked logistics and material handling;
- mobile manipulation;
- crane / gantry positioning;
- fixed fabrication and joining;
- inspection and nondestructive evaluation;
- maintenance and component exchange;
- aerial observation where permitted.

Do not add a new platform enum variant merely because a concept has a name. Add a platform only when its capabilities, kinematic model, payload envelope, sensors, safety boundary, and benchmark fixture are defined.

## 4. LITHOS-1 demonstrator

The first physical target is one instrumented structural bay, not a city-scale prototype.

### Required capabilities

1. Identify and retrieve a component with a machine-readable component passport.
2. Transport it within a declared payload and stability envelope.
3. Position it using coarse-to-fine alignment.
4. Join it using a reversible, inspectable connection.
5. Measure the installed geometry and connection state independently.
6. Detect a deliberately introduced assembly defect.
7. Enter a safe state after injected faults.
8. Remove and reinstall the component without damaging reusable parts.
9. Produce a reproducible evidence bundle linking task, component, robot, calibration, measurements, verifier, and result.

### Demonstrator boundaries

- No human occupancy claim.
- No structural certification claim.
- No Antarctic deployment claim.
- No autonomous heavy-lift operation around people without an independently engineered safety case.
- No claim that a successful simulation demonstrates physical performance.

## 5. LITHOS-ARC benchmark programme

The benchmark programme has ten tracks. Full protocol, metrics, fixtures, and staged targets are in BENCHMARK_PROTOCOL.md.

| Track | Research question |
|---|---|
| ARC-01 Assembly correctness | Can the system build a target structure to measured tolerances? |
| ARC-02 Long-horizon planning | Can it plan and execute dependency-constrained construction sequences? |
| ARC-03 Multi-robot coordination | Can heterogeneous agents cooperate without deadlock or unsafe interference? |
| ARC-04 Precision manipulation | Can it handle tolerance, compliance, insertion, fastening, and misalignment? |
| ARC-05 Independent inspection | Can it detect defects without relying on the executing robot's self-report? |
| ARC-06 Fault recovery | Can it recover safely from sensor, actuator, communication, and localization faults? |
| ARC-07 Sim-to-real transfer | How much does performance degrade between simulation and physical hardware? |
| ARC-08 Harsh-environment endurance | How do cold, wind, snow, visibility and icing affect the system? |
| ARC-09 Circular lifecycle | Can it disassemble, inspect, refurbish and reuse components? |
| ARC-10 Evidence and cyber assurance | Can every critical operation be authorized, traced, replayed and independently audited? |

## 6. How to compare with the state of the art

LITHOS-ARC should not claim to replace or outperform existing benchmarks. It should reuse their useful task primitives and add the construction-lifecycle dimensions they do not fully cover.

- **RAMP** provides an accessible robotic assembly benchmark using beams and peg fasteners, with planning, manipulation, diagnostics, and recovery challenges.
- **LABIT** (2026 preprint) targets long-horizon industrial assembly, including sequential screw, placement, insertion, and snap-fit tasks under different tolerances.
- **NASA ARMADAS** demonstrates a modular-robot approach to assembling voxel structures and publishes research on multi-agent construction planning. It is an important architectural comparator, not proof of a field-ready habitat construction system.
- **SCALAR** (2026–2029 project) proposes coordinated cranes, mobile robots and effectors for multi-scale timber construction; its full-scale TRL-4 demonstration is a planned validation milestone.
- **Antarctic multi-robot field work** has reported three-robot coordinated exploration, crevasse sensing, autonomous docking, over 500 km cumulative travel and over 200 operating hours. This is relevant polar mobility evidence, not construction evidence.

Primary references:
- RAMP paper: https://arxiv.org/abs/2305.09644
- LABIT preprint: https://arxiv.org/abs/2610.16398
- NASA ARMADAS: https://www.nasa.gov/automated-reconfigurable-mission-adaptive-digital-assembly-systems-armadas/
- NASA multi-agent construction planning: https://ntrs.nasa.gov/citations/20250002417
- SCALAR / CORDIS: https://cordis.europa.eu/project/id/101306614
- Antarctic multi-robot field study: https://www.mdpi.com/2076-3417/15/18/10086


### Commercial industry baseline

Commercial construction robotics already demonstrates that narrow, digitally integrated tasks can deliver practical value. These are function-specific comparators, not general autonomous construction systems.

| System | Publicly reported capability | What LITHOS should learn | Important limit |
|---|---|---|---|
| Dusty Robotics FieldPrinter | Vendor reports 1/16-inch layout accuracy and deployment across 1,000+ buildings / 300M+ square feet | BIM-to-field traceability, site-control registration, single-operator workflow, repeatable layout | Vendor-reported figures; operates on suitable hard floor surfaces, not rough terrain or structural assembly |
| Hilti Jaibot | Semi-autonomous BIM-driven overhead drilling; Hilti reports up to 8 hours per charge | Automate repetitive, ergonomically hazardous installation tasks and preserve digital progress records | Task-specific drilling system, not a general manipulator or construction fleet |
| Built Robotics Exosystem | Autonomous excavation / trenching retrofit; vendor publishes 180 ft/hour maximum trenching rate and 0.1 ft digging accuracy | Retrofit existing heavy equipment, keep human workflows and equipment ecosystems in view | Vendor-published maximums are not directly comparable with Antarctic site preparation |
| Built Robotics Gen 1 piling pilot | Australian Renewable Energy Agency lesson report records 1,723 piles installed during a 2025 pilot deployment | A meaningful field deployment comparator for repetitive outdoor installation | Solar-farm piling is a narrow, prepared-site task, not modular habitat construction |

Sources:
- Dusty FieldPrinter: https://www.dustyrobotics.com/discover/construction-robot and https://support.dustyrobotics.com/hc/en-us/articles/53228299459355-What-Is-the-Dusty-FieldPrinter-An-Overview-of-the-Layout-Printing-Robot-and-System
- Hilti Jaibot: https://www.hilti.co.za/content/hilti/META/ZA/en/business/business/trends/jaibot-semi-autonomous-drilling-robot.html
- Built Robotics trenching: https://www.builtrobotics.com/solutions/trenching
- Australian Renewable Energy Agency piling pilot lessons report: https://arena.gov.au/assets/2025/06/Built-Robotics-Australian-Robotic-Piling-Deployment-for-Large-Scale-Solar%E2%80%AF-Lesson-Learnt-Report-1.pdf

**Competitive interpretation:** industry is strongest where the task is narrow, repetitive, well-surveyed, and supported by a digital plan. LITHOS should not try to beat these products at their own specialized tasks without evidence. Its proposed differentiation is the verified handoff between heterogeneous machines, structural assembly and disassembly, independent inspection, fault recovery, and component lifecycle records across an entire worksite.

Safety standards to assess for applicability include ISO 10218-1:2025, ISO 10218-2:2025, and ISO 3691-4:2023. Applicability, harmonization, and jurisdictional requirements must be determined by qualified safety engineers; citing a standard is not evidence of compliance.

## 7. Antarctic-specific constraints

ANTARCTICA 22K is a long-horizon research case. This document does not assert that permanent civilian city construction or industrial material extraction is currently permissible under the Antarctic Treaty System.

Robotic site work must be assessed against environmental protection, prior environmental evaluation, protected-area requirements, wildlife disturbance, waste management, fuel logistics, and equipment recovery obligations. The Antarctic Environmental Protocol's mineral-resource prohibition is not bypassed by automating excavation.

The robotics programme should first be developed and tested on terrestrial sites. Any Antarctic field work requires appropriate authorization and environmental assessment.

## 8. Staged programme

| Stage | Deliverable | Exit evidence |
|---|---|---|
| 0 — Specification | RIM-1, task contract, benchmark protocol | Reviewed interfaces and test definitions |
| 1 — Simulation | One structural bay, robot reachability, contact and assembly sequence | Reproducible simulation runs and failure cases |
| 2 — Bench hardware | Component handling, alignment, joining, inspection | Instrumented repeatability tests |
| 3 — Cold qualification | Component, battery, sensor and actuator cold tests | Environmental test reports |
| 4 — Integrated demonstrator | LITHOS-1 build / inspect / disassemble / rebuild | Independent acceptance records |
| 5 — Terrestrial pilot | Supervised construction or maintenance task | Site-specific safety case and operational data |
| 6 — Polar research | Limited, authorized scientific field trials | Environmental authorization and field evidence |

No stage is considered complete because a runner was queued, a job was skipped, or a document was written.

## 9. Current Symtropy baseline and gap

Public repository inspected at base commit c7db32206eaab58ed2d1ae3c402323e63c343595 on 2026-12-17.

Observed in crates/bridges/symtropy-robotics-bridge-core:
- PlatformType lists ten existing platform categories.
- RoboticAgent exposes a physics body, platform, tick, and motor-gain interface.
- MotorPlanner returns per-actuator command vectors.
- UniformGainPlanner broadcasts the same gain to all actuators and is explicitly documented as a trivial baseline, not a realistic controller.
- JointSafetyAuthority applies per-joint safety tiers from surprise values.

This is a useful abstraction layer, but it does not yet provide construction-specific task contracts, articulated construction-robot kinematics, validated grasp / load / fastening models, independent inspection, component lifecycle tracking, or physical safety certification.

Do not claim those capabilities until implemented and tested.

## 10. Immediate next engineering work

1. Review and freeze the task-contract state machine.
2. Define RIM-1 component metadata and interface acceptance tests.
3. Build a minimal structural-bay simulation fixture with one carrier, one positioning device, one manipulator, and one independent inspection process.
4. Reproduce RAMP and LABIT-relevant baselines where licensing and fixture availability permit.
5. Add fault injection and replay before increasing autonomy.
6. Keep simulation, hardware, and field evidence in separate result classes.

## 11. Non-goals

- A humanoid-only construction strategy.
- An unconstrained AI controlling heavy machinery.
- Replacing certified machine safety with AI, blockchain, or digital twins.
- Claiming that Antarctic ISRU or a permanent city is legally approved.
- Treating rendered visuals, simulation, unit tests, or CI success as physical qualification.
- Claiming SOTA superiority before controlled, reproducible comparisons.
