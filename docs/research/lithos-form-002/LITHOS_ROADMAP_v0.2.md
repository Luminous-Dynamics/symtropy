# LITHOS — Master Research and Execution Roadmap v0.2

**Date:** 2026-12-20  
**Status:** research programme / staged qualification plan  
**Parent:** FORM-001 / PR #8289  
**Active continuation:** FORM-002 / PR #8302

## 1. Mission

Develop a portable architectural knowledge system that connects generative form, spatial programme, geology, tectonics, climate, cultural meaning, professional evidence, fabrication, lifecycle and operational learning—without replacing the specialist tools or accountable professionals in those domains.

The product is not a style generator and not a substitute for BIM, CAD, engineering analysis or building control. It is the semantic, provenance and decision layer that keeps the important design knowledge connected.

## 2. Current status — December 20, 2026

| Workstream | Current state | Evidence boundary |
|---|---|---|
| FORM-001 | Eight archetypes, 21 identities, three tectonic directions, Great Archive brief and review protocols in PR #8289 | Research specification; no qualified design |
| FORM-002 | Typed rule contract, fail-closed qualification crate, JSON schemas, evidence/provenance models, typed material/programme/decision/geometry models and fixtures in PR #8302 | PASS on exact head 5331600: 9 schema/fixture pairs, rustfmt, 76 Rust tests and strict Clippy; see CI validation receipt |
| ARCH-001 | Nine A1–C3 concept cards, shared programme graph and machine-readable concept dataset | Schematic hypotheses; not scaled plans, CAD geometry or engineering |
| OPT-001 | Multi-fidelity/SOTA protocol with 2025/2026 optimization comparators | Targets proposed; no benchmark run |
| DECISION-001 | Value-of-information search across candidates, claims and fidelity levels; typed Rust query selector, Pareto frontier, authorization-policy reference and checked-in fixture; constrained and decoupled Knowledge Gradient comparators | Query-selection primitive authored; no BO/acquisition model or benchmark run; policy references require host authentication |
| MAT-001 | Geological/material intelligence specification, typed passport model, evidence binding, schemas, exact synthetic slab-nesting corpus and deterministic bottom-left search baseline | Search authored and fixture-linked; Cargo execution pending; no real stock scan or laboratory test |
| LIGHT-001 | Climate morphology specification and room-specific performance classes | No site/weather simulation run |
| CULTURE-001 | Participation, consent, attribution, restricted-knowledge and dissent protocol | No community consultation or endorsement claimed |
| TIME-001 | Digital thread, model calibration, operational monitoring and post-occupancy protocol | No building or operational dataset |
| Portfolio architecture | 21 institutions treated as a civic network with shared/distributed services | No site/city portfolio study |
| Adapter conformance | Geometry/BIM/analysis/material/fabrication adapter boundaries and adoption gates | Third-party engines are unqualified candidates |

## 3. The next execution sequence

### Gate 1 — Reproducible domain core

**Work:** FORM-002  
**Deliverables:**
- compile and test `symtropy-architecture`;
- run Clippy and rustfmt;
- validate JSON schema fixtures;
- add property-based tests for malformed rule inputs, lineage, units and evidence;
- freeze a v0.1 rule/operator catalogue with explicit semantic versioning;
- add candidate/event serialization and migration fixtures.

**Exit:** exact commit builds; all tests and lint checks pass; negative fixtures fail as expected; an independent rerun can reproduce results.

### Gate 2 — Great Archive schematic experiment

**Work:** ARCH-001  
**Deliverables:**
- use the common 19-space programme graph;
- resolve client/archive brief, collection types, growth, staffing and operating model;
- generate equal-fidelity plan/section studies for A1–C3;
- preserve all nine candidate identifiers and design provenance;
- compare public, research, collections and service routes;
- complete preliminary access, circulation, daylight and service screens.

**Exit:** nine comparable schematic candidates, with no concept represented as engineering-qualified. Site and local code are still required for dimensioned plans.

### Gate 3 — Geometry and interoperability adapters

**Work:** ADAPTER-001 / FORM-003  
**Deliverables:**
- build geometry fixtures for planes, arcs, vaults, portals, screens, joints and scan-derived stone components;
- test degeneracy, tolerances, units, topology, round-trip and deterministic replay;
- evaluate CADR against a mature reference geometry kernel;
- evaluate IFCR against official IFC/IDS fixtures and IfcOpenShell;
- record unsupported features and data loss.

