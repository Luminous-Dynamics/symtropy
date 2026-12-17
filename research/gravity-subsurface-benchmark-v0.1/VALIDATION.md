# Validation record v0.1

- Python parser tests run locally: 12 passed.
- Five source-rendered NOAA records parsed successfully.
- JSON Schema Draft 2020-12 validation: all five parsed records valid.
- No transformations applied: vertical sign, horizontal CRS, gravity offset and anomaly reduction remain unresolved/unknown.
- Full 14,559-row file: not downloaded locally; no source SHA-256 claimed.
- CGS grid archive/readme: not downloaded.
- Rust source and tests: authored, not compiled locally because cargo/rustc are unavailable.
- Physical field qualification and external baseline parity: not performed.

A parser pass does not certify source semantics, gravity reductions, geological inference or field performance.