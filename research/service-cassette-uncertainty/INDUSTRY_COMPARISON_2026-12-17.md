# Industry comparison — service-cassette tolerance and lifecycle evidence (2026-12-17)

This is a capability map from current vendor documentation, not an independent product evaluation or a claim that every listed feature is available in every license/configuration.

## Established industry capabilities

| Capability area | Publicly documented examples | Strength already present in industry |
|---|---|---|
| MEP fabrication authoring | Autodesk Revit Fabrication | Convert design-intent MEP models to fabrication-intent models, place fabrication parts, route parts and prepare data for construction detailing. |
| Constructible manufacturer content | Trimble SysQue | Manufacturer-based MEP content, LOD 400 constructible models, spool sheets and fabrication data workflows. |
| Multidiscipline building design | Bentley OpenBuildings Designer | Point-cloud/reality-model context, clash detection, parametric HVAC/piping/plumbing, IFC/COBie/Revit exchange and iTwin integration. |
| Reality capture to as-built BIM | FARO As-Built | Point-cloud extraction to CAD/BIM, building-systems documentation, tie-in points and clearance measurement for modular exchange. |
| In-field as-built verification | Hexagon documentation and verification | Reality capture and field comparison of as-built deviations against BIM/design. |
| Robotics performance measurement | NIST Performance Assessment Framework for Robotic Systems | Task-oriented component measures for perception, mobility, dexterity and safety, composed into system performance models. |

Official product/reference sources:
- Autodesk Revit MEP Fabrication workflow: https://help.autodesk.com/cloudhelp/2026/ENU/Revit-MEPEng/files/GUID-8B1F35A9-FF26-46EB-98B1-DAA0AB067BA6.htm
- Trimble SysQue: https://www.trimble.com/en/products/trimble-sysque
- Bentley OpenBuildings Designer: https://www.bentley.com/en/products/openbuildings-designer/
- FARO As-Built: https://www.faro.com/en/Products/Software/As-BuiltTM-Software
- Hexagon as-built verification: https://hexagon.com/solutions/documentation-verification
- NIST robotic system assessment: https://www.nist.gov/programs-projects/performance-assessment-framework-robotic-systems

## What Symtropy should not rebuild

Do not create:
- a general BIM authoring platform;
- another MEP parts catalog or fabrication spool generator;
- a point-cloud registration / scan-to-BIM product;
- a generic clash detector;
- a second commissioning or safety authority;
- another component registry or custody ledger.

Consume outputs from those tools through versioned open interfaces and retain the exact originating owner, model, article, instrument and evidence identities.

## Where a differentiated contribution is plausible

The narrower, defensible opportunity is to connect:

1. **Design and fabrication intent:** exact model/BOM/interface revision and tolerance source.
2. **Measurement evidence:** instrument/acquisition/calibration identity, frame, units, capture time and uncertainty model.
3. **Tolerance-chain decision:** measured stage contributions, correlation assumptions, guard band and indeterminate state.
4. **Installed acceptance:** separate final installed-interface measurement and independent functional test.
5. **Lifecycle change:** maintenance, removal, repair, requalification, reinstallation and recommissioning.
6. **Evidence lineage:** immutable relation between the physical article and every configuration/measurement/decision revision.

The core differentiator is not more geometric detail. It is a reproducible, risk-aware decision trail from design intent to actual accepted service and subsequent reuse.

## Fair competitive benchmark design

Compare products and workflows only on the same:
- physical cassette and interface family;
- frozen design/BOM/configuration;
- test instruments and measurement method;
- tolerance source and decision rule;
- evidence completeness and age;
- final installed and functional acceptance;
- complete workflow scope, including setup, rejected work, remeasurement and rework.

Report both what a platform directly measures and what it merely imports or assumes. A point-cloud overlay, coordination model, fabrication model, measurement record and accepted physical interface are distinct artifacts.

Do not use vendor feature lists as accuracy evidence. Product performance claims require independently measured trials.

## Strategic positioning

Symtropy should be an interoperable engineering evidence and lifecycle decision substrate that composes the best existing authoring, fabrication, metrology, robotics and provenance systems. Its competitive advantage must come from exact configuration binding, uncertainty-aware decisions, evidence continuity and validated end-to-end outcomes.