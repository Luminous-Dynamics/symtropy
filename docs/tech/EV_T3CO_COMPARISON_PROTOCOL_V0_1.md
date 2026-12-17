# T3CO 2.1.2 comparative benchmark protocol v0.1

**Status:** external-model benchmark contract; no T3CO run or Luminous superiority claim yet  
**Date:** 28 November 2026  
**Tracking:** EV-T3CO-COMPARISON-001 #7983; general harness #2164  
**Pinned reference:** NatLabRockies/T3CO v2.1.2, commit 725330f426d8bc6473811b9613d45cd0f270662d

## 1. Purpose

Use the National Laboratory of the Rockies Transportation Technology Total Cost of Ownership tool (T3CO) as a strong external baseline for commercial-vehicle powertrain performance and lifecycle cost. Do not rebuild its models or claim that the Luminous Rust mission kernel replaces it.

This contract defines a reproducible comparison boundary, exact source pin, South African localization rules, input/output evidence, and the complementary questions that Luminous can test beyond the T3CO baseline.

## 2. Pinned SOTA reference

- Repository: https://github.com/NatLabRockies/T3CO
- Exact release commit: https://github.com/NatLabRockies/T3CO/commit/725330f426d8bc6473811b9613d45cd0f270662d
- Release version in pyproject.toml: 2.1.2
- Release notes: https://github.com/NatLabRockies/T3CO/blob/main/docs/whats_new.md
- Model overview: https://github.com/NatLabRockies/T3CO/blob/main/docs/T3CO_Overview.md
- Quick start: https://github.com/NatLabRockies/T3CO/blob/main/docs/quick_start.md
- Ledger output dictionary: https://github.com/NatLabRockies/T3CO/blob/main/docs/pages/ledger_outputs_descriptions.md

T3CO's documented capabilities include:
- performance and TCO for a specified commercial vehicle;
- powertrain component optimization against TCO and declared performance objectives;
- FASTSim-based vehicle and drive-cycle modelling when the FASTSim integration is installed;
- gradeability, acceleration and range constraints;
- single drive cycles or weighted composite drive cycles;
- fuel/energy, capital, maintenance, insurance, financing, residual, charging/fueling dwell and downtime cost components;
- payload-capacity opportunity cost;
- NSGA2, PatternSearch, NelderMead and PSO optimization paths in its 2.x documentation.

The v2.1 residual-value change is material. T3CO 2.1 uses a compounded annual residual-value calculation; NLR's release notes report discounted TCO 2.7%–18.2% lower across its demo analyses versus v2.0. Those are NLR demo-case results, not a universal factor to apply to Luminous vehicles. Pin 2.1.2 and do not compare against v2.0 as the current baseline.

### Machine-readable upstream source identity

The upstream source identity is pinned in `fixtures/t3co-2.1.2-reference-manifest.json`, with shape contract `schemas/t3co-reference-manifest-v0.1.schema.json`. In addition to the release commit, the manifest records the exact upstream `pyproject.toml`, `poetry.lock` and `src/t3co/__init__.py` Git object IDs. These are Git SHA-1 object identifiers, not SHA-256 file-byte digests; the manifest explicitly leaves raw-byte SHA-256 values null until a reproducible checkout computes them. The checked-in Poetry lock identifies FASTSim 2.1.2 as optional and constrained to Python `>=3.8,<3.11`; the upstream project metadata declares the FASTSim extra only below Python 3.11. Therefore a T3CO-only install and a FASTSim-enabled comparison are distinct execution lanes. A future run must record which lane was installed, the platform-specific resolved environment and actual import/runtime evidence. This source manifest does not mean either lane has been executed.

## 3. Comparison philosophy: complement, do not clone

The Luminous EV cargo evaluator and LC-02 package frontier currently provide:
- deterministic integer/fixed-point battery energy-window arithmetic;
- six declared battery-terminal channels;
- static longitudinal two-axle point-load reactions;
- segment-specific payload tonne-kilometres;
- exact identity/provenance digests;
- bounded payload-grid scanning and non-dominated candidate reporting.

