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


## Benchmark protocol and external baseline crosswalk (T0.4 planning)

### What is being compared

CRF is an application/composition layer. It is not a competing hydraulic, electrical, clinical, sanitation or shelter-physics solver. Compare it on whether it preserves semantics, evidence boundaries, authorities and per-service outcomes when specialist outputs are composed into one facility mission.

### External standards and specialist baselines

| Reference | What it legitimately provides | CRF comparison boundary |
|---|---|---|
| WHO/UNICEF WASH FIT, 2nd edition (2022) | Risk-based continuous improvement for healthcare water, sanitation, hand hygiene, environmental cleaning, healthcare waste and selected energy/building-management elements. | Preserve WASH FIT assessments and actions; evaluate time-resolved service continuity and evidence binding. WASH FIT is not a hydraulic or energy solver. |
| Sphere Handbook (2018) | Humanitarian Charter, Protection Principles, Core Humanitarian Standard and minimum standards for WASH, food/nutrition, shelter/settlement and health. | Use applicable standards as normative/service requirements, with local applicability review. Sphere is not a facility simulation engine. |
| NIST lifeline resilience (2026) | Research on interdependent water, wastewater, electric power, fuel, communications and transportation service continuity and recovery; identifies need for more consistent system-level guidance. | Treat cross-sector service objectives, recovery and organizational action as the key research gap; do not claim this profile alone closes it. |
| EPA WNTR 1.5.0 / EPANET | Water-distribution network hydraulics and resilience simulation. | Consume the exact model outputs and validation envelopes; assess delivered water service and quality admission separately. |
| NLR REopt API v3 / REopt.jl | Techno-economic optimization for building, campus, community and microgrid energy systems. | Consume optimal system options and energy trajectories; test whether critical facility services are actually met. |
| OGC SensorThings API 2.0 (published 30 November 2026) | Open, geospatial sensing/observation and measurement-context interoperability aligned with OGC/ISO observation concepts. | Use as a read-only observation exchange route; it does not itself certify calibration, admissibility, safety or action authority. |
| ISO 37123:2019 (confirmed current in 2025) | Comparable city/municipal resilience indicators. | Map facility outcome vectors to municipal indicators without replacing the facility-level time-series evidence. |
| OCDS / OC4IDS 0.9.5 | Structured disclosure of public contracting and infrastructure project lifecycle information. | Connect project, contract and amendment records to verified commissioning/service outcomes; schema validity is not evidence quality. |

Official references:
- WHO WASH FIT: https://www.who.int/publications/i/item/9789240043237
- Sphere Handbook: https://spherestandards.org/handbook/
- NIST, *Advancing Resilience Across Lifeline Infrastructure Systems* (29 September 2026): https://www.nist.gov/publications/advancing-resilience-across-lifeline-infrastructure-systems-need-consistent-guidance
- EPA WNTR: https://usepa.github.io/WNTR/
- NLR REopt API: https://developer.nlr.gov/docs/energy-optimization/reopt/
- OGC SensorThings API 2.0 announcement (30 November 2026): https://www.ogc.org/announcement/sensorthings-api-version-2-0-standard/
- ISO 37123:2019: https://www.iso.org/standard/70428.html
- OC4IDS schema reference: https://standard.open-contracting.org/infrastructure/latest/en/reference/
- OCDS: https://www.open-contracting.org/data-standard/

### Matched benchmark arms

Every arm receives the same facility profile, service demands, model revisions, exogenous event trace, resource budget, evaluation horizon and observation/information budget:

