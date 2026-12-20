# Standards and Industry Map — checked 20 December 2026

## 1. EN 17860 carrier-cycle family

The EN 17860 family is the principal European carrier-cycle standards reference to evaluate for cargo-cycle product architecture. Applicability depends on intended use, track count, gross mass, passenger use, trailer configuration and exact design.

| Part | Published subject | Luminous use |
|---|---|---|
| EN 17860-1 | Terms and definitions | Vocabulary and configuration classification |
| EN 17860-2:2024+A1:2026 (AENOR lists In Force from 17 June 2026); DIN EN 17860-2:2026-10 is the German national publication listed as available pre-publication in October 2026 | Lightweight single-track carrier-cycle mechanical aspects | LumaCargo-R longtail and LumaCargo-F front-loader, if in scope |
| EN 17860-3:2024 | Lightweight multi-track carrier-cycle mechanical aspects | Trike architecture, if in scope |
| EN 17860-4:2025 | Heavyweight carrier-cycle mechanical and functional aspects | Heavy-duty cycle architectures, if in scope |
| EN 17860-5:2024 | Electrical aspects | Assisted drive, battery, BMS and charger on covered carrier cycles |
| EN 17860-6:2025 | Passenger transport | Family/passenger versions, if in scope |
| EN 17860-7:2024 | Cargo trailers | Trailer configurations, if in scope |

Public scope listings for EN 17860-2:2024+A1:2026 state up to 250 kg MGVW where the manufacturer defines the carrier cycle for private use and up to 300 kg where the manufacturer defines it for commercial use. Confirm precise wording, conditions and intended-use classification in the licensed normative edition. Part 3's public scope summary states 300 kg MGVW for lightweight multi-track carrier cycles. Confirm all applicability and exact test clauses from licensed normative standards before design freeze.

Part 5 explicitly excludes charging stations. A Luminous inductive dock is therefore not qualified by cycle/battery/charger conformity alone. Treat the dock as a separately engineered product with its own electrical, EMC, field-exposure, foreign-object detection, thermal, ingress, interoperability and functional-safety case.

## 2. Manufacturer-published comparison anchors

These are vendor-published ratings, not matched independent test results.

| Product / configuration | Published mass limit | Published component facts | Source |
|---|---:|---|---|
| Tern GSD Gen 3 | 210 kg MGVW | 100 kg rear rack; 130 kg max rider; manual states bike 32–34 kg without battery | Tern product safety and manual |
| Urban Arrow FamilyNext² | 250 kg combined bike+rider+load | 55.6 kg unladen; 125 kg max rider | Urban Arrow official specification / manual |
| Riese & Müller Load4 75 | 200 kg GVWR | 37.1 kg listed weight; 110 kg max rider; 15 kg luggage rack | Riese & Müller official specification |

Primary-source URLs:
- https://www.ternbicycles.com/us/explore/product-safety/how-we-test-our-cargo-and-passenger-carrying-bikes-safety
- https://live.ternbicycles.com/2025-03/24-TN-UM-QSG-GSD-g3-EN-ES-FR-DE-IT_WEB.pdf
- https://urbanarrow.com/family-bikes/familynext-two
- https://www.urbanarrow.com/manual-familynext-2
- https://www.r-m.de/en-us/bikes/load4-75/

Important comparison caveats:
- Model variants and installed batteries change unladen mass.
- MGVW, rack, seat, box, wheel, tyre and rider ratings are distinct limits.
- Do not subtract a bike's weight without battery from MGVW if the MGVW definition includes battery mass.
- Do not infer cargo allowance until all non-cargo mass and each placement/component rating are known.
- Published maximum range, torque and nominal Wh are not matched mission results.

## 3. Battery and passport requirements

The US CPSC's micromobility lithium-ion battery rule is a proposed rule under 16 CFR Part 1265 / RIN 3041-AE10, not a final rule as checked 20 December 2026. Public technical meetings on battery and electrical-system proposals occurred on 9 and 10 December 2026. Track final rulemaking and the exact product/market scope; do not represent the proposal as binding law.

The EU Batteries Regulation Article 77 states that, from 18 February 2027, each LMT battery placed on the market or put into service must have an electronic battery passport. The exact product category and operator responsibilities must be checked for each market placement. Luminous should design serial identity, event lineage, repair/repurpose and data access boundaries now, while reusing the Mycelix Battery Passport owner rather than creating a duplicate registry.

## 4. South African classification

The South African Government's page for National Road Traffic Amendment Act 8 of 2024 lists commencement as “To be proclaimed” as checked 20 December 2026. The Act text includes a proposed power-assisted pedal-cycle definition with pedals, integral motor, maximum mass of 30 kg and design speed not exceeding 25 km/h, subject to prescribed requirements. Do not treat that amended definition as operative until commencement and implementing regulations are verified.

