# Processed Jonkershoek snapshot descriptive audit

**Source commit:** `78dd4a990a041ce9dd82a855bd2c2673bc94b034` (2025-07-09)  
**Status:** complete descriptive audit of the published processed CSV snapshots; no raw SAEON export, forecast model, causal analysis or operational warning qualification.

## Data custody and method

The complete contents of the four published processed CSV snapshots were inspected from the pinned public GitHub repository. The hourly file was read in 12 bounded line-range requests; the daily file was read in full. Calculations were performed in memory. The raw CSV bytes were **not** added to this repository or retained as a local dataset.

The Git blob IDs below identify the exact source objects in the pinned repository. A Git blob SHA-1 is not a plain SHA-1 of the file bytes and is not a SHA-256 checksum. A local reproduction script is provided in `analysis/jonkershoek_snapshot_audit.py`; it can recompute the Git blob ID and the descriptive summaries when the published CSVs are obtained by cloning the pinned repository.

| File | Bytes | Git blob SHA-1 | README-reported rows |
|---|---:|---|---:|
| `data/data_hourly_2025-07-09.csv` | 8,286,941 | `270b31542e23f68883b8e3777ba3467ce178d5c4` | 115,413 |
| `data/data_daily_2025-07-09.csv` | 501,270 | `8e2c8dbd302fbaf548d61ecb429cfcb084c269bc` | 4,839 |
| `data/metadata_hourly_2025-07-09.csv` | 309 | `1d96b19afc0498ecb62c05de03a9e3601c049369` | 8 metadata rows |
| `data/metadata_daily_2025-07-09.csv` | 668 | `b936a04475257552f0eb7eb171960cbac278edd5` | 14 metadata rows |

Source repository: [ecoforecast-africa/streamflow_jonkershoek](https://github.com/ecoforecast-africa/streamflow_jonkershoek/tree/78dd4a990a041ce9dd82a855bd2c2673bc94b034).

## Hourly streamflow findings

| Measure | Result |
|---|---:|
| Rows | 115,413 |
| Time range | 2011-08-24 14:00 +02:00 to 2025-04-29 09:00 +02:00 |
| Valid streamflow values | 115,389 |
| Missing streamflow values | 24 |
| Duplicate timestamps | 0 |
| Non-monotone timestamp transitions | 0 |
| Observed timestamps at minute 30 | 0 |
| Exactly 60-minute adjacent intervals | 115,381 |
| Adjacent intervals longer than 60 minutes | 31 |
| Expected hourly slots absent between records | 4,511 |
| Longest adjacent-record interval | 47,580 minutes (33 days, 1 hour) |

Streamflow distribution (m³/s; order-statistic quantiles):

| Statistic | Value |
|---|---:|
| Mean | 0.09795 |
| Population standard deviation | 0.21468 |
| Median | 0.0392 |
| 90th percentile | 0.1987 |
| 95th percentile | 0.3304 |
| 99th percentile | 1.014 |
| Maximum | 7.15 |

### Project-defined threshold proxy

The Ecoforecast README defines an event proxy as streamflow exceeding 4.076 m³/s, described as the flow associated with water rising above the Langrivier V-notch weir wall.

Against that **project-defined proxy** in this processed hourly file:
- 20 hourly observations exceed 4.076 m³/s.
- These form 13 observed contiguous episodes under the rule that successive exceedances must be exactly 60 minutes apart.
- The largest exceedance is 7.15 m³/s at 2019-10-25 16:00 +02:00.
- The longest observed run contains three hourly observations.

The episode count is observation-dependent. Missing streamflow values and gaps longer than one hour break observed runs; an episode may therefore be split by missing observations. These are not independently verified flood events, and 4.076 m³/s is not validated here as a regulatory or operational warning threshold.

## Daily streamflow findings

| Measure | Result |
|---|---:|
| Rows | 4,839 |
| Date range | 2011-08-24 to 2025-04-29 |
| Unique dates | 4,839 |
| Duplicate dates | 0 |
| Valid daily mean streamflow values | 4,838 |
| Missing daily mean streamflow values | 1 |
| Missing calendar dates between consecutive records | 159 |
| Maximum daily mean | 2.482875 m³/s on 2023-09-25 |
| Days with daily mean above 4.076 m³/s | 0 |

This confirms the source README's observation that daily mean flow does not exceed the proxy threshold. It does **not** contradict the 20 hourly exceedance observations: aggregation to daily means suppresses shorter peaks.

## Exploratory rainfall association (not causal)

For the 4,198 days with both valid daily mean streamflow and daily rainfall, same-day Pearson correlation is 0.5121. The correlation between flow on day `t` and rainfall on day `t-1` is 0.2559 across 4,184 pairs.

These are unadjusted descriptive correlations only. They do not account for autocorrelation, seasonality, antecedent soil moisture, missingness, catchment processes, sensor separation or multiple comparisons. They are not causal effects or forecast skill estimates.

## Source-code reproduction hazards to test

The pinned R download/processing script includes transformations that should be reproduced exactly once and then challenged one at a time:

1. It removes streamflow rows whose timestamp minute component is `30`. The processed file consequently has no minute-30 timestamps. This does not establish that the removed source observations were duplicates or invalid; inspect the raw cadence and quantify the impact.
2. It maps multiple reflectometer sensor identifiers to the same nominal depth label and then averages repeated timestamp/variable values. Confirm sensor placement and semantics before treating those sensors as interchangeable replicates.
3. It uses `pivot_wider(..., values_fn = mean)`, which can conceal repeated timestamp/variable records through aggregation. Audit duplicates before aggregation.
4. It derives daily streamflow from the filtered hourly streamflow. This is appropriate only for the declared daily-mean estimand; it cannot preserve short peak exceedances.
5. It joins streamflow and weather on timestamps. Verify timezones, sampling support, station representativeness and missingness before using weather as predictors.
6. The source README describes local `Africa/Johannesburg` timestamps with a `+02:00` offset. Preserve offset-aware times and verify daylight/timezone semantics from the actual export.

The README's 12,478 hourly and 527 daily plotting warnings refer to values removed by the plotted long-form data/scale process; they must not be interpreted as direct counts of missing streamflow observations.

## Reproducibility command

After obtaining the four processed CSV files from the pinned repository:

```bash
python analysis/jonkershoek_snapshot_audit.py \
  --kind hourly \
  --csv data/data_hourly_2025-07-09.csv \
  --expected-git-blob-sha1 270b31542e23f68883b8e3777ba3467ce178d5c4

python analysis/jonkershoek_snapshot_audit.py \
  --kind daily \
  --csv data/data_daily_2025-07-09.csv \
  --expected-git-blob-sha1 8e2c8dbd302fbaf548d61ecb429cfcb084c269bc
```

The script uses only the Python standard library. Unit tests use synthetic fixtures and do not claim to validate the real data pipeline.

## Claim ceiling

This audit establishes descriptive properties of the exact processed snapshot at the pinned commit. It does not reproduce the raw SAEON download, validate the external R pipeline end-to-end, establish an independent flood-event ground truth, estimate forecast skill, infer historical afforestation effects, validate the 4.076 m³/s warning threshold, or support operational flood decisions.
