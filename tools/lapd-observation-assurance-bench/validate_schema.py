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


def verify_file(root: Path, relative_path: str, expected_bytes: int, expected_sha256: str) -> None:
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


def verify_raw_dataset(root: Path, dataset: dict[str, Any]) -> None:
    if dataset.get("digest_algorithm") != "sha256":
        raise ValueError("unsupported artifact digest algorithm")
    verify_file(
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
    elif representation == "PROCESSED":
        if not dataset.get("preprocessing_pipeline_digest"):
            raise ValueError("processed artifact lacks pipeline digest")
        if not dataset.get("raw_parent_artifact_id"):
            raise ValueError("processed artifact lacks parent identity")
        parent_path = dataset.get("raw_parent_path")
        if parent_path == dataset["artifact_path"]:
            raise ValueError("processed artifact cannot be its own byte parent")
        verify_file(
            root,
            parent_path,
            dataset["raw_parent_byte_count"],
            dataset["raw_parent_digest"],
        )
    else:
        raise ValueError(f"unsupported raw dataset representation: {representation}")


def decode_pointer(pointer: str) -> list[str]:
    if not isinstance(pointer, str) or not pointer.startswith("/"):
        raise ValueError(f"invalid JSON Pointer: {pointer!r}")
    tokens = []
    for raw in pointer[1:].split("/"):
        token = raw.replace("~1", "/").replace("~0", "~")
        if "~" in token.replace("~", "", 0):
            # The Rust runner validates malformed escapes; this catches malformed
            # RFC 6901 tokens in the independent fixture-validation path.
            index = 0
            while index < len(raw):
                if raw[index] == "~":
                    if index + 1 >= len(raw) or raw[index + 1] not in "01":
                        raise ValueError(f"invalid JSON Pointer escape: {pointer}")
                    index += 2
                else:
                    index += 1
        tokens.append(token)
    return tokens


def apply_json_patch(document: Any, mutations: list[dict[str, Any]]) -> Any:
    value = copy.deepcopy(document)
    for mutation in mutations:
        operation = mutation["op"]
        tokens = decode_pointer(mutation["path"])
        if not tokens:
            raise ValueError("root JSON Patch operations are not supported")
        parent = value
        for token in tokens[:-1]:
            parent = parent[int(token)] if isinstance(parent, list) else parent[token]
        leaf = tokens[-1]
        if isinstance(parent, list):
            if operation == "add" and leaf == "-":
                parent.append(copy.deepcopy(mutation["value"]))
            elif operation == "add":
                parent.insert(int(leaf), copy.deepcopy(mutation["value"]))
            elif operation == "replace":
                parent[int(leaf)] = copy.deepcopy(mutation["value"])
            elif operation == "remove":
                parent.pop(int(leaf))
            else:
                raise ValueError(f"unsupported JSON Patch operation: {operation}")
        else:
            if operation == "add":
                parent[leaf] = copy.deepcopy(mutation["value"])
            elif operation == "replace":
                if leaf not in parent:
                    raise ValueError(f"replace target does not exist: {mutation['path']}")
                parent[leaf] = copy.deepcopy(mutation["value"])
            elif operation == "remove":
                del parent[leaf]
            else:
                raise ValueError(f"unsupported JSON Patch operation: {operation}")
    return value


def verify_byte_backed_corpus(corpus: dict[str, Any]) -> None:
    base = corpus["base_fixtures"]["BASE-VALID-001"]
    verify_raw_dataset(ROOT, base["raw_dataset"])
    positive_cases = [case for case in corpus["cases"] if case["kind"] == "POSITIVE_CONTROL"]
    for case in positive_cases:
        fixture = apply_json_patch(base, case["mutations"])
        verify_raw_dataset(ROOT, fixture["raw_dataset"])

    raw_digest_negative = next(case for case in corpus["cases"] if case["case_id"] == "NEG-014")
    corrupted = apply_json_patch(base, raw_digest_negative["mutations"])
    try:
        verify_raw_dataset(ROOT, corrupted["raw_dataset"])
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
    corpus = load_json(CORPUS_PATH)

    Draft202012Validator.check_schema(evidence_schema)
    Draft202012Validator.check_schema(corpus_schema)
    print("PASS both JSON Schemas are valid Draft 2020-12 schemas")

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
        "corpus envelope and all fixtures",
    )

    cases = corpus.get("cases", [])
    ids = [case.get("case_id") for case in cases]
    positive = sum(case.get("kind") == "POSITIVE_CONTROL" for case in cases)
    negative = sum(case.get("kind") == "NEGATIVE_CONTROL" for case in cases)
    if len(cases) != 30 or positive != 6 or negative != 24 or len(set(ids)) != len(ids):
        raise SystemExit(
            f"FAIL frozen corpus cardinality: cases={len(cases)}, positive={positive}, "
            f"negative={negative}, unique_ids={len(set(ids))}"
        )
    print("PASS frozen corpus cardinality: 30 cases, 6 positive controls, 24 negative controls")
    verify_byte_backed_corpus(corpus)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