**Exit:** a backend passes an explicit feature/test matrix; no third-party tool is promoted based only on a successful example import or build.

### Gate 4 — Climate and material coupling

**Work:** LIGHT-001 + MAT-001  
**Deliverables:**
- define an actual climate/site fixture;
- model room-specific daylight, glare, heat, air quality, ventilation and collection requirements;
- scan or create consented synthetic stone component corpus;
- compare manual and geometry-aware nesting;
- link material passport to cut plans, assembly and repair sequence.

**Exit:** independent simulation/test evidence for a bounded fragment and material stock corpus. A real building remains unqualified.

### Gate 5 — Human and cultural design review

**Work:** CULTURE-001  
**Deliverables:**
- identify relevant local partners and prospective users;
- agree participation, consent, attribution, compensation and restricted-data arrangements;
- run blind interpretation and accessible walk-through reviews;
- record disagreement and design response;
- repeat selected measures post-occupancy if a building is eventually delivered.

**Exit:** participation and permission records are complete for the actual project scope. Attendance is not treated as endorsement.

### Gate 6 — Prototype and lifecycle validation

**Work:** TIME-001 / MAT-001  
**Deliverables:**
- construct a full-scale entrance/arcade/screen/joint fragment;
- measure thermal, moisture, daylight, movement, water ingress and maintenance access;
- verify a removal/repair procedure;
- preserve as-built deviations and calibration records;
- establish commissioning and post-occupancy plan.

**Exit:** physical measurements and as-built records support only the tested fragment; building-level claims wait for construction and operational evidence.

### Gate 7 — Integrated portfolio and measured operation

**Work:** Portfolio-001 / TIME-001  
**Deliverables:**
- test distributed, clustered and hybrid institution networks;
- assess equitable access, shared-service utilization and resilience;
- link as-operated data to design requirements;
- perform a twelve-month post-occupancy review after opening;
- feed generalized, consented lessons back into the grammar.

**Exit:** measured operational evidence and a documented, privacy-respecting learning loop.

## 4. Research questions with highest potential payoff

1. Can semantic grammar reduce the search space without collapsing architectural diversity?
2. Can a provenance graph make every important form/material/assembly decision auditable across the building lifecycle?
3. Can uncertainty-aware sequential optimization achieve >95% fewer high-fidelity evaluations on exact reference cases while retaining ≥99% epsilon-Pareto recall?
4. Can geometry-aware reuse improve qualified material yield by ≥10 percentage points against expert baselines on fixed stock fixtures?
5. Can a multi-scale institution network improve service access and utilization while reducing duplicated built area and lifecycle burden?
6. Can predictions be connected to physical prototype and as-operated evidence without turning a digital twin into a surveillance system?
7. Can cultural meaning remain attributable, plural and permission-governed rather than reduced to universalized symbols?

Each question must have a benchmark or observational protocol before it becomes a claim.

## 5. Resource strategy

Continue with work that can be executed without external runners:
- specifications and schemas;
- synthetic, exact-enumerable fixtures;
- pure Rust domain model and tests;
- candidate datasets and plan/section relationship studies;
- literature comparison and standard mapping;
- static JSON/schema validation;
- test corpora for future backend conformance.

Do not block these tasks on CAD, CFD, FEA, EnergyPlus, Radiance or CI availability. But do not mark specialist analysis, compilation or physical validation as complete when it has not been run.

## 6. Scope discipline

- No site was specified: no true north, topography, geotechnical conditions or local code assumptions are fabricated.
- No archive schedule was specified: no floor areas, stack capacity, humidity/temperature setpoints or occupancy limits are invented.
- No material stock was scanned: no stone property, yield or provenance result is claimed.
- No community was consulted: no cultural authenticity or endorsement is claimed.
- No building was constructed: no operational performance is claimed.
- Every research target is labelled as proposed until measured.

## 7. Definition of success

LITHOS is successful when it produces a reproducible and independently reviewable path from design intent to built and operated outcome, while increasing viable choice, preserving cultural agency, reducing avoidable material loss and making lifecycle trade-offs visible.

It is not successful merely because it generates many models, produces impressive renders, uses AI, or has a large number of schema fields.