They do **not** provide the vehicle-dynamics and discounted lifecycle-cost model supplied by T3CO/FASTSim. Conversely, a T3CO result does not by itself qualify a particular South African chassis/body conversion, establish individual wheel/tyre or per-axle safety limits, prove a calibrated field reserve, or demonstrate a changing-payload multi-stop service outcome.

The research hypothesis is that the combined system can provide additional decision value through:
1. measured South African vocation-specific missions;
2. actual payload changes by route segment;
3. separately metered traction, HVAC, refrigeration, liftgate/PTO, body auxiliary, charger-input and site-import channels;
4. exact chassis/body/battery/software/tyre configuration identity;
5. hard mass/axle and approval gates that cannot be traded against lower TCO;
6. calibrated reserve and completed-service evidence;
7. traceable evidence class and claim ceiling for every value.

These advantages must be tested against T3CO and measured reference data; they are not assumed.

## 4. Exact reproducibility manifest

Every benchmark run must preserve:
- T3CO repository URL, release version and exact commit SHA;
- Python runtime and full dependency lock, including exact FASTSim version if enabled;
- operating system, CPU architecture and numerical environment;
- Vehicle, Scenario and Config file bytes and SHA-256;
- all auxiliary input files (fuel prices, residual values, cost curves, toggles, etc.) and SHA-256;
- source drive-cycle bytes, units, origin, revision, transformation and digest;
- optimization algorithm, design-variable bounds, population size, random seed where supported, convergence tolerances, max generations, parallelism and termination reason;
- full stdout/stderr, warnings, errors and unsupported input mappings;
- exact output CSV/JSON files and SHA-256;
- evaluator/normalizer revision and final comparison report digest.

The 2.1.2 default package and FASTSim-enabled package have different dependency constraints. Record the actual selected extra and dependency graph; do not report only a package label. T3CO's documented FASTSim extra is limited to Python versions below 3.11 in the current project metadata. A pinned, isolated external environment is acceptable for running the baseline; it does not imply that Luminous production systems should adopt Python.

## 5. Vehicle and mission input mapping

T3CO's documented Vehicle input supports fields including cargo_kg, aux_kw, battery ESS mass/capacity and charging efficiency. It takes vehicle, scenario and configuration inputs, and its range/energy analysis uses declared drive cycles or weighted composites.

Create an explicit field map with four allowed states:
- MAPPED: exact source field and unit conversion identified;
- OMITTED_WITH_RATIONALE: not represented by T3CO and intentionally excluded;
- UNSUPPORTED: no legitimate mapping exists;
- UNRESOLVED: mapping requires further source/code review.

Do not treat a blank or absent field as zero. Do not invent T3CO input fields from the Luminous schema.

### Payload state

A T3CO Vehicle record's cargo_kg is a fixed cargo input for that run. Do not claim that one static vehicle/drive-cycle run natively tracks every delivery stop and changing payload mass.

For changing-load routes:
1. Preserve the source mission's original route segments and payload load/unload events.
2. Run a clearly labelled static-payload T3CO baseline with a declared representative payload.
3. A separate leg-level T3CO analysis may be investigated only when the drive-cycle segments, vehicle initialization and state carry-over can be justified. Report each leg as a subcase and disclose that this may not equal one continuous mission simulation.
4. Do not add per-leg energy values into a purported continuous mission result unless battery/state initialization, stop/start transients, thermal state, grade and cycle segmentation are shown to be additive and valid.
5. When equivalence cannot be established, keep the T3CO static-load result and Luminous segment-payload result as distinct evidence views.

### Auxiliary and refrigeration

