---
title: Living Garden Compiler Industry Gap Analysis
version: 0.3
status: research-assessment
date: 2026-12-18
---

# Living Garden Compiler: Industry Gap Analysis v0.3

## The right competitive frame

LGC should not try to replace a mature CAD package, a garden calendar, an irrigation hydraulics calculator or a formal sustainability rating system in their strongest domains. The opportunity is to connect design decisions to verifiable local observations and to qualify claims through the full lifecycle.

A defensible product position is an **evidence and assurance layer for living landscapes**, interoperable with existing design and observation systems.

## Publicly documented capabilities

| Product/system | Publicly documented strengths | LGC should do |
|---|---|---|
| GrowVeg Garden Planner | Garden layout, spacing, local-weather-based calendar, reminders, companion planting, crop rotation, succession planning and shopping lists | Interoperate with planning outputs; add evidence provenance, local measurement qualification, water/food ledgers and post-installation validation |
| Vectorworks Landmark | GIS/survey context, site models, grading/slope, drainage, planting/softscape, irrigation system analysis, water management, schedules, BIM and sustainability analysis | Do not duplicate CAD/BIM authoring; receive geometry and export evidence-qualified requirements/receipts |
| Land F/X Irrigation F/X | CAD-based irrigation planning, manufacturer equipment catalogues, pipe sizing, pressure and flow calculations | Use for hydraulic engineering where appropriate; add measured commissioning, meter reconciliation and outcome evidence |
| SITES v2 | Formal performance-based landscape rating system with 18 prerequisites, 200 points and certification levels | Map relevant LGC evidence to SITES documentation where licensed/appropriate; never imply LGC is a substitute for formal certification |
| OGC SensorThings API 2.0 | Open observation and measurement interoperability, including metadata about observation acts, methods, devices and features of interest | Build import/export adapters and preserve source identity; keep external service dependencies outside the calculation kernel |

Public product descriptions: GrowVeg https://www.growveg.com/garden-planner-intro.aspx ; Vectorworks Landmark https://www.vectorworks.net/en-GB/landmark/capabilities ; Land F/X https://www.landfx.com/irrigationfx ; SITES https://www.sustainablesites.org/certification-guide ; OGC SensorThings API 2.0 https://docs.ogc.org/is/23-019/23-019.html

These are descriptions of published features, not a complete teardown of private vendor architectures. Public documentation does not prove that a vendor lacks internal evidence or provenance capabilities. LGC's opportunity must be proven with explicit comparative tasks.

## Where LGC can create a differentiated result

1. **Proof-carrying plans:** every critical design decision carries input assumptions, source records, constraints, version and reason codes.
2. **Evidence-qualified outcomes:** planned, estimated, measured and independently verified quantities remain distinct.
3. **Claim lineage:** a water-productivity or biodiversity claim traces to its measurement inputs, method, software, parameters and accountable agent.
4. **Local causal validation:** a design is evaluated against matched or randomized site-specific field evidence, not merely generic planting heuristics.
5. **Adaptive re-compilation:** new observations can invalidate an earlier recommendation, trigger a re-plan and preserve the exact before/after evidence.
6. **Open interoperability:** OGC observation APIs, PROV-compatible lineage and GIS/CAD exchange avoid a proprietary data island.

## Fair head-to-head comparisons

- GrowVeg: same garden layout and crop-calendar tasks; compare usability, climate input provenance, planting feasibility and schedule correctness. Do not compare LGC's claim graph against GrowVeg's visual layout as though they were the same task.
- Vectorworks: same geometry/import/export and site-model tasks; compare spatial correctness only where LGC claims that capability. Vectorworks remains the mature authoring/BIM baseline.
- Land F/X: same hydraulic design cases; LGC must not claim superior pressure/flow or manufacturer-component calculations until it has equivalent validated hydraulic solvers.
- SITES: map evidence completeness and traceability against declared prerequisites/credits. A successful mapping exercise is not a certification result.
- SensorThings: test schema round-trip, preservation of observation metadata and source IDs. Do not invent a proprietary observation protocol when a standard exists.

## Competitive moat to build

The moat is not a larger plant catalogue. It is a versioned body of local, audited evidence and a compiler that can answer:
- what was intended to happen;
- which assumptions and authorities justified the plan;
- what was actually measured;
- which methods and software transformed measurements;
- which claims are supported, contradicted or still unassessed;
- what intervention should change when the evidence changes.

This becomes harder to replicate as field trials, taxonomic corrections, measurement protocols, independently verified datasets and reproducible claim graphs accumulate.

## Gaps that remain before superiority claims

- no surveyed pilot site or live plant trial is validated by this standalone core;
- no full terrain, shade, drainage, hydrology or irrigation-network solver;
- no validated multi-sensor fusion or spatial interpolation;
- no scientific uncertainty propagation for derived ratios;
- no signed provenance attestation or authenticated agent identity;
- no user study showing lower planning effort or better adoption;
- no independently verified increase in harvest, water savings, pollinator services, soil carbon or resilience.

The next product proof should be a small, instrumented pilot with an independently reviewed sampling protocol and an end-to-end claim from raw readings to qualified outcome. Until then, LGC is a research prototype with a promising assurance architecture, not an industry-beating commercial system.
