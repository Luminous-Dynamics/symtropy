# REVERIE v1.1 validation report

**Date:** 17 December 2026  
**Scope:** Companion local research/reference-model package; this GitHub PR is documentation/schema only.

## Local package checks
- Numerical reference tests: 27 passed.
- Exposure Passport Draft 2020-12 schema tests: 4 passed.
- Total: 31 local tests passed.
- CSV/JSON structure validator: passed.
- Fixture generator executed twice; outputs compared byte-for-byte.
- Python byte-compilation: passed.
- Curated 29-file archive: ZIP integrity and SHA-256 manifest verified.

The local tests validate the companion local package. This PR does not add the Python reference-model implementation or its tests to the Symtropy workspace; CI status is separate and must be read from the PR checks.

## Not executed / not claimed
- No Rust compilation from this PR.
- No CFD, calibrated acoustic simulation or physical prototype.
- No supplier contact/quotation, hardware purchase or assembly.
- No calibrated physical or thermal-manikin test.
- No participant or sleep-efficacy study.
- No formal SANS compliance determination.
- No claim that REVERIE beats a commercial product or state of the art.

## Git provenance
Branch: research/reverie-bedroom-systems-v1.1  
Base: main at 16e823acab71ed3b99ac720f58735e1320941e30  
Pull request: https://github.com/Luminous-Dynamics/symtropy/pull/8148  
No direct main-branch commit or merge.
