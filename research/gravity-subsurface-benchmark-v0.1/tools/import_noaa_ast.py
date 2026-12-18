#!/usr/bin/env python3
"""Raw-preserving parser for the NOAA Africa fixed-width gravity station file."""
from __future__ import annotations
import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

DATASET_ID = "noaa-ngdc-southern-africa-gravity-G01451"
SOURCE_URI = "https://www.ngdc.noaa.gov/mgg/gravity/1999/data/regional/africa/africa.ast"

class RecordError(ValueError):
    pass

def parse_field(raw: str, name: str, line_no: int) -> float:
    try:
        value = float(raw.strip())
    except ValueError as exc:
        raise RecordError(f"line {line_no}: invalid {name}") from exc
    if not math.isfinite(value):
        raise RecordError(f"line {line_no}: non-finite {name}")
    return value

def parse_record(line: str, line_no: int) -> dict:
    row = line.rstrip("\r\n")
    try:
        row.encode("ascii")
    except UnicodeEncodeError as exc:
        raise RecordError(f"line {line_no}: non-ASCII input") from exc
    if len(row) < 40:
        raise RecordError(f"line {line_no}: expected 40 columns, got {len(row)}")
    if len(row) > 40:
        raise RecordError(f"line {line_no}: unexpected trailing data beyond column 40")
    if row[9:10].strip() or row[29:31].strip():
        raise RecordError(f"line {line_no}: unexpected data in separator columns")

    lat = parse_field(row[0:9], "latitude", line_no)
    lon = parse_field(row[10:19], "longitude", line_no)
    vertical = parse_field(row[19:29], "vertical ordinate", line_no)
    gravity = parse_field(row[31:40], "observed gravity", line_no)
    if not -90 <= lat <= 90:
        raise RecordError(f"line {line_no}: latitude outside [-90, 90]")
    if not -180 <= lon <= 180:
        raise RecordError(f"line {line_no}: longitude outside [-180, 180]")

    return {
        "dataset_id": DATASET_ID,
        "source_line_number": line_no,
        "latitude_deg_raw": lat,
        "longitude_deg_raw": lon,
        "vertical_field_name_raw": "sea_level_elev_m",
        "vertical_ordinate_raw_m": vertical,
        "vertical_semantics_status": "UNRESOLVED_CONFLICT",
        "vertical_crs_declared": "EPSG:5715",
        "horizontal_crs": None,
        "observed_gravity_raw_mgal": gravity,
        "gravity_reference": "IGSN71",
        "gravity_reduction_status": "UNKNOWN",
        "gravity_offset_status": "UNKNOWN",
        "source_sha256": None,
        "raw_record_ascii": row,
        "raw_record_sha256": hashlib.sha256(row.encode("ascii")).hexdigest(),
        "source_uri": SOURCE_URI
    }

def main() -> int:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("input", type=Path)
    p.add_argument("--manifest", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    a = p.parse_args()
    manifest = json.loads(a.manifest.read_text(encoding="utf-8"))
    if manifest.get("dataset_id") != DATASET_ID:
        p.error("manifest dataset_id mismatch")
    count = 0
    try:
        with a.input.open("r", encoding="ascii", newline="") as src, a.output.open("w", encoding="utf-8", newline="\n") as dst:
            for line_no, line in enumerate(src, 1):
                if not line.strip():
                    continue
                dst.write(json.dumps(parse_record(line, line_no), sort_keys=True, separators=(",", ":")) + "\n")
                count += 1
    except (OSError, UnicodeError, RecordError) as exc:
        print(f"import failed: {exc}", file=sys.stderr)
        return 2
    print(json.dumps({"records_written": count, "transformations": "NONE_RAW_PRESERVING"}, sort_keys=True))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())