# Global Commercial Electric Mobility Engineering & Qualification Programme v0.1

**Status:** programme charter and architecture contract; not a vehicle qualification  
**Date:** 17 December 2026  
**Primary owner:** EV-PLATFORM-001 #2112  
**Benchmark owner:** EV-BENCH-001 #2164  
**Related global owner:** GLOBAL-MOBILITY-001 #1832

## 1. Programme scope: global by design

This is a **global commercial-mobility engineering and qualification programme**. South Africa is one market profile and an early deployment/proving context, not the product architecture, data model, regulatory scope or benchmark boundary.

The programme must support commercial road vehicles and electric mobile machinery across markets, climates, grid systems, currencies, vehicle classes, duty cycles, connector families, charging protocols and approval regimes. It must not assume that one chassis, battery format, voltage, connector, tariff, regulatory pathway or vehicle architecture works everywhere.

The programme composes the existing global portfolio mandate in #2112, benchmark harness #2164 and GLOBAL-MOBILITY #1832. This document makes the global-to-local architecture explicit; it does not establish a duplicate EV portfolio, TCO engine, grid solver, identity system or evidence ledger.

## 2. Architecture: one global engineering core, many regional realization profiles

### 2.1 Global engineering core

The following contracts are shared across markets:

- Typed SI engineering quantities and explicit physical boundaries.
- Vehicle class and configuration identity, including source classification and market applicability.
- Mission contract: work required, payload/occupants, route segments, stop/load/unload events, departure/arrival windows, environment and reserve.
- Vehicle and battery models: usable capacity, SOH, temperature, SOC-dependent pack-terminal acceptance, pack-to-stored-energy conversion, power limits, degradation evidence and explicit energy boundaries.
- Charging models: EVSE AC input, DC connector output, pack-terminal DC input, electrochemically stored energy, separate conversion losses, communication, connector and equipment constraints.
- Depot/fleet models: vehicle arrivals/departures, queues, shared resources, site import/export, power quality and declared contingencies.
- Engineering constraints: mass/GVM, axle/tyre, thermal, braking, safety, serviceability, cybersecurity and repair.
- Lifecycle and affordability model with currency, tax, financing, residual, maintenance, downtime and end-of-life boundaries explicitly supplied by a market profile.
- Evidence provenance, uncertainty, negative controls, deterministic outputs, configuration digests and claim ceilings.

The global core shall not hard-code a national currency, tariff, time zone, utility voltage, connector, approval rule or market incentive. Those are profile inputs, not hidden defaults.

### 2.2 Regional realization profile

Every deployment or comparison binds a versioned profile with at least:

1. **Jurisdiction and market:** country/territory, any supranational regime, local vehicle category, effective dates, target use and approval authority.
2. **Vehicle approval:** applicable type approval or national certification, conversion/individual approval, EMC, battery safety/durability, braking, crash, functional safety, cybersecurity and production-conformity obligations.
3. **Charging interoperability:** coupler/connector family, AC/DC voltage and current envelope, communication stack/version, authentication/payment, metrology and bidirectional-power permission.
4. **Grid and facility:** nominal voltage/frequency/phase, earthing, protection, transformer and feeder limits, import/export conditions, utility approval and connection lead time.
5. **Economics:** ISO 4217 currency, effective-dated energy and demand tariff, time bands, taxes/levies, inflation/FX methodology, financing, labour, energy/fuel prices, residual values and incentives.
6. **Operating environment:** ambient and pack temperatures, altitude, terrain/grade, dust/water/corrosion exposure, road quality, payload and route/shift distributions.
7. **Service ecosystem:** parts availability and lead time, technician skills, charging access, recovery/towing, pack repair/reuse/recycling and local manufacturing capacity.
8. **Evidence/data rights:** source, version, date, dataset licence, privacy basis, transformation, digest, evidence class and transfer restrictions.