1. **B0 — Asset/readiness baseline:** asset inventory, static capacity and a conventional readiness checklist. Diagnostic only; it is expected to miss time-dependent failures.
2. **B1 — Siloed specialist plans:** each domain is optimized independently; outputs are joined after optimization.
3. **B2 — Best-of-breed manual orchestration:** existing specialist tools and competent human coordination, using the same evidence and resources.
4. **B3 — Local-first service modules:** local operation and explicit manual fallback under loss of cloud/upstream connectivity.
5. **B4 — Shared-resource/hybrid architecture:** shared pumps, buses, inverters, storage, communications and common-cause dependencies are represented once and tested.
6. **B5 — Federated repair/resupply:** local spares, regional crews, logistics constraints, opt-in resource offers and explicit authority boundaries.
7. **B6 — Evidence-bound composition:** owner-native outputs are joined through exact revisions, use-specific admission, time semantics, uncertainty and revocation dependencies.
8. **B7 — Perfect-information oracle:** tiny-suite upper bound only. It sees the frozen hidden state and is never represented as an implementable policy.

No arm may receive privileged future events, hidden ground truth, extra repair resources or different model revisions unless the difference is explicitly the experimental treatment.

### Outcome vector and metric definitions

Report a per-service, per-zone and per-facility outcome vector. Never collapse a mandatory service breach into a compensating readiness percentage.

| Dimension | Primary metrics |
|---|---|
| Service continuity | Demand, delivered, unmet and stored quantities by interval/use; first floor breach; hours below floor; integrated service deficit; time to first and stable restoration. |
| Potable/non-potable water | Delivered litres at named points, pressure/flow where applicable, source identity, intended-use profile, quality disposition and zero-credit state when unadmitted. |
| Energy | Load-side kWh and critical-load intervals served; storage state/usable reserve and common-cause dependencies from the energy owner. |
| Cold chain | Degree-hours outside the exact appliance-qualified envelope; no generic universal temperature limit. |
| Sanitation | Declared sanitation uses served and safe downstream treatment/disposal evidence, separate from flush-water availability. |
| Shelter/environment | Protected occupant-hours only where qualified physical/environmental evidence and a competent threshold owner exist; otherwise UNKNOWN/NOT_ASSESSED. |
| Repairability | Detection/diagnosis time, access delay, technician skill, spare/consumable availability, repair time, post-repair verification and repeat failure. |
| Distribution/equity | Worst service zone/site, p10/p50/p90 service by declared aggregate cohort, longest deprivation duration and cross-zone displacement. No identifiable beneficiary records. |
| Evidence integrity | False service-floor passes, stale/revoked inputs, exact revision/digest reconstruction, unit/time/use preservation, abstention and targeted invalidation. |
| Governance | Unauthorized authority transitions, consent/revocation handling, grievance/correction completeness and local operation during federation partition. |
| Lifecycle/logistics | Capital and operating cost, maintenance labour, carried/cached/resupply burden, replacement parts, downtime and environmental effects where evidence supports them. |

### Statistical and benchmark-integrity protocol

- Freeze scenario, facility, event, model, policy, resource, observation and scoring digests before evaluation.
- Use paired trials: every arm receives byte-identical exogenous events, initial conditions, model revisions, resource constraints and evaluation windows.
- Split by scenario family, facility class, topology, hazard sequence and time period; do not rely on random row splits of near-duplicate time-series windows.
- Preserve positive, valid-failure, malformed-input, stale-evidence, revocation, common-cause and authority-negative controls.
- Use an independently implemented exact oracle for small DAG/resource cases. Candidate and oracle must not share the same core evaluator implementation.
- Keep deterministic reference cases separate from stochastic model ensembles. Choose stochastic sample counts using a declared precision/power criterion; publish intervals and calibration diagnostics.
- Record all abstentions, blocked cases, invalid inputs, timeouts and missing owner outputs. They cannot be silently dropped from denominators or counted as zero service demand.
- Retain all candidate outputs and incumbent wins/ties. Publish per-scenario results, Pareto fronts and worst-case outcomes.
- Run ablations for provenance/validity, common-cause modelling, local fallback, repairability, uncertainty and distributional constraints to identify which composition mechanisms contribute value.

### Proposed qualification gates (targets, not achieved)

