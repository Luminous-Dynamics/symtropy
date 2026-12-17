# CAP-001 R11 — Ceramic electrode translation and qualification

Status: research specification plus executable evidence gate. No physical samples have been fabricated in this work package.

## New R11 contribution

- CAP-Q: base-metal-electrode (BME) and co-firing translation for high-energy lead-free ceramic MLCC architectures.
- Evidence schema for co-firing trials.
- Uncertainty-aware threshold gate and matched reference-electrode versus BME comparison auditor.
- Synthetic known-truth fixture and negative-control tests.
- Adapter contract for existing Symtropy energy-system measurement/service APIs.

## Why CAP-Q exists

Three 2026 TTB MLCC architectures provide complementary parent references:

- 15.8 J/cm3 Wrec, 97.5% efficiency; four effective ~15 µm dielectric layers; Pt internal electrodes.
- 17.6 J/cm3 Wrec, 96.8% efficiency; ~3.7 µm dielectric layers; Pt internal electrodes.
- 23.2 ± 1.2 J/cm3 Wrec, 92.8 ± 0.4% efficiency; ~19 µm dielectric layers; Pd internal electrodes.

These are separate devices, fields and operating conditions. None of these three published examples is evidence of a Ni-BME process for the same TTB compositions. A BME route is a research question, not an assumed solution.

## Evidence boundary

All numbers in data/synthetic_cofire_pair.json are synthetic test fixtures. They are not measurements, recipes, or evidence of Ni compatibility. Literature values are reported by their sources and have not been reproduced by Luminous.

A per-trial gate result is not product qualification. Physical qualification requires independent lots, matched protocols, statistically justified sample sizes, packaged-device tests, process capability and application-specific standards review.

## Run

From this directory:

    python3 -m unittest discover -s tests -v
    python3 -m compileall -q tools tests
    python3 tools/cofire_evidence_gate.py data/synthetic_cofire_pair.json

No third-party Python dependencies are required.

## Non-goals

- No modification to core Symtropy physics or the energy-system APIs.
- No duplicate workload scheduler, grid adequacy model, power meter, or energy accounting engine.
- No automatic physical equipment actuation.
- No claim of IEC/UL qualification, commercial readiness or BME compatibility.

The CAP-Q unit tests include negative controls for incompatible units and boolean-as-number inputs. Paired comparison outputs include a conservative worst-case difference interval from the two supplied expanded uncertainty bounds; this is not a formal confidence interval and does not assume independent errors. The JSON Schema conditional requires a VALID calibration, UTC timestamp and SHA-256 raw-data digest for MEASURED observations.

## Dedicated validation workflow

A path-scoped workflow at `.github/workflows/capacitor-research.yml` runs the CAP-Q Python suite, compile check, JSON Schema negative controls, and synthetic-only evidence-gate CLI. It uses the pinned test dependency in `requirements-test.txt` and does not duplicate or modify the Rust energy-systems engine.
