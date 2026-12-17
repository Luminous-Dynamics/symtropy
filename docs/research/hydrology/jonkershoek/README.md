# Jonkershoek paired-catchment and modern hydrology case study

**Status:** documentation / metadata-qualified research case; empirical reanalysis not yet run  
**Tracking:** [Symtropy #8136](https://github.com/Luminous-Dynamics/symtropy/issues/8136)  
**Parent benchmark:** [HYDRO-CONTEXTUAL-BENCHMARK-001 #5338](https://github.com/Luminous-Dynamics/symtropy/issues/5338)

## Purpose

Use the Jonkershoek long-term catchment experiment and modern SAEON observations as a South African case study for catchment-conditioned hydrology validation, intervention-response analysis, forecast verification, observation-process audit and ecological-state composition.

This is deliberately **not** a new hydrology engine, forecast service, ecological simulator, GIS, evidence ledger or canonical water-state authority. It composes the existing Symtropy hydrology and Living World owners.

## Two evidence regimes — do not splice them

1. **Historical paired-catchment experiment:** established in 1935; six neighbouring catchments, five successively afforested at eight-year intervals between 1940 and 1980, one retained as fynbos control. The primary study is Slingsby et al. (2021), *Hydrological Processes*, [10.1002/hyp.14101](https://doi.org/10.1002/hyp.14101). Recover exact catchment/treatment mapping, chronology, instrumentation and raw records from the primary archive before estimating effects.
2. **Modern automated observations:** SAEON Langrivier streamflow and Langrivier/Dwarsberg weather observations. These use modern sensors and observation methods. Their cadence, calibration, location, datum, quality flags and missingness must be audited from actual exported records.

The historical and modern series are related parts of one research site, but they are different measurement regimes. They must not be concatenated into a homogeneous time series without an explicit instrument/measurement bridge.

## Source and data status

- SAEON catalogue metadata for three modern observations is recorded in [dataset_register.v0.1.json](./dataset_register.v0.1.json).
- The Ecoforecast Africa repository is pinned to commit `78dd4a990a041ce9dd82a855bd2c2673bc94b034` (2025-07-09). Its published README documents processed hourly and daily CSV snapshots, not the original raw SAEON files.
- The GitHub blob IDs and byte sizes for those processed files are recorded in the register. The raw files have not been imported into this repository or independently re-hashed here.
- The SAEON catalogue “download” pages are query interfaces. Do not assume their URLs are direct file-download URLs.
- Do not commit SAEON API credentials, tokens, raw observations or restricted archives.

## Processed snapshot audit

A descriptive audit of the pinned Ecoforecast hourly/daily processed CSVs is recorded in [PROCESSED_SNAPSHOT_AUDIT_2025_07_09.md](./PROCESSED_SNAPSHOT_AUDIT_2025_07_09.md). The audit read the public processed file contents through GitHub and computed timestamp, missingness, gap and threshold-proxy summaries. It does not mean raw SAEON files were acquired into this repository or that a forecast was reproduced. The standard-library audit script and synthetic tests are provided under `analysis/` and `tests/`. A chronological one-hour-ahead baseline tournament is also documented in [ONE_STEP_BASELINE_AUDIT_2025_07_09.md](./ONE_STEP_BASELINE_AUDIT_2025_07_09.md), with code in `analysis/jonkershoek_one_step_baselines.py` and machine-readable results in `ONE_STEP_BASELINE_RESULTS.json`.

## Start here

- [Case-study contract](./CASE_STUDY_CONTRACT_V0_1.md)
- [Benchmark matrix](./BENCHMARK_MATRIX_V0_1.md)
- [Advanced hydrological method comparators](./ADVANCED_METHOD_COMPARATORS_V0_1.md)
- [Acquisition and reproduction protocol](./DATA_ACQUISITION_AND_REPRODUCTION_PROTOCOL.md)
- [Run manifest schema](./run_manifest.schema.v0.1.json)
- [Example metadata-only run manifest](./run_manifest.example.v0.1.json)

## Claim ceiling

This release establishes a research design, source register and reproducibility plan only. It does not reproduce the historical treatment effects, reproduce the Ecoforecast forecast, validate the 4.076 m³/s project threshold as an operational warning threshold, demonstrate hydrological skill, establish ecological benefit, or authorize water-management action.