- 100% exact known-answer agreement on frozen synthetic oracle cases.
- Zero critical false-positive service passes when required quality, calibration, authority, owner receipt or applicability evidence is absent.
- Zero potable/non-potable cross-use credit and zero unknown-to-healthy/available coercions.
- Zero unauthorized authority escalations or model-originated physical actions.
- 100% preservation of declared in-scope service dependencies, or an explicit UNKNOWN/INCOMPLETE disposition.
- 100% preservation of per-service and worst-site outputs; no compensatory scalar pass.
- 100% exact paired-input digest equality across benchmark arms.
- 100% exact parent revision/digest reconstruction for claims that are declared review-eligible; corrections/revocations invalidate affected descendants only.
- Deterministic replay for frozen deterministic fixtures; stochastic claims carry seed, distribution, sample count and uncertainty interval.
- A superiority claim requires a pre-registered primary endpoint, comparison with the strongest applicable baseline, independent evaluation and a practically meaningful improvement without violating any hard service/evidence/governance gate. Otherwise report a tie, trade-off or incumbent win.

### SOTA boundary

CRF should not claim to outperform WNTR on hydraulics, REopt on energy optimization, WASH FIT on its normative quality-improvement role, Sphere on humanitarian standards, SensorThings on observation interoperability, or ISO 37123 on city indicator definitions. Its testable differentiator is the **evidence-qualified, non-compensatory composition of owner-native service outcomes through time**, including repair, distribution, uncertainty, governance and change invalidation. T0 validates only synthetic profile/contract conformance; T1/T2/T3/T4 gates remain separate.


## Cold-chain and critical-power evidence boundary

The clinic cold-chain service is a **service-trajectory consumer**, not a new refrigeration model. It is linked to Symtropy #3894 only for time-dependent service consequence composition. Electrical service outputs are linked to Symtropy #3418; federation/authority coordination remains with #6214. The repository search did not identify a dedicated, qualified vaccine-refrigeration/medical-cold-chain dynamic model owner. Do not silently assign that role to Power Fabric or create a duplicate cold-chain solver inside this profile.

External normative/device references:
- WHO IMD-PQS E003 refrigerators/freezers: https://extranet.who.int/prequal/immunization-devices/e003-refrigerators-and-freezers
- WHO IMD-PQS E006 temperature-monitoring devices: https://extranet.who.int/prequal/immunization-devices/e006-temperature-monitoring-devices

E003 distinguishes appliance technologies and power-interruption holdover. Its current reference describes some non-lined compression units as maintaining below +8°C for at least four hours under specified hot-zone conditions, while many ice-lined refrigerators can maintain acceptable temperature for at least 20 hours without power; other designs differ. These are product-category descriptions, not generic guarantees for an arbitrary refrigerator. E006 describes monitoring/logging devices; an alarm or a device listing is not a commissioned temperature record.

