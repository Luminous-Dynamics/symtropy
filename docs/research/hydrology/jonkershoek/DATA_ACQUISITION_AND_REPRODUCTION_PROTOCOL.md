# Jonkershoek data acquisition and reproduction protocol

## 1. Source admission

For each source, record:
- source authority, dataset ID/DOI and exact metadata revision/access date;
- dataset-specific licence and attribution text;
- original file name, byte size, native checksum and raw-file SHA-256 after receipt;
- time zone, cadence, unit, sensor/station, spatial support and measurement process;
- flags, calibration/rating history, missingness and known corrections.

A catalogue/query URL is not a raw file URL. Use the source's supported authenticated query/export process. Never commit credentials, tokens or raw data when terms prohibit redistribution.

## 2. Modern SAEON exports

Acquire the three records in the dataset register through the SAEON Observations Database / Observations Monitor as permitted by the current dataset licence and user account. Export the full approved date range and preserve the source export unchanged.

Immediately:
1. Calculate SHA-256 of every exported file.
2. Store raw bytes in a local, access-controlled data area, not Git.
3. Record export filters, query, date interval, timezone, selected station/sensor, metadata response and licence.
4. Validate timestamp parsing and native cadence without resampling.
5. Preserve quality flags and missing values. Do not interpolate or drop rows by default.
6. Produce separate derived files with transformation script, parameters, input hashes and output hashes.

## 3. Ecoforecast comparator snapshot

Reproduction target:
- Repository: https://github.com/ecoforecast-africa/streamflow_jonkershoek
- Commit: `78dd4a990a041ce9dd82a855bd2c2673bc94b034`
- Commit date: 2025-07-09
- Tree: `78dd4a990a041ce9dd82a855bd2c2673bc94b034` (Git commit ID; tree SHA `8b761544591e85c324381d386db775a8ee493745`)

Published processed files:
- `data/data_hourly_2025-07-09.csv` — 8,286,941 bytes; Git blob SHA `270b31542e23f68883b8e3777ba3467ce178d5c4`; 115,413 rows as stated in README.
- `data/data_daily_2025-07-09.csv` — 501,270 bytes; Git blob SHA `8e2c8dbd302fbaf548d61ecb429cfcb084c269bc`; 4,839 rows as stated in README.
- `data/metadata_hourly_2025-07-09.csv` — 309 bytes; Git blob SHA `1d96b19afc0498ecb62c05de03a9e3601c049369`.
- `data/metadata_daily_2025-07-09.csv` — 668 bytes; Git blob SHA `b936a04475257552f0eb7eb171960cbac278edd5`.

These are processed derivatives. Their Git blob SHA-1 values are not SHA-256 digests. Recompute SHA-256 after local acquisition and preserve the pinned commit.

## 4. Source-code reproduction audit

Before rerunning the published R workflow, inspect and document each transformation:
- Filtering streamflow observations with minute component `30`: count removed rows and test whether they represent duplicate/half-hour samples, real measurement cadence or a distinct sensor stream.
- Multiple reflectometer sensor identifiers are assigned the same nominal depth labels. Verify physical sensor installation and placement before averaging.
- `pivot_wider(..., values_fn = mean)` aggregates repeated timestamp/variable values. Report duplicate counts and compare with an explicit sensor-level representation.
- Daily streamflow is computed as a daily mean. Do not use it for peak-flow threshold detection when intraday peaks are the target.
- Weather and streamflow are joined on timestamps. Verify timezone offsets, cadence, duplicate timestamps and data freshness first.
- The README shows local timestamps with `Africa/Johannesburg` and strips a `+02:00` suffix in an illustrative parsing snippet. Preserve timezone-aware source timestamps; do not silently reinterpret them as UTC.
- Report all missing/out-of-range values and the effect of every filter separately. The README reports 12,478 hourly and 527 daily values removed by plotting, but these are not independently reproduced here.

Run two tracks:
A. Exact reproduction of the pinned published processing, preserving each original transformation.
B. Audited alternatives, with one transformation changed at a time and raw/source identities retained.

Never overwrite the exact-reproduction result with the audited alternative.

## 5. Historical archive admission

Obtain the historical catchment data, treatment schedule, catchment boundaries, rainfall records, plantation/harvest rotations, fire history and gauge metadata from SAEON/site curators and the primary Slingsby et al. archive. Confirm redistribution/derivative rights first.

The broad historical design is not enough to build a causal model. Exact catchment mapping, afforestation date, control, gauge transitions, spatial area and pre-treatment observations are required.

## 6. Completion states

- `METADATA_VERIFIED_RAW_NOT_ACQUIRED`: catalogue or repository metadata was inspected; no payload bytes are in our custody.
- `RAW_ACQUIRED_NOT_AUDITED`: exact raw bytes and SHA-256 are recorded; structural/quality audit pending.
- `RAW_AUDITED`: source structure, units, timestamps, missingness and transformations audited.
- `REPRODUCTION_COMPLETE`: exact published code/parameters reproduced with independent outputs and hashes.
- `EMPIRICAL_VALIDATION_COMPLETE`: separate qualification gate with test design, uncertainty and held-out evidence.

Do not infer a later state from an earlier one.
