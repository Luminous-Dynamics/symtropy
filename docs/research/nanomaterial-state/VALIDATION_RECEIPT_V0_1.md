# Validation receipt — Nanomaterial Observation Benchmark v0.1

**Status:** local validation completed; GitHub exact-head workflow pending.  
**Evidence class:** code/schema conformance using synthetic fixtures and public metadata registry.

- Python unit tests: **33 passed, 0 failed**.
- Python compilation: passed.
- Draft 2020-12 schemas: **3 meta-schema checks passed**.
- Synthetic fixture: 2 observation records and 2 preparation events validated.
- Measurand oracle: `DISTINCT_MEASURANDS` for TEM primary-particle diameter versus DLS hydrodynamic diameter.
- Dependency oracle: `SHARED_DEPENDENCY`; observations share a sample-lineage root. No physical independence claim is made.
- Preparation graph: chronology, ancestry, lineage roots, unique sample producers, and acyclicity checked.
- Source-byte verifier: correct SHA-256/length accepted; byte mismatch rejected.
- METRINO register: 6 candidate records pass schema/status checks; every binary remains `PUBLIC_RECORD_BYTES_NOT_RETRIEVED`.
- Qualification: `NOT_ESTABLISHED`.

## Claim ceiling

All observation and preparation fixture values are synthetic. Public METRINO record metadata and provider checksum declarations were catalogued, but no METRINO binary was retrieved or locally checksummed. No physical experiment, laboratory result, SOTA improvement, regulatory conformance, or standards certification is claimed. GitHub Actions has not yet run on the proposed PR head; queued, skipped, absent, or stale runs are not passes.