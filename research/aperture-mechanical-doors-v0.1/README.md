# Aperture Mechanical Doors & Secret Architecture

**Status:** research / prototype-development  
**Snapshot:** v0.2 · 2026-12-20  
**Parent programme:** Aperture building-opening systems research

This is a distinct mechanical-door workstream within Aperture. It extends the parent programme's building-opening thesis without replacing or delaying the retrofit-first screen, adapter, secondary-glazing, ventilation and shading tracks in aperture-v1.1.

## Product families

- **GRACE-FS:** manually operated, free-swing pivot and hinge systems.
- **GRACE-SC:** controlled self-closing systems with separately qualified closer behaviour.
- **VEIL:** concealed flush doors integrated into wall and cabinetry surfaces.
- **PASSAGE:** structural bookcase, cabinet and furniture-integrated pivot doors.
- **KINETIC:** folding walls and coordinated mechanical room dividers.
- **HOUSE:** an architectural demonstrator for the above systems, not a construction-ready building design.

## Programme thesis

Optimize the complete installed opening across motion quality, structural support, accessibility, safety, environmental performance, serviceability and lifecycle—not the isolated hinge rating or initial visual appearance.

## Start here

- [Product architecture](docs/01-mechanical-door-systems.md)
- [Motion model and benchmark protocol](docs/02-motion-and-measurement-protocol.md)
- [Motion impedance and support loads](docs/05-motion-impedance-and-support-loads.md)
- [Performance index and research frontier](docs/05-performance-index-and-research-frontier.md)
- [3D payload model and uncertainty](docs/06-system-model-and-uncertainty.md)
- [Benchmark scorecard](data/benchmark-scorecard.csv)
- [Secret architecture and life-safety gates](docs/03-secret-architecture-and-life-safety.md)
- [Aperture House demonstrator](docs/04-house-demonstrator.md)
- [Competitive evidence register](data/competitive-evidence.csv)
- [Experiment plan](data/experiment-plan.csv)
- [Motion Passport template](data/motion-passport-template.json)
- [Synthetic analytical reference case](data/synthetic_reference_case.json)
- [Motion Passport JSON Schema](motion-passport.schema.json)
- [Independent inertia/pressure reference tool](tools/motion_reference.py)
- [Motion impedance/support-load tool](tools/motion_dynamics.py)
- [Passport validator](tools/validate_passport.py)
- [Development test dependencies](requirements-dev.txt)
- [One-command research test runner](run_tests.py)

## Reproduction

From this directory, install the optional development dependency and run:

```sh
python -m pip install -r requirements-dev.txt
PYTHONPATH=. python -m unittest discover -s tests -v
python tools/validate_passport.py data/synthetic_reference_case.json
python tools/validate_passport.py data/motion-passport-template.json
```

The Python tools are independent research references. They are not Symtropy runtime dependencies, hardware controllers, structural calculators or certification tools. The standalone runner executes the standard-library unit tests; the GitHub workflow additionally installs the declared development validator and runs the Motion Passport contract checks.

## Evidence classes

- **SYNTHETIC:** generated fixtures and analytical examples only.
- **MODELLED:** computed from explicit geometry, material, boundary and model assumptions.
- **PROTOTYPE:** instrumented physical specimen.
- **LAB:** independent laboratory report; accreditation scope must match the method.
- **FIELD:** installed in a named building and observed under stated use/environment.

Evidence must never be promoted from one class to another without new observations. The Motion Passport validator requires specimen identity, measured geometry/mass properties, calibration and raw-data references for physical evidence. LAB records additionally require laboratory and accreditation-scope references; FIELD records require a reviewer.

## Core constraints

1. Life safety and egress are hard gates, never terms in a weighted score.
2. Component capacity is not a complete doorset rating.
3. Free-swing and self-closing devices use separate test families.
4. A concealed door must remain operable from the occupied side without a puzzle, key, tool or power dependency where it forms part of an escape route.
5. A secret route is additional circulation, never a substitute for required accessible or escape circulation.
6. Geometry, units, uncertainty, calibration, configuration and test conditions accompany every numerical claim.
7. No root workspace, Symtropy runtime or existing CI gate is changed by this sub-programme.

## Current validation boundary

Local analytical tests and schema negative controls pass, but no physical prototype, FEA/CFD, accredited laboratory test, structural sign-off, certification or SOTA superiority is claimed. Read exact-head GitHub CI status separately; queued, skipped, absent or unrelated workflow runs are not passes.

## Licensing and IP

The parent programme's licensing decision remains open. This research does not claim ownership of generic pivot, hinge, cam, latch, bookcase-door or damping mechanisms. A separate patent-family, registered-design and freedom-to-operate review is required before commercialization.
