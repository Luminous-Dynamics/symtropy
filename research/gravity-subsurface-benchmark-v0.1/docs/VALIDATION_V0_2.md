# Validation status — prism forward operator v0.2

Date: 17 December 2026

## Local Python validation

- Six Python physics tests passed.
- Two Harmonica tests were skipped locally because Harmonica is not installed.
- Five canonical off-axis cases and twelve randomized prism/observation cases were compared with independent 24-point tensor Gauss–Legendre volume integration.
- Total: 17 cases and 51 component comparisons.
- Maximum absolute difference: 9.237055564881302e-14 mGal.
- Mean absolute difference: 1.5412573376960347e-14 mGal.
- Metamorphic tests: horizontal reflection, density linearity/sign, translation invariance, adjacent-prism superposition, source-free Jacobian symmetry and zero trace.

## Rust qualification

The Rust module includes nine unit tests and is added to the existing standalone crate. Local environment has no `cargo`, `rustc` or `rustfmt`; the new Rust code has not been compiled locally. The prior PR exact-head CI passed before this addition and does not qualify this code. Updated exact-head CI is required.

## External parity

The updated PR workflow installs pinned Harmonica 0.7.0 and Choclo 0.3.1 and runs canonical plus 20 randomized parity cases. It was not run locally. No Harmonica/Choclo pass is claimed before the updated exact-head workflow succeeds.

## Data and geology

- Complete NOAA 14,559-row archive not downloaded.
- CGS grid/readme not downloaded.
- NOAA vertical sign/CRS conflict unresolved; no coordinate conversion or inversion from the historical records is authorized.
- No inversion result, geological truth or physical field qualification is claimed.
