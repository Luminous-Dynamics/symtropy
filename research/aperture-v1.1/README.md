# Aperture — Building-Opening Systems Research

**Status:** research / prototype-development  
**Snapshot:** v1.1 · 2026-12-18  
**Repository home:** Luminous-Dynamics/symtropy/research/aperture-v1.1

Aperture investigates repairable, locally adaptable, independently verifiable systems for the boundary between buildings and their environments: insect screens, retrofit adapters, secondary glazing, ventilation, shading, and eventually complete windows and doors.

This is an engineering research programme, not a released or certified product.

## Thesis

Optimise the useful performance of the installed building opening over its service life, not only the nominal performance of a factory-made window.

Aperture's first commercial hypothesis is a retrofit-first family: screen carrier and mesh cassette, followed by detachable secondary glazing and ventilation modules. New complete-window systems remain a later track.

## Core principles

1. Retrofit before replacement where technically safe and economically justified.
2. Separate product, installed-opening, and whole-building performance evidence.
3. Use open, versioned mechanical interfaces and configuration-specific compatibility claims.
4. Make worn components replaceable without discarding serviceable assemblies.
5. Qualify performance across tolerance, contamination, ageing, maintenance, and installation states.
6. Preserve independent hard safety gates; do not average away structural, water, egress, or insect-exclusion failures.
7. Treat synthetic, modelled, prototype, accredited-laboratory, and field evidence as distinct classes.

## Programme structure

- [Product thesis and architecture](docs/01-product-thesis-and-architecture.md)
- [Aperture Interface Profile proposal](docs/02-aperture-interface-profile.md)
- [SOTA and benchmark register](docs/03-sota-and-benchmark-register.md)
- [Verification and evidence plan](docs/04-verification-and-evidence-plan.md)
- [South African execution plan](docs/05-south-african-execution-plan.md)
- [Risks, safety and claims boundaries](docs/06-safety-ip-and-claims.md)
- [Requirements dataset](data/requirements.csv)
- [Benchmark dataset](data/benchmark-register.csv)
- [Opening survey template](data/host-opening-survey-template.csv)

## Related Aperture workstream

Mechanical pivot doors, concealed doors, structural bookcase passages and the Aperture House demonstrator are developed as a separately reviewable extension:

- [Mechanical Doors & Secret Architecture](../aperture-mechanical-doors-v0.1/README.md)

This extension does not replace or delay the retrofit-first screen, adapter, secondary-glazing, ventilation or shading sequence described above. Its test methods, product claims and prototype gates remain separate.

## Current status

- Research, architecture, requirements, schemas, test planning, and local software tools have been developed.
- Synthetic fixtures have been used to validate software behaviour; they are not product measurements.
- No physical Aperture prototype has been built or independently tested.
- No supplier quote, material stock confirmation, certification, or freedom-to-operate opinion is claimed.
- South African standards editions and laboratory accreditation scopes must be verified against current official records before design freeze or certification claims.

## First physical milestone

Build a comparative screen carrier and panel using commercially available profiles, mesh, retainers, shims, and replaceable seals. Measure the bare opening and complete screened assembly under matched pressure conditions; test edge bypass, retention, serviceability, contamination, and installation repeatability.

## Evidence vocabulary

- SYNTHETIC: generated test fixture only.
- MODELLED: computed from explicit assumptions and model version.
- PROTOTYPE: measured on a physical engineering specimen.
- LAB: third-party laboratory evidence; accreditation scope must be checked per method.
- FIELD: measured in an identified installed building and operating context.

Never promote one evidence class into another without new evidence.

## Licensing

Licensing and contribution terms for the Aperture workstream require an explicit decision. Do not infer that an existing repository licence automatically settles patent, design-right, or commercial-use questions for future hardware.