Do not infer that a generic auxiliary load models product-core temperature, multiple cargo zones, PCM melt fraction, door-event transients or cold-chain compliance. The T3CO result can be a vehicle-level performance/cost baseline under an explicitly declared auxiliary load. The detailed thermal result remains owned by #7955 and must be measured/modelled against its own temperature-compliance contract.

## 6. South African economic localization

### Dated Johannesburg electricity tariff reference

The City of Johannesburg 2026/27 Final Budget Book, Annexure B (printed pages 78–79), includes a Large Customer–TOU low-voltage tariff schedule. It lists the following energy charges (c/kWh):
- Peak: 322.00 summer / 766.24 winter.
- Standard: 242.42 summer / 292.56 winter.
- Off-peak: 186.35 summer / 200.44 winter.

The same table lists an LV maximum-demand charge of R461.28/kVA, monthly service charge R2,444.32 and monthly capacity charge R2,185.32. The schedule explicitly excludes the 6 c/kWh network surcharge, 2% business/large-power-user surcharge and VAT. The associated Industrial TOU rules specify summer September–May, winter June–August; weekday peak 07:00–10:00 and 18:00–20:00; Saturday/public-holiday standard 07:00–12:00 and 18:00–20:00 with no peak; Sunday standard 17:00–19:00 with no peak. The remaining periods are off-peak as recorded in the fixture. Qualifying business consumers require supply capacity above 100 kVA and application/approval. Minimum billed demand is the greatest of measured demand, 70 kVA, or 80% of the average of the three highest recorded demands over the prior 12 months. Customers below 0.96 power factor are billed for reactive energy above 30% of active kWh at 46.25 c/kVArh. The winter peak/off-peak energy spread is R5.658/kWh, equivalent to R5,658 per MWh shifted before those omitted charges and before any demand-charge effect.

Source: City of Johannesburg, Medium-Term Budget 2026/27–2028/29, Annexure B, https://joburg.org.za/documents_/Documents/2026-27-Final-Medium-Budget-Reports/2026-27-FINAL-BUDGET-BOOK.pdf

Treat this as one dated scenario reference, not an assumed tariff for every depot. Confirm the exact City Power/Eskom tariff category, supply voltage, contracted notified maximum demand, billable demand rule, time bands, levies, surcharges, VAT and actual invoice for the target depot. The optimizer must compare both energy arbitrage and monthly demand/fixed charges while enforcing vehicle departure service levels.

T3CO documents an EIA Annual Energy Outlook pathway that resolves US ZIP codes to US Census divisions. That path is not applicable to Johannesburg or South African tariffs. Do not put a South African location into a US ZIP field, and do not silently retain US fuel/electricity prices or US cost assumptions.

Create a dated, source-qualified South African scenario pack for:
- electricity energy tariffs, time-of-use periods, demand charges, municipal/utility class and effective dates;
- diesel/petrol price series, levy/tax treatment, geography and dates;
- vehicle, battery, conversion, charger, depot, maintenance, insurance, labour and parts quotations;
- VAT treatment and cash/lease/loan financing assumptions;
- discount rate, inflation/escalation, residual value and vehicle life;
- annual utilization, route-days, charging dwell, downtime and service demand;
- depot connection/import capacity, charger efficiency and storage costs.

T3CO output fields carry names such as _dol. Do not infer the currency convention from these suffixes alone. Review the code/input path and use one consistent declared currency for every input, curve and output. Do not mix local ZAR capital prices with US-dollar auxiliary cost curves or US regional energy prices. If a currency conversion is required, pin the FX source, observation date, rate and transformation. Prefer a fully localized ZAR scenario where the model convention permits it.

### Published local OEM scenario to reproduce (not independent evidence)

Farizon South Africa's "For Fleets" page publishes an 83 kWh SuperVan L1H1 worked TCO case:
- R0.70/km depot-charged BEV versus R2.44/km equivalent diesel;
- electricity assumption R2.80/kWh;
- diesel assumption R28.00/L (stated VAT-exclusive);
- annual distance 60,000 km;
- five-year estimated TCO R1,059,021 versus R1,506,169;
- route examples include Johannesburg 150–220 km/day, Cape Town approximately 200 km/day and Durban–Johannesburg approximately 570 km with a fast-charge stop.

