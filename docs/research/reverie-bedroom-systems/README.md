# REVERIE — Human-centred bedroom systems research

**Status:** Research specification and reference-model companion package. Not a certified product, medical device, building design, validated controller or compliance determination.

REVERIE investigates bedroom design around time-varying occupant exposure, independent personal comfort, safe passive/active environmental systems, local-first control, serviceability and independently verifiable evidence.

## Repository documents

- [Research dossier](./REVERIE_RESEARCH_DOSSIER_V1_1.md) — thesis, research findings, paradigm shifts, architecture, standards and claim boundaries.
- [Benchmark and experiment protocol](./BENCHMARK_AND_EXPERIMENT_PROTOCOL_V1_1.md) — matched-service comparators, six challenge suites, test gates and human feasibility design.
- [Control and Exposure Passport architecture](./CONTROL_AND_EXPOSURE_ARCHITECTURE_V1_1.md) — authority hierarchy, occupant fairness, privacy and measurement semantics.
- [Reference model contract](./REFERENCE_MODEL_CONTRACT_V1_1.md) — equations, assumptions, units and limits of desk models.
- [Benchmark matrix](./REVERIE_BENCH_MATRIX_V1_1.csv) — machine-readable proposed metrics and gates.
- [Exposure Passport schema](./schemas/exposure_record.schema.json) — Draft 2020-12 measurement record.
- [Sources and standards register](./SOURCES_AND_STANDARDS_REGISTER_V1_1.csv) — research DOIs, public standard metadata, statuses and scope caveats.
- [Symtropy Scan-to-BIM integration note](./SYMTROPY_SCAN_BIM_INTEGRATION_V0_1.md) — additive reuse proposal; does not duplicate the existing replay contract.
- [Validation report](./VALIDATION_REPORT_V1_1.md) — local reference-package checks and explicit non-claims.

## Core proposition

Do not optimize a thermostat, mattress, room-average score or AI prediction in isolation. Design and verify the complete occupant-exposure system: passive envelope, room air, moisture, thermal microclimates, sound, light, bounded local control, sensor quality, implementation fidelity, total-system energy and serviceability.

## Claim discipline

Every statement must be labelled as a standard/regulatory requirement, published evidence, vendor claim, model result, calibrated measurement or human outcome. Command acknowledgement is not physical realization. Model output is not commissioning evidence. Missing or suspect data cannot count as passing.

## Status

This branch is documentation/schema work. It does not change main or the existing Scan-to-BIM implementation. No physical prototype, CFD/acoustic validation, supplier quotation, SANS compliance, sleep-efficacy or state-of-the-art victory is claimed.
