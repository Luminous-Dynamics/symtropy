# South African EV commercial vehicle competitor ledger — 28 November 2026

**Purpose:** date-stamped design-input and benchmark-source ledger for Luminous EV family  
**Tracking:** #7953 (market ledger), #7888 (family architecture), #7892 (LC-02), #7954 (LC-03), #7941 (mission benchmark)  
**Evidence class:** OEM-published / distributor-published / secondary market publication; not independent matched tests or dealer quotations.

## 1. Executive findings

The initial comparison set was materially incomplete. A Cars.co.za article dated 23 November 2026 identifies five fully electric panel vans available in South Africa. Several exceed the original LC-02 concept targets of 900–1,100 kg payload and 4.8–7.0 m³ cargo volume.

The design problem must therefore move from "design a 70 kWh electric van" to a constrained package frontier across:
- as-built payload and axle margins;
- usable cargo volume, aperture geometry and loading ergonomics;
- battery mass / usable energy / charge curve;
- loaded mission energy and reserve;
- body auxiliary and refrigeration energy;
- acquisition price, conversion cost, repairability and cost per completed delivery.

A larger nominal pack is not automatically superior. For instance, Farizon's V7E page shows a 130 kg maximum-payload difference between the 50 kWh and 67 kWh variants, with the same nominal cargo volume. This is precisely the battery mass–payload trade that LC-02 should expose in its design space.

## 2. Local BEV panel-van market

Cars.co.za's 23 November 2026 report identifies five panel vans as currently available locally and gives November 2026 starting prices. The following table reconciles that secondary-market snapshot with local OEM pages where available.

| Vehicle / version | Battery | Cargo volume | Published payload | Local published range | November 2026 starting price (secondary source) |
|---|---:|---:|---:|---:|---:|
| Farizon V7E L1H1 50 kWh | 50 kWh | 6.95 m³ | 1,338 kg | Farizon OEM: 240 km WLTP combined | R599,000 |
| MAXUS eDeliver 3 | 50.23 kWh | 4.8 m³ | 945 kg | 250 km WLTP combined | R764,750 |
| Foton eView | 50 kWh LFP | 7.0 m³ | 1,150 kg | 195 km listed; local brochure identifies WLTP | R850,000 |
| Farizon SV L1H1 | 83 kWh | 6.95 m³ | 1,265 kg | 376 km as reported for local L1H1 | R899,000 |
| MAXUS eDeliver 5 panel van | 64 kWh | 8.7 m³ | 1,220–1,265 kg | 301 km WLTP combined on current OEM page | R913,100 |

### 2.1 Farizon V7E specification conflict

There is a material local-source inconsistency:
- Farizon's official South African page lists 50 kWh / 240 km WLTP and 67 kWh / 328 km WLTP, with 1,338 kg / 1,208 kg maximum payload respectively.
- Cars.co.za's 23 November article reports 328 km / 475 km for the 50 kWh / 67 kWh versions.

Use the OEM local page provisionally. Do not use the higher values in a leaderboard until a VIN/variant-specific South African CoC or test-cycle source and written dealer confirmation are obtained.

Farizon official page also lists 100 kW DC, 20–80% in up to 18 minutes (50 kWh) or 30 minutes (67 kWh), and 11 kW AC. These are manufacturer figures; pack temperature and actual charge curves still require testing.

### 2.1.1 V7E variant-level mass and package trade

The current Farizon South Africa V7E OEM page provides a useful same-body, same-GVM variant comparison:

| Local V7E variant | Nominal battery | Kerb mass | GVM | Published max payload | Cargo volume |
|---|---:|---:|---:|---:|---:|
| 50 kWh | 50 kWh | 1,812 kg | 3,150 kg | 1,338 kg | 6.95 m³ |
| 67 kWh | 67 kWh | 1,942 kg | 3,150 kg | 1,208 kg | 6.95 m³ |

The OEM page also lists 500 mm loading height, 1,250 mm between wheel arches and 12 m turning circle for the model. The 17 kWh nominal increase is paired with a 130 kg kerb-mass increase and 130 kg payload reduction at fixed GVM, equivalent to 7.65 kg of net variant-mass increase per added nominal kWh.

This is a **variant-level net mass/payload observation**, not a direct measurement of the battery pack mass. It can include trim or other component changes and must not be used as a universal battery-specific-mass factor. Obtain VIN/variant-specific weighing and equipment reconciliation before calibration or teardown-level conclusions.

