# EV Cargo Securement Qualification Contract v0.1

**Status:** requirements/applicability research and physical test plan; no component or vehicle securement qualification claimed  
**Date:** 17 December 2026  
**Tracking:** #8202; 3D cargo state #8008; LC-02 package #7892; body interface #7946; SOTA loading reproduction #8201

## 1. Critical scope decisions

### ISO 27956:2009 is the primary delivery-van equipment reference to assess

The official ISO page states that ISO 27956:2009 applies to vehicle-relevant equipment for securing cargo in delivery vans with GVM up to 7.5 tonnes, including N1 and N2 vehicles. It sets minimum requirements and test methods for cargo securing intended to protect occupants from shifting cargo. Its scope includes partitioning systems and lashing points. ISO says this edition was last reviewed and confirmed in 2024 and remains current.

Official page: https://www.iso.org/standard/44442.html

For a goods vehicle derived from an M1 passenger car, the standard's scope note limits application to the partitioning-system requirements. Exact category and design lineage must be established for each Luminous derivative.

### EN 12195-1:2010 is not a generic LC-02 lashing calculation

The standard's scope expressly excludes vehicles with a total weight equal to or below 3,500 kg and notes that lighter vehicles may experience higher road acceleration values. LC-02's target GVM is at this boundary. Do not invoke the EN 12195-1 calculation method as if it automatically qualifies a 3,500 kg N1 van.

References:
- BSI standard record: https://knowledge.bsigroup.com/products/load-restraining-on-road-vehicles-safety-calculation-of-securing-forces
- SIS standard record: https://www.sis.se/en/produkter/packaging-and-distribution-of-goods/freight-distribution/other/ssen1219512010/
- Text preview, including scope: https://cdn.standards.iteh.ai/samples/32961/4592590bcf194f1a8ffa917a5db7d258/SIST-EN-12195-1-2011.pdf

Use EN 12195-1 only for vehicle/transport configurations where it is in scope and adopted/applicable. Do not copy its acceleration factors into the N1 product test without a qualified standards/applicability rationale.

### South African legal floor

Regulation 246 of the National Road Traffic Regulations prohibits operating a vehicle carrying goods unless goods are safely contained in the body or securely fastened and protected against being dislodged/spilled; loads must not obscure the driver's required view.

Regulations 330A–330C set consignor/consignee obligations around overloaded vehicles, require written payload and distribution information, require a sufficiently accurate method for establishing vehicle/axle mass and keeping load records, and prescribe goods declaration information to be carried.

Sources:
- Government Gazette R.846/2014 amendments (Regulations 330A–330C): https://www.gov.za/sites/default/files/gcis_document/201411/38142rg10303gon846.pdf
- Current consolidated Regulation 246: https://api.acts.co.za/national-road-traffic-act-1996/r225_246__manner_in_which_good.php
- Current consolidated Regulation 330A: https://www.acts.co.za/national-road-traffic-act-1996/r225_330a__offering_and_accept

Confirm current legal text and interpretation with qualified South African regulatory counsel/technical service before relying on it for product approval or customer contracts.

## 2. Paradigm: qualify the entire restraint load path

A cargo restraint is only as strong as the complete path:
cargo/package → contact and support surfaces → blocking or restraint device → lashing point/partition/body panel → body attachments → chassis/body structure → protected occupant zone.

A high-rated webbing strap cannot compensate for an inadequately anchored ring, weak floor reinforcement, poor partition attachments, damaged body material, missing edge protection or an incorrectly installed arrangement.

Keep these evidence dispositions separate:
1. geometry fits;
2. item manifest/load state reconciles;
3. restraint declaration exists;
4. restraint device has valid type/rating evidence;
5. anchor/partition has applicable component test evidence;
6. body attachment/load path has structural evidence;
7. installed assembly matches the tested configuration;
8. vehicle-level test passes the specified duty;
9. regulatory approval and change-control are complete.

## 3. Vehicle-category matrix

| Configuration | Reference to assess | Main qualification concern |
|---|---|---|
| LC-02 clean-sheet N1 delivery van | ISO 27956:2009, subject to local applicability | Partition and lashing-point tests; occupant protection from shifting cargo |
| LC-03 N1 utility/bakkie | ISO 27956 applicability must be confirmed; SA Reg 246/330A-C | Deck/canopy attachment, anchor strength and load distribution |
| N2 commercial truck | Applicable EN 12195 / EN 12640 / EN 12642 set, vehicle approval and SA rules | Lashing forces, rated anchors/body structure, per-axle load states |
| M1 passenger-derived cargo variant | ISO 27955 where applicable; ISO 27956 partition provision only as scope permits | Passenger-zone protection and partition attachment |
| Any conversion | Exact body/chassis configuration and applicable approval route | Converter identity, body mass, anchor placement and requalification on change |