A profile can be `DRAFT`, `PARTIALLY_SUPPORTED`, `APPROVED_FOR_STATED_SCOPE` or `EXPIRED`. A profile's approval never transfers to a different jurisdiction, vehicle category, model year, charger, tariff class or configuration without a documented applicability decision.

The machine-readable contract is `schemas/ev-market-profile-v0.1.schema.json`. The draft example `fixtures/ev-market-profile-south-africa-draft-v0.1.json` deliberately leaves regulatory adapters, charging interfaces, grid data, climate envelope and service network unresolved while referencing the existing Johannesburg tariff fixture. It demonstrates that a profile can be structurally valid without pretending to be approved or complete.

The initial fixture set now includes draft profiles for South Africa/Johannesburg, Germany, California/United States and China. These are deliberately sparse jurisdictional starting points with official source portals/legislation identified and vehicle approval, charging interfaces, grid, tariffs, climate and service details marked unresolved. Their presence does **not** mean those markets are qualified; the workflow validates their structure while their evidence status remains `draft`.

### 2.3 Localization is not a fork

Regional differences should be expressed as declarative profile data and adapters around the same global contracts. Do not fork mission mathematics, energy accounting or evidence semantics per country. A local rule that changes a physical or safety requirement remains explicit and versioned; do not force it into a generic scalar.

## 3. Global reference markets and use-case coverage

The programme's initial reference-market matrix should cover:

| Reference market | Why it belongs in the benchmark | Initial candidate evidence |
|---|---|---|
| China / East Asia | Largest current electric-truck growth; distinct charging and manufacturing ecosystem | Published local specifications, GB/T/MCS/ChaoJi applicability research, fleet data with rights |
| European Union / EEA | UNECE type-approval ecosystem, AFIR infrastructure rules, growing public HDV charging | Drive cycles, EAFO/AFIR data, truck charging deployments, TUM fleet research |
| United States / Canada | Distinct federal/provincial/state approval, utility tariffs, CCS/NACS ecosystem and extensive fleet datasets | NLR Fleet DNA, DriveCAT, DOE charging data, utility tariffs |
| India / South Asia | High-heat/high-utilization freight and bus use, distinct national standards and economics | AIS/BIS/CMVR requirements, local mission measurements and fleet sources |
| South Africa / Southern Africa | Early LCV/fleet proving context, high relevance of local TOU/demand charges, grid constraints and long-distance logistics | #7970/#7971 admitted missions, City Power/Eskom/municipal profiles, local OEM/vehicle measurements |
| Latin America | High-altitude, tropical, long-distance and uneven infrastructure conditions | Country-specific vehicle/charging profiles and licensed mission data |
| MENA / Gulf | High ambient heat, dust, high cooling loads and long-distance freight | Local environmental cases, charging/utility profiles and measured fleet data |
| Oceania | Large distances, remote depot/grid resilience and diverse duty cycles | Country-specific duty, grid and charging evidence |

This table is a coverage plan, not a claim that every regional profile or dataset has already been admitted. Additional markets are added by evidence availability and operational importance, not by treating continent-level averages as representative data.

### Current global market signal (IEA 2026, observations for 2025)

The programme's market weighting should reflect the actual transition, not a North-American/European-only reference set:

- Global electric-truck sales exceeded 400,000 in 2025, doubled year-on-year and reached 9% of global truck sales. China accounted for over 90% of those sales; roughly one in four trucks sold in China was electric.
- The IEA estimated more than 70,000 public charging points globally that could accommodate heavy-duty vehicles in 2025, but only around 1,200 could be verified as truck-exclusive. It estimated those accessible chargers were shared by more than seven electric heavy-duty trucks on average.
- The IEA reports that shifting part of depot charging load can reduce maximum depot power demand by up to 60% in some cases. This is a modeled/context-specific upper result, not a universal savings target.
- Public charging infrastructure exceeded 7 million points globally across all vehicle classes at end-2025; this number must not be confused with the far smaller HDV-accessible subset.