Engineering implication: every LC-02 candidate must carry explicit battery mass, location, body/option mass and axle centroid. Compare useful route reserve and time-to-ready against the payload capacity given up by each larger pack. The V7E's 50/67 kWh trade is an unusually relevant local comparator because the OEM reports both options with the same cargo volume and 3,150 kg GVM.

Source: Farizon South Africa V7E official product page, accessed 28 November 2026: https://www.farizon.co.za/v7e

### 2.2 MAXUS eDeliver 3

Current MAXUS South Africa product page lists 50.23 kWh, 250 km WLTP combined, 4.8 m³, 945 kg payload and 22.4 kWh/100 km WLTP combined, with 5–80% DC charging in 45 minutes. MAXUS also reports five vehicles in commercial operation, totalling 327,000+ km, on its product page. Treat that as an OEM-reported fleet demonstration, not independent fleet measurement or a matched test.

The local brochure and page have some version/date differences in figures; use the current local OEM page for the 28 November 2026 snapshot and verify the exact variant in a dealer quote.

### 2.3 Foton eView

Foton South Africa's product page lists 50 kWh LFP, 85 kW peak motor output, 290 Nm, 195 km battery range and 7 m³ cargo volume. Its local brochure lists 3,150 kg GVM, 2,000 kg kerb mass and 1,150 kg payload. Cars.co.za reports a November starting price of R850,000. Confirm the exact homologated variant and payload definition before treating the brochure figure as the available-cargo mass.

### 2.4 Farizon SV L1H1

Cars.co.za reports the South African L1H1 version at 83 kWh, 170 kW / 336 Nm, 6.95 m³, 1,265 kg payload, 376 km range and R899,000 starting price. A local Farizon distributor page displays broader SV-family maxima of 9–13 m³, 1,390 kg gross payload and 350–551 km range. Do not combine those family maxima with the specific L1H1 row; retain exact model-year and body identity.

### 2.5 MAXUS eDeliver 5

Current MAXUS South Africa page lists a 64 kWh battery, 301 km WLTP combined, 8.7 m³, 1,220–1,265 kg payload, 120 kW, 23.9 kWh/100 km and 20–80% DC in 36 minutes. Cars.co.za reports a November starting price of R913,100 and 1,220 kg panel-van payload. Treat OEM variant range as a range across exact configurations, not a single guaranteed configuration.

## 3. South African battery-electric bakkies

### 3.1 Geely Riddara RD6

Cars.co.za's 23 September 2026 bakkie comparison identifies the Riddara RD6 as the only fully electric double-cab bakkie then listed in its local market snapshot. Geely's Riddara brand announced right-hand-drive RD6 / RD6 ECON launch in South Africa in September 2026.

Cars.co.za lists:
- Econ RWD: 63 kWh, 180 kW / 309 Nm, 1,115 kg payload, 2,500 kg braked towing;
- Econ AWD: 73 kWh, 280 kW / 485 Nm, 1,235 kg payload, 3,000 kg braked towing;
- Apex AWD: 1,030 kg payload, 3,000 kg braked towing, starting from R781,900;
- range starts at R611,900.

These are publication-reported derivative values; confirm exact variant, GVM, axle ratings and CoC. Its unibody-oriented electric platform is an important comparator, but not a substitute for a ladder-frame durability benchmark if LC-03 is developed for high fatigue, concentrated loads and severe off-road service.

### 3.2 MAXUS eTerron 9

Current MAXUS South Africa product page lists:
- 102.2 kWh battery;
- 430 km WLTP combined range;
- 620 kg maximum payload;
- 3,500 kg braked / 750 kg unbraked towing;
- 4WD;
- 20–80% DC in 42 minutes on 115 kW.

It is a high-energy, tow-oriented product. Its 620 kg published payload demonstrates why "bakkie capability" cannot be represented by one scalar. Payload-first and tow-first utility missions must be evaluated separately. Confirm local stock/price and exact approval variant directly with MAXUS; the product page is not a dealer quotation.

### 3.3 Electrified but not BEV competitors

For total-cost and mission comparisons, retain these distinct powertrain classes:
- Foton Tunland V7/V9 48 V mild hybrid;
- Toyota Hilux 2.8GD-6 MHEV;
- Changan Hunter K50 REEV, with petrol generator;
- BYD Shark 6 PHEV.

