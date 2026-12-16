#!/usr/bin/env python3
"""Validate device/batch/paper split isolation and raw-file non-overlap."""
from __future__ import annotations
import json
from collections import defaultdict
from pathlib import Path
from typing import Any
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "schemas" / "rhombohedral_split_manifest.schema.json"
FIXTURES = ROOT / "fixtures"


def load(path: Path) -> Any:
    with path.open("r", encoding="utf-8") as handle:
        return json.load(handle)


def flatten(record: dict[str, Any]) -> list[tuple[str, dict[str, Any]]]:
    return [
        (partition["name"], sample)
        for partition in record["partitions"]
        for sample in partition["records"]
    ]


def semantic_errors(record: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    names = [item["name"] for item in record["partitions"]]
    if set(names) != {"train", "validation", "test"} or len(names) != 3:
        errors.append("split must contain exactly one train, validation and test partition")
        return errors

    rows = flatten(record)
    sample_ids = [row["sample_id"] for _, row in rows]
    duplicates = sorted({item for item in sample_ids if sample_ids.count(item) > 1})
    if duplicates:
        errors.append(f"sample IDs occur more than once: {duplicates}")

    group_fields = ["device_id", "raw_file_sha256"]
    if record["strategy"] in {"batch_holdout", "paper_holdout"}:
        group_fields.append("fabrication_batch_id")
    if record["strategy"] == "paper_holdout":
        group_fields.append("paper_id")

    for field in group_fields:
        partition_by_group: dict[str, set[str]] = defaultdict(set)
        for partition, row in rows:
            value = row[field]
            if value is None or str(value).strip() == "":
                errors.append(f"{record['strategy']} requires non-empty {field}")
                continue
            partition_by_group[str(value)].add(partition)
        leaking = sorted(key for key, assigned in partition_by_group.items() if len(assigned) > 1)
        if leaking:
            errors.append(f"{field} crosses partitions: {leaking}")

    invalid_origins = sorted({
        row["record_origin"]
        for _, row in rows
        if row["record_origin"] not in {"published_raw_archive", "physical_measurement"}
    })
    if invalid_origins:
        errors.append(
            "synthetic controls and literature digitizations cannot be discovery split records: "
            + ", ".join(invalid_origins)
        )
    return errors


def split_summary(record: dict[str, Any]) -> dict[str, dict[str, int]]:
    summary: dict[str, dict[str, int]] = {}
    for partition in record["partitions"]:
        rows = partition["records"]
        summary[partition["name"]] = {
            "samples": len(rows),
            "devices": len({row["device_id"] for row in rows}),
            "batches": len({row["fabrication_batch_id"] for row in rows if row["fabrication_batch_id"]}),
            "papers": len({row["paper_id"] for row in rows}),
            "contact_pairs": len({(row["device_id"], row["contact_pair_id"]) for row in rows if row["contact_pair_id"]}),
        }
    batch_partitions: dict[str, set[str]] = defaultdict(set)
    for partition, row in flatten(record):
        if row["fabrication_batch_id"]:
            batch_partitions[row["fabrication_batch_id"]].add(partition["name"] if isinstance(partition, dict) else partition)
    summary["_audit"] = {
        "batch_ids_crossing_partitions": sum(1 for assigned in batch_partitions.values() if len(assigned) > 1)
    }
    return summary


def validate(record: dict[str, Any], validator: Draft202012Validator) -> list[str]:
    schema_errors = [
        f"schema {list(error.absolute_path)}: {error.message}"
        for error in validator.iter_errors(record)
    ]
    if schema_errors:
        return schema_errors
    return semantic_errors(record)


def main() -> int:
    schema = load(SCHEMA)
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    valid = load(FIXTURES / "valid_synthetic_grouped_split.json")
    failures = validate(valid, validator)
    if failures:
        raise SystemExit("valid split rejected: " + "; ".join(failures))
    for filename in (
        "invalid_device_overlap.json",
        "invalid_raw_file_overlap.json",
        "invalid_literature_digitization.json",
        "invalid_split_phase_label_leakage.json",
    ):
        candidate = load(FIXTURES / filename)
        if not validate(candidate, validator):
            raise SystemExit(f"negative split unexpectedly passed: {filename}")
    print("QMA grouped split integrity: PASS")
    print("  Draft 2020-12 schema: valid")
    print("  device holdout: valid")
    print("  cross-partition device, raw-file, evidence-origin and label leakage: rejected")
    summary = split_summary(valid)
    for partition in ("train", "validation", "test"):
        counts = summary[partition]
        print(
            f"  {partition}: samples={counts['samples']} devices={counts['devices']} "
            f"batches={counts['batches']} papers={counts['papers']} "
            f"device-contact-pairs={counts['contact_pairs']}"
        )
    print(
        "  audit: batch_ids_crossing_partitions="
        f"{summary['_audit']['batch_ids_crossing_partitions']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
