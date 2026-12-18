# Gravity Subsurface Benchmark — South Africa v0.1

Status: research contract, raw-preserving importer and source-evidence-gated transformation prototype. The complete NOAA source file and CGS grid archive are not downloaded in this release. No processed regional gravity dataset or geological inversion result is included.

## Purpose

Create a reproducible South African gravity-station ingestion and subsurface density benchmark. The first deliverable parses the historical NOAA/NCEI Southern Africa ASCII station format without silently converting its vertical ordinate, assigning a horizontal CRS, changing gravity datums, or applying corrections.

This terrestrial gravity work is distinct from the Symtropy Earth-interior/geodynamo benchmark.

## Critical metadata gate

Dataset metadata assigns vertical CRS EPSG:5715 (MSL depth, axis down), while the source field is named \`sea_level_elev_m\` and NOAA's generic dictionary describes that field as height above sea level. The separate \`sea_level_elev_sign\` field is absent from the Africa ASCII record. The parser therefore preserves the raw signed value and marks its semantics unresolved. It does not flip signs or convert heights.

The dataset-level horizontal CRS is not identified in the inspected metadata. Supplied latitude/longitude values are preserved without assigning WGS84 or reprojecting.

## Raw-record integrity

The importer requires exactly 40 ASCII columns, retains the exact row payload (excluding CR/LF terminators), and computes a SHA-256 digest for each retained row. The complete-source SHA-256 remains null until the complete original file is acquired and hashed. A per-record digest is not a substitute for the complete-file digest.

## Contents

- \`DATA_PROVENANCE_AND_CRS_GATE_V0_1.md\` — source history and unresolved metadata.
- \`BENCHMARK_PROTOCOL_V0_1.md\` — synthetic, historical and ground-truthed tiers.
- \`MODEL_ADEQUACY_AND_DECISION_PROTOCOL_V0_1.md\` — competing models, uncertainty and decision gates.
- \`PARADIGM_AND_SOTA_ROADMAP_V0_1.md\` — current method families, comparison plan and research targets.
- \`TRANSFORMATION_GATE_V0_1.md\` — explicit conversion rules and limitations.
- \`manifest.noaa-southern-africa.v0.1.json\` — provenance record; complete source digest remains null.
- \`schemas/raw-gravity-station.schema.json\` — raw station contract.
- \`fixtures/noaa-africa-sample.ast\` — five source-rendered lines, not the full archive.
- \`tools/import_noaa_ast.py\` and \`tests/\` — dependency-free Python reference importer and tests.
- \`rust/\` — standalone Rust parser and explicit source-evidence-gated vertical resolution API.
- \`.github/workflows/gravity-sa-ingest.yml\` — Python/Rust qualification workflow.

## Quick start

    python3 -m unittest discover -s research/gravity-subsurface-benchmark-v0.1/tests -v

    python3 research/gravity-subsurface-benchmark-v0.1/tools/import_noaa_ast.py \
      research/gravity-subsurface-benchmark-v0.1/fixtures/noaa-africa-sample.ast \
      --manifest research/gravity-subsurface-benchmark-v0.1/manifest.noaa-southern-africa.v0.1.json \
      --output /tmp/noaa-sample.jsonl

    cargo test --manifest-path research/gravity-subsurface-benchmark-v0.1/rust/Cargo.toml --all-targets
    cargo fmt --manifest-path research/gravity-subsurface-benchmark-v0.1/rust/Cargo.toml -- --check
    cargo clippy --manifest-path research/gravity-subsurface-benchmark-v0.1/rust/Cargo.toml --all-targets -- -D warnings

## Claim ceiling

A parser pass is not data-quality certification. A forward-model parity test is not inversion validation. Historical observed gravity is not a processed Bouguer anomaly. A good held-out gravity prediction is not proof of a unique density model. A density model is not a geotechnical safety assessment.

The conversion API requires source-specific evidence metadata but does not authenticate that evidence. Do not use it for this dataset until the sign/CRS conflict is resolved independently.

See the provenance gate before using any values in an elevation-dependent forward model.

## v0.2 — Exact rectangular-prism forward physics

This increment adds a dependency-free Rust forward operator for the Newtonian acceleration of a homogeneous axis-aligned rectangular prism.

- Inputs: local Cartesian easting/northing/elevation-positive-up coordinates in metres; prism density contrast in kg/m³.
- Outputs: east, north and down-positive vertical acceleration in mGal.
- Numerical handling: stable logarithmic antiderivatives, finite-input and strict-bound validation, typed singular-evaluation errors, and exact zero-density behavior.
- Tests: canonical reference values, symmetry, density linearity/sign, translation invariance, adjacent-prism superposition, invalid-input rejection and singular-vertex rejection.
- Independent validation: the Python reference is checked against 24-point tensor Gauss–Legendre volume integration. The result is recorded in `results/PRISM_QUADRATURE_PARITY_V0_2.json`.
- External comparison: a pinned Harmonica 0.7.0 / Choclo 0.3.1 parity lane is part of the dedicated workflow. It is **not a pass** until the updated exact-head workflow succeeds.

This operator is deliberately separate from data corrections and inversion. It does not apply latitude, free-air, Bouguer, terrain, tidal, drift, datum or regional-field corrections. NOAA vertical sign/CRS semantics remain unresolved and the importer does not feed them to this operator.

See:
- `docs/PRISM_FORWARD_OPERATOR_V0_2.md`
- `docs/RESEARCH_ROADMAP_V0_2.md`
- `docs/VALIDATION_V0_2.md`

Claim boundary: a forward-kernel regression is not inversion qualification, geological identification or field accuracy.


## v0.3 — Dual-observable synthetic identifiability prototype

A separate sensor-research increment adds a reproducible two-prism example where two distinct density/geometry hypotheses are matched to identical gravity at one station but differ in vertical gravity gradient. The gradient contract is explicitly `d(g_down)/d(elevation_up)`, reported in Eotvos; do not silently map it to another instrument's `Gzz` sign convention.

- Result: 1.01293991 mGal for both hypotheses at the reference point (matched by construction).
- 1 m vertical baseline: −92.94 E for the shallow compact model and −32.91 E for the deep broad model; absolute separation 60.03 E.
- A 0.25–5 m baseline sweep and hypothetical noise-sensitivity arithmetic are included.
- Four unit tests cover the matched-gravity construction, gradient separation, baseline convergence and invalid-baseline rejection.

This is a two-model noiseless synthetic identifiability example, not an instrument specification or field detection claim. Multiple gravity stations may also distinguish the hypotheses. See issue [#8154](https://github.com/Luminous-Dynamics/symtropy/issues/8154) for the separate quantum-hybrid calibration and robotic multi-physics benchmark.