Do not use one generic standard list for every variant. Establish exact GVM/category, vehicle lineage, destination market and locally adopted editions first.

## 4. Required configuration record

Bind each physical installation to:
- vehicle VIN/serial, exact variant, GVM and body configuration digest;
- cargo-bay and body CAD/drawing revision;
- partition/headboard/sideboard part ID, material, gauge, attachment and fastener specification;
- anchor/lashing-point ID, 3D coordinates, orientation, local reinforcement, rating, rating direction(s), test report and certificate;
- restraint device type, model, size, LC/STF/label data as applicable, batch, inspection state and evidence;
- floor/contact material and friction test source, where friction is used in an applicable method;
- item mass/CoM and placement evidence for each route segment;
- installation procedure, operator identity/training record, inspection checklist and post-installation photos/receipts;
- vehicle software/telematics identity if it informs loading/mass warnings;
- applicable regulatory/technical-service review and expiry/retest triggers.

A rating printed on a strap is not a vehicle-anchor rating. An anchor capacity is not a body load-path rating.

## 5. Physical qualification program

Exact test loads, directions, fixtures, specimen counts and acceptance criteria must come from the current controlled version of the applicable standard and the responsible technical service. This contract does not invent proof-load numbers.

Minimum engineering work packages:
- component testing of anchor/ring and its attachment;
- partition system static loading and attachment;
- body/floor/deck/sidewall/headboard subassembly strength;
- installation repeatability and inspection;
- load distribution and cargo movement for empty/full/partial/asymmetric/high-CoM states;
- post-test damage, permanent deformation, pull-out, weld/fastener integrity and residual condition;
- representative vehicle braking, cornering, avoidance, vibration and rough-road tests only under an approved physical test plan;
- requalification after body, anchor, fastener, partition, floor, or structural changes.

Retain the raw sensor/force/deflection records, calibration receipts, specimen serials, test fixture geometry, photos, environmental conditions, test report and independent review.

## 6. Digital integration with #8008

The current 3D cargo state adapter may record:
- item IDs, mass, dimensions and CoM;
- exact placements on each route segment;
- load/unload events;
- restraint declarations and evidence refs;
- anchor IDs and anchor coordinates;
- geometry and configuration digests.

This is an evidence transport contract, not a securement adequacy evaluator. The next stage must add a separately qualified force/load-case model. It must use applicable vehicle-class-specific acceleration requirements, restraint geometry, preload, friction and package/anchor/body capacities with uncertainty and installation tolerance.

The current spatial axle projection checks static longitudinal two-axle reactions within a half-millimetre x-coordinate enclosure. It does not model cargo movement, vertical/lateral force, per-wheel load, dynamic transfer, structural stress, occupant intrusion or restraint capacity.

## 7. Frozen negative controls

- EN 12195-1 is applied to an N1 vehicle at/below 3,500 kg without scope review.
- A strap LC rating is mistaken for anchor-point or body attachment capacity.
- A restraint declaration is treated as proof of installed/tested state.
- A drawing load rating is not linked to physical specimen/configuration.
- Anchor location or floor reinforcement changes without test impact assessment.
- Partition is attached to non-structural trim or an unqualified body panel.
- Cargo contact/friction is credited without the correct surface, contamination, wet/dry or wear evidence.
- Load mass, CoM, route stop or configuration changes while reusing a prior restraint result.
- The simplified support/adjacency model from a pallet optimizer is presented as restraint adequacy.
- Physical test failures or post-test damage are excluded from the result denominator.
- Simulation, synthetic fixture or CAD geometry is promoted to physical qualification.

## 8. Proposed acceptance targets (not achieved)

- 100% of installed restraint and partition components bound to exact ratings, evidence and configuration IDs.
- 100% detection of unknown/expired/unmatched anchor or restraint records in the frozen negative suite.
- Zero false-qualified output when any required physical test or approval record is missing.
- 100% route-segment manifest/placement/restraint-record reconciliation.
- Applicable controlled-standard tests pass for the exact configuration before promotion.
- Post-test inspection and installation repeatability accepted by an independent reviewer.
- No field/safety claim until independently witnessed physical tests and regulatory review are complete.

## 9. Claim ceiling

This is a research and physical qualification plan. It does not declare any Luminous restraint system compliant, assign a lashing-point rating, or claim safe cargo retention, occupant protection, road approval or homologation.
