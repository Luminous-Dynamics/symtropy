#!/usr/bin/env python3
"""Validate LAPD-001 JSON Schemas, fixtures, and byte-backed synthetic artifacts."""
from __future__ import annotations

import copy
import hashlib
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs" / "research" / "space"
EVIDENCE_SCHEMA_PATH = DOCS / "LAPD_001_OBSERVATION_EVIDENCE_SCHEMA_V0_1.json"
CORPUS_SCHEMA_PATH = DOCS / "LAPD_001_OBSERVATION_EVIDENCE_CORPUS_SCHEMA_V0_1.json"
CORPUS_PATH = DOCS / "LAPD_001_OBSERVATION_EVIDENCE_CORPUS_V0_1.json"
DCC_REFERENCE_SCHEMA_PATH = DOCS / "LAPD_001_DCC_CERTIFICATE_REFERENCE_SCHEMA_V0_1.json"
RAW_ARTIFACT_SCHEMA_PATH = DOCS / "LAPD_001_RAW_OBSERVATION_ARTIFACT_SCHEMA_V0_1.json"
PROCESSED_ARTIFACT_SCHEMA_PATH = DOCS / "LAPD_001_PROCESSED_OBSERVATION_ARTIFACT_SCHEMA_V0_1.json"


def load_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"cannot load {path}: {error}") from error


def report_errors(validator: Draft202012Validator, instance: Any, label: str) -> None:
    errors = sorted(
        validator.iter_errors(instance),
        key=lambda error: list(map(str, error.absolute_path)),
    )
    if not errors:
        print(f"PASS {label}")
        return
    for error in errors:
        location = "/" + "/".join(str(part) for part in error.absolute_path)
        print(f"FAIL {label} at {location}: {error.message}", file=sys.stderr)
    raise SystemExit(1)


def safe_artifact_path(root: Path, relative_path: str) -> Path:
    if not isinstance(relative_path, str) or not relative_path.strip():
        raise ValueError("artifact path is empty")
    if "\\" in relative_path or "\x00" in relative_path:
        raise ValueError("artifact path contains a non-portable or invalid separator")
    candidate = Path(relative_path)
    if candidate.is_absolute() or any(part in ("", ".", "..") for part in relative_path.split("/")):
        raise ValueError(f"artifact path must be normalized and relative: {relative_path}")
    resolved_root = root.resolve(strict=True)
    resolved_path = (resolved_root / candidate).resolve(strict=True)
    if not resolved_path.is_relative_to(resolved_root):
        raise ValueError(f"artifact resolves outside the declared root: {relative_path}")
    if not resolved_path.is_file():
        raise ValueError(f"artifact is not a regular file: {relative_path}")
    return resolved_path


def verify_file(
    root: Path,
    relative_path: str,
    expected_bytes: int,
    expected_sha256: str,
) -> bytes:
    if not isinstance(expected_bytes, int) or expected_bytes <= 0:
        raise ValueError(f"invalid artifact byte count: {relative_path}")
    path = safe_artifact_path(root, relative_path)
    payload = path.read_bytes()
    observed_sha256 = hashlib.sha256(payload).hexdigest()
    if len(payload) != expected_bytes:
        raise ValueError(
            f"byte-count mismatch for {relative_path}: expected {expected_bytes}, found {len(payload)}"
        )
    if observed_sha256 != expected_sha256:
        raise ValueError(f"SHA-256 mismatch for {relative_path}")
    return payload


