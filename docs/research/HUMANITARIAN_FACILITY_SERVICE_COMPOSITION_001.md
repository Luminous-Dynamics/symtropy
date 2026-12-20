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


## Related work and current comparison baselines

This work enters an active research area. It must not claim to invent multi-infrastructure resilience or whole-of-event modelling.

- **Brunner, Skipper and Logan (December 2026), “Estimating whole-of-event consequences in interdependent infrastructure systems,” Reliability Engineering & System Safety 276, article 112894.** The paper models time-dependent cascades and recovery across electricity, water and wastewater networks, reporting disruption duration, service restoration and spatial disparities. This directly reinforces the need to reuse Symtropy #3894/#1739 and to evaluate full service trajectories rather than a static dependency diagram. DOI: https://doi.org/10.1016/j.ress.2026.112894
- **“A resilience assessment framework for healthcare systems considering water electricity and transportation system failures” (Journal of Safety Science and Resilience, online 10 January 2026).** It considers water, electricity and transport interdependencies, uses a demand-perspective supply/demand ratio and accessibility indicators, and identifies vulnerable nodes. These are useful comparison measures; our distinct contribution is the facility mission profile, cross-owner evidence binding, non-compensatory service outcomes, local repair/federation and explicit evidence/authority ceilings. DOI: https://doi.org/10.1016/j.jnlssr.2026.100288
- **“A systemic framework for the assessment of water resilience in healthcare facilities” (International Journal of Disaster Risk Reduction, September 2026, article 106313).** This examines cascading water risks across hospital units and clinical/support functions. It is a direct water-resilience related-work item, not something to duplicate in this profile layer. DOI: https://doi.org/10.1016/j.ijdrr.2026.106313
- **NLR REopt V3** remains the techno-economic optimization baseline for energy generation, storage, resilience and performance. The composition layer must consume REopt or Symtropy energy-owner outputs, not substitute a simplistic energy screen. https://developer.nlr.gov/docs/energy-optimization/reopt/v3/
- **FMI 3.0 Co-Simulation** provides a possible future interface for heterogeneous domain models, including event mode, intermediate updates, early return and variable communication steps. FMI does not specify the co-simulation master algorithm; time synchronization, rollback, conservation and determinism must be tested by the integrating runtime. https://fmi-standard.org/docs/3.0/
- **NIST emergency-response robot test methods** provide repeatable task-level measures for maneuvering, mobility, dexterity, sensing, endurance, communications and logistics. A FieldWorks task-value benchmark must layer human workload, service impact, interventions and lifecycle cost on top; it must not replace NIST physical capability testing. https://www.nist.gov/programs-projects/emergency-response-robots

## Benchmark design: what would demonstrate a real advance

The evaluation must compare identical demand, mission window, hazard/event bytes, domain-model revisions, resource budgets, local operating rules and evidence classes. Preserve specialist model outputs and report their versions. Candidate baselines:

1. Specialist/siloed planning with post-hoc facility composition.
2. Existing Symtropy service cascade and deterministic timeline owners, with the facility profile used only as the application input.
3. Local autonomous modules with declared manual fallbacks.
4. Shared-resource facility topology with explicit common-cause domains.
5. Evidence-bound composition profile with the same owner-native outputs and service contracts.

Report separate, non-compensatory outcomes:
- service-hours lost and restoration-time distributions for each service;
- demand/supply ratio or unmet demand by declared point of use;
- quality-admitted delivered volume, never raw volume alone for potable-water claims;
- qualified cold-chain envelope excursions;
- outage/accessibility constraints, including blocked transport and repair access;
- worst-site and cohort results, service floors and inequality;
- common-cause and repeated-shock consequences;
- repair time, spare/technician availability and repeat failures;
- model runtime, resource/communications budget, uncertainty and missing evidence.

No scalar “facility resilience score” may hide a service-floor failure. A profile that lacks owner outputs must remain incomplete. A missing quality assessment must produce zero potable-water credit. A simulation must never be promoted to measured or independently verified evidence.

For a genuine improvement claim, compare the proposed composition layer to the strongest applicable existing method under matched inputs. Report ties and incumbent wins. Use paired scenario sets, multiple hazard seeds, sensitivity analysis, calibration/validation splits where measured data exists, and uncertainty intervals. Do not tune on the held-out challenge set.

## Paradigm shifts and research hypotheses

1. **Facility mission contracts, not equipment catalogues:** begin with locally governed service obligations, then bind compatible specialist hardware/models.
2. **Temporal outcomes, not static readiness:** report service loss, degraded operation, recovery and repeat shock trajectories.
3. **Non-compensatory assurance:** power surplus cannot compensate for unsafe water or failed cold chain; each mandatory service has its own floor and evidence state.
4. **Evidence-bound composition:** a dependency is only as strong as its owner-native evidence, calibration, scope, freshness, intended-use admission and authority.
5. **Local-first capability:** the facility can continue safely without WAN; reconciliation is explicit and never fabricates missing history.
6. **Human/robot assistance measured by service impact:** an autonomous task is not beneficial if it consumes protected resources or interrupts a critical service.

These are research hypotheses and architectural goals, not demonstrated SOTA improvements.


## T0.1 owner/use-binding hardening

The T0.1 fixture separates potable drinking water from water intended for clinical sanitation. The sanitation service references the whole-chain sanitation owner (#4902); water for sanitation remains a distinct non-potable, use-specific service and is not credited without its own use-quality assessment.

For every water service, the intended-use reference on the service must exactly match the assessment intended-use reference. A future admitted assessment must be bound to the exact output receipt and contract revision of its declared Mycelix quality owner. A work-item URL or non-empty opaque reference alone is not a quality admission.

The T0 schema is synthetic-only. Owner bindings remain REFERENCE_ONLY; measured/independently verified service evidence, attached owner receipts and use-quality admission are rejected in this T0 profile. A later measured profile requires a separately versioned schema and owner-authenticated adapter, not a mutation of this synthetic fixture.

Additional adversarial cases cover measured-evidence promotion, attached synthetic receipts, unbound potable-quality assertions, intended-use substitution, sanitation-owner misbinding and non-potable use without quality admission.


## T0 companion facility fixtures

The T0 corpus now includes three separate, generalized synthetic facility classes under the same schema and claim ceiling:

- `humanitarian_clinic_synthetic_v0.1.json` — primary-care clinic with critical power, potable drinking water, cold chain, sanitation and communications.
- `humanitarian_community_water_point_synthetic_v0.1.json` — pump/auxiliary power, drinking water at a declared collection point, local communications and repair support.
- `humanitarian_temporary_shelter_synthetic_v0.1.json` — critical electricity, drinking water, separate drinking and toilet-flushing water services, sanitation, communications, environmental support and repair support.

Each water service remains use-specific and receives zero credit while quality admission is unknown. Shelter sanitation, environmental support and repair capability remain separate outcomes. The companion profiles are synthetic structural fixtures only; they do not establish population needs, safety thresholds, service capacity, shelter suitability, repair availability or operational readiness. The T0 workflow validates and uploads one deterministic receipt per facility profile.

### T0 companion-profile semantic review

The community water-point and temporary-shelter fixtures use service-floor units that match their declared metric dimensions (fractions for availability/service fractions, hours for repair-support duration, occupant-hours for protected occupancy). The shelter's sanitation dependency is explicitly linked to a separate non-potable toilet-flushing water service; personal-hygiene water is not used as a proxy for sanitation functionality. Both toilet-flushing water and sanitation remain independently uncredited while their respective use-quality and downstream-disposition evidence is unknown.
