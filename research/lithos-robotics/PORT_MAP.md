
# LITHOS Robotics — Public Repository Port Map

**Status:** proposed ownership map, based on public repository inspection on 2026-12-17.  
**Scope:** public repositories only. The private monorepo is intentionally excluded.

## 1. Canonical home

The LITHOS Robotics programme specification, benchmark protocol, RIM-1 interface concept, and task-contract proposal live in the public Symtropy repository, under research/lithos-robotics/.

This keeps the engineering design and simulation work close to the existing Symtropy robotics bridge without prematurely creating a separate repository or duplicating the entire city concept.

## 2. Destination map

### Symtropy — physical simulation and engineering benchmark

**Port:**
- structural-bay and construction-site simulation fixtures;
- robot platform kinematics and collision envelopes;
- component and connection models;
- assembly / disassembly task graph;
- multi-agent coordination and replay;
- fault injection;
- LITHOS-ARC benchmark harness and run manifests.

**Do not port yet:**
- unvalidated structural material models;
- real actuator control loops;
- Antarctic site geology or city-wide masterplan data;
- certified safety logic.

Current public baseline includes symtropy-robotics-bridge-core, RoboticAgent, MotorPlanner, PlatformType, and JointSafetyAuthority. The existing UniformGainPlanner is a scalar broadcast baseline, not a construction controller.

### Symthaea — cognitive planning and diagnosis

**Port when justified by an interface and benchmark:**
- construction task decomposition;
- task scheduling and replanning;
- perception-to-world-model hypotheses;
- anomaly detection and fault diagnosis;
- operator-facing explanations and uncertainty reports.

**Boundary:** Symthaea may propose or revise plans, but it must not grant its own authority or bypass deterministic safety limits. Do not make consciousness metrics or Phi thresholds a prerequisite for physical safety.

### Sol Atlas — geospatial and spatial state

**Port:**
- terrain / site layers and coordinate reference metadata;
- survey observations and uncertainty;
- geological and environmental evidence references;
- structure and component spatial registration;
- as-built versus design geometry comparison;
- inspection coverage and change detection.

The current public sol-atlas-leptos repository describes a planetary energy-transition visualization. A LITHOS site model should be a distinct domain layer or companion module, not a claim that the current globe application already provides construction-grade GIS or geotechnical analysis.

### Mycelix — identity, authority, provenance, and lifecycle

**Port after schema review:**
- robot and operator identities;
- scoped task authorization;
- component passports and custody history;
- signed work receipts;
- independent verifier attestations;
- maintenance, reuse, and disposition records.

Mycelix's public README identifies much of the wider system as pre-alpha and distinguishes unit tests from real multi-agent integration coverage. Treat it as an authority/provenance research substrate, not a production safety controller or certified construction ledger.

## 3. Interface contracts between systems

| Producer | Consumer | Contract |
|---|---|---|
| Sol Atlas | Symtropy | versioned spatial scene, frames, uncertainty, geometry references |
| Symtropy | Symthaea | simulation outcomes, constraints, task feasibility, uncertainty |
| Symthaea | Symtropy / robot adapter | proposed task plan with explicit preconditions and plan hash |
| Mycelix | task orchestrator | scoped authorization and revocation state |
| Robot adapter | evidence store | timestamped observations, command trace, component and tool identity |
| Independent verifier | Mycelix / task orchestrator | acceptance or rejection with measurement references |

All cross-system payloads need schema versions, stable IDs, units, coordinate frames, timestamps, provenance, and explicit uncertainty semantics.

## 4. Port order

1. Keep the programme docs in Symtropy.
2. Implement a simulation-only component and task fixture in Symtropy.
3. Define stable spatial scene and component identity schemas before Sol Atlas integration.
4. Define task-plan input/output contracts before Symthaea integration.
5. Define authority and evidence schemas before Mycelix integration.
6. Add hardware adapters only after simulation fixtures and safety boundaries are reviewed.

## 5. Repository hygiene

- Public repositories and public documentation only.
- Do not copy private monorepo files or private implementation details.
- Keep changes focused and branch-scoped.
- Pin the base commit and report the resulting commit SHA.
- Do not weaken CI gates or represent queued/skipped checks as passes.
- Do not claim simulation, hardware, or field validation without corresponding artifacts.
