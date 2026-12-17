# HUMANITARIAN-FACILITY-SERVICE-COMPOSITION-001

**Status:** T0 application profile and semantic validator; synthetic fixture only.  
**Tracking:** Symtropy issue [#8134](https://github.com/Luminous-Dynamics/symtropy/issues/8134).  
**Branch:** `research/humanitarian-facility-service-composition-v0-1`.

## Purpose and research question

Define a reusable composition profile for humanitarian clinics, community water points, temporary shelters and other essential community facilities.

The unit of analysis is the time-resolved service delivered at declared points of use—not installed assets, nominal nameplate capacity or a single facility-readiness score.

For a declared facility mission, service population/demand basis and disturbance envelope: **does evidence-bound composition of specialist systems preserve and restore essential services more reliably and equitably than siloed subsystem planning, without hiding unknowns, transferring authority or allowing one service surplus to compensate for another service failure?**

## Composition boundary: reuse existing owners

This programme owns only the facility mission/profile, cross-owner binding references, non-compensatory outcome vector and reusable application fixtures. It does not create another domain solver, asset/GIS registry, measurement authority, provenance ledger, event runtime, optimizer or robot controller.

| Concern | Existing owner | Reuse boundary |
|---|---|---|
| Interdependent infrastructure service cascades | Symtropy [#3894](https://github.com/Luminous-Dynamics/symtropy/issues/3894) | Typed dependency propagation and service-consequence trajectories |
| Deterministic timelines, resource conservation and recovery | Symtropy [#1739](https://github.com/Luminous-Dynamics/symtropy/issues/1739) | Event ordering, resource transitions, interventions and stable recovery |
| Local-first four-scope federation | Symtropy [#6214](https://github.com/Luminous-Dynamics/symtropy/issues/6214) | Site/community/municipality/city coordination and authority |
| Point-of-use water service continuity | Symtropy [#5364](https://github.com/Luminous-Dynamics/symtropy/issues/5364) | Use-specific service, quality admission and water buffers |
| Whole-chain sanitation | Symtropy [#4902](https://github.com/Luminous-Dynamics/symtropy/issues/4902) | Sanitation throughput and safe downstream disposition |
| Unoccupied integrated-service test cell | Symtropy [#4531](https://github.com/Luminous-Dynamics/symtropy/issues/4531) | Staged physical integration and qualification |
| Human field-capability systems | Symtropy [#8081](https://github.com/Luminous-Dynamics/symtropy/issues/8081) | Carried/cached/resupplied personal and team capability; not facility utilities |
| Education-facility WASH | Symtropy [#8088](https://github.com/Luminous-Dynamics/symtropy/issues/8088), [PR #8090](https://github.com/Luminous-Dynamics/symtropy/pull/8090) | School-specific adapter; do not copy learner/cohort records |
| Raw water observations vs standards-bound assessment | Mycelix [#6100](https://github.com/Luminous-Dynamics/mycelix/issues/6100) | Preserve observation / assessment / certification / authorization separation |
| Instrument capability, measurands, uncertainty and timebase | Mycelix #6034, #6029, #6048, #6054, #6057 | Measurement authority and evidence applicability |
| Identity and provenance | Existing Mycelix owners | No second trust or asset ledger |
| Energy and hydraulic reference models | NLR REopt; EPANET/WNTR; existing Symtropy owners | Specialist baselines and domain outputs, not reimplemented here |

An issue/work-item reference is not an output receipt. An attached output receipt is not a physical measurement. A structurally valid profile is not an engineering-ready design.

## Paradigm shift

Move from:

`installed assets + nominal capacity -> facility readiness`

to:

`facility mission + named point-of-use services + owner-native evidence + dependency/event composition -> separate service trajectories, floors, uncertainty and unresolved obligations`

A clinic does not have "90% resilience" if power is available but water is unsafe, or its cold-chain appliance leaves its qualified operating envelope. Service outcomes are typed and non-compensatory. There is no single scalar readiness or resilience percentage.

## T0 profile contract

The versioned profile binds:
- facility type, generalized scope and revision; the facility/GIS owner remains authoritative;
- mission horizon, interval and timebase;
- aggregate demand basis only; no patient, beneficiary, household or volunteer records;
- named service types, intended uses, units and points/zones of use;
- owner-native work-item references and, only when available, pinned output contract/receipt references;
- typed service dependencies and failure-domain references;
- service-floor metric, unit, time window, threshold value and threshold source;
- use-specific water-quality admission and exact appliance-qualified cold-chain envelope;
- operator, spares, repair and restoration assumptions;
- accountable service owner, competent authority, community decision, grievance/correction route and privacy profile;
- safe degraded mode and human fallback;
- a fixed claim ceiling.

Unknown/stale/missing evidence stays UNKNOWN / NEEDS_EVIDENCE. Potable water receives zero service credit unless the exact source/use assessment is admitted by the water evidence owner. Cold-chain service remains unassessed without the exact qualified appliance envelope.

## Non-compensatory outcome vector

Report per service, never as a weighted composite:
1. Electricity: load-side energy and time-resolved critical-load service, including kW limits, SOC, reserve and recovery evidence.
2. Water: demanded/delivered/stored/unmet volume by intended use, with point-of-use pressure/flow where relevant; no potable credit without exact quality admission.
3. Cold chain: degree-hours outside the exact qualified appliance envelope and recovery.
4. Sanitation: throughput and safe downstream treatment/disposition.
5. Communications: local availability, outage duration and offline/store-and-forward reconciliation.
6. Shelter/environment: protected occupant-hours only where applicable physical evidence exists.
7. Repair: diagnosis-to-verified-return-to-service time, qualified operator/parts availability and recurrence.
8. Distribution: worst-site/cohort service, minimum service floors and inequality.
9. Lifecycle/logistics: carried, cached, regional and resupply burdens reported separately.

## Matched comparison protocol

Use the same mission, service contracts, demand/event bytes, model revisions, service floors, evidence classes, resource budgets and horizon for:
- siloed specialist plans composed after subsystem analysis;
- locally autonomous modules with manual fallback;
- shared-resource configurations with explicit common-cause domains;
- federated repair/resupply with site-held critical spares;
- evidence-bound facility composition.

Consume owner-native outputs. Do not replace REopt, EPANET/WNTR, qualified cold-chain models, sanitation models, or the existing cascade/event runtimes. Record runtime/budget, input versions, uncertainty, missingness, abstention and all failures. Preserve ties and incumbent wins.

## Synthetic challenge families

Grid outage; grid plus water-source/treatment interruption; unadmitted potable water; cold-chain envelope violation; common-bus/pump/communications common-cause failure; repeated shock before stable recovery; unavailable technician/spare; site/community/municipal partition; stale, duplicated, conflicting or revoked evidence; unequal service at distribution points; manual fallback; late correction with targeted invalidation; and a robot-proposed maintenance action that interrupts a protected service.

All T0 quantities/events are synthetic unless explicitly sourced and evidence-classed. Public fixtures must not contain exact clinic/shelter coordinates, patient data, beneficiary identities or conflict-sensitive logistics.

## T0 acceptance targets

- 100% known-answer agreement on frozen synthetic fixtures.
- Zero false service-floor passes when owner output, quality, calibration, authority or relevant evidence is missing.
- Zero cross-use potable-water credit without admitted source/use assessment.
- Zero authority escalation from forecasts, optimizers, Symthaea proposals or federation records.
- Every declared in-scope dependency is represented or disposition is INCOMPLETE/UNKNOWN.
- 100% preservation of per-service and worst-site outcome vectors; no compensatory scalar pass.
- Correct targeted correction/revocation propagation, with no unrelated-branch invalidation.
- Identical input bundle and deterministic profile reproduce the same T0 disposition.

These are software/contract targets only. Physical targets require a site-specific design basis, admitted metrology, professional review, safe unoccupied test cell and independent reference methods.

## Implementation and claim ceiling

T0 adds a JSON Schema, privacy-minimized synthetic clinic fixture, duplicate-key-aware schema/semantic validator, adversarial unit tests and exact-head CI workflow. It does not execute the energy, hydraulic, water-quality, sanitation, cold-chain, cascade, federation or robotics models. Exact owner output contracts must be pinned before adapters are implemented.

A T0 pass establishes profile structure and selected semantic invariants only. It is not an operational facility design, engineering approval, potable-water certification, medical advice, regulatory compliance, partner endorsement, field reliability result or SOTA win. No autonomous switching, water release, clinical decision, sensitive location disclosure, beneficiary tracking or physical work authorization is created.
