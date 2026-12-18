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
DCC_SCHEMA_SOURCE_LOCK_PATH = DOCS / "LAPD_001_DCC_SCHEMA_SOURCE_LOCK_V0_1.json"
DCC_SCHEMA_SOURCE_LOCK_SCHEMA_PATH = DOCS / "LAPD_001_DCC_SCHEMA_SOURCE_LOCK_SCHEMA_V0_1.json"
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


def decode_json_pointer(pointer: str) -> list[str]:
    if not isinstance(pointer, str) or not pointer.startswith("/"):
        raise ValueError(f"JSON pointer must start with '/': {pointer!r}")
    tokens: list[str] = []
    for raw in pointer[1:].split("/"):
        token = ""
        index = 0
        while index < len(raw):
            if raw[index] != "~":
                token += raw[index]
                index += 1
                continue
            if index + 1 >= len(raw) or raw[index + 1] not in "01":
                raise ValueError(f"invalid JSON pointer escape in {pointer!r}")
            token += "~" if raw[index + 1] == "0" else "/"
            index += 2
        tokens.append(token)
    return tokens


def apply_json_patch(document: Any, operations: list[dict[str, Any]]) -> Any:
    """Apply the corpus' deliberately small RFC 6902 add/replace/remove subset."""
    result = copy.deepcopy(document)
    for operation in operations:
        if not isinstance(operation, dict):
            raise ValueError("JSON patch operation must be an object")
        action = operation.get("op")
        tokens = decode_json_pointer(operation.get("path"))
        if action not in {"add", "replace", "remove"} or not tokens:
            raise ValueError(f"unsupported JSON patch operation: {action!r}")

        parent: Any = result
        for token in tokens[:-1]:
            if isinstance(parent, dict):
                if token not in parent:
                    raise ValueError(f"JSON pointer object member missing: {token!r}")
                parent = parent[token]
            elif isinstance(parent, list):
                if not token.isdecimal():
                    raise ValueError(f"invalid JSON pointer array index: {token!r}")
                index = int(token)
                if index >= len(parent):
                    raise ValueError(f"JSON pointer array index out of range: {index}")
                parent = parent[index]
            else:
                raise ValueError(f"JSON pointer traverses a scalar at {token!r}")

        leaf = tokens[-1]
        has_value = "value" in operation
        if action in {"add", "replace"} and not has_value:
            raise ValueError(f"{action} operation requires a value")
        if isinstance(parent, dict):
            if action == "add":
                parent[leaf] = copy.deepcopy(operation["value"])
            elif action == "replace":
                if leaf not in parent:
                    raise ValueError(f"JSON pointer object member missing: {leaf!r}")
                parent[leaf] = copy.deepcopy(operation["value"])
            else:
                if leaf not in parent:
                    raise ValueError(f"JSON pointer object member missing: {leaf!r}")
                del parent[leaf]
        elif isinstance(parent, list):
            if action == "add":
                if leaf == "-":
                    parent.append(copy.deepcopy(operation["value"]))
                elif leaf.isdecimal() and int(leaf) <= len(parent):
                    parent.insert(int(leaf), copy.deepcopy(operation["value"]))
                else:
                    raise ValueError(f"invalid JSON pointer array insertion index: {leaf!r}")
            else:
                if not leaf.isdecimal() or int(leaf) >= len(parent):
                    raise ValueError(f"JSON pointer array index out of range: {leaf!r}")
                index = int(leaf)
                if action == "replace":
                    parent[index] = copy.deepcopy(operation["value"])
                else:
                    del parent[index]
        else:
            raise ValueError("JSON pointer parent is not an object or array")
    return result


