# Validation status — Aperture Mechanical Doors v0.2

## Completed locally

- Python 3.13.5 first-order inertia, payload and uniform-pressure reference equations executed.
- 8/8 motion-impedance and eccentric-gravity support-couple tests passed.
- 7/7 inertia, payload, pressure and invalid-geometry tests passed.
- 4/4 Motion Passport contract tests passed.
- JSON Schema Draft 2020-12 schema checked using jsonschema 4.26.0.
- Synthetic analytical Motion Passport fixture validates.
- Blank Motion Passport template validates.
- Prototype evidence without raw measurements is rejected.
- LAB evidence without an accreditation-scope reference is rejected.
- Python CSV and JSON fixtures were parsed successfully.

Total: **19/19 local unit and contract tests passed**.

## Reproduction commands

From this directory:

```sh
python -m pip install -r requirements-dev.txt
PYTHONPATH=. python -m unittest discover -s tests -v
python tools/validate_passport.py data/synthetic_reference_case.json
python tools/validate_passport.py data/motion-passport-template.json
```

The validator uses the optional `jsonschema` Python package. It is a research/documentation utility, not a runtime dependency of Symtropy or a hardware controller.

## Analytical reference example

For an explicitly synthetic 80 kg, 1.0 m × 2.3 m × 70 mm uniform leaf, with a vertical pivot axis 100 mm from the edge and at mid-thickness:

- First-order leaf inertia: 19.4993 kg·m².
- At 50 Pa uniform pressure over the leaf, idealized yaw torque: 46 N·m.
- Equivalent tangential force at a 0.9 m handle radius: 51.11 N.
- With 2.1 m upper/lower reaction separation and 0.4 m CG eccentricity, idealized gravity reaction couple: 149.43 N.

These are outputs of stated simplified equations, not physical measurements, wind-load design values, support sizing or bearing/anchor approval.

## Not performed

- Rust compilation or integration with Symtropy.
- Physical prototype or rig construction.
- FEA/CFD, pressure-chamber, acoustic or environmental tests.
- Structural load-path, bearing, frame or anchorage sign-off.
- Accredited laboratory testing.
- Building approval, fire testing, accessibility certification or product certification.
- Patentability or freedom-to-operate opinion.

## Claim ceiling

The 19 passing tests verify only the included first-order equations, data-contract behavior and fail-closed schema rules. The synthetic passport validates evidence-record shape only. None of these results validates hardware, bearing selection, structural support, wind loading, safe operation or product performance. CI status must be read from the exact PR head; queued, skipped, missing or unrelated workflow runs are not passes.