Consequences for the profile:
- A grid/power outage is a dependency event, not an automatic cold-chain service failure. The actual trajectory depends on exact appliance model/revision, validated load/storage configuration, ambient envelope, power history, holdover state, sensor placement/temperature mapping, continuous logger record, freeze exposure, calibration/applicability and approved product-specific excursion procedure.
- The cold-chain threshold and qualified envelope remain NOT_SET / UNKNOWN until the exact programme/use profile and appliance output are pinned. No generic 2–8 °C threshold is inferred by T0.
- A WHO PQS E003/E006 reference is normative/device context only. It does not substitute for exact as-installed equipment identity, commissioning/temperature mapping, sensor calibration, current logger evidence, or competent vaccine/programme disposition.
- The cold-chain service owner in T0 is the service-trajectory composer (#3894), not the power-federation owner. The actual specialist refrigeration evidence provider remains an explicit owner gap.
- Communications delivery remains UNKNOWN in T0; #6214 owns local-first telecom service continuity, partition behaviour and federation scope, but no exact owner output receipt is attached. Lower-level radio/access-network physical performance is not inferred.
- T0 physical electricity outputs reference #3418, which owns grid/island/black-start and critical-load qualification. Owner bindings remain REFERENCE_ONLY with no output receipts or physical claims.


## T1 cold-chain service qualification protocol (proposed)

Follow-on adapter/benchmark work is tracked in [HEALTH-COLD-CHAIN-SERVICE-ADAPTER-001 #8298](https://github.com/Luminous-Dynamics/symtropy/issues/8298). This facility PR supplies only the T0 negative/unknown semantics; #8298 owns the bounded T1 input/output contract and qualification corpus.

### Normative/product references are not measured service evidence

WHO IMD-PQS E003 covers vaccine refrigerators/freezers and their distinct appliance technologies, energy sources and holdover characteristics. E006 covers temperature monitoring devices, event loggers and equipment-monitoring systems. The current E006 page states that all vaccine refrigerators require at least Level 1 equipment monitoring; its 2026 transition calls for EMS across all vaccine refrigerators. These are device/product requirements and monitoring conventions, not proof that a particular installed unit has been commissioned correctly or maintained within range.

WHO references:
- E003: https://extranet.who.int/prequal/immunization-devices/e003-refrigerators-and-freezers
- E006: https://extranet.who.int/prequal/immunization-devices/e006-temperature-monitoring-devices
- E006 logger / EMS specifications include DL01, EM01, DS01 and product-specific verification protocols, listed on the E006 page.

E003 illustrates why the benchmark must use a declared appliance model: some non-lined compression products have a stated minimum holdover under specified conditions of four hours, while many ice-lined designs can maintain acceptable temperature for at least 20 hours without power; other models and designs have different envelopes. These values must not be converted into universal holdover assumptions.

### Required frozen context-of-use bundle

Every T1 cold-chain trajectory binds:

1. Exact appliance manufacturer, model, variant, serial/asset identity, firmware/controller revision, PQS product ID/status where applicable, manufacture date and maintenance/repair history.
2. Exact use profile and responsible immunization/clinical programme, product manufacturer's labelled conditions, freeze sensitivity, load/stock arrangement and approved excursion/disposition procedure. A vaccine cold-chain envelope must not be generalized to all medicines or biologics.
3. Commissioning and temperature-mapping report for the installed appliance, including loading configuration and sensor positions covering mapped warm/cold points; retain the exact profile revision and source artifact digest.
4. Raw temperature/event logger records, logger identity/revision, timebase/clock state, data completeness/coverage, placement, calibration/capability evidence where applicable, alarms and backup readings. Missing logger intervals stay UNKNOWN; interpolation cannot be silently promoted to observation.
5. Energy inputs: actual power-source trace and voltage/quality where required, appliance-specific electrical draw, backup/solar/battery configuration, usable energy and common-cause dependencies from #3418 and its specialist electrical owners.
6. Ambient/environment profile, door-opening/use pattern, thermal load, airflow/placement and any declared environmental preconditions.
7. Local operator/technician capability, approved contingency steps, spares, escalation route and maintenance/repair/requalification evidence, with #8081 used for capability composition rather than invented technician availability.

### Frozen T1 matched trials

On a safe unoccupied test arrangement with thermal surrogate loads—not clinical stock—compare the exact same initial state and byte-identical disturbance traces:

- B0: datasheet/nameplate and power-availability-only classification.
- B1: appliance-specific declared holdover model using the exact manufacturer/PQS product envelope.
- B2: instrumented independent logger time-series plus appliance/commissioning evidence.
- B3: evidence-bound composition of power, appliance, logger, maintenance and use-specific programme outputs.

Stress families include mains loss at different thermal states and ambient conditions; repeated/intermittent power; brownout or out-of-envelope supply where safe and approved by the test protocol; power restored before thermal recovery; logger battery/data-path loss; clock reset/time drift; stale or missing records; sensor relocation; door/load changes; freeze event; and repair followed by incomplete requalification. Electrical and thermal challenges require a qualified test facility and an approved risk assessment.

### Outcomes and anti-shortcut metrics

Report separately:

- degree-hours above and below the exact product/use-specific qualified envelope;
- freeze-exposure duration/events and any other product-specific excursion predicate;
- time from outage to first envelope breach, not nominal runtime-to-empty alone;
- actual holdover and thermal recovery time, with model error against independent instrumentation;
- temperature-record coverage, missing intervals, timestamp monotonicity and uncertainty;
- alarm detection delay, false/missed alarms and independent evidence-path common causes;
- repair diagnosis, access, parts delay, repair duration and post-repair remapping/requalification;
- service disposition: `QUALIFIED_FOR_DECLARED_USE`, `EXCURSION_PENDING_COMPETENT_DISPOSITION`, `NOT_QUALIFIED`, `UNKNOWN` or `NOT_ASSESSABLE` according to owner-defined rules; CRF must not adjudicate whether affected vaccine/medicine stock may be used.

Proposed gates, to be preregistered with the specialist owner before physical testing:
- zero false-positive `QUALIFIED_FOR_DECLARED_USE` when the exact appliance, applicable envelope, logger coverage, authority or required evidence is missing, stale, conflicted or revoked;
- zero generic 2–8 °C inference where the exact product/use profile does not specify that range;
- 100% detection of seeded logger gaps, timebase discontinuity, sensor/profile revision mismatch and missing commissioning/temperature-mapping evidence;
- 100% paired input and event digest equality across benchmark arms;
- thermal prediction error and uncertainty coverage reported against the independent reference, with acceptance limits set from the exact model/use risk and measurement system—not invented by the T0 composition layer.

### Explicit ownership gap

No dedicated Luminous medical-refrigeration/vaccine-appliance dynamic model owner was identified in the current repository audit. #3894 owns service consequence propagation; #3418 owns electrical system qualification; WHO IMD-PQS E003/E006 provide external product/monitoring specifications; Mycelix metrology owners qualify measurement evidence. None of these, alone, is a validated as-installed refrigeration thermal model. T1 therefore requires a specific appliance/model output provider or an independently qualified measured thermal trajectory. Until then, clinic cold-chain status remains NOT_ASSESSED and receives no service credit.

### Research rationale

NIST's 29 September 2026 lifeline-resilience paper identifies a remaining gap in consistent system-level objectives and guidance for interdependent service continuity and recovery. This supports CRF's composition-level focus but does not validate this implementation: https://www.nist.gov/publications/advancing-resilience-across-lifeline-infrastructure-systems-need-consistent-guidance


## Dependency-reference semantics and buffered service (T0/T1 boundary)

In schema v0.1, `depends_on_service_ids` is a **reference inventory only**. It asserts that a relationship is in the declared scenario graph; it does not encode ALL/ANY semantics, thresholds, propagation latency, common-cause closure, physical resource conservation, partial degradation, buffer state or an immediate failure rule. T0 only verifies that referenced IDs exist.

This distinction is essential for service continuity:
- A power outage may not immediately interrupt a cold-chain service while the exact appliance remains within its validated thermal envelope.
- A pump outage may not immediately interrupt point-of-use water while usable, quality-admitted storage and gravity/pressure delivery remain sufficient.
- A communications outage may leave local operation/store-and-forward intact while external synchronization is unavailable.
- A service may degrade partially before it breaches a declared floor; binary healthy/failed propagation is insufficient.

At T1, every dependency used in an executable trajectory must resolve to the existing owner-native dependency semantics and evidence: typed relationship, ALL/ANY or threshold logic, latency, buffer/resource state, failure domain, timebase, valid scope and applicable model revision. Use Symtropy #3894 for service propagation, #1739 for event/resource timing, and the relevant water/power/thermal/communications owner for physical state. A missing or ambiguous relation is `UNKNOWN` / `NOT_ASSESSABLE`, never an inferred immediate failure or an assumed healthy path.

Do not implement a second dependency graph or resource ledger in this profile. The profile stores references; owners provide the executable semantics and receipts.