def decode_artifact(payload: bytes, label: str) -> dict[str, Any]:
    try:
        value = json.loads(payload.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError(f"{label} is not valid UTF-8 JSON: {error}") from error
    if not isinstance(value, dict):
        raise ValueError(f"{label} must be a JSON object")
    return value


def verify_raw_records(document: dict[str, Any], evidence: dict[str, Any]) -> None:
    if document.get("schema") != "luminous.lapd.raw-observation.v0.1":
        raise ValueError("raw observation artifact schema identifier mismatch")
    records = document.get("records")
    if not isinstance(records, list) or not records:
        raise ValueError("raw observation artifact has no records")
    by_id: dict[str, dict[str, Any]] = {}
    for record in records:
        sample_id = record.get("sample_id")
        if not isinstance(sample_id, str) or not sample_id or sample_id in by_id:
            raise ValueError("raw artifact sample IDs are missing or duplicated")
        by_id[sample_id] = record

    samples = evidence["acquisition"]["samples"]
    if len(by_id) != len(samples):
        raise ValueError("raw artifact sample count does not match the evidence record")
    for sample in samples:
        raw = by_id.get(sample["sample_id"])
        if raw is None:
            raise ValueError(f"raw artifact lacks sample {sample['sample_id']}")
        for field in (
            "value",
            "unit",
            "quality",
            "statistical_semantics",
            "censoring",
        ):
            if raw.get(field) != sample.get(field):
                raise ValueError(f"raw/evidence sample projection mismatch: {sample['sample_id']} {field}")
        if raw.get("frame_id") != sample.get("frame_id"):
            raise ValueError(f"raw/evidence frame mismatch: {sample['sample_id']}")
        if sample.get("sequence_authenticated") and (
            raw.get("sequence") != sample.get("sequence")
            or not raw.get("sequence_authenticated")
        ):
            raise ValueError(f"authenticated sequence mismatch: {sample['sample_id']}")


def verify_raw_dataset(root: Path, dataset: dict[str, Any], evidence: dict[str, Any]) -> None:
    if dataset.get("digest_algorithm") != "sha256":
        raise ValueError("unsupported artifact digest algorithm")
    primary_bytes = verify_file(
        root,
        dataset["artifact_path"],
        dataset["byte_count"],
        dataset["declared_digest"],
    )

    representation = dataset["representation"]
    parent_fields = (
        "raw_parent_artifact_id",
        "raw_parent_path",
        "raw_parent_digest",
        "raw_parent_byte_count",
    )
    if representation == "RAW":
        if dataset.get("preprocessing_pipeline_digest") is not None:
            raise ValueError("raw artifact must not declare a processing pipeline")
        if any(dataset.get(field) is not None for field in parent_fields):
            raise ValueError("raw artifact must not declare parent artifact fields")
        document = decode_artifact(primary_bytes, dataset["artifact_path"])
        if document.get("artifact_id") != dataset["artifact_id"]:
            raise ValueError("raw artifact ID does not match the evidence record")
        verify_raw_records(document, evidence)
    elif representation == "PROCESSED":
        pipeline_digest = dataset.get("preprocessing_pipeline_digest")
        parent_id = dataset.get("raw_parent_artifact_id")
        parent_path = dataset.get("raw_parent_path")
        parent_digest = dataset.get("raw_parent_digest")
        parent_byte_count = dataset.get("raw_parent_byte_count")
        if not isinstance(pipeline_digest, str) or len(pipeline_digest) != 64:
            raise ValueError("processed artifact lacks a valid pipeline digest")
        if not isinstance(parent_id, str) or not parent_id:
            raise ValueError("processed artifact lacks parent identity")
        if parent_path == dataset["artifact_path"] or not parent_path:
            raise ValueError("processed artifact cannot be its own byte parent")
        primary_path = safe_artifact_path(root, dataset["artifact_path"])
        resolved_parent_path = safe_artifact_path(root, parent_path)
        if primary_path == resolved_parent_path:
            raise ValueError("processed artifact and raw parent resolve to the same file")

        processed = decode_artifact(primary_bytes, dataset["artifact_path"])
        if (
            processed.get("schema") != "luminous.lapd.processed-observation.v0.1"
            or processed.get("artifact_id") != dataset["artifact_id"]
            or processed.get("raw_parent_artifact_id") != parent_id
            or processed.get("preprocessing_pipeline_digest") != pipeline_digest
        ):
            raise ValueError("processed artifact metadata does not match the evidence record")

        processed_records = processed.get("records")
        if not isinstance(processed_records, list) or len(processed_records) != len(evidence["acquisition"]["samples"]):
            raise ValueError("processed artifact record count mismatch")
        processed_by_id: dict[str, dict[str, Any]] = {}
        for record in processed_records:
            sample_id = record.get("sample_id")
            if not isinstance(sample_id, str) or not sample_id or sample_id in processed_by_id:
                raise ValueError("processed artifact sample IDs are missing or duplicated")
            processed_by_id[sample_id] = record
        for sample in evidence["acquisition"]["samples"]:
            record = processed_by_id.get(sample["sample_id"])
            if record is None:
                raise ValueError(f"processed artifact lacks sample {sample['sample_id']}")
            if (
                sample.get("value") is None
                or record.get("derived_value") != sample.get("value")
                or record.get("unit") != sample.get("unit")
                or record.get("source_artifact") != parent_id
                or (
                    sample.get("sequence_authenticated")
                    and record.get("sequence") != sample.get("sequence")
                )
            ):
                raise ValueError(f"processed/evidence sample projection mismatch: {sample['sample_id']}")

        parent_bytes = verify_file(root, parent_path, parent_byte_count, parent_digest)
        parent = decode_artifact(parent_bytes, parent_path)
        if parent.get("artifact_id") != parent_id:
            raise ValueError("raw parent artifact ID mismatch")
        verify_raw_records(parent, evidence)
    else:
        raise ValueError(f"unsupported raw dataset representation: {representation}")


def verify_byte_backed_corpus(corpus: dict[str, Any]) -> None:
    base = corpus["base_fixtures"]["BASE-VALID-001"]
    verify_raw_dataset(ROOT, base["raw_dataset"], base)
    positive_cases = [case for case in corpus["cases"] if case["kind"] == "POSITIVE_CONTROL"]
    for case in positive_cases:
        fixture = apply_json_patch(base, case["mutations"])
        verify_raw_dataset(ROOT, fixture["raw_dataset"], fixture)

    raw_digest_negative = next(case for case in corpus["cases"] if case["case_id"] == "NEG-014")
    corrupted = apply_json_patch(base, raw_digest_negative["mutations"])
    try:
        verify_raw_dataset(ROOT, corrupted["raw_dataset"], corrupted)
    except (OSError, ValueError, KeyError):
        pass
    else:
        raise SystemExit("FAIL NEG-014: corrupted declared digest unexpectedly matched artifact bytes")

    traversal = copy.deepcopy(base["raw_dataset"])
    traversal["artifact_path"] = "../Cargo.toml"
    try:
        verify_raw_dataset(ROOT, traversal)
    except (OSError, ValueError, KeyError):
        pass
    else:
        raise SystemExit("FAIL path traversal: artifact outside the declared root was accepted")

    print("PASS byte-backed raw and processed artifact hashes, byte counts, parent lineage, and path confinement")
    print("PASS NEG-014 corrupted digest and path-traversal control are rejected")


def main() -> int:
    evidence_schema = load_json(EVIDENCE_SCHEMA_PATH)
    corpus_schema = load_json(CORPUS_SCHEMA_PATH)
    dcc_reference_schema = load_json(DCC_REFERENCE_SCHEMA_PATH)
    raw_artifact_schema = load_json(RAW_ARTIFACT_SCHEMA_PATH)
    processed_artifact_schema = load_json(PROCESSED_ARTIFACT_SCHEMA_PATH)
    corpus = load_json(CORPUS_PATH)

    for schema in (
        evidence_schema,
        corpus_schema,
        dcc_reference_schema,
        raw_artifact_schema,
        processed_artifact_schema,
    ):
        Draft202012Validator.check_schema(schema)
    print("PASS all five JSON Schemas are valid Draft 2020-12 schemas")

    registry = Registry().with_resource(
        evidence_schema["$id"],
        Resource.from_contents(evidence_schema),
    )
    report_errors(
        Draft202012Validator(evidence_schema),
        corpus["base_fixtures"]["BASE-VALID-001"],
        "base fixture",
    )
    report_errors(
        Draft202012Validator(corpus_schema, registry=registry),
        corpus,
        "corpus envelope and all evidence fixtures",
    )

    raw_artifact_validator = Draft202012Validator(raw_artifact_schema)
    processed_artifact_validator = Draft202012Validator(processed_artifact_schema)
    report_errors(
        raw_artifact_validator,
        load_json(ROOT / "tools/lapd-observation-assurance-bench/fixtures/raw-observation-001.json"),
        "raw observation artifact",
    )
    report_errors(
        raw_artifact_validator,
        load_json(ROOT / "tools/lapd-observation-assurance-bench/fixtures/raw-saturated-observation-001.json"),
        "saturated raw observation artifact",
    )
    report_errors(
        processed_artifact_validator,
        load_json(ROOT / "tools/lapd-observation-assurance-bench/fixtures/processed-observation-001.json"),
        "processed observation artifact",
    )

    cases = corpus.get("cases", [])
    ids = [case.get("case_id") for case in cases]
    positive = sum(case.get("kind") == "POSITIVE_CONTROL" for case in cases)
    negative = sum(case.get("kind") == "NEGATIVE_CONTROL" for case in cases)
    if len(cases) != 39 or positive != 7 or negative != 32 or len(set(ids)) != len(ids):
        raise SystemExit(
            f"FAIL frozen corpus cardinality: cases={len(cases)}, positive={positive}, "
            f"negative={negative}, unique_ids={len(set(ids))}"
        )
    print("PASS frozen corpus cardinality: 39 cases, 7 positive controls, 32 negative controls")
    verify_byte_backed_corpus(corpus)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