These observations support an initial emphasis on China/East Asia, EU/EEA, North America and South Africa/Southern Africa, while the global corpus still needs independently admitted mission and utility data from additional markets.

## 4. Vehicle classes: mission families, not one universal skateboard

The portfolio in #2112 remains mission-specific. At minimum, the global qualification framework should support:

- L-category and cargo micro-mobility where relevant;
- M1 passenger and accessible shuttle;
- N1 light commercial vans and pickups;
- N2 medium-duty delivery, service, municipal and vocational trucks;
- N3 heavy-duty regional and long-haul freight;
- buses and coaches;
- port/yard terminal tractors;
- mining vehicles and underground mobile equipment;
- agricultural tractors and implement carriers;
- construction and industrial mobile machinery.

Legal vehicle categories are not universally identical across jurisdictions. Every profile must preserve the source classification and mapping; a label such as N1/N2/N3 must not be inferred where the local homologation system uses a different category.

## 5. Global benchmark tracks

Reuse the existing programme owners and keep their test boundaries distinct:

| Track | Primary question | Existing owner |
|---|---|---|
| EV-MISSION | Does the exact configuration complete the same work with the same payload and service contract? | #7950, #7986, #2112 |
| EV-CHARGE | How does measured/modelled acceptance vary with SOC, temperature, SOH and charging equipment? | #2116, #2164 |
| EV-FLEET | How many jobs complete under queues, taper, late arrivals and outages? | #2115, #2137 |
| EV-DEPOT | What is the minimum grid connection and charger/storage configuration that still meets service? | #2139, #8130 |
| EV-FEEDER | Does the charging schedule satisfy balanced and phase-aware network constraints? | #8126, #8127 |
| EV-T3CO | What does a pinned external powertrain/TCO model predict under a fair, localized comparison? | #7983/#7984 |
| EV-THERMAL | Are traction battery, cabin and cargo thermal constraints met? | #7955 |
| EV-REPAIR/CIRCULARITY | Can the vehicle and pack be inspected, diagnosed, repaired and returned to service safely? | #2155, #6321 |
| EV-INTEROP | Does the exact EV/EVSE/back-end combination communicate, authenticate, transfer energy and recover correctly? | #7962/#7963 |
| EV-REGULATORY | Is this exact configuration approved for the stated market and use? | NRCS/market-specific admission work |

All paired comparisons must use the same functional work, payload, route/drive cycle, environmental boundary, vehicle mass boundary, service level, charging-energy meter boundary, lifetime and economic assumptions. If an input cannot be matched, preserve the discrepancy and restrict the conclusion.

## 6. Current international standards and regulatory landscape

The profile registry must version standards and legal applicability rather than assume one global connector or one global approval:

