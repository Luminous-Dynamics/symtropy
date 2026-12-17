# REVERIE v1.1 — Human-centred bedroom systems research

**Status:** Research and engineering reference package. Not a certified product, medical device, building design, or validated control system.

REVERIE investigates how to design bedrooms around the time-varying conditions experienced by each occupant, while preserving safety, privacy, accessibility, energy efficiency, maintainability, and individual agency.

## Core proposition

Do not optimize a thermostat, mattress, room average, or AI prediction in isolation. Design and verify the complete occupant-exposure system:

- passive envelope and outdoor-climate response;
- safe and commissioned room environment;
- independent personal microclimates where they demonstrably help;
- moisture, acoustic and spectral-light constraints;
- bounded local control with occupant overrides;
- sensor quality, provenance, uncertainty and missing-data accounting;
- measured command-to-environment implementation fidelity;
- whole-system energy, serviceability and lifecycle evidence.

## Package contents

- `REVERIE_RESEARCH_DOSSIER_V1_1.md` — programme thesis, research synthesis, architecture and paradigm shifts.
- `BENCHMARK_AND_EXPERIMENT_PROTOCOL_V1_1.md` — matched-service experiment, gates and statistical plan.
- `CONTROL_AND_EXPOSURE_ARCHITECTURE_V1_1.md` — safety authority, fairness, privacy, exposure data contract.
- `REFERENCE_MODEL_CONTRACT_V1_1.md` — equations, assumptions, limits and model-to-test boundary.
- `benchmark_matrix_v1.1.csv` — measurable requirements and provisional targets.
- `literature_and_standards_register_v1.1.csv` — source register and scope limitations.
- `risk_register_v1.1.csv` — engineering hazards and mitigations.
- `schemas/exposure_record.schema.json` — Draft 2020-12 Exposure Passport record schema.
- `examples/` — valid and missing-record examples.
- `reference_model/` — dependency-free Python screening models and tests; optional JSON Schema tests need `jsonschema>=4.20`.
- `REVERIE_BENCH_SPEC_V0_1.md` — proposed open benchmark task families and comparison rules.
- `SYMTROPY_SCAN_BIM_INTEGRATION_V0_1.md` — reuse map for the existing Symtropy built-asset / scan-to-BIM evidence contracts.
- `validate_package.py`, `package_release.py` — local validation and release packaging scripts.
- `fixtures/` — reproducible CO2, duct-velocity, psychrometric, bed-heat-destination and profile-fidelity scenarios.

## Reproduce local reference tests

```bash
cd reference_model
python -m unittest -v test_reverie_model.py
python -m unittest -v test_exposure_schema.py  # optional jsonschema dependency
```

The reference code uses the Python standard library. It is a transparent arithmetic oracle for early design discussions; the intended production implementation remains Rust-first. No Rust build is claimed because this execution environment does not provide `rustc` or `cargo`.

## Claim discipline

Every claim must be labelled as one of: standard/regulatory requirement; published evidence; vendor claim; model result; measured result; or human outcome. Each has a different evidence burden. Passing a model test does not validate a physical room. Code compliance does not prove that every occupant received acceptable exposure. Command acknowledgement does not prove that the environment achieved the commanded profile. Missing or suspect data cannot silently count as passing.

## Release gates

1. Freeze room archetypes and site-specific pressure/weather/envelope assumptions.
2. Obtain fan curves, installed static pressure, sound power, SFP, filter data and service terms.
3. Build and qualify a two-position thermal/breathing surrogate rig.
4. Commission reference instruments, supply/extract paths and condensate safety.
5. Run matched-comfort, matched-IAQ, whole-system energy comparisons with command-to-environment fidelity reporting.
6. Only then conduct a prospective human feasibility study with ethics review and pre-registration.

**Current claim boundary:** desk models and software tests only. No physical prototype, CFD validation, acoustic certification, vendor quote, human outcome or SANS compliance is claimed.