Source: https://www.farizon.co.za/for-fleets

A partial public-figure arithmetic audit is also stored in the OEM scenario JSON. At 60,000 km/year for five years, the displayed R2.44/km versus R0.70/km energy/fuel costs imply R522,000 difference; the displayed electric purchase premium is R94,600 and the scheduled-maintenance advantage across three 100,000 km intervals is R1,770. These disclosed components imply simplified savings of R429,170, compared with the page's five-year TCO gap of R447,148, leaving R17,978 not reconciled by the displayed items. This is not evidence of an error: it identifies financing, residual, insurance, tax and other cost boundaries that must be recovered before reproducing the OEM result.

This is an OEM/distributor economic model, not an independent matched test, binding quotation or instrumented fleet result. Keep the 83 kWh SuperVan separate from the V7E 50/67 kWh variants. The R2.80/kWh assumption must be reconstructed from its tariff/time-band and site-cost boundary; do not assume it includes City of Johannesburg demand/fixed charges, network/business surcharges, VAT or depot capex. Reproduce the vendor scenario as a frozen input case, then run a separate independently localized case using actual bills, tariff class, charging losses, payload, utilization, maintenance, downtime and route evidence. Do not present the OEM-reported cost gap as a Luminous saving claim.

### Machine-readable local scenario records

The following source-qualified examples are included for reproducible downstream use:
- `fixtures/ev-sa-city-of-johannesburg-2026-27-large-customer-tou-lv.json`, validated against `schemas/ev-sa-tariff-scenario-v0.1.schema.json`;
- `fixtures/ev-farizon-supervan-sa-oem-tco-reference-2026-11.json`, validated against `schemas/ev-oem-tco-reference-v0.1.schema.json`.

The tariff record preserves seasonal TOU rates, service/capacity/demand charges, local clock bands, qualifying criteria, the 70 kVA minimum / 80%-of-three-highest-demand ratchet rule, the power-factor/reactive-energy rule, stated surcharges and VAT exclusions. It still does not invent the site's meter demand integration interval, contracted notified maximum demand, written tariff approval or actual invoice values. The OEM record preserves the vendor's scenario assumptions and its unresolved VAT/cost boundaries. Neither fixture is a live account bill, measured fleet result or Luminous operating-cost claim. A strict schema-shape audit is not proof that the economic model has been reproduced.

South African Section 12V/AIS incentives remain outside the base-case cash flow until eligibility, asset use, taxpayer structure and interaction are independently confirmed.

## 7. Matched benchmark cases

The benchmark matrix should include, where model applicability and data allow:
- NLR parcel delivery and refuse cycles from DriveCAT as external US vocational reference cases;
- a transparent road-load/grade/stop-start reference with hand-checkable known answers;
- locally measured South African commercial mission records admitted under #7970/#7971;
- exact local production BEV competitor variants from #7953;
- matched ICE and non-BEV electrified alternatives;
- Luminous candidate configurations with exact configuration digest.

Every paired case should match:
- vehicle class/GVM category and finished mass boundary;
- payload definition, occupants, options, body mass and cargo distribution;
- route/drive cycle, grade, stop density, speed trace and annual utilization;
- ambient/HVAC and auxiliary assumptions to the extent the model supports them;
- charging and energy meter boundaries;
- lifetime, financing, discounting, replacement, maintenance and residual assumptions;
- electricity/fuel price trajectory and currency basis.

Where a variable cannot be matched, record the discrepancy and restrict the comparison claim rather than adjusting an unexplained value to make the candidate look favourable.

## 8. Outputs and reporting

