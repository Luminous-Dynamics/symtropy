#!/usr/bin/env python3
"""Offline validator for cycle rider–vehicle–load evidence traces."""

from __future__ import annotations

import csv
import hashlib
import json
import math
import statistics
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker


ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "schema" / "trace-record.schema.json"


class ValidationFailure(Exception):
    """A trace or referenced artifact failed validation."""


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ValidationFailure(f"cannot read JSON {path}: {exc}") from exc


def inside_root(relative_path: str) -> Path:
    candidate = (ROOT / relative_path).resolve()
    try:
        candidate.relative_to(ROOT.resolve())
    except ValueError as exc:
        raise ValidationFailure(f"path escapes package root: {relative_path}") from exc
    if not candidate.is_file():
        raise ValidationFailure(f"artifact does not exist: {relative_path}")
    return candidate


def validate_channel(channel: dict[str, Any]) -> int:
    artifact = channel["artifact"]
    path = inside_root(artifact["path"])
    raw = path.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != artifact["sha256"]:
        raise ValidationFailure(f"{channel['channel_id']}: SHA-256 mismatch: {artifact['path']}")

    try:
        with path.open("r", encoding="utf-8", newline="") as stream:
            reader = csv.DictReader(stream)
            headers = reader.fieldnames or []
            if len(headers) != len(set(headers)):
                raise ValidationFailure(f"{artifact['path']}: duplicate CSV column names")
            required = {artifact["timestamp_column"], artifact["value_column"]}
            missing = required - set(headers)
            if missing:
                raise ValidationFailure(f"{artifact['path']}: missing columns {sorted(missing)}")
            rows = list(reader)
    except (OSError, UnicodeDecodeError, csv.Error) as exc:
        raise ValidationFailure(f"cannot parse {artifact['path']}: {exc}") from exc

    if len(rows) != artifact["sample_count"]:
        raise ValidationFailure(
            f"{channel['channel_id']}: found {len(rows)} samples, "
            f"declared {artifact['sample_count']}"
        )

    times: list[float] = []
    for line_number, row in enumerate(rows, start=2):
        try:
            timestamp = float(row[artifact["timestamp_column"]])
            value = float(row[artifact["value_column"]])
        except (TypeError, ValueError) as exc:
            raise ValidationFailure(f"{artifact['path']}:{line_number}: non-numeric sample") from exc
        if not math.isfinite(timestamp) or not math.isfinite(value):
            raise ValidationFailure(f"{artifact['path']}:{line_number}: non-finite sample")
        times.append(timestamp)

    intervals = [right - left for left, right in zip(times, times[1:])]
    if any(interval <= 0 for interval in intervals):
        raise ValidationFailure(f"{channel['channel_id']}: timestamps not strictly increasing")

    median_interval = statistics.median(intervals)
    measured_rate = 1.0 / median_interval
    nominal_rate = channel["nominal_rate_hz"]
    rate_error = abs(measured_rate - nominal_rate) / nominal_rate
    if rate_error > channel["rate_tolerance_fraction"]:
        raise ValidationFailure(
            f"{channel['channel_id']}: measured rate {measured_rate:.6g} Hz "
            f"outside tolerance from {nominal_rate:.6g} Hz"
        )

    gap_ratio = max(intervals) / median_interval
    if gap_ratio > channel["max_gap_to_median_ratio"]:
        raise ValidationFailure(
            f"{channel['channel_id']}: sample gap ratio {gap_ratio:.6g} "
            f"exceeds {channel['max_gap_to_median_ratio']:.6g}"
        )
    return len(rows)


def validate_manifest(manifest_name: str) -> dict[str, int]:
    manifest_path = (ROOT / "fixtures" / manifest_name).resolve()
    try:
        manifest_path.relative_to(ROOT.resolve())
    except ValueError as exc:
        raise ValidationFailure("manifest path escapes package root") from exc

    manifest = read_json(manifest_path)
    if not isinstance(manifest, dict) or manifest.get("split_policy") != "rider_disjoint":
        raise ValidationFailure("manifest must declare split_policy=rider_disjoint")
    record_names = manifest.get("records")
    if not isinstance(record_names, list) or not record_names:
        raise ValidationFailure("manifest records must be a non-empty list")

    schema = read_json(SCHEMA_PATH)
    Draft202012Validator.check_schema(schema)
    schema_validator = Draft202012Validator(schema, format_checker=FormatChecker())

    trace_ids: set[str] = set()
    rider_partitions: dict[str, str] = {}
    channel_samples = 0
    channel_count = 0

    for record_name in record_names:
        if not isinstance(record_name, str):
            raise ValidationFailure("record paths must be strings")
        record_path = (manifest_path.parent / record_name).resolve()
        try:
            record_path.relative_to(ROOT.resolve())
        except ValueError as exc:
            raise ValidationFailure(f"record path escapes package root: {record_name}") from exc
        record = read_json(record_path)
        errors = sorted(schema_validator.iter_errors(record), key=lambda error: list(error.path))
        if errors:
            first = errors[0]
            where = ".".join(str(part) for part in first.path) or "<root>"
            raise ValidationFailure(f"{record_name}: schema error at {where}: {first.message}")

        trace_id = record["trace_id"]
        if trace_id in trace_ids:
            raise ValidationFailure(f"duplicate trace_id: {trace_id}")
        trace_ids.add(trace_id)

        rider = record["rider"]["rider_code"]
        split = record["rider"]["evaluation_split"]
        existing_split = rider_partitions.setdefault(rider, split)
        if existing_split != split:
            raise ValidationFailure(f"rider split leakage: {rider} appears in {existing_split} and {split}")

        if record["maneuver"]["end_s"] <= record["maneuver"]["start_s"]:
            raise ValidationFailure(f"{trace_id}: maneuver end must follow start")

        load_ids = [item["load_id"] for item in record["load_items"]]
        if len(load_ids) != len(set(load_ids)):
            raise ValidationFailure(f"{trace_id}: duplicate load item ID")

        channel_ids: set[str] = set()
        for channel in record["instrumentation_channels"]:
            channel_id = channel["channel_id"]
            if channel_id in channel_ids:
                raise ValidationFailure(f"{trace_id}: duplicate channel ID {channel_id}")
            channel_ids.add(channel_id)
            channel_samples += validate_channel(channel)
            channel_count += 1

    return {
        "traces": len(trace_ids),
        "channels": channel_count,
        "channel_samples": channel_samples,
    }


def expect_rejected(manifest_name: str) -> None:
    try:
        validate_manifest(manifest_name)
    except ValidationFailure as exc:
        print(f"PASS: negative control rejected ({manifest_name}): {exc}")
        return
    raise ValidationFailure(f"negative control unexpectedly accepted: {manifest_name}")


def main() -> int:
    try:
        counts = validate_manifest("manifest.json")
        print(
            "PASS: valid synthetic dataset "
            f"({counts['traces']} traces, {counts['channels']} channels, "
            f"{counts['channel_samples']} channel samples)"
        )
        for name in [
            "negative-split-leak.json",
            "negative-bad-hash.json",
            "negative-time-order.json",
        ]:
            expect_rejected(name)
        print("Claim ceiling: synthetic evidence-contract and artifact-integrity checks only.")
    except ValidationFailure as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
