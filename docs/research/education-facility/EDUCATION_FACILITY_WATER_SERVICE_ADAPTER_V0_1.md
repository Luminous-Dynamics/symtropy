# Education-Facility Water-Service Adapter v0.1

**Status:** research / documentation-only integration contract  
**Tracking:** Symtropy [SCHOOL-WASH-SERVICE-ADAPTER-001 #8088](https://github.com/Luminous-Dynamics/symtropy/issues/8088)  
**Sol-Atlas source profile:** [CITY-EDUCATION-FACILITY-PROFILE-001 / PR #1011](https://github.com/Luminous-Dynamics/sol-atlas-leptos/pull/1011)  
**Evidence ceiling:** owner mapping and interface design only; no school, hydraulic model, water quality, regulatory, occupancy, health, or educational outcome is qualified.

## 1. Purpose

This adapter maps a Sol-Atlas / CityMaker education-facility profile to Symtropy's existing water-service evaluation and evidence interfaces.

The evaluation object is **time-resolved water-dependent service at declared school points of use**, stratified by intended use, operating interval and service zone. It is not nominal tank autonomy, a school-wide average, a student-level data product, or a regulatory checklist.

The unit of service credit is:

> A measured or otherwise explicitly classified volume delivered at a named point of use, during a declared interval, with evidence appropriate to the intended use and any required pressure/flow floor.

A litre physically present in storage is not automatically a litre of usable or potable service. Unknown-quality water occupies inventory but receives no potable-service credit.

This is a consumer/integration contract. It does not create another water solver, hydraulic network, facility asset register, GIS/BIM system, water-quality authority, metrology passport, service ledger, school-management system or operational authority.

## 2. Paradigm shift

Replace:

`learner count × nominal daily demand → tank size → outage hours`

with:

`aggregate cohorts + calendar + typed uses + zone-level service floors + source/quality evidence + point-of-use hydraulics → service trajectories with uncertainty and traceable claims`

The key conceptual shifts are:

1. **Inventory → useful service.** Measure delivery at the point and time of use, not only tank level or gross throughput.
2. **Daily averages → temporal demand.** Preserve occupied hours, cleaning windows, holidays, staggered cohorts and after-hours uses.
3. **One facility total → non-compensatory service zones.** Excess supply at one building cannot erase a breach at another.
4. **One water category → use-specific water classes.** Drinking, handwashing, flushing, cleaning and non-potable landscape demand are not interchangeable.
5. **A model result → an evidence-bounded claim.** Separate synthetic, simulated, operator-reported, measured, laboratory-tested, professionally reviewed and regulator-authorized evidence.
6. **Static resilience → recovery trajectories.** Record time to first shortfall, duration below service floors, restoration and stable re-verification.
7. **A single “school score” → a Pareto/service vector.** Safety, quality, access and minimum service floors are hard gates, not benefits that can be offset by cost or energy savings.

## 3. Ownership and composition

| Owner | Owns | Adapter relationship |
|---|---|---|
| **Sol-Atlas / CityMaker** | Facility and site scope, geometry, asset identity, service profile, spatial/functional equivalence and post-occupancy context | Supplies versioned profile and site references; remains authoritative for facility context |
| **Symtropy water-service programme** | Existing T0 arithmetic, water/service accounting, treatment and pump benchmarks, scenario evaluation | Consumes typed inputs; no duplicate evaluator |
| **Symtropy hydraulic/network specialists** | EPANET/OWA-EPANET and qualified network hydraulic models, pump/valve/network behavior | Supply hydraulic pressure/flow trajectories when the school topology requires them |
| **Symtropy service assurance** | Service floors, observability, matched experiments, restoration semantics and model-to-measurement evaluation | Supplies existing evaluation contracts |
| **Symtropy water-domain exchange** | Typed exchange between specialist catchment, basin, network and treatment models | Uses conservative, provenance-bound exchanges where multiple domains meet |
| **Mycelix** | Identity, authority, consent, evidence custody, sample/measurement provenance, assessment lineage, correction/revocation | Supplies references and qualification status; a producer cannot self-qualify its evidence |
| **Symthaea** | Exploration, scenario hypotheses, experiment selection and analysis | May propose experiments; cannot self-authorize or self-certify |
| **Praxis** | Learner-controlled learning evidence and independent assessment | Optional supervised learning projects only; not an operations or maintenance data path |

### Existing Symtropy work to reuse

- [#4978 / draft PR #4962](https://github.com/Luminous-Dynamics/symtropy/pull/4962): 23-case water-service T0 evaluator for pump, treatment and leak-diagnostic arithmetic.
- [draft PR #5348](https://github.com/Luminous-Dynamics/symtropy/pull/5348): 15-case WaterLoop physical-service T0 evaluator; storage, qualified source substitution, pump energy, pressure/flow service floors and leak metrics.
- [#5364](https://github.com/Luminous-Dynamics/symtropy/issues/5364): time-resolved household/community water service under compound outages; reuse its point-of-use and use-class semantics without copying household assumptions into school requirements.
- [#5027](https://github.com/Luminous-Dynamics/symtropy/issues/5027): independent, non-compensatory service floors per zone/community.
- [#5045](https://github.com/Luminous-Dynamics/symtropy/issues/5045): observability qualified by sensor failure domains, topology, clock and calibration.
- [#5069](https://github.com/Luminous-Dynamics/symtropy/issues/5069): independently verified service restoration and stable-dwell semantics.
- [#5075 / draft PR #5079](https://github.com/Luminous-Dynamics/symtropy/pull/5079): paired deployment-input parity and training/runtime budget disclosure.
- [#4398](https://github.com/Luminous-Dynamics/symtropy/issues/4398): EPANET differential qualification and hydraulic engine scope.
- [#8065 / draft PR #8066](https://github.com/Luminous-Dynamics/symtropy/pull/8066): conservative water-domain exchange contracts and semantic receipt.
- [#4902](https://github.com/Luminous-Dynamics/symtropy/issues/4902): sanitation/wastewater service-chain owner; do not equate water delivery with functioning sanitation.
- Mycelix [#6927 / draft PR #6928](https://github.com/Luminous-Dynamics/mycelix/pull/6928): water sample chronology, metrology and quality evidence.

These linked issues and PRs have different maturity states. Draft, partially validated, queued, or pending work is not treated as merged or qualified by this adapter.

## 4. Adapter input contract

The adapter consumes owner-native references. It does not mint replacement asset, sensor, sample, authority or evidence identities.

| Input group | Required semantics | Owner |
|---|---|---|
| Facility and scope | Facility profile revision, scope digest, topology/geometry and service-boundary references | Sol-Atlas |
| Cohort frame | Aggregate learner counts by relevant grade/phase; boarding cohort where applicable; staff and declared visitors/community users; denominator, source date, uncertainty and evidence class | Sol-Atlas / authorized source |
| Calendar and schedule | Term dates, school days, occupied hours, staggered sessions, cleaning/maintenance windows, holidays and approved after-hours use | Sol-Atlas / school source |
| Intended use | Drinking, food preparation, handwashing/personal hygiene, toilet flushing where waterborne, cleaning, and approved non-potable uses | Sol-Atlas profile; use-specific evidence from Mycelix |
| Service zones | Named buildings and points/groups of use, including drinking terminals, washbasins, kitchen, toilet blocks, staff and accessible facilities | Sol-Atlas |
| Physical system | Source, storage compartments, usable volume, operating heel, overflow, quarantine, pumps, power dependencies, valves and topology revision | Sol-Atlas asset refs; Symtropy model inputs |
| Hydraulic observations | Outlet pressure/flow, storage levels, source flow and electrical power with channel, timebase, calibration and uncertainty | Mycelix metrology; site measurement |
| Quality admission | Sample, method, analyte, intended-use profile, sampling time, result, uncertainty, review and validity interval | Mycelix / competent laboratory |
| Regulatory basis | Exact instrument/version, clause, geography, responsible authority, applicability disposition, review identity and date | Sol-Atlas source crosswalk + competent WSA/WSI/legal reviewer |
| Model run | Solver name/version, configuration digest, scenario, boundary conditions, calibration/validation references and claim ceiling | Symtropy |

### Population and demand separation

Do not collapse the following into one number:

- planned capacity;
- enrollment;
- scheduled attendance;
- actual aggregate attendance;
- staff presence;
- approved visitor/community use;
- measured service demand.

Missing occupancy or calendar data is unknown, not zero. Day-school and boarding-school profiles are distinct. Vacations may reduce learner demand but do not imply zero cleaning, guarding, maintenance, or authorized community-use demand.

Do not store individual learner identity, personal attendance histories or sensitive participation records in the water-service adapter.

## 5. Service semantics and non-compensatory rules

1. Keep a separate time series for each intended use and required service zone.
2. Credit only delivery at the declared boundary and time. If outlet pressure/flow is a requirement, a tank-level observation alone is insufficient.
3. Keep gross tank volume, usable volume, operating heel, quarantine, overflow, leakage, reject, purge and drain distinct.
4. Potable and non-potable sources remain physically and semantically segregated. No cross-use credit without a current, profile-matched quality admission.
5. A measured quality result is tied to its sample, method, analytical scope, location, time, calibration and review. A sensor proxy or AI score cannot mint potability.
6. One zone's surplus cannot compensate for another zone's service-floor breach. Report both each local result and any aggregate diagnostic.
7. Water service and sanitation service remain distinct. Water for flushing can be an input to the sanitation owner; it does not prove that a toilet is usable, clean, private, accessible, safe, supplied with toilet paper or equipped for menstrual health.
8. Unknown, stale, conflicted, invalid, revoked or scope-mismatched evidence yields `INDETERMINATE`, `PENDING` or a failing disposition as appropriate. It never silently becomes a pass.
9. Service restoration requires independent, current observations at the relevant service zones, quality re-admission where applicable, and the existing stable-dwell semantics. Closing a work order or observing source pressure return is not enough.
10. No output authorizes school opening, closure, reopening, rationing, or physical pump/valve actuation. Relevant authorities and qualified professionals retain those decisions.

## 6. Synthetic challenge corpus

The first adapter test set should include at least these distinct cases, each with an independent expected-output oracle and a declared synthetic-only evidence ceiling:

| ID | Challenge | Required behavior |
|---|---|---|
| SCH-WAT-001 | Normal term-day operation | Exact service accounting by zone, use and occupied interval |
| SCH-WAT-002 | Holiday / closed-school period | Learner demand changes, but declared staff/cleaning/security demand is not silently zeroed |
| SCH-WAT-003 | Staggered cohorts / partial-day attendance | Preserve time-of-day peaks; reject daily-average-only equivalence |
| SCH-WAT-004 | Day school vs boarding | Distinct demand profile; no boarding demand inferred without evidence |
| SCH-WAT-005 | 24/36/48/72-hour source interruption | Preserve timeline and compare occupied vs unoccupied periods |
| SCH-WAT-006 | Source available, pump/grid unavailable | Distinguish inventory from deliverable outlet service |
| SCH-WAT-007 | Full tank, insufficient outlet pressure/flow | Service-floor breach despite available storage |
| SCH-WAT-008 | Water present, potable-quality evidence stale/missing | Zero potable-service credit and indeterminate quality disposition |
| SCH-WAT-009 | Non-potable source with no matched use admission | No unsupported use-class substitution |
| SCH-WAT-010 | School-wide supply appears sufficient, one zone fails | Local breach remains visible; no aggregate false pass |
| SCH-WAT-011 | Demand surge or approved event | Preserve frozen denominator and matched exogenous scenario |
| SCH-WAT-012 | Common power/gateway/clock/calibration fault | Invalidate dependent channels together |
| SCH-WAT-013 | Source restoration without outlet/quality verification | No verified-restored disposition |
| SCH-WAT-014 | Missing facility scope, topology, occupancy or denominator | Not assessable; do not invent zero/default values |
| SCH-WAT-015 | Source-to-tank-to-outlet transfer double counted | Detect duplicate/overlapping inventory or service credit |
| SCH-WAT-016 | Regulatory applicability unresolved | Remain pending; never present as compliance |

A future measured corpus must not be split randomly by adjacent time rows. Hold out complete sites, seasons, outage events and topology revisions where relevant.

## 7. Benchmark and SOTA comparison

### What established tools already do

- **EPA EPANET 2.2** is a specialist extended-period hydraulic and water-quality engine for pressurized networks, with pressure-dependent demand and robust handling of difficult low/zero-flow states. [Official manual](https://usepa.github.io/EPANET2.2/).
- **OWA:EPANET 2.3.5** adds features including FAVAD pressure-dependent pipe leakage and a Flow Balance report; it should be an explicit contemporary reference where its features apply. [Release history](https://github.com/OpenWaterAnalytics/EPANET/releases).
- **EPA WNTR 1.5.0** is an EPANET-compatible resilience analysis package. [Documentation](https://usepa.github.io/WNTR/) · [1.5.0 release notes](https://usepa.github.io/WNTR/whatsnew.html).
- **BattLeDIM / L-Town** provides a historical SCADA-like network benchmark for leakage detection/localization; **LeakDB** provides large simulated hydraulic scenario populations. These are useful for network diagnostics, not direct evidence of school WASH performance. [BattLeDIM rules](https://zenodo.org/record/3902046/files/BattLeDIM_Problem_Description_and_Rules-v1.3.1.pdf) · [LeakDB](https://waterfutures.github.io/WaterBenchmarkHub/benchmarks/KIOS-LeakDB.html).
- **Bentley OpenFlows WaterSight** documents integration of SCADA/telemetry and GIS, real-time hydraulic models, energy assessment, emergency scenarios and leakage geolocation. It is an integrated-industry comparator, not a result we have independently reproduced. [Official product page](https://www.bentley.com/en/products/openflows-watersight/).
- **WHO's 2026 Guidelines for Drinking-water Quality** emphasize health-based targets, proactive water safety planning and independent surveillance. A software quality score cannot substitute for this risk-management and surveillance structure. [WHO 2026 edition](https://www.who.int/publications/i/item/9789240121225).

### Public school-WASH data versus engineering data

The WHO/UNICEF Joint Monitoring Programme (JMP) is a useful external population/context benchmark. Its school-WASH database contains national datasets and harmonized estimates; the 2026 progress update reports the 2015–2025 series and separates basic, limited and no service for drinking water, sanitation and hygiene. These are valuable for defining comparable school service categories, contextual strata and system-level coverage—not for calibrating a school's tank inventory, pressure, outlet flow, outage duration or within-day service trajectory.

Use these populations in distinct evidence lanes:

- **JMP/national monitoring lane:** country and regional school-WASH coverage, service-ladder distributions, trend and inequality context; preserve source year, definition, coverage and estimation method.
- **School facility survey lane:** school-level facility/source/availability/condition observations from EMIS, census or facility survey sources where accessible and rights-cleared; preserve survey design, sampling frame, missingness and observation date.
- **Engineering telemetry lane:** site-specific tank-level, source/outlet flow, pressure, pump power, outage, sample and restoration observations with Mycelix metrology and provenance admission. This requires a properly reviewed and safeguarded instrumented pilot; it is not inferred from the JMP.
- **Synthetic/model lane:** EPANET/WNTR and deterministic fixtures for challenge coverage, separated from measured observations and never pooled as real performance.

JMP guidance describes EMIS and periodic school facility surveys as primary data sources, and publishes core/expanded data-collection guidance. This offers a principled acquisition path: first establish what school-facility observations already exist and their data rights; then supplement only the missing engineering variables through an appropriately authorized pilot. Do not build a parallel student-level surveillance dataset.

Sources: [UNICEF DATA — WASH in schools](https://data.unicef.org/topic/water-and-sanitation/wash-in-schools/); [JMP school data explorer](https://washdata.org/data/info/school); [JMP school data collection and analysis resources](https://washdata.org/index.php/topics/wash-schools/resources-wash-schools-data-collection-and-analysis); [JMP 2026 progress update](https://data.unicef.org/resources/jmp-wash-in-schools-2026/).

### Matched benchmark arms

A. Conventional manual demand/storage spreadsheet using the same declared profile and service floors.

B. Existing Symtropy T0 service evaluator(s), unchanged. These establish arithmetic and contract behavior, not hydraulic network accuracy.

C. A qualified EPANET/OWA-EPANET or WNTR workflow where spatial topology, pressure, flow, valves and pumps materially affect delivery.

D. An integrated digital-twin workflow such as WaterSight, but only if an authorized matched data and scenario environment is available.

E. The composed Luminous workflow: Sol-Atlas profile and topology + specialist Symtropy/EPANET model + Mycelix evidence and uncertainty + independent service-restoration evaluation.

All arms must receive the same site boundary, cohort/schedule, demand/fault traces, sensor budget, time grid, intended-use quality profile, service floors, topology revision and evaluation horizon. Report model-development effort, training data, compute, memory, runtime latency and operator burden separately. Do not claim that a vendor product was numerically beaten from a feature comparison or a synthetic-only run.

## 8. Metrics and qualification targets

Report metrics separately rather than constructing a universal school score.

### Service outcomes

- demand, delivered and unmet volume by use and zone;
- first shortfall time and duration below each service floor;
- conservative service-floor margin at each required point;
- service interval coverage, occupied-hour coverage and total calendar coverage;
- outlet pressure and flow where relevant;
- quality-qualified volume by intended use;
- source restoration time and independently verified restoration time.

### Physical/model quality

- inventory and constituent closure residuals with unit/basis-specific uncertainty;
- model-to-measurement residuals for flow, pressure, level and energy;
- out-of-sample prediction error by site, season, operating regime and evidence tier;
- prediction-interval coverage, interval width and calibration diagnostics;
- sensitivity to uncertain demand, source availability, pump efficiency, leakage, storage geometry and topology;
- explicit model discrepancy / inadequacy disposition.

### Assurance and operational burden

- false-pass rate on critical controls;
- stale/missing/conflicted evidence detection and correct abstention;
- service-zone coverage and failure-domain observability;
- detection-to-restoration and verified recovery distributions;
- energy per useful delivered volume, maintenance effort, spares and lifecycle cost where admitted.

### T0 hard gates (targets)

- 100% exact match against an independently authored frozen oracle.
- Zero false passes on the negative-control cases.
- Zero unsupported potable or cross-use claims.
- 100% output service credits trace to current source, use, zone, time and evidence references.
- No missing required zone or channel is absorbed by an aggregate pass.
- Deterministic replay for pinned input, implementation, solver/config and evidence revisions.

Do not choose a universal NSE, RMSE or percentage error threshold across unlike sites. Seibert, Vis and Pool (2026) demonstrate that expected hydrological-model skill varies across catchments and input-data quality; they recommend lower/upper benchmarks rather than fixed universal thresholds. [HESS 30, 5857–5871 (2026)](https://doi.org/10.5194/hess-30-5857-2026).

## 9. South African source handling

Keep the following instruments as separate, versioned source records:

- DWS GN 982 (2017), school/educational-facility water and sanitation norms;
- DWS GN 6292 (2025), revised compulsory water and sanitation services standards;
- DBE Public School Infrastructure Regulations (2024);
- DoH GN 7779 (2026), National Environmental Health Norms and Standards;
- DBE WinS 2026 implementation guidance.

The Sol-Atlas PR #1011 v0.5 crosswalk already identifies unresolved school institutional-connection applicability questions for GN 6292 clauses 2, 4 and 9. The adapter reads that disposition and keeps it pending until appropriate WSA/WSI and competent legal/professional interpretation exists. It does not infer applicability or decide the legal interaction between instruments.

Primary links:
- [DWS GN 982 (2017)](https://www.gov.za/sites/default/files/gcis_document/201709/41100gon982.pdf)
- [DWS GN 6292 (2025)](https://www.gov.za/sites/default/files/gcis_document/202506/52814gon6292.pdf)
- [DBE Public School Infrastructure Regulations (2024)](https://www.education.gov.za/Portals/0/Documents/Publications/Regulations%20Relating%20to%20Minimum%20Uniform%20Standards%20for%20Public%20School%20Infrastructure.pdf)
- [DoH GN 7779 (2026)](https://www.health.gov.za/wp-content/uploads/2026/09/Replacement-Gazetted-National-EH-Norms-and-Standards-GN-7779-Aug-2026.pdf)
- [DBE WASH in Schools / WinS 2026](https://www.education.gov.za/ArchivedDocuments/ArchivedArticles/WInS2026.aspx)

## 10. Evidence tiers and delivery stages

| Stage | Work | Evidence ceiling |
|---|---|---|
| T0 | Documentation, input contract, schema, synthetic known-answer fixtures, independent semantic oracle | Arithmetic and interface correctness only |
| T1 | Unoccupied controlled fixture with calibrated storage/flow/pressure/electricity instruments and admitted sample methods | Bench behavior within the tested envelope |
| T2 | Independent laboratory, repeatability and endurance tests | Method/specimen-specific results |
| T3 | Approved, supervised site pilot with school, WSA/WSI, professional, safeguarding, privacy and other applicable approvals | Site-, season- and profile-specific service evidence |
| T4 | Replicated sites/seasons and independently reviewed lifecycle outcomes | Transfer claims only within demonstrated population and envelope |

### Immediate sequence

1. Review and freeze the adapter ownership and service vocabulary against Sol-Atlas PR #1011 and Symtropy #5364.
2. Identify the exact current input/output files and receipts from the existing water-service T0 and WaterLoop evaluators; do not author a second schema until this is confirmed.
3. Write the school mapping table from Sol-Atlas fields to existing owner-native references.
4. Add the synthetic adapter corpus and independent oracle to the existing evaluation package only after its stacked PR lineage is reviewed.
5. Run exact-head schema, format, tests, Clippy and digest-bound evaluator workflows. Skipped/queued checks do not count as passes.
6. Keep all physical, school operational, legal and water-quality claims pending until their respective evidence gates are met.

## 11. Safety and privacy

No learner-level biometric, face, audio, emotion, continuous-location or behavioral-surveillance data. Prefer asset/zone aggregates. Do not expose exact locations of sensitive infrastructure in public benchmark artifacts.

Students must not operate pressure vessels, mains electricity, pumps, chemical dosing, untreated greywater or other hazardous plant. Any educational activity must be voluntary, age-appropriate and supervised; students do not substitute for paid or qualified facility operators or maintenance staff.

## 12. Current claim status

This document is a proposed adapter contract. It contains no executable implementation and no new test result. Existing Symtropy PRs mentioned above retain their own open/draft/qualification state. The earlier Learning Environments v0.5 package's synthetic Python results do not qualify this Rust repository, a hydraulic model, a real school, statutory compliance, drinking-water quality, physical service or student outcome.

**Core rule:** evidence qualifies claims; models do not self-qualify; no unknown is converted into zero; no school-wide average hides a local service failure.