Use the ledger fields actually emitted by the pinned version. Where available, capture:
- discounted TCO and levelized cost per distance;
- energy economy and kWh per distance;
- component and acquisition cost breakdowns;
- battery/ESS cost and mass assumptions;
- payload-capacity opportunity cost;
- charging/fueling dwell duration, labor and opportunity cost;
- maintenance/repair downtime and opportunity cost;
- range, acceleration and gradeability metrics with their exact test cycle and conditions.

Keep the following quantities separate:
- battery-terminal kWh;
- charger-input kWh;
- site/grid-import kWh;
- fuel energy and electricity energy;
- cost per vehicle-km;
- cost per payload tonne-km;
- cost per completed on-time mission;
- T3CO discounted TCO under its declared functional and economic unit.

Miles/km, Wh/kWh and currency transformations must have frozen known-answer tests and source digests. Do not multiply an average cost-per-mile into a ZAR-per-delivery value without matching route distance, utilization, payload work, service completion and cost boundary.

Report paired deltas, model residuals, scenario sensitivity, unsupported domains and all failed/indeterminate cases. No single weighted score may hide a hard payload, axle, safety, service or regulatory failure.

## 9. Acceptance and promotion gates

### Software / model reproducibility
- Exact T3CO 2.1.2 source commit and package identity are pinned.
- 100% of Vehicle/Scenario/Config/auxiliary/drive-cycle inputs have hashes and source/license provenance.
- Every field mapping is MAPPED, OMITTED_WITH_RATIONALE, UNSUPPORTED or UNRESOLVED.
- Repeated frozen baseline runs reproduce outputs within a preregistered numeric tolerance.
- Serial/parallel equivalence is checked where the selected optimization path supports it.
- Currency, energy, distance, discount-period and payload-unit conversions have known-answer tests.
- Unsupported fields, model warnings and failed runs remain visible.
- No result is accepted without source/configuration identity and declared functional/economic boundary.

### Fair comparison
- Both models receive identical supported mission/economic inputs within the comparison lane.
- Fixed-candidate T3CO output is distinguished from T3CO optimizer output.
- The Luminous Pareto frontier is distinguished from a physically optimized/validated vehicle.
- The complete result set, including failed, infeasible, unsupported and indeterminate candidates, is retained.
- No output is promoted to field evidence without independent instrumented observations.

### Performance ambition
Do not predeclare a percentage improvement before a measured baseline and uncertainty budget exist. After paired held-out South African mission data is admitted, preregister measurable hypotheses:
- lower per-vocation energy prediction error;
- better-calibrated reserve and mission-completion envelopes;
- more accurate ZAR cost per completed service from local tariff and downtime evidence;
- earlier and lower false-feasible acceptance for mass/axle constraints;
- lower decision regret when selecting pack/body configurations across payload and reserve trade-offs.

A useful result may be that T3CO is better on one task and Luminous adds value on another. Publish that result honestly.

## 10. Reuse and ownership

- #7983 owns the T3CO 2.1.2 comparative protocol and South African scenario pack.
- #2164 owns the general industry-comparison harness and evidence policy.
- #7970/#7971 own South African duty-cycle data admission and quality.
- #7941/#7950 own the mission evaluator and executable static package frontier.
- #7892 owns LC-02 CAD-ready package and as-built mass ledger.
- #7955 owns refrigeration and thermal architecture.
- #2139 owns depot/grid-capacity scheduling and resilience.
- #7240 owns forecast calibration and deployment shift.

This protocol does not create a second TCO engine, FASTSim replacement, fleet optimizer, drive-cycle library or raw telematics store.

## 11. Claim ceiling

No T3CO run has yet been executed against a Luminous candidate by this protocol. No model superiority, cost saving, energy reduction, range, payload, reliability or field advantage is claimed. T3CO 2.1.2 is an external comparison baseline, not a South African physical truth source. Any comparison requires pinned inputs, localized economic data, matching duty conditions and independent measurement evidence.