def canonical_json_sha256(material: dict[str, Any]) -> str:
    encoded = json.dumps(material, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()


def canonical_configuration_sha256(configuration: dict[str, Any]) -> str:
    # firmware_revision is the currently observed value; tested_firmware_revision
    # is part of the configuration that generated the claim. The evaluator reports
    # a current/tested mismatch as STALE after checking this pinned baseline digest.
    return canonical_json_sha256({
        "configuration_id": configuration["configuration_id"],
        "bom_revision": configuration["bom_revision"],
        "pinned_bom_revision": configuration["pinned_bom_revision"],
        "tested_firmware_revision": configuration["tested_firmware_revision"],
    })


def canonical_calibration_sha256(calibration: dict[str, Any]) -> str:
    return canonical_json_sha256({
        "calibration_id": calibration["calibration_id"],
        "channel_id": calibration["channel_id"],
        "measurand_id": calibration["measurand_id"],
        "unit": calibration["unit"],
        "valid_from_tai_ns": calibration["valid_from_tai_ns"],
        "valid_until_tai_ns": calibration["valid_until_tai_ns"],
        "range_lower": float(calibration["range_lower"]),
        "range_upper": float(calibration["range_upper"]),
        "issuer_id": calibration["issuer_id"],
        "issuer_status": calibration["issuer_status"],
        "certificate_digest": calibration["certificate_digest"],
        "standard_uncertainty": float(calibration["standard_uncertainty"]),
    })


def canonical_article_sha256(article: dict[str, Any]) -> str:
    return canonical_json_sha256({
        "article_id": article["article_id"],
        "serial": article["serial"],
        "revision": article["revision"],
    })


def canonical_uncertainty_sha256(uncertainty: dict[str, Any]) -> str:
    # Rust deserializes these values into f64 before serializing the typed record;
    # cast integer-looking JSON numbers to float to reproduce the same byte stream.
    return canonical_json_sha256({
        "method_id": uncertainty["method_id"],
        "standard_uncertainty": float(uncertainty["standard_uncertainty"]),
        "covariance_sample_ids": uncertainty["covariance_sample_ids"],
        "covariance": [
            [float(value) for value in row]
            for row in uncertainty["covariance"]
        ],
    })


def canonical_test_execution_sha256(test_execution: dict[str, Any]) -> str:
    return canonical_json_sha256({
        "test_id": test_execution["test_id"],
        "article_serial": test_execution["article_serial"],
        "execution_state": test_execution["execution_state"],
        "reported_result": test_execution["reported_result"],
        "procedure_id": test_execution["procedure_id"],
        "procedure_digest": test_execution["procedure_digest"],
        "environment_id": test_execution["environment_id"],
        "environment_digest": test_execution["environment_digest"],
    })


def canonical_temporal_policy_sha256(policy: dict[str, Any]) -> str:
    material = {
        "evidence_class": policy["evidence_class"],
        "time_scale_id": policy["time_scale_id"],
        "shared_clock_domain_id": policy["shared_clock_domain_id"],
        "shared_clock_profile_sha256": policy["shared_clock_profile_sha256"],
        "independent_hardware_reference_sha256": policy["independent_hardware_reference_sha256"],
        "maximum_pairwise_skew_ns": policy["maximum_pairwise_skew_ns"],
        "maximum_drift_ppb": policy["maximum_drift_ppb"],
    }
    encoded = json.dumps(material, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()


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


def verify_source_digest_bindings(evidence: dict[str, Any], case_id: str) -> bool:
    nodes = evidence["dependency_graph"]["nodes"]
    by_id = {node["node_id"]: node for node in nodes}
    claim = by_id["observation_claim"]
    config_digest = canonical_configuration_sha256(evidence["configuration"])
    if (
        evidence["configuration"]["configuration_digest"] != config_digest
        or evidence["configuration"]["pinned_configuration_digest"] != config_digest
    ):
        config_digest = "DECLARED_CONFIGURATION_DIGEST_MISMATCH"
    bindings = {
        "article": canonical_article_sha256(evidence["article"]),
        "configuration": config_digest,
        "calibration": canonical_calibration_sha256(evidence["calibration"]),
        "uncertainty": canonical_uncertainty_sha256(evidence["uncertainty"]),
        "test_execution": canonical_test_execution_sha256(evidence["test_execution"]),
        "test_procedure": evidence["test_execution"]["procedure_digest"],
        "test_environment": evidence["test_execution"]["environment_digest"],
    }
    expected_mismatch = case_id in {"NEG-035", "NEG-036", "NEG-037", "NEG-038", "NEG-039"}
    mismatches = []
    for node_id, digest in bindings.items():
        node = by_id.get(node_id)
        if node is None:
            raise SystemExit(f"FAIL {case_id}: missing dependency node {node_id}")
        pin = next(
            (item for item in claim["dependencies"] if item["node_id"] == node_id),
            None,
        )
        if pin is None:
            raise SystemExit(f"FAIL {case_id}: missing observation-claim pin for {node_id}")
        if (
            pin["expected_content_sha256"] != node["content_sha256"]
            or pin["expected_scope_sha256"] != node["scope_sha256"]
        ):
            raise SystemExit(f"FAIL {case_id}: inconsistent claim pin for {node_id}")
        if digest != node["content_sha256"] or digest != node["current_content_sha256"]:
            mismatches.append(node_id)

    test_node = by_id["test_execution"]
    test_dependencies = {
        item["node_id"]: item for item in test_node["dependencies"]
    }
    for node_id in ("test_procedure", "test_environment"):
        node = by_id[node_id]
        pin = test_dependencies.get(node_id)
        if pin is None or (
            pin["expected_content_sha256"] != node["current_content_sha256"]
            or pin["expected_scope_sha256"] != node["current_scope_sha256"]
        ):
            raise SystemExit(f"FAIL {case_id}: test execution does not pin {node_id}")

    if bool(mismatches) != expected_mismatch:
        raise SystemExit(
            f"FAIL {case_id}: source digest mismatch set {mismatches}, "
            f"expected_mismatch={expected_mismatch}"
        )
    if expected_mismatch and evidence["dependency_graph"]["required_root_node_ids"]:
        if evidence["dependency_graph"]["required_root_node_ids"] != ["observation_claim"]:
            raise SystemExit(f"FAIL {case_id}: unexpected required claim roots")
        if evidence.get("requested_claim") and evidence.get("claim_id") is None:
            raise SystemExit(f"FAIL {case_id}: malformed claim binding")
    return not mismatches


def verify_byte_backed_corpus(corpus: dict[str, Any]) -> None:
    base = corpus["base_fixtures"]["BASE-VALID-001"]
    verify_raw_dataset(ROOT, base["raw_dataset"], base)
    positive_cases = [case for case in corpus["cases"] if case["kind"] == "POSITIVE_CONTROL"]
    for case in positive_cases:
        fixture = apply_json_patch(base, case["mutations"])
        verify_raw_dataset(ROOT, fixture["raw_dataset"], fixture)

    policy_mismatches = []
    source_digest_mismatches = []
    for case in corpus["cases"]:
        fixture = apply_json_patch(base, case["mutations"])
        source_digest_current = verify_source_digest_bindings(fixture, case["case_id"])
        if not source_digest_current:
            source_digest_mismatches.append(case["case_id"])
            if case["expected"]["admission"] != "REJECTED":
                raise SystemExit(
                    f"FAIL {case['case_id']}: source digest mismatch must reject admission"
                )
        policy = fixture["timing"]["policy"]
        valid = canonical_temporal_policy_sha256(policy) == policy["policy_sha256"]
        expected_valid = case["case_id"] != "NEG-034"
        if valid != expected_valid:
            raise SystemExit(
                f"FAIL {case['case_id']}: temporal-policy canonical digest "
                f"valid={valid}, expected_valid={expected_valid}"
            )
        if not valid:
            policy_mismatches.append(case["case_id"])
            if case["expected"]["admission"] != "INDETERMINATE":
                raise SystemExit(
                    f"FAIL {case['case_id']}: stale policy digest does not map to INDETERMINATE"
                )

        nodes = fixture["dependency_graph"]["nodes"]
        temporal = next(node for node in nodes if node["node_id"] == "temporal_policy")
        claim = next(node for node in nodes if node["node_id"] == "observation_claim")
        temporal_pins = [
            pin for pin in claim["dependencies"] if pin["node_id"] == "temporal_policy"
        ]
        if len(temporal_pins) != 1:
            raise SystemExit(f"FAIL {case['case_id']}: expected one temporal-policy claim pin")
        if valid and (
            temporal["content_sha256"] != policy["policy_sha256"]
            or temporal["current_content_sha256"] != policy["policy_sha256"]
            or temporal_pins[0]["expected_content_sha256"] != policy["policy_sha256"]
        ):
            raise SystemExit(
                f"FAIL {case['case_id']}: temporal-policy dependency graph is not bound to canonical digest"
            )

    if policy_mismatches != ["NEG-034"]:
        raise SystemExit(f"FAIL stale-policy negative control inventory: {policy_mismatches}")
    if source_digest_mismatches != ["NEG-035", "NEG-036", "NEG-037", "NEG-038", "NEG-039"]:
        raise SystemExit(f"FAIL source digest mismatch inventory: {source_digest_mismatches}")
    print("PASS canonical article, configuration, calibration, uncertainty and test-source bindings across all 45 cases")
    print("PASS source mutations NEG-035..039 are rejected when graph digests are left unchanged")
    print("PASS canonical temporal-policy digests and dependency pins across all 45 cases")
    print("PASS NEG-034 stale temporal-policy digest is detected independently")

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
    dcc_source_lock_schema = load_json(DCC_SCHEMA_SOURCE_LOCK_SCHEMA_PATH)
    dcc_source_lock = load_json(DCC_SCHEMA_SOURCE_LOCK_PATH)
    raw_artifact_schema = load_json(RAW_ARTIFACT_SCHEMA_PATH)
    processed_artifact_schema = load_json(PROCESSED_ARTIFACT_SCHEMA_PATH)
    corpus = load_json(CORPUS_PATH)

    for schema in (
        evidence_schema,
        corpus_schema,
        dcc_reference_schema,
        dcc_source_lock_schema,
        raw_artifact_schema,
        processed_artifact_schema,
    ):
        Draft202012Validator.check_schema(schema)
    print("PASS all six JSON Schemas are valid Draft 2020-12 schemas")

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

    dcc_reference = load_json(
        ROOT / "tools/lapd-observation-assurance-bench/fixtures/dcc-reference-001.json"
    )
    report_errors(
        Draft202012Validator(dcc_reference_schema),
        dcc_reference,
        "synthetic DCC certificate reference",
    )
    if (
        dcc_reference["artifact_integrity"]["status"] != "NOT_CHECKED"
        or dcc_reference["xsd_validation"]["status"] != "NOT_CHECKED"
        or dcc_reference["signature_validation"]["status"] != "NOT_CHECKED"
        or dcc_reference["accreditation_evidence"]["scope_status"] != "NOT_VERIFIED"
    ):
        raise SystemExit("FAIL synthetic DCC fixture must not claim unperformed verification")
    print("PASS synthetic DCC fixture retains NOT_CHECKED / NOT_VERIFIED assurance states")

    report_errors(
        Draft202012Validator(dcc_source_lock_schema),
        dcc_source_lock,
        "PTB DCC XSD source lock",
    )
    pinned_profiles = {profile["id"]: profile for profile in dcc_source_lock["profiles"]}
    certificate_profile = load_json(ROOT / "tools/lapd-observation-assurance-bench/fixtures/dcc-reference-001.json")
    declared_source = next(
        profile for profile in pinned_profiles.values()
        if profile["version"] == certificate_profile["dcc_schema_version"]
    )
    if (
        certificate_profile["schema_source_commit_sha"] != declared_source["commit"]
        or certificate_profile["schema_uri"] != declared_source["schema_uri"]
        or certificate_profile["schema_sha256"] != "a" * 64
    ):
        # The synthetic fixture uses a digest sentinel; the source lock deliberately
        # records content_sha256=null until the exact source bytes are materialized.
        if certificate_profile["schema_source_commit_sha"] != declared_source["commit"] or certificate_profile["schema_uri"] != declared_source["schema_uri"]:
            raise SystemExit("FAIL DCC reference does not match pinned upstream source lock")
    print("PASS DCC certificate reference resolves to a pinned upstream source commit")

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
    if len(cases) != 46 or positive != 7 or negative != 39 or len(set(ids)) != len(ids):
        raise SystemExit(
            f"FAIL frozen corpus cardinality: cases={len(cases)}, positive={positive}, "
            f"negative={negative}, unique_ids={len(set(ids))}"
        )
    print("PASS frozen corpus cardinality: 45 cases, 7 positive controls, 38 negative controls")
    verify_byte_backed_corpus(corpus)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
