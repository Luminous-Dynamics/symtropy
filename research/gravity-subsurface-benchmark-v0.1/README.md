# Gravity Subsurface Benchmark — South Africa v0.1

Status: research contract and raw-preserving importer prototype. The complete NOAA source file and CGS grid archive are not downloaded in this release. No processed regional gravity dataset or geological inversion result is included.

## Purpose

Create a reproducible South African gravity-station ingestion and subsurface density benchmark. The first deliverable is intentionally narrow: parse the historical NOAA/NCEI Southern Africa ASCII station format without silently converting its vertical ordinate, gravity datum, horizontal CRS, or correction history.

This terrestrial gravity work is distinct from the Symtropy Earth-interior/geodynamo benchmark.

## Critical metadata gate

Dataset metadata assigns vertical CRS EPSG:5715 (MSL depth, axis down), while the source field is named sea_level_elev_m and NOAA's generic dictionary describes that field as height above sea level. The separate sea_level_elev_sign field is absent from the Africa ASCII record. The parser therefore preserves the raw signed value and marks its semantics unresolved. It does not flip signs or convert heights.

The dataset-level horizontal CRS is not identified in the landing-page metadata. Supplied latitude/longitude values are preserved without assigning WGS84 or reprojecting.

## Contents

- DATA_PROVENANCE_AND_CRS_GATE_V0_1.md — source history and unresolved metadata.
- BENCHMARK_PROTOCOL_V0_1.md — synthetic, historical and ground-truthed tiers.
- manifest.noaa-southern-africa.v0.1.json — provenance record.
- schemas/raw-gravity-station.schema.json — raw station contract.
- fixtures/noaa-africa-sample.ast — five source-rendered lines, not the full archive.
- tools/import_noaa_ast.py — dependency-free importer.
- tests/test_import_noaa_ast.py — parser and claim-boundary checks.
- rust/ — standalone dependency-free parser crate.

## Quick start

    python3 -m unittest discover -s research/gravity-subsurface-benchmark-v0.1/tests -v

    python3 research/gravity-subsurface-benchmark-v0.1/tools/import_noaa_ast.py \
      research/gravity-subsurface-benchmark-v0.1/fixtures/noaa-africa-sample.ast \
      --manifest research/gravity-subsurface-benchmark-v0.1/manifest.noaa-southern-africa.v0.1.json \
      --output /tmp/noaa-sample.jsonl

When Rust is available:

    cargo test --manifest-path research/gravity-subsurface-benchmark-v0.1/rust/Cargo.toml --all-targets

## Claim ceiling

A parser pass is not data-quality certification. A forward-model parity test is not inversion validation. Historical observed gravity is not a processed Bouguer anomaly. A good held-out gravity prediction is not proof of a unique density model. A density model is not a geotechnical safety assessment.

See the provenance gate before using any values in an elevation-dependent forward model.