Official source:
https://www.gov.za/documents/acts/national-road-traffic-amendment-act-8-2024-english-afrikaans-10-dec-2024

The design programme must obtain a current NRCS / Department of Transport / legal classification opinion for each proposed configuration, especially cargo bicycles above 30 kg, speed-pedelecs, throttle modes, adaptive cycles, cargo trikes and trailers.

## 5. Wireless power boundary

SAE J2954_202408 is a stationary light-duty vehicle wireless power transfer specification. It defines interoperability, EMC/EMF, performance, safety and testing and supports charging levels up to 11 kVA. It is not a cargo-bicycle charging-station standard and does not establish a dynamic-road charging system.

EN 17860-5 excludes charging stations. Luminous should baseline safe conductive charging for cycles and qualify any inductive dock as a separate system. Do not use SAE J2954 alone as a claim of bicycle dock conformity.

## 6. Research and vendor demonstration evidence

- NTT/Mitsubishi Heavy Industries reported 1 kW optical launch and 152 W received over 1 km in a 2025 atmospheric-turbulence experiment. This is a component/system experiment, not passenger-aircraft power qualification.
- Reach Power reported a 10-hour autonomous wireless-powered drone demonstration in October 2026. The public report is a vendor-reported demonstration; independent raw data sufficient for a matched efficiency comparison has not been established by this work package.
- These belong to the wider Symtropy / Power Fabric wireless-energy research. This bicycle crate does not implement a second WPT model.

## 7. External source list

- DIN EN 17860 search/status: https://www.din.de/en/meta/search/61764!search?query=DIN+EN+17860
- Swedish Institute for Standards, EN 17860-2:2024+A1:2026: https://www.sis.se/en/produkter/road-vehicles-engineering/cycles/ss-en-17860-22024a12026/
- EN 17860-3 public scope: https://cdn.standards.iteh.ai/samples/74083/947b47d4a5aa4cc48cd5f248d29553c7/SIST-EN-17860-3-2024.pdf
- EN 17860-5 scope: https://files.infocentre.io/files/docs_clients/126_2025459362_4665630_EN_17860-5_2024.pdf
- CPSC proposed rule: https://www.govinfo.gov/content/pkg/FR-2026-06-24/pdf/2026-12749.pdf
- CPSC December 9 technical meeting: https://www.cpsc.gov/Newsroom/Public-Calendar/2026-12-09-103000/TC-2271-CPSC-Proposed-Rulemaking-on-Topic-of-Batteries-for-Use-in-Electric-Vehicles-Micromobility-Consumer-Products
- EU Batteries Regulation Article 77: https://eur-lex.europa.eu/eli/reg/2023/1542/oj
- SAE J2954: https://saemobilus.sae.org/standards/j2954_202408-wireless-power-transfer-light-duty-plug-electric-vehicles-alignment-methodology
- NTT/MHI experiment: https://www.mhi.com/news/250917.html
- Reach Power demonstration: https://reachpower.com/news/wireless-powered-drone-10-hour-flight/


## 8. Edition-status caution

The European EN 17860-2:2024+A1:2026 listing at AENOR shows an edition date of 17 June 2026 and status In Force. DIN's German national implementation, DIN EN 17860-2:2026-10, is listed as available pre-publication in October 2026 and replaces DIN EN 17860-2:2025-06. These catalogue statuses are not conflicting: they describe the EN amendment and a national publication route. The programme must use the exact national adoption and effective edition agreed with the conformity laboratory for the target market.

AENOR listing: https://tienda.aenor.com/en/p/norma-cen-en-17860-2-2024-a1-2026-83789



DIN Media lists DIN EN 17860-2:2026-10 as available pre-publication in October 2026 and states that it replaces DIN EN 17860-2:2025-06. This public catalogue status is not a substitute for obtaining the exact licensed national/adopted normative text, checking publication/effectivity status in the target market, and confirming whether the 2026 document is the applicable edition for product certification. The Luminous clause matrix must be frozen against the exact laboratory-agreed edition, not this summary.


## 9. Additional national publication status

DIN's national committee listing currently shows:
- DIN EN 17860-2:2026-10, EN 17860-2:2024+A1:2026;
- DIN EN 17860-3:2025-06, EN 17860-3:2024;
- DIN EN 17860-4:2026-06, EN 17860-4:2025;
- DIN EN 17860-5:2025-06, EN 17860-5:2024;
- DIN EN 17860-6:2026-06, EN 17860-6:2025;
- DIN EN 17860-7:2025-06, EN 17860-7:2024.

Source: https://www.din.de/en/getting-involved/standards-committees/nasport/national-committees/68242/wdc-grem%3Adin21%3A193947083%21search-grem-details?masking=true

