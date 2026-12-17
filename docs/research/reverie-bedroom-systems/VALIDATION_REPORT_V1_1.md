# REVERIE v1.1 validation report

**Date:** 17 December 2026  
**Scope:** local research/reference-model package only.

## Local checks
- Numerical reference tests: 27 passed.
- Exposure Passport Draft 2020-12 schema tests: 4 passed.
- Total: 31 local tests passed.
- CSV/JSON structure validator: passed.
- Fixture generator executed twice; outputs compared byte-for-byte.
- Python byte-compilation: passed.
- Curated 29-file archive: ZIP integrity and SHA-256 manifest verified.

## Not executed / not claimed
- No Rust compilation (no rustc/cargo in the current execution environment).
- No CFD, calibrated acoustic simulation or physical prototype.
- No supplier contact/quotation, hardware purchase or assembly.
- No calibrated physical or thermal-manikin test.
- No participant or sleep-efficacy study.
- No formal SANS compliance determination.
- No claim that REVERIE beats a commercial product or state of the art.

## Git provenance
Prepared on branch research/reverie-bedroom-systems-v1.1 from inspected Symtropy main SHA 16e823acab71ed3b99ac720f58735e1320941e30. Documentation/specification PR only; no direct main-branch commit or merge. CI results must be read from the PR checks and remain separate from local tests.
