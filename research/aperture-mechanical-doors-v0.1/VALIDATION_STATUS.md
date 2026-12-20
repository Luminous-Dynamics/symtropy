# Validation status — Aperture Mechanical Doors v0.1

## Completed locally

- Python 3.13.5 reference model executed.
- 7 unit tests passed using Python's standard-library unittest.
- Tests cover rectangular-leaf inertia with thickness, centre-pivot sensitivity, point-payload parallel-axis inertia, uniform-pressure torque, equivalent handle force and invalid-geometry rejection.
- Motion Passport JSON parsed successfully.
- CSV files parsed successfully.
- All test fixtures are analytical/synthetic.

## Not performed

- Rust compilation or integration with Symtropy.
- Physical prototype or rig construction.
- FEA/CFD, pressure-chamber, acoustic or environmental tests.
- Structural load-path or anchorage sign-off.
- Accredited laboratory testing.
- Building approval, fire testing, accessibility certification or product certification.
- Patentability or freedom-to-operate opinion.

## Claim ceiling

The seven passing tests verify only the included first-order equations and input validation. They do not validate hardware, bearing selection, structural support, wind loading, safe operation or product performance. CI status for the pull-request head must be read from GitHub; queued/skipped jobs are not passes.
