# Culina Air — SOTA and Industry Positioning

**Status:** Research synthesis and benchmark design. No Culina physical measurements or SOTA wins are claimed.

## Research frontier

### Source capture is no longer a sufficient endpoint

A July 2026 *Building and Environment* paper reports 95.9–97.1% pollutant capture efficiency for a particular experimental push-pull residential kitchen system at declared exhaust rates of 360–480 m³/h. This is a research comparator under that study's geometry and operating conditions, not an expectation for arbitrary installations. [DOI 10.1016/j.buildenv.2026.114676](https://doi.org/10.1016/j.buildenv.2026.114676).

A September 2026 *Building and Environment* study used experimentally validated CFD, geometry-aware surrogate learning and Bayesian optimization for multi-level range-hood geometry. It reports a 7.57 percentage-point improvement in its envelope-based capture metric, a 17.58% reduction at a representative breathing point and a 9.56% reduction in area-averaged breathing-zone concentration for its selected design. These motivate transferability tests; they do not establish general installed-home performance. [DOI 10.1016/j.buildenv.2026.114970](https://doi.org/10.1016/j.buildenv.2026.114970).

A 2026 *Building Simulation* paper develops EDCE (Envelope-Based Direct Capture Efficiency) to distinguish direct capture from pollutant recirculation and describe the spatial capture envelope. [DOI 10.1007/s12273-026-1427-y](https://doi.org/10.1007/s12273-026-1427-y).

### ACH is not a complete spatial performance metric

A multi-zone commercial kitchen study published 1 December 2026 reports pollutant hotspots, recirculation and stagnation despite elevated volumetric ventilation. This is a commercial-kitchen study; its lesson is methodological, not a domestic exposure estimate. [DOI 10.1016/j.enbuild.2026.118310](https://doi.org/10.1016/j.enbuild.2026.118310).

A March 2026 residential study investigated eight ventilation strategies in Hong Kong apartments during pan-frying and found interactions between hood, door and window operation. This supports explicit controlled context in matched testing. [DOI 10.1016/j.enbuild.2026.116994](https://doi.org/10.1016/j.enbuild.2026.116994).

## Culina's paradigm shift

Move from **appliance-centric ratings** to **occupant- and task-centred environmental assurance**:

`cooking source → plume/capture geometry → hood/duct/make-up air → room and adjacent zones → occupant location/dwell → concentration time series`

Keep these metrics distinct:

1. Installed exhaust airflow and pressure state.
2. Source capture efficiency under an applicable method.
3. Capture envelope / EDCE when its exact method is reproduced.
4. Zone-specific pollutant concentration time series.
5. Occupied-zone concentration-time proxy from declared occupant zone traces.
6. Personal breathing-zone exposure, requiring suitable personal/near-field sampling.
7. Inhaled dose and health risk, requiring additional validated models/competent assessment and outside this oracle.

A lower source-capture metric does not automatically establish lower occupied-zone concentrations; a lower zone-time proxy is not inhaled dose. Averages must not conceal a zone-specific peak.

## Industry comparison

Commercial kitchen design platforms such as Cyncly focus on product catalogues, visual planning, quoting, manufacturing and installation workflows. Culina should not replicate that catalogue/renderer stack. Its intended position is a **cross-platform independent assurance layer** that consumes declared geometry and equipment configurations and returns evidence-linked constraints, scenario comparisons, uncertainty and qualification status.

Potential adapters: IFC/BIM geometry, CAD exports, manufacturer equipment schedules, calibrated instrument records, CFD outputs and maintenance/component records. Every adapter must preserve units, coordinate systems, revision, validity, evidence class and source identity. Imported model outputs are not automatically physical observations.

## Direct benchmark matrix

| Comparator | Strength | Culina comparison |
|---|---|---|
| Standard externally exhausting wall hood | Established test family | Applicable capture method, installed airflow, duct pressure, noise, power and room-zone concentrations |
| Push-pull / air-curtain research system | High capture under specific geometry | Same source, cooktop, chamber, airflow boundary, uncertainty and installation constraints |
| Geometry-optimized multi-level hood | Validated CFD + surrogate + Bayesian design | EDCE reproduction and breathing-zone concentrations on held-out geometry |
| General room ventilation / high ACH | Whole-room dilution | Multi-zone time series, recirculation and hotspot measures |
| CAD/kitchen design platforms | Catalogues, visualization, manufacturing flow | Integrate; do not compete on catalogue breadth |

## Proposed benchmark ladder (targets, not results)

### Contract / integrity gates
- Zero accepted cases with missing pollutant × zone × interval samples.
- 100% of physical measurement series identify instrument model, serial, calibration reference, trial-time validity, sampling method and time alignment.
- Paired runs preserve controlled context and occupancy traces; only declared interventions may differ.
- Zero promotion of synthetic/simulated/literature records to observed physical.
- Retain both zone-level peak metrics and occupant-path proxies; no opaque composite score.

### Performance aspirations after metrology baseline
- Compare at least three system families where access permits.
- Development gate: ≥90% capture under an applicable method; engineering target: ≥95%. Neither is sufficient to claim superiority over the reported 2026 push-pull result.
- Direct source-capture SOTA challenge: exceed the reported 97.1% upper result in a genuinely method-aligned, same-boundary comparison, with uncertainty and independent repeats reported. If methods or configurations are not aligned, report results separately and do not rank them.
- Primary system-level objective: reduce the matched occupied-zone concentration-time proxy by ≥20% while not worsening the pre-registered peak/p95 outcome in any monitored zone, and report power, noise and thermal comfort as co-equal trade-offs. These are proposed research targets, not standards or achieved results.
- Report fan/auxiliary energy, noise, thermal comfort, make-up air, installed pressure loss and operating burden alongside pollutant metrics.
- Establish repeatability and uncertainty before freezing superiority margins; do not invent a generic tolerance.

## How to beat SOTA defensibly

1. Reproduce the published push-pull and geometry-optimization methods as closely as possible.
2. Freeze room geometry, cooking task/load, cookware, sensor position, duct/filter, fan settings, door/window/HVAC and make-up air.
3. Match pollutant species/fractions, measurement boundaries and test methods.
4. Add held-out room geometries and occupant paths to test transfer instead of tuning and testing on the same layouts.
5. Compare every monitored zone, not just cook position or nominal hood capture.
6. Repeat independent runs/days, retain failed and missing runs, and report uncertainty plus peak/p95.
7. Claim superiority only on aligned metrics and comparable physical protocols with independent replication.

The plausible contribution is not “AI kitchen layout”; it is traceable coupling of source capture, spatial field, operating context and occupant time-location with hard evidence gates and post-installation verification.

## Standards applicability

- ANSI/ASHRAE 62.2-2025 is the current published residential ventilation reference identified for this programme. Confirm South African adoption and project applicability; use licensed text and qualified professionals.
- ASTM E3087-18R26 (updated 30 April 2026) is an active, scope-limited capture test method for specified externally exhausting wall-mounted domestic hoods within its apparatus, width and airflow bounds. It does not cover all island, downdraft or recirculating designs.
- Use the fourth edition of SANS 10400-S as the South African accessibility reference where applicable, with licensed text and local professional interpretation.

## Claim boundaries

This oracle does not perform CFD, source-capture testing, personal sampling, dose calculation, health-risk assessment, code checking, equipment actuation or ventilation certification. Its uncertainty envelope is an arithmetic conservative envelope, not a statistical confidence interval. It reports declared-zone summaries, not a continuous 3D concentration field.

## Current product landscape (official product descriptions, checked 17 December 2026)

| Platform | Documented strengths | Culina relationship |
|---|---|---|
| Cyncly Design Flex / kitchen portfolio | Professional kitchen and bath design, manufacturer catalogues, 3D renderings, project management, quote/order and connected manufacturing/install workflows; AI capabilities are rolling out in stages. | Integrate catalogue-accurate geometry and product data; provide independent environmental, accessibility, repair and installed-performance assurance. |
| HomeByMe Kitchen Planner | Consumer 2D floorplan with dimensions, 3D kitchen visualization, catalog customization, layout variants and 4K rendering. | Offer a validation/export bridge, not a competing renderer. |
| Autodesk Revit | Parametric building components, BIM documentation/schedules, CAD/IFC interoperability, developer APIs and building performance analysis features. | Consume building context and return requirement/evidence overlays; do not become a BIM authoring replacement. |
| SketchUp + EasySketch extension | Parametric cabinet geometry, configurable modules, finishes, reusable variants and kitchen-specific visualization. | Import component envelopes/door swings and test access, spatial and maintenance constraints. |

Vendor product descriptions are not independent proof of product performance. This is a positioning comparison, not a feature-by-feature teardown or a claim that other tools lack any particular assurance capability.

## Revised strategic moat

Culina's strongest potential advantage is a cross-platform, versioned **design-to-as-installed evidence graph**:

`requirements → exact geometry/product configuration → predicted performance → installed configuration → calibrated observations → deviations/maintenance → requalification`

A rendering tool represents intended appearance. A BIM model represents structured design information. A simulation represents a model prediction. An instrument reports a measurement within its uncertainty and sampling boundary. Culina's job is to preserve those distinctions and connect them without silently upgrading one evidence type into another.

This could create value in procurement, commissioning, retrofits, accessibility adaptation, maintenance and warranty investigations—provided the connectors and independent test procedures are built and validated.