They are not BEV efficiency leaderboard peers, but they are real commercial customer alternatives. Their fuel use, grid electricity, liquid fuel, battery energy, towing, payload, maintenance and lifecycle boundaries must be modeled separately.

## 4. What this means for Luminous LC-02

### 4.1 Previous concept target is not yet competitive differentiation

The earlier LC-02 concept was:
- 55 / 70 kWh;
- 4.8–7.0 m³;
- approximately 900–1,100 kg target payload;
- 4.6–5.2 m length.

This does not yet beat the best local offerings on payload or cargo volume. We must not market it as a differentiated specification.

### 4.2 Revised design-space hypotheses

Investigate these competitive targets, always subject to mass/axle/tyre/brake/CG/crash constraints:
- 3,150 kg and 3,500 kg GVM variants as separate exact vehicle configurations;
- 50–55 kWh urban pack and 64–75 kWh extended-shift pack;
- 7.0 m³ / 1,150 kg finished-payload competitive floor;
- 8.0–8.7 m³ and 1,200–1,250 kg finished payload as a long/high-roof stretch candidate;
- cargo floor height at or below 550 mm as a packaging study, not a fixed requirement;
- turning circle ≤11.5 m as a stretch target;
- 20–80% charging curve target by pack and qualified temperature rather than peak kW; investigate 18–25 minutes for smaller pack and ≤30 minutes for larger pack only if cell acceptance and battery life evidence support it.

Do not raise the target spec without checking whether the whole product can achieve it. These are search bounds for a multi-objective design study.

### 4.3 Metrics that matter more than nominal range

- delivered payload after body, occupants, tools and accessories;
- usable cargo volume and Euro-pallet fit / between-wheel-arch width;
- battery-terminal Wh per payload tonne-km from segment payload states;
- reserve-safe completed route with refrigeration/HVAC/PTO;
- energy per on-time delivery;
- charge curve under identical pack temperature, EVSE power and SOC;
- local spares, repair time, pack/service access, body-conversion lead time;
- total ownership cost and depot connection cost.

## 5. What this means for Luminous LC-03

Separate:
- payload-first 4×2 work bakkie, target ≥1,100 kg finished rated payload as a hypothesis;
- towing / rough-road / 4×4 derivative, with a separately declared bed payload, trailer mass, tow-ball download, GTM, grade and thermal envelope.

A 2.5–3.0 tonne braked towing target is a useful initial stretch study; 3.5 tonnes must not be assumed achievable simply because the eTerron 9 lists that rating. Compare the payload/tow trade directly and test simultaneous load states.

## 6. Competitive test protocol

Every rival comparison must pin:
- exact model year, VIN/variant, battery, drive, cab/body and options;
- local GVM, kerb mass, axle and tyre limits;
- payload definition, including occupants/equipment;
- cargo volume, floor height, aperture and wheel-arch geometry;
- range cycle and exact cycle value;
- charger input power and 20–80% SOC charge curve;
- source date, source owner, URL, document revision and evidence class;
- written price/quote date, VAT/freight/extras and warranty/service conditions.

Physical tests must use the same route, payload distribution, driver policy, tyres/pressure, ambient, HVAC, auxiliary loads and charging boundary. Publish all failed runs and measurement uncertainty.

## 7. Sources

- Cars.co.za, 23 Nov 2026, five BEV panel vans: https://www.cars.co.za/motoring-news/5-fully-electric-panel-vans-available-in-sa/365457/
- Farizon V7E official SA page: https://www.farizon.co.za/v7e
- MAXUS eDeliver 3: https://maxus.co.za/edeliver3/
- Foton eView: https://fotonsa.co.za/new-models/eview-panel-van/
- Foton eView brochure: https://www.fotonrustenburg.co.za/models/eview-panel-van/files/brochures/Foton%20eView%20Panel%20Van%20Brochure.pdf
- Farizon SV local page: https://www.farizontrucks.co.za/farizon-sv-panel-van
- MAXUS eDeliver 5: https://maxus.co.za/edeliver5-panel-van/
- Cars.co.za, 23 Sep 2026, electrified bakkies: https://www.cars.co.za/motoring-news/the-5-electrified-double-cab-bakkies-on-sas-new-vehicle-market/358686/
- Riddara official South Africa launch announcement: https://www.riddara.com/newsroom/20260916
- MAXUS eTerron 9 local page: https://maxus.co.za/eterron9/

## 8. Claim ceiling

