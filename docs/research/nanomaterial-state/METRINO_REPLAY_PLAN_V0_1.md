# METRINO replay plan v0.1

**Status:** executable planning specification; source bytes not yet retrieved.  
**Snapshot:** 17 December 2026.

## Priority order

### P0 — Empa SAXS IONP10 / UCNP20 (Zenodo 20684412)

The public record lists raw SAXS measurements, transmission/background-corrected data, MATLAB data-reduction workflows, fitting scripts, and particle-size analysis (CC BY 4.0).

1. Retrieve exact record files; save record version, file names, provider checksums, lengths, and URLs.
2. Compute local SHA-256 and reconcile provider metadata before processing.
3. Pin MATLAB/runtime versions and preserve original scripts unchanged.
4. Reproduce correction, reduction, and fitting outputs.
5. Compare curves and fit parameters against the publication's stated uncertainty and model assumptions.
6. Only after native replay passes, add an independent implementation and compare residual/failure modes.

A successful replay qualifies only reproducibility of this Empa contribution for the exact files, material systems, and settings—not all METRINO partners or SAXS generally.

### P0 — D3 measurement SOP guide (Zenodo 21641655)

Use its tested procedures and decision tables to populate a method/measurand crosswalk. It is a methodological reference, not a raw-measurement dataset.

### P0 — D5 biological-matrix preparation / biotransformation (Zenodo 21536481, version 2)

Use matrix spiking, extraction, matrix-interference, AF4 fractionation, and recovery examples to test the preparation-event model. Preserve each published matrix/material/procedure scope. The record notes that version 2 corrected public confidentiality metadata.

### P1 — D6 fractionation guide (Zenodo 21646537)

Use MD-AF4, SEC, and complementary SAXS applicability, recovery, critical-parameter, and limitation data.

### P1 — D7/D8 tissue and spatial track (Zenodo 21537147 / 21641447)

D7 supplies tissue/tissue-phantom/cellular preparation and uptake/distribution SOPs. D8 reports an internal multimodal interlaboratory comparison across TPEF, ToF-SIMS, SEM-EDX, LA-ICP-MS, and ICP-MS/OES in epoxy phantoms, engineered tumor models, HfO2-spiked tissue, and A549 cells. Keep this spatial track separate from aqueous particle-size and dissolution scores.

## Intake contract

Every downloaded source file must bind exact record DOI/version, file name, file URL, provider checksum (when supplied), byte length, local SHA-256, retrieval time/tool, license, and parent record. Provider MD5 is not a substitute for local SHA-256. A record page or provider checksum declaration is not possession of the bytes. Do not mark a file checksum-verified until exact bytes are locally present and both checks reconcile.

## Comparative acceptance

- Exact source-byte identity is established before native processing.
- Native analysis is replayed before introducing a new method.
- Every output retains original measurand, population, matrix, time, calibration, preparation, and method identity.
- Same-measurand comparison is separate from different-measurand semantic separation.
- Cross-method differences use observation models and uncertainty, not naive averaging.
- Failed reproduction remains a failure result with its trace/environment; do not alter the source protocol to force a pass.