- **[ISO 15118-20:2022, Amendment 1 (2026)](https://www.iso.org/standard/77845.html):** vehicle/EVSE communication supporting power transfer, bidirectional-transfer sequences and newer AC DER/MCS/security concepts. The standard's existence does not grant a local utility export permission.
- **[IEC 61851-23-3:2026](https://webstore.iec.ch/en/publication/69016):** MCS DC EVSE requirements, including an EV-side rated voltage envelope up to 1,250 V DC; bidirectional-power requirements are not yet covered by that publication.
- **[SAE J3271_202503](https://saemobilus.sae.org/standards/j3271_202503-sae-megawatt-charging-system-electric-vehicles):** MCS information report covering coupler, communications/controls, cable handling/cooling, grid use cases and interoperability procedures.
- **IEC 61851-21-1:2026:** EV charging-mode EMC requirements; the 2026 revision includes bidirectional charging mode.
- **[UNECE WP.29 / GTR 22](https://unece.org/fr/media/press?f%5B0%5D=program%3A295&f%5B1%5D=program%3A1079%2C404%2C295&f%5B2%5D=program%3A1427&f%5B3%5D=topics%3A391&page=0):** global technical work on electrified-vehicle battery durability, including heavy-duty relevance. GTRs and UN Regulations require jurisdictional adoption/implementation; they are not automatically law everywhere.
- **EU AFIR / EU vehicle type approval:** European-specific obligations and timelines must be separately checked for the actual vehicle class and infrastructure installation date.
- **North American, Chinese, Indian and other national regimes:** preserve the exact national standards, authority, effective dates, connector family and vehicle-category applicability in their market profiles.

The 2026 UNECE Fast & Smart Charging cluster has a particularly relevant work programme. Its Fast Charge Power Curve (FCPC) is being developed as a harmonized DC fast-charging test procedure for M1, M2 and N1 vehicles, with later phases for consumer KPIs and investigation of heavy-duty extension. An October 2026 status report recorded eight open points requiring validation/verification and a smart/bidirectional-charging roadmap targeted for publication in Q1 2027. This is active standardization work, not an already adopted universal heavy-duty protocol. ([GRPE-94 FCPC explanatory note](https://unece.org/sites/default/files/2026-03/GRPE-94-09e.pdf), [GRPE-95-40 status report](https://globalautoregs.com/documents/43902), [EVE-100-05 revised terms](https://globalautoregs.com/documents/43808)).

This creates an important research opportunity: establish an independently reproducible commercial-vehicle charge-curve measurement corpus whose experimental inputs and outputs are compatible where possible with emerging UNECE FCPC procedures, then validate an HDV/MCS extension. A Symtropy proposal must remain labelled as a research method until adopted by the relevant standards bodies.

The initial measurement proposal is documented in `docs/research/EV_GLOBAL_CHARGE_CURVE_MEASUREMENT_PROTOCOL_V0_1.md`, with machine-readable run schema `schemas/ev-charge-curve-measurement-run-v0.1.schema.json` and a synthetic schema/replay fixture. It requires separate, calibrated meter records and raw time-series samples for EVSE AC input, connector DC output and battery pack-terminal DC input; SOC/capacity-derived stored-energy change is reported separately with its estimator and uncertainty. The protocol is a research proposal, not an adopted standard.

The market context is changing quickly and asymmetrically. The IEA's 2026 outlook reports that global electric-truck sales exceeded 400,000 in 2025, doubled year-on-year and reached 9% of truck sales; China accounted for over 90% of global electric-truck sales, with roughly one in four trucks sold in China electric. The IEA estimates over 70,000 public charging points globally that could accommodate heavy-duty vehicles, but only about 1,200 verifiably truck-exclusive points. It also identifies depot charging as the attractive baseline for many fleet cases while noting the need for en-route/opportunity charging for long-distance applications. These figures show why global coverage must include China/East Asia, Europe, North America and other regions rather than extrapolate from a single market ([IEA Global EV Outlook 2026 — truck sales](https://www.iea.org/reports/global-ev-outlook-2026/trends-in-other-ev-modes), [charging infrastructure](https://www.iea.org/reports/global-ev-outlook-2026/electric-vehicle-charging-chap-6-and-10)).

## 7. Evidence, datasets and cross-region validation

Use diverse, rights-cleared external and local evidence without treating one geography as universal:

- [NLR Fleet DNA / DriveCAT](https://www.nrel.gov/transportation/drivecat.html): useful U.S. vocational cycles and historical fleet activity, but not a substitute for local duty cycles.
- [DOE EV charging datasets](https://livewire.energy.gov/dataset-search?SearchResultsortOption=%22Last+Updated%22): session, vehicle/charger attributes and charging data; source and measurement boundary vary by record.
- TUM/German heavy-truck datasets: useful for independent European fleet reproduction after version-specific dataset licence and privacy review.
- EAFO / AFIR, national charging databases, utility publications and tariff books: infrastructure/market context, not vehicle performance tests.
- Manufacturer published curves and specifications: evidence class remains manufacturer-published until independently measured.
- Local measured fleets: essential for regional calibration and held-out transfer testing.

Never randomly split adjacent telemetry samples. Hold out entire vehicles, fleets/operators, routes, depots, geography and calendar periods as appropriate. Preserve source licence and privacy basis. Synthetic fixtures verify software only.

## 8. Global acceptance targets (research targets, not achievements)

### Software and evidence
- 100% of numeric inputs have explicit units, boundary, evidence class and source identity.
- Zero omitted or double-counted energy channels across EVSE AC input, connector DC output, pack-terminal DC input and battery-stored energy.
- Zero false-feasible outcomes in frozen hard-negative mission, charge, thermal, mass and feeder cases.
- 100/100 deterministic input-order permutations produce identical canonical outputs.
- Every market adapter has effective dates and explicit unresolved/applicability fields; expired rules cannot be silently treated as current.

### Cross-market validation
- At least four versioned regulatory/charging profiles with current applicability evidence and `APPROVED_FOR_STATED_SCOPE` or an equivalent reviewed status before claiming global profile coverage. Draft fixtures alone do not satisfy this target.
- At least three independently sourced regional mission datasets before claiming cross-region transfer.
- At least four environmental/duty envelopes, including high ambient heat, cold operation, high altitude/grade and high-utilization urban stop-start.
- At least two independently implemented feeder engines for admitted grid cases; unsupported model elements remain explicit.

### Model performance hypotheses
- Median battery-energy prediction error below 5% and P95 below 10% on held-out, instrumented missions after calibration.
- Median charge-time prediction error below 5% and P95 below 10% across held-out SOC/temperature/SOH test conditions.
- TCO error target below 5% median on held-out, invoice-reconciled fleet cases, but only when the accounting boundary and currency/tax treatment match.
- No aggregate percentage-saving claim until matched real-world baseline data and confidence intervals support it.

These are ambitious qualification targets. They are not measured performance of the current Luminous models.

## 9. How to compete with the state of the art

Do not try to replace every mature tool in the industry. Use task-level parity and independent comparison:

- T3CO/FASTSim for vehicle performance, powertrain optimization and lifecycle-cost baselines.
- DriveCAT/Fleet DNA and DOE datasets for external duty-cycle and fleet-operation reference data.
- OpenDSS, pandapower and PowerModelsDistribution for independent feeder model comparisons where model features match.
- ISO/IEC/SAE/UNECE/region-specific procedures for applicable charging and vehicle-conformity requirements.
- OEM and independent laboratory charging curves for measured power acceptance and energy-boundary validation.

The differentiator worth proving is the joined evidence chain from exact configuration and customer mission → battery/thermal limits → EV/EVSE interoperability → interval charge schedule → site and feeder constraints → localized lifecycle economics → completed service outcome. Each existing industry model can remain the strongest baseline in its own domain.

## 10. First global proving sequence

1. Finish the global, evidence-labeled SOC-curve evaluator in #2116.
2. Integrate per-band charge transitions into fleet queues and outage events under #2137.
3. Integrate the queue output into time-series depot/feeder assurance under #8130/#2139.
4. Complete independent phase-aware feeder parity under #8127.
5. Reproduce one external U.S. fleet dataset and one European heavy-truck dataset under their respective licences.
6. Keep the South African light-commercial mission and 2026/27 tariff fixture as one localized case; add a second market profile before any global-transfer claim.
7. Only after simulation parity, calibrate against laboratory charge curves and instrumented fleet/depot sessions.

## 11. Claim ceiling

This charter establishes a global programme structure and research targets. It does not mean the programme has approved global vehicles, regulatory profiles, charging networks, market economics or physical performance. South African results cannot be presented as global results; neither can U.S., European or Chinese results be transferred without validation. No present claim of industry superiority is made.