This is a date-stamped market-research snapshot. Manufacturer/distributor and media specifications/prices are not independent matched tests, exact dealer quotations, or confirmation of homologation for every derivative. No Luminous product performance, price competitiveness, payload, range, warranty, production capability or superiority is claimed.


## 9. Live listing and OEM correction — 17 December 2026

The November snapshot remains a dated market baseline. The following live listing/OEM details were checked again on 17 December 2026 and should be kept in a separate evidence lane from manufacturer starting prices.

### 9.1 Farizon V7E live advertised listing

AutoTrader's South African V7E inventory page showed one active listing in December 2026 at **R595,000** for a new 2026 V7E L1H1 50 kWh panel van in Milnerton. The individual listing says price before fees/extras and gives 240 km range; it was last updated 23 October 2026. This is a current online advert, not an accepted purchase quote, stock confirmation or delivered fleet price.

Sources:
- AutoTrader live V7E overview: https://www.autotrader.co.za/cars-for-sale/farizon/v7e
- Individual 2026 V7E 50 kWh listing: https://www.autotrader.co.za/car-for-sale/farizon/v7e/panel-van/28805531

The current local Farizon OEM page clarifies its two battery variants:
- 50 kWh: 240 km WLTP combined, 1,338 kg max payload;
- 67 kWh: 328 km WLTP combined, 1,208 kg max payload;
- both list 6.95 m³ volume, 500 mm cargo loading height, 1,250 mm between wheel arches, 12 m turning circle, 100 kW DC and 11 kW AC;
- 20–80% DC is listed as up to 18 minutes on 50 kWh and up to 30 minutes on 67 kWh.

This resolves the earlier reported 328/475 km discrepancy in favour of the official local OEM page (240/328 km). Do not keep the contradictory secondary-source range pair as an accepted South African product figure.

Official source: https://www.farizon.co.za/v7e

### 9.2 MAXUS eDeliver 5 live advertised listing

A Commercialfind listing viewed 17 December 2026 showed a new 2026 SAIC MAXUS eDeliver 5 L2H2 64 kWh panel van in Pretoria at **R739,000 excluding VAT / R849,850 including VAT**, 0 km. The listing says its specifications are a guideline and should be confirmed with the seller. It reports 1,940 kg tare, 120 kW, 64 kWh LFP, 23.9 kWh/100 km, and 20–80% DC in 36 minutes at 70 kW (listing specification).

This listing differs from Cars.co.za's November reported starting price of R913,100. Keep both as different dated evidence types:
- November media-reported starting price: R913,100;
- 17 December advertised dealer/listing price: R849,850 incl. VAT / R739,000 excl. VAT.

Neither is a binding fleet quotation. Written quotations must state body variant, payload, warranty, service/maintenance, delivery, fees, VAT, discount conditions and price validity.

Sources:
- Commercialfind 2026 eDeliver 5 L2H2 listing: https://www.commercialfind.co.za/commercials-for-sale/listing/SAIC-Maxus-eDeliver-5-L2H2-(64kWh)-Panel-Van/8718765
- MAXUS SA official eDeliver 5 page (64 kWh, 301 km WLTP combined, 8.7 m³, 1,220–1,265 kg, 20–80% DC 36 min): https://maxus.co.za/edeliver5-panel-van/

### 9.3 Pricing evidence rules

Maintain separate columns and date stamps for:
1. OEM list/starting price;
2. media-reported starting price;
3. public dealer advert;
4. written dealer quote;
5. signed fleet purchase order;
6. delivered/registered cost including fees, VAT and conversion.

A public online listing can be used to form a dated market hypothesis, but it is not proof of an available unit or a price a fleet can actually purchase at. Do not compare ex-VAT and VAT-inclusive prices or include conversion cost on only one side.

### 9.4 Competitive implications

The local benchmark should now use a dated range:
- V7E 50 kWh is advertised at R595,000 in one live AutoTrader listing and has OEM-published 1,338 kg payload / 6.95 m³;
- eDeliver 5 L2H2 is advertised at R849,850 incl. VAT in one Pretoria listing and has OEM-published up to 8.7 m³ / up to 1,265 kg.

This strengthens the urgency of a package-plus-economics comparison. The Luminous LC-02 cannot claim price, payload or energy superiority from these advertised figures alone; it must compare exact finished-body configurations and obtain written quotes and matched mission evidence.


## 10. Competitive bar reset — 17 December 2026

