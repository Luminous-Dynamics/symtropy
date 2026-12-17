# Data provenance and CRS gate — South Africa gravity v0.1

## Source identity

Candidate dataset: NOAA/NCEI legacy regional gravity archive, file family africa.

The catalogue reports 14,559 observations; received by the archive in January 1986; source/contributor South African Department of Mineral and Energy Affairs, Geological Survey; principal investigator R. J. Kleywegt; observed gravity reference IGSN 71; and observations randomly distributed within the Republic of South Africa.

The source family includes africa.ast, africa.bin, africa.fmt, africa.hdr and auxiliary files. The complete ASCII file bytes have not been downloaded into this repository.

The catalogue states access constraints are none and requests acknowledgement of NOAA/NCEI and the original contributor. No explicit standardized open-data licence was identified in the inspected records. Do not invent a CC licence; review source terms before redistributing the complete archive.

## ASCII format

The NOAA format file declares 1-based inclusive columns:

| Field | Columns | Format | Import treatment |
|---|---:|---|---|
| latitude | 1–9 | float, 5 decimals | raw supplied degrees |
| longitude | 11–19 | float, 5 decimals | raw supplied degrees |
| sea_level_elev_m | 20–29 | float, 2 decimals | raw signed vertical ordinate |
| obs_grav | 32–40 | float, 2 decimals | observed-gravity value; NOAA dictionary says mGal |

Records are 40 columns. Parser validates ASCII and fixed-width fields, ignores blank lines, rejects malformed/non-finite values and out-of-range latitude/longitude. The vertical ordinate may be negative and is preserved.

## Hard conflict: vertical axis and sign

Dataset-level ISO metadata assigns EPSG:5715, MSL depth, metre, axis direction down.

NOAA's generic gravity dictionary describes sea_level_elev_m as height of the observation surface above sea level. It describes the land sign convention in a separate sea_level_elev_sign field; that field is not present in the Africa ASCII layout.

The source material inspected does not resolve this conflict. Therefore the parser:
1. stores the raw value as vertical_ordinate_raw_m;
2. retains original field name sea_level_elev_m;
3. records the dataset metadata declaration EPSG:5715;
4. sets vertical_semantics_status to UNRESOLVED_CONFLICT;
5. performs no sign inversion, vertical datum transformation, terrain correction, free-air correction or Bouguer reduction.

Resolution requires source-specific confirmation from NOAA/NCEI or the originating Geological Survey, including whether EPSG:5715 was intended for this file and how sign is encoded.

## Horizontal CRS

Dataset-level page provides geographic latitude/longitude bounds but does not identify a horizontal CRS/datum or coordinate epoch. Preserve values as supplied; do not silently label EPSG:4326 or reproject.

## Gravity and reduction semantics

NOAA's generic dictionary describes obs_grav as observed/measured gravity in mGal and lists IGSN71 as the dataset reference. The dictionary notes that some datasets subtract large constants; Africa is not among its named offset-removed examples. This does not establish the complete offset/reduction history for this particular dataset.

Retain raw gravity values, reference IGSN71, and offset/reduction status UNKNOWN. Do not subtract a constant or call the values free-air anomaly, Bouguer anomaly, terrain-corrected gravity or a modern reoccupation.

No station-specific uncertainty, occupation date, meter model, base-station loop, terrain correction, tide correction or drift correction was identified in the inspected source.

## Acquisition status

The web-rendered africa.ast exposes 14,559 lines. Five lines are included as a parser fixture. The complete file bytes were not downloaded; no full-source SHA-256 is claimed. The 38.42 MB CGS gravity grid archive and its readme were also not downloaded or audited in this release.

## Required source-resolution gate before inversion

- Resolve EPSG:5715 versus sea_level_elev_m sign semantics.
- Establish horizontal datum and coordinate epoch, or keep analysis in untransformed coordinates.
- Establish vertical datum/sign semantics.
- Establish gravity offset/reduction history.
- Acquire source bytes, independently SHA-256 hash them, and reconcile row count to 14,559.
- Cross-check parser output against source file and format spec.
- Characterize duplicates, outliers and missing values without silent deletion.

Until then, these data support parser conformance and cautious descriptive inventory only, not authoritative subsurface inversion.

## Sources

- NOAA/NCEI metadata: https://www.ncei.noaa.gov/access/metadata/landing-page/bin/iso?id=gov.noaa.ngdc.mgg.geophysics:G01451
- ASCII: https://www.ngdc.noaa.gov/mgg/gravity/1999/data/regional/africa/africa.ast
- Format: https://www.ngdc.noaa.gov/mgg/gravity/1999/data/regional/africa/africa.fmt
- Description: https://www.ngdc.noaa.gov/mgg/gravity/1999/data/regional/africa/africa.txt
- NOAA dictionary: https://www.ncei.noaa.gov/sites/default/files/2022-11/Land%20and%20Marine%20Gravity%20Data%20-%20Dictionary%20of%20Terms.pdf
- EPSG:5715: https://epsg.io/5715
- CGS geophysical data: https://www.geoscience.org.za/cgs/systems/publications/geophysical-data/