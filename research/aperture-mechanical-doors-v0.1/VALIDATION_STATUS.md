# Validation status — Aperture Mechanical Doors v0.1

## Local verification
- Original reference equations: 7/7 Python standard-library tests passed in prior local validation.
- Generalized 3D point-mass model: 5/5 analytical test cases independently re-executed after correcting the outboard payload fixture.
- Combined test inventory: 12 tests; the five newly added 3D cases pass in the current validation step. The prior seven remain a prior-turn result, not a newly rerun combined suite.
- Tests cover rectangular leaf inertia, point payloads, uniform-pressure torque, 3D centre of gravity, payload outside leaf footprint, gravity moment components, constant-speed inertia negative control and invalid inputs.
- CSV and JSON source data parsed in local validation. Numerical cases are synthetic/analytical.

Run the repository-local test runner from any working directory:
`python research/aperture-mechanical-doors-v0.1/run_tests.py`

## Not verified
No physical prototype, rig test, FEA/CFD, pressure chamber, acoustic/environmental test, structural/anchorage/bearing-life sign-off, accredited lab test, building approval, certification, patentability or freedom-to-operate opinion. No Rust build or Symtropy runtime integration. GitHub CI is not claimed as passing for the current PR head.

The 3D model is a point-mass yaw-inertia and gravity-moment screening tool. It is not a structural model.