The original LC-02 design-study floor of **7.0 m³ / 1,150 kg** should not be described as a market-leading target. Current local OEM specifications already reach or exceed it:

| Exact market reference | Battery | OEM-reported cargo volume | OEM-reported payload | OEM range / energy / charge claims |
|---|---:|---:|---:|---|
| Farizon V7E 50 kWh | 50 kWh | 6.95 m³ | 1,338 kg | 240 km WLTP combined; 20–80% DC up to 18 min |
| Farizon V7E 67 kWh | 67 kWh | 6.95 m³ | 1,208 kg | 328 km WLTP combined; 20–80% DC up to 30 min |
| MAXUS eDeliver 5 Panel Van | 64 kWh | Up to 8.7 m³ | 1,220–1,265 kg | 301 km WLTP combined; 23.9 kWh/100 km; 20–80% DC 36 min |

The Farizon South African OEM page reports both battery options at the same 3,150 kg GVM, with a 130 kg kerb-mass increase and 130 kg payload reduction for the 67 kWh variant, while the cargo volume remains 6.95 m³. This is a useful variant-level mass/payload trade, not a direct measurement of pack mass.

MAXUS South Africa's eDeliver 5 Panel Van page advertises the 8.7 m³ maximum cargo volume and 1,220–1,265 kg payload range. The exact local body/seat/trim combination corresponding to each maximum must be pinned before treating both headline maxima as simultaneous values on one VIN/variant. Do not mix a high-roof body volume with payload from another derivative.

Sources checked 17 December 2026:
- Farizon South Africa, V7E: https://www.farizon.co.za/v7e
- MAXUS South Africa, eDeliver 5 Panel Van: https://maxus.co.za/edeliver5-panel-van/

### 10.1 Reframe the engineering win condition

The 7.0 m³ / 1,150 kg floor is a **minimum study gate**, not differentiation. The 8.0–8.7 m³ / 1,200–1,250 kg stretch band is also already represented by a local OEM's advertised envelope. LC-02 should not proceed on the assumption that increasing either headline number automatically creates a competitive vehicle.

The new primary challenge is to demonstrate a **higher serviceable-work frontier** on the same customer manifest and route:

1. Retain both Farizon V7E battery variants and the exact MAXUS eDeliver 5 Panel Van derivative as the first physical comparator set.
2. Match GVM category, exact body/battery variant, occupants/equipment, tyre and axle limits, load distribution, ambient, route, driver policy, HVAC and charging boundary.
3. Measure *finished* payload after all production body, battery, conversion, occupant, option and equipment masses. Measure the usable cargo envelope and access apertures; do not substitute nominal catalogue volume.
4. Reproduce the same multi-drop item manifest with identical stop sequence and item masses. Measure direct-extraction rate, rehandles, unload labour time, missed service windows, cargo restraint, and mass/axle state after every delivery.
5. Meter battery-terminal Wh per payload tonne-km and Wh per on-time delivery on the same route. Report reserve at return and actual 20–80% charge curves at matched pack temperature and EVSE power.
6. Compare lifecycle cost per completed on-time delivery, including vehicle/body cost, energy, labour, downtime, maintenance, charging installation and residual value.

### 10.2 Proposed stretch hypotheses — not achieved results

- At least **10% lower battery-terminal Wh per payload tonne-km** than the best matched physical comparator, without losing reserve or on-time performance.
- At least **20% lower cargo-access/rehandling labour time** on a preregistered multi-drop manifest, with 100% manifest mass reconciliation and no added safety/qualification failures.
- At least **5% lower cost per completed on-time delivery** on a disclosed fleet TCO boundary.
- No regression in hard GVM, axle, tyre, restraint, body structural and approval gates.

All percentages are research hypotheses. The baseline must be measured first, and uncertainty/confidence intervals must be reported. No value here is a prediction of LC-02 capability or a superiority claim.

### 10.3 Architecture consequence

This pushes the differentiator away from a simple battery-and-cube race toward a vehicle-plus-operations system:
- body/bay geometry and doors optimized for stop order;
- layouts planned for extraction, not just static utilization;
- lightweight body/fit-out with measured structural and restraint load paths;
- load-state sensors and payload/axle-margin awareness;
- mission-specific smaller pack when route reserve supports it;
- high-efficiency thermal/body auxiliaries and predictable charging;
- serviceable modular components, repairability and low downtime.

The optimizer must not trade away hard safety or approval gates to improve utilization, energy or cost.
