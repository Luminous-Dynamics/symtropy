---
title: Shelter Pole-Joint Prototype and Qualification Plan
identifier: SHELTER-JOINT-001
version: 0.1
status: design-brief-physical-execution-blocked
parent_issue: https://github.com/Luminous-Dynamics/symtropy/issues/8081
child_issue: https://github.com/Luminous-Dynamics/symtropy/issues/8083
---

# SHELTER-JOINT-001 — Repairable shelter pole-joint prototype

## Objective

Define and qualify a repairable shelter pole-segment connector / ferrule as the first mechanical field-equipment article. Begin with a component-level engineering definition and blocked test protocol; do not jump directly to a finished tent or field-use claim.

## Research hypothesis

A connector designed for inspectability, replaceable wear surfaces and repeatable restoration may reduce total service burden without degrading structural performance. This is a testable hypothesis, not an established result.

A connector can fail through pullout/slip, bending or local crushing, tube splitting, fatigue, abrasion, contamination, corrosion, misassembly or repair-induced damage. A design that is light but difficult to inspect or restore may be inferior to a slightly heavier design that can be safely repaired and requalified.

## Scope

1. Select a precise shelter archetype and intended environmental/load envelope before dimensioning.
2. Freeze the pole/tube interface, connector role, load path and failure modes.
3. Identify exact commercial controls by product SKU, pole/tube diameter, connector revision and lot. Manufacturer photos or headline specifications are insufficient.
4. Compare a small number of candidate connector concepts only after requirements and manufacturing constraints are known.
5. Define mechanical, environmental, wear and repair endpoints separately.
6. Create a blocked, randomized coupon experiment with predeclared analysis and a separate confirmation stage.
7. Keep complete-shelter testing and field trials behind component and subassembly gates.

## Required measurements

- insertion and removal force;
- axial retention, pullout and slip;
- bending and shear response;
- local crushing, ovalization and tube-end damage;
- cyclic insertion/mating and structural fatigue;
- dimensional drift and fit after cycles;
- corrosion, moisture, temperature and grit-contamination effects;
- glove-compatible handling and misassembly susceptibility;
- inspection and diagnosis time;
- repair/replacement time, tools, skills and spare mass;
- post-repair structural verification and requalification status.

Do not invent acceptance loads. Derive them from the selected shelter architecture, intended service conditions, applicable standard and responsible engineering review.

## Experimental discipline

Before physical execution, freeze:
- exact shelter archetype and use envelope;
- load path, joint function and controlled drawings;
- exact commercial control and candidate revisions/lots;
- material certificates, process route, tolerances and specimen conditioning;
- test methods and their editions;
- instrument calibration, measurement-system analysis and uncertainty;
- engineering-derived acceptance limits and risk assessment;
- specimen IDs, block structure, randomization and deviation handling;
- responsible test facility and technical approval.

Determine sample size from the primary endpoint, measured variance source, minimum important difference, design structure and confirmation objective. Block known nuisance variables, randomize within blocks, and retain all outcomes—including aborted, invalidated and failed runs.

Screening and confirmation data must remain separate. Do not reuse screening specimens as independent confirmation.

The earlier 2^3 / 27-specimen schedule is a planning illustration only. It is not an approved, powered or authorized test plan.

## Staged gates

1. Material and geometry characterization.
2. Connector coupon tests.
3. Subassembly integration and cyclic/environmental tests.
4. Post-repair requalification.
5. Complete shelter testing against the applicable tent requirements.
6. Field trial only after structural, environmental, safety and other required gates pass.

No human field use is authorized by this specification.

## Composition

- Parent FIELD-CAPABILITY-001 #8081 owns functional units, system boundaries and whole-system comparisons.
- Symtropy GAUGE pilot #8059 may inform relevant rigid-body measurement and comparison practices; it does not qualify this connector.
- Benchmark integrity #8054 owns holdout and leakage controls.
- Replay determinism #8075 owns the simulation replay contract.
- EV carrier serviceability #6321 provides a phase-separated repair-evidence pattern only; EV-specific assumptions do not transfer.
- Symthaea ORSE-14 #14429 may prioritize decision-relevant experiments; it cannot authorize testing or release.
- No structural/soft-body physics is added to Symtropy core solely for this study.

## Acceptance

- [ ] Shelter archetype, user/mission profile and environmental envelope frozen.
- [ ] Connector function, load path and failure modes documented.
- [ ] Exact commercial control(s) selected and revision/lot recorded.
- [ ] Candidate geometry/material/process definitions controlled.
- [ ] Test methods, instruments, calibration and measurement uncertainty frozen.
- [ ] Engineering-derived acceptance limits and risk review approved.
- [ ] Randomized screening plan and analysis model preregistered.
- [ ] Confirmation protocol separated from screening.
- [ ] Repair and post-repair verification included.
- [ ] All execution outcomes have immutable identifiers and evidence status.

## Claim ceiling

No shelter safety, load-bearing, wind resistance, field reliability, certification or commercial-superiority claim is established by this issue, this specification, synthetic models or unrun test plans.
