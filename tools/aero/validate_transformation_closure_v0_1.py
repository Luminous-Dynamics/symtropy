#!/usr/bin/env python3
"""Independent Python oracle for AERO declared transformation-run closure."""
from __future__ import annotations

import copy
import hashlib
import json
from pathlib import Path
from typing import Any


CANON = "rust-serde-json-struct-order-v1"
SCHEMA = "AeroTransformationClosureV0_1"

U64_MAX = (1 << 64) - 1
RUN_RECEIPT_FIELDS = (
    "run_id", "transform_id", "owner_namespace", "source_system_ref",
    "transform_artifact_sha256", "build_provenance_sha256",
    "transform_contract_sha256", "configuration_sha256", "input_cut_sha256",
    "output_partition_ref", "empty_input_permitted_by_contract",
    "empty_output_permitted_by_contract", "runtime_ref",
    "execution_identity_ref", "access_policy_ref", "invocation_sha256",
    "execution_status", "started_at_unix_ms", "completed_at_unix_ms",
    "receiver_first_seen_at_unix_ms", "as_known_at_unix_ms",
    "input_manifest_sha256", "output_manifest_sha256",
)


def _unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON object key: {key}")
        result[key] = value
    return result


def strict_json_loads(value: str) -> Any:
    return json.loads(value, object_pairs_hook=_unique_object)



def _unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON object key: {key}")
        result[key] = value
    return result


def _json_bytes(value: Any) -> bytes:
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def _sha(value: Any) -> str:
    return hashlib.sha256(_json_bytes(value)).hexdigest()


def _valid_id(value: Any) -> bool:
    return (
        isinstance(value, str)
        and bool(value.strip())
        and value == value.strip()
        and all(0x21 <= ord(char) <= 0x7E for char in value)
    )


def _valid_sha(value: Any) -> bool:
    return (
        isinstance(value, str)
        and len(value) == 64
        and all(char in "0123456789abcdef" for char in value)
    )


def canonical_input_record(row: dict[str, Any]) -> dict[str, Any]:
    disposition = row["disposition"]
    kind = disposition["kind"]
    if kind == "CONSUMED":
        canonical_disposition = {
            "kind": kind,
            "output_refs": list(disposition["output_refs"]),
        }
    elif kind == "EXCLUDED":
        canonical_disposition = {
            "kind": kind,
            "policy_rule_ref": disposition["policy_rule_ref"],
            "reason_code": disposition["reason_code"],
        }
    elif kind == "SUPERSEDED":
        canonical_disposition = {
            "kind": kind,
            "survivor_input_ref": disposition["survivor_input_ref"],
            "policy_rule_ref": disposition["policy_rule_ref"],
        }
    elif kind == "UNKNOWN":
        canonical_disposition = {
            "kind": kind,
            "reason_code": disposition["reason_code"],
        }
    elif kind == "OUT_OF_SCOPE":
        canonical_disposition = {
            "kind": kind,
            "boundary_ref": disposition["boundary_ref"],
        }
    else:
        raise ValueError(f"unsupported input disposition: {kind}")
    return {
        "input_ref": row["input_ref"],
        "record_sha256": row["record_sha256"],
        "disposition": canonical_disposition,
    }


def canonical_output_record(row: dict[str, Any]) -> dict[str, Any]:
    return {
        "output_ref": row["output_ref"],
        "record_sha256": row["record_sha256"],
        "operation_ref": row["operation_ref"],
        "input_refs": list(row["input_refs"]),
    }


def _exact_keys(value: Any, expected: set[str]) -> bool:
    return isinstance(value, dict) and set(value) == expected


def _strict_shape(case: dict[str, Any]) -> bool:
    top_keys = {"schema", "run", "inputs", "outputs"}
    run_keys = {
        "run_id", "transform_id", "owner_namespace", "source_system_ref",
        "transform_artifact_sha256", "build_provenance_sha256",
        "transform_contract_sha256", "configuration_sha256", "input_cut_sha256",
        "output_partition_ref", "empty_input_permitted_by_contract",
        "empty_output_permitted_by_contract", "runtime_ref",
        "execution_identity_ref", "access_policy_ref", "invocation_sha256",
        "execution_status", "started_at_unix_ms", "completed_at_unix_ms",
        "receiver_first_seen_at_unix_ms", "as_known_at_unix_ms",
        "input_manifest_sha256", "output_manifest_sha256", "receipt_sha256",
    }
    if not _exact_keys(case, top_keys) or not _exact_keys(case.get("run"), run_keys):
        return False
    run = case["run"]
    if not isinstance(case["schema"], str):
        return False
    string_run_fields = run_keys - {
        "empty_input_permitted_by_contract", "empty_output_permitted_by_contract",
        "started_at_unix_ms", "completed_at_unix_ms",
        "receiver_first_seen_at_unix_ms", "as_known_at_unix_ms",
    }
    if any(not isinstance(run[field], str) for field in string_run_fields):
        return False
    if any(
        isinstance(run[field], bool)
        or not isinstance(run[field], int)
        or run[field] < 0
        or run[field] > (2**64 - 1)
        for field in (
            "started_at_unix_ms", "completed_at_unix_ms",
            "receiver_first_seen_at_unix_ms", "as_known_at_unix_ms",
        )
    ):
        return False
    if any(
        not isinstance(run[field], bool)
        for field in ("empty_input_permitted_by_contract", "empty_output_permitted_by_contract")
    ):
        return False
    if run["execution_status"] not in {"SUCCEEDED", "FAILED", "UNKNOWN"}:
        return False
    if not isinstance(case.get("inputs"), list) or not isinstance(case.get("outputs"), list):
        return False

    input_keys = {"input_ref", "record_sha256", "disposition"}
    output_keys = {"output_ref", "record_sha256", "operation_ref", "input_refs"}
    disposition_keys = {
        "CONSUMED": {"kind", "output_refs"},
        "EXCLUDED": {"kind", "policy_rule_ref", "reason_code"},
        "SUPERSEDED": {"kind", "survivor_input_ref", "policy_rule_ref"},
        "UNKNOWN": {"kind", "reason_code"},
        "OUT_OF_SCOPE": {"kind", "boundary_ref"},
    }
    for row in case["inputs"]:
        if not _exact_keys(row, input_keys):
            return False
        if not isinstance(row["input_ref"], str) or not isinstance(row["record_sha256"], str):
            return False
        disposition = row.get("disposition")
        if not isinstance(disposition, dict):
            return False
        kind = disposition.get("kind")
        if not isinstance(kind, str) or kind not in disposition_keys:
            return False
        if not _exact_keys(disposition, disposition_keys[kind]):
            return False
        if kind == "CONSUMED":
            if not isinstance(disposition["output_refs"], list) or not all(
                isinstance(item, str) for item in disposition["output_refs"]
            ):
                return False
        elif kind == "EXCLUDED":
            if not isinstance(disposition["policy_rule_ref"], str) or not isinstance(
                disposition["reason_code"], str
            ):
                return False
        elif kind == "SUPERSEDED":
            if not isinstance(disposition["survivor_input_ref"], str) or not isinstance(
                disposition["policy_rule_ref"], str
            ):
                return False
        elif kind == "OUT_OF_SCOPE":
            if not isinstance(disposition["boundary_ref"], str):
                return False
        elif kind == "UNKNOWN":
            if not isinstance(disposition["reason_code"], str):
                return False

    for row in case["outputs"]:
        if not _exact_keys(row, output_keys):
            return False
        if not all(
            isinstance(row[field], str)
            for field in ("output_ref", "record_sha256", "operation_ref")
        ):
            return False
        if not isinstance(row["input_refs"], list) or not all(
            isinstance(item, str) for item in row["input_refs"]
        ):
            return False
    return True

def input_manifest_body(case: dict[str, Any]) -> dict[str, Any]:
    run = case["run"]
    rows = sorted(case["inputs"], key=lambda row: row["input_ref"])
    return {
        "schema": "AeroTransformationInputManifestV0_1",
        "canonicalization_profile": CANON,
        "run_id": run["run_id"],
        "input_cut_sha256": run["input_cut_sha256"],
        "inputs": [canonical_input_record(row) for row in rows],
    }


def output_manifest_body(case: dict[str, Any]) -> dict[str, Any]:
    run = case["run"]
    rows = sorted(case["outputs"], key=lambda row: row["output_ref"])
    return {
        "schema": "AeroTransformationOutputManifestV0_1",
        "canonicalization_profile": CANON,
        "run_id": run["run_id"],
        "output_partition_ref": run["output_partition_ref"],
        "outputs": [canonical_output_record(row) for row in rows],
    }


def run_receipt_body(run: dict[str, Any]) -> dict[str, Any]:
    # Explicit order mirrors the Rust receipt-body struct; the receipt digest
    # is deliberately excluded to avoid self-reference.
    return {
        "schema": "AeroTransformationRunReceiptV0_1",
        "canonicalization_profile": CANON,
        "run_id": run["run_id"],
        "transform_id": run["transform_id"],
        "owner_namespace": run["owner_namespace"],
        "source_system_ref": run["source_system_ref"],
        "transform_artifact_sha256": run["transform_artifact_sha256"],
        "build_provenance_sha256": run["build_provenance_sha256"],
        "transform_contract_sha256": run["transform_contract_sha256"],
        "configuration_sha256": run["configuration_sha256"],
        "input_cut_sha256": run["input_cut_sha256"],
        "output_partition_ref": run["output_partition_ref"],
        "empty_input_permitted_by_contract": run["empty_input_permitted_by_contract"],
        "empty_output_permitted_by_contract": run["empty_output_permitted_by_contract"],
        "runtime_ref": run["runtime_ref"],
        "execution_identity_ref": run["execution_identity_ref"],
        "access_policy_ref": run["access_policy_ref"],
        "invocation_sha256": run["invocation_sha256"],
        "execution_status": run["execution_status"],
        "started_at_unix_ms": run["started_at_unix_ms"],
        "completed_at_unix_ms": run["completed_at_unix_ms"],
        "receiver_first_seen_at_unix_ms": run["receiver_first_seen_at_unix_ms"],
        "as_known_at_unix_ms": run["as_known_at_unix_ms"],
        "input_manifest_sha256": run["input_manifest_sha256"],
        "output_manifest_sha256": run["output_manifest_sha256"],
    }


def refresh_commitments(case: dict[str, Any]) -> None:
    case["run"]["input_manifest_sha256"] = _sha(input_manifest_body(case))
    case["run"]["output_manifest_sha256"] = _sha(output_manifest_body(case))
    case["run"]["receipt_sha256"] = _sha(run_receipt_body(case["run"]))


def evaluate(case: dict[str, Any]) -> tuple[str, list[str]]:
    if not _strict_shape(case):
        return "REJECTED", ["MANIFEST_FIELD_SET_MISMATCH"]

    rejected = False
    unverified = False
    incomplete = False
    reasons: set[str] = set()
    run = case.get("run", {})

    if case.get("schema") != SCHEMA:
        rejected = True
        reasons.add("SCHEMA_MISMATCH")

    for key in (
        "run_id",
        "transform_id",
        "owner_namespace",
        "source_system_ref",
        "output_partition_ref",
        "runtime_ref",
        "execution_identity_ref",
        "access_policy_ref",
    ):
        if not _valid_id(run.get(key)):
            rejected = True
            reasons.add("INVALID_RUN_IDENTIFIER")

    for key in (
        "transform_artifact_sha256",
        "build_provenance_sha256",
        "transform_contract_sha256",
        "configuration_sha256",
        "input_cut_sha256",
        "invocation_sha256",
        "input_manifest_sha256",
        "output_manifest_sha256",
        "receipt_sha256",
    ):
        if not _valid_sha(run.get(key)):
            rejected = True
            reasons.add("INVALID_RUN_DIGEST")

    if not case.get("inputs") and not run.get("empty_input_permitted_by_contract", False):
        incomplete = True
        reasons.add("EMPTY_INPUT_MANIFEST_NOT_PERMITTED")
    if not case.get("outputs") and not run.get("empty_output_permitted_by_contract", False):
        incomplete = True
        reasons.add("EMPTY_OUTPUT_MANIFEST_NOT_PERMITTED")

    if run.get("started_at_unix_ms", 0) > run.get("completed_at_unix_ms", 0):
        rejected = True
        reasons.add("EXECUTION_TIME_ORDER_INVALID")
    if run.get("receiver_first_seen_at_unix_ms", 0) < run.get("completed_at_unix_ms", 0):
        rejected = True
        reasons.add("RECEIPT_FIRST_SEEN_PRECEDES_COMPLETION")
    if (
        run.get("receiver_first_seen_at_unix_ms", 0) > run.get("as_known_at_unix_ms", 0)
        or run.get("completed_at_unix_ms", 0) > run.get("as_known_at_unix_ms", 0)
    ):
        unverified = True
        reasons.add("RUN_NOT_KNOWN_AT_CUTOFF")

    status = run.get("execution_status")
    if status == "FAILED":
        rejected = True
        reasons.add("TRANSFORMATION_EXECUTION_FAILED")
    elif status == "UNKNOWN":
        unverified = True
        reasons.add("TRANSFORMATION_EXECUTION_UNKNOWN")
    elif status != "SUCCEEDED":
        rejected = True
        reasons.add("INVALID_EXECUTION_STATUS")

    try:
        input_digest = _sha(input_manifest_body(case))
        if input_digest != run.get("input_manifest_sha256"):
            rejected = True
            reasons.add("INPUT_MANIFEST_COMMITMENT_MISMATCH")
    except (KeyError, TypeError):
        rejected = True
        reasons.add("INPUT_MANIFEST_SERIALIZATION_FAILED")

    try:
        output_digest = _sha(output_manifest_body(case))
        if output_digest != run.get("output_manifest_sha256"):
            rejected = True
            reasons.add("OUTPUT_MANIFEST_COMMITMENT_MISMATCH")
    except (KeyError, TypeError):
        rejected = True
        reasons.add("OUTPUT_MANIFEST_SERIALIZATION_FAILED")

    try:
        if _sha(run_receipt_body(run)) != run.get("receipt_sha256"):
            rejected = True
            reasons.add("RUN_RECEIPT_COMMITMENT_MISMATCH")
    except KeyError:
        rejected = True
        reasons.add("RUN_RECEIPT_COMMITMENT_MISMATCH")

    input_index: dict[str, dict[str, Any]] = {}
    for record in case.get("inputs", []):
        input_ref = record.get("input_ref")
        if not _valid_id(input_ref) or not _valid_sha(record.get("record_sha256")):
            rejected = True
            reasons.add("INVALID_INPUT_RECORD")
        if input_ref in input_index:
            rejected = True
            reasons.add("DUPLICATE_INPUT_IDENTITY")
        input_index[input_ref] = record

    output_index: dict[str, dict[str, Any]] = {}
    for record in case.get("outputs", []):
        output_ref = record.get("output_ref")
        if (
            not _valid_id(output_ref)
            or not _valid_id(record.get("operation_ref"))
            or not _valid_sha(record.get("record_sha256"))
        ):
            rejected = True
            reasons.add("INVALID_OUTPUT_RECORD")
        if output_ref in output_index:
            rejected = True
            reasons.add("DUPLICATE_OUTPUT_IDENTITY")
        output_index[output_ref] = record

    for record in case.get("inputs", []):
        input_ref = record.get("input_ref")
        disposition = record.get("disposition", {})
        kind = disposition.get("kind")
        if kind == "CONSUMED":
            refs = disposition.get("output_refs", [])
            if not refs:
                incomplete = True
                reasons.add("CONSUMED_INPUT_HAS_NO_OUTPUT_LINEAGE")
            seen: set[str] = set()
            for output_ref in refs:
                if output_ref in seen:
                    rejected = True
                    reasons.add("DUPLICATE_INPUT_OUTPUT_EDGE")
                seen.add(output_ref)
                output = output_index.get(output_ref)
                if output is None:
                    rejected = True
                    reasons.add("INPUT_REFERENCES_UNKNOWN_OUTPUT")
                elif input_ref not in output.get("input_refs", []):
                    rejected = True
                    reasons.add("INPUT_OUTPUT_LINEAGE_NOT_RECIPROCAL")
        elif kind == "EXCLUDED":
            if not _valid_id(disposition.get("policy_rule_ref")) or not _valid_id(
                disposition.get("reason_code")
            ):
                rejected = True
                reasons.add("INVALID_EXCLUSION_DISPOSITION")
        elif kind == "SUPERSEDED":
            survivor = disposition.get("survivor_input_ref")
            if (
                not _valid_id(disposition.get("policy_rule_ref"))
                or survivor == input_ref
            ):
                rejected = True
                reasons.add("INVALID_SUPERSESSION_DISPOSITION")
            target = input_index.get(survivor)
            if target is None:
                rejected = True
                reasons.add("SUPERSESSION_SURVIVOR_MISSING")
            elif target.get("disposition", {}).get("kind") != "CONSUMED":
                incomplete = True
                reasons.add("SUPERSESSION_SURVIVOR_NOT_CONSUMED")
        elif kind == "OUT_OF_SCOPE":
            if not _valid_id(disposition.get("boundary_ref")):
                rejected = True
                reasons.add("INVALID_OUT_OF_SCOPE_BOUNDARY")
        elif kind == "UNKNOWN":
            incomplete = True
            reasons.add("INPUT_DISPOSITION_UNKNOWN")
            if not _valid_id(disposition.get("reason_code")):
                reasons.add("UNKNOWN_INPUT_REASON_MISSING")
        else:
            rejected = True
            reasons.add("INVALID_INPUT_DISPOSITION")

    for output in case.get("outputs", []):
        output_ref = output.get("output_ref")
        refs = output.get("input_refs", [])
        if not refs:
            incomplete = True
            reasons.add("OUTPUT_HAS_NO_INPUT_LINEAGE")
        seen: set[str] = set()
        for input_ref in refs:
            if input_ref in seen:
                rejected = True
                reasons.add("DUPLICATE_OUTPUT_INPUT_EDGE")
            seen.add(input_ref)
            source = input_index.get(input_ref)
            if source is None:
                incomplete = True
                reasons.add("OUTPUT_REFERENCES_UNAVAILABLE_INPUT")
            else:
                disposition = source.get("disposition", {})
                if disposition.get("kind") == "CONSUMED":
                    if output_ref not in disposition.get("output_refs", []):
                        rejected = True
                        reasons.add("OUTPUT_INPUT_LINEAGE_NOT_RECIPROCAL")
                else:
                    rejected = True
                    reasons.add("OUTPUT_REFERENCES_NON_CONSUMED_INPUT")

    if rejected:
        return "REJECTED", sorted(reasons)
    if unverified:
        return "UNVERIFIED", sorted(reasons)
    if incomplete:
        return "INCOMPLETE", sorted(reasons)
    return "CLOSED_FOR_DECLARED_RUN_MANIFESTS", sorted(reasons)


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    fixture_path = (
        root
        / "docs"
        / "research"
        / "aviation"
        / "examples"
        / "aero_transformation_closure_v0_1.json"
    )
    fixture = json.loads(
        fixture_path.read_text(encoding="utf-8"), object_pairs_hook=_unique_object
    )
    disposition, reasons = evaluate(fixture)
    expected = "CLOSED_FOR_DECLARED_RUN_MANIFESTS"
    if disposition != expected:
        raise SystemExit(f"FAIL: expected {expected}, got {disposition}: {reasons}")

    # Known-answer vectors independently checked by both Python and Rust tests.
    assert fixture["run"]["input_manifest_sha256"] == _sha(input_manifest_body(fixture))
    assert fixture["run"]["output_manifest_sha256"] == _sha(output_manifest_body(fixture))
    assert fixture["run"]["receipt_sha256"] == _sha(run_receipt_body(fixture["run"]))

    # Cross-language known-answer vectors are fixed, not computed from the fixture.
    assert fixture["run"]["input_manifest_sha256"] == (
        "2c64e592d4e06e527bfd0a73ccdbd898a9214ddf12bb947876ecb191b69488bd"
    )
    assert fixture["run"]["output_manifest_sha256"] == (
        "76c2a5355013315d610cec4e3d033e00dc87e02421f3a422fc9c4ada3fd34c17"
    )
    assert fixture["run"]["receipt_sha256"] == (
        "7ca86d6ae027c10fe9ef34c9ffffece2a6c71d452bbbd5fc5d72cd55d20d46d8"
    )

    run_body_fields = (
        "run_id", "transform_id", "owner_namespace", "source_system_ref",
        "transform_artifact_sha256", "build_provenance_sha256",
        "transform_contract_sha256", "configuration_sha256", "input_cut_sha256",
        "output_partition_ref", "empty_input_permitted_by_contract",
        "empty_output_permitted_by_contract", "runtime_ref",
        "execution_identity_ref", "access_policy_ref", "invocation_sha256",
        "execution_status", "started_at_unix_ms", "completed_at_unix_ms",
        "receiver_first_seen_at_unix_ms", "as_known_at_unix_ms",
        "input_manifest_sha256", "output_manifest_sha256",
    )

    def mutate_run_value(value: Any) -> Any:
        if isinstance(value, bool):
            return not value
        if isinstance(value, int):
            return value + 1
        if isinstance(value, str) and len(value) == 64 and _valid_sha(value):
            return ("0" if value[0] != "0" else "1") + value[1:]
        if value == "SUCCEEDED":
            return "FAILED"
        return f"{value}-tampered"

    for field in run_body_fields:
        stale_run = copy.deepcopy(fixture)
        stale_run["run"][field] = mutate_run_value(stale_run["run"][field])
        observed, reasons = evaluate(stale_run)
        if observed != "REJECTED" or "RUN_RECEIPT_COMMITMENT_MISMATCH" not in reasons:
            raise SystemExit(
                f"FAIL: stale run receipt field {field} was not rejected: "
                f"{observed} {reasons}"
            )
    stale_run_digest = copy.deepcopy(fixture)
    stale_run_digest["run"]["receipt_sha256"] = "0" * 64
    assert evaluate(stale_run_digest)[0] == "REJECTED"

    try:
        json.loads('{"schema":"first","schema":"second"}', object_pairs_hook=_unique_object)
    except ValueError as error:
        if "duplicate JSON object key" not in str(error):
            raise
    else:
        raise SystemExit("FAIL: duplicate JSON object keys were accepted")

    unknown_top = copy.deepcopy(fixture)
    unknown_top["run"]["unbound_extension"] = "not-committed"
    assert evaluate(unknown_top)[0] == "REJECTED"
    unknown_row = copy.deepcopy(fixture)
    unknown_row["inputs"][0]["unbound_extension"] = "not-committed"
    assert evaluate(unknown_row)[0] == "REJECTED"
    unknown_disposition = copy.deepcopy(fixture)
    unknown_disposition["inputs"][0]["disposition"]["unbound_extension"] = "not-committed"
    assert evaluate(unknown_disposition)[0] == "REJECTED"

    oversized_time = copy.deepcopy(fixture)
    oversized_time["run"]["completed_at_unix_ms"] = 2**64
    assert evaluate(oversized_time)[0] == "REJECTED"

    pre_completion = copy.deepcopy(fixture)
    pre_completion["run"]["receiver_first_seen_at_unix_ms"] = 199
    refresh_commitments(pre_completion)
    assert evaluate(pre_completion)[0] == "REJECTED"

    late = copy.deepcopy(fixture)
    late["run"]["receiver_first_seen_at_unix_ms"] = 300
    refresh_commitments(late)
    assert evaluate(late)[0] == "UNVERIFIED"

    invalid_boundary = copy.deepcopy(fixture)
    invalid_boundary["inputs"][-1]["disposition"]["boundary_ref"] = ""
    refresh_commitments(invalid_boundary)
    assert evaluate(invalid_boundary)[0] == "REJECTED"

    unknown = copy.deepcopy(fixture)
    unknown["inputs"][0]["disposition"] = {
        "kind": "UNKNOWN",
        "reason_code": "lineage-not-observable",
    }
    unknown["outputs"][0]["input_refs"].remove("in-a")
    refresh_commitments(unknown)
    assert evaluate(unknown)[0] == "INCOMPLETE"

    broken = copy.deepcopy(fixture)
    broken["outputs"][0]["input_refs"].remove("in-a")
    refresh_commitments(broken)
    assert evaluate(broken)[0] == "REJECTED"

    stale = copy.deepcopy(fixture)
    stale["run"]["configuration_sha256"] = "0" * 64
    assert evaluate(stale)[0] == "REJECTED"

    def mutate_run_field(value: Any) -> Any:
        if isinstance(value, bool):
            return not value
        if isinstance(value, int):
            return value + 1 if value < U64_MAX else value - 1
        if value in {"SUCCEEDED", "FAILED", "UNKNOWN"}:
            return "FAILED" if value != "FAILED" else "UNKNOWN"
        if _valid_sha(value):
            return ("0" if value[0] != "0" else "1") + value[1:]
        return f"{value}-tampered"

    # Every run-receipt body field is stale-digest tested independently.
    for field in RUN_RECEIPT_FIELDS:
        changed = copy.deepcopy(fixture)
        changed["run"][field] = mutate_run_field(changed["run"][field])
        assert evaluate(changed)[0] == "REJECTED", field

    # Duplicate JSON object keys must be rejected before conversion to dict.
    try:
        strict_json_loads('{"run_id":"first","run_id":"second"}')
    except ValueError as error:
        assert "duplicate JSON object key" in str(error)
    else:
        raise SystemExit("FAIL: duplicate JSON object keys were silently accepted")

    # Rust's u64 parser rejects values above u64::MAX; the Python oracle must too.
    overflow = copy.deepcopy(fixture)
    overflow["run"]["as_known_at_unix_ms"] = U64_MAX + 1
    assert evaluate(overflow)[0] == "REJECTED"

    duplicate_input = copy.deepcopy(fixture)
    duplicate_input["inputs"].append(copy.deepcopy(duplicate_input["inputs"][0]))
    refresh_commitments(duplicate_input)
    assert evaluate(duplicate_input)[0] == "REJECTED"

    duplicate_output = copy.deepcopy(fixture)
    duplicate_output["outputs"].append(copy.deepcopy(duplicate_output["outputs"][0]))
    refresh_commitments(duplicate_output)
    assert evaluate(duplicate_output)[0] == "REJECTED"

    permuted = copy.deepcopy(fixture)
    permuted["inputs"].reverse()
    permuted["outputs"].reverse()
    assert evaluate(permuted) == evaluate(fixture)
    assert input_manifest_body(permuted) == input_manifest_body(fixture)
    assert output_manifest_body(permuted) == output_manifest_body(fixture)
    assert permuted["run"]["input_manifest_sha256"] == fixture["run"]["input_manifest_sha256"]
    assert permuted["run"]["output_manifest_sha256"] == fixture["run"]["output_manifest_sha256"]

    empty = copy.deepcopy(fixture)
    empty["inputs"] = []
    empty["outputs"] = []
    refresh_commitments(empty)
    assert evaluate(empty)[0] == "INCOMPLETE"
    empty["run"]["empty_input_permitted_by_contract"] = True
    empty["run"]["empty_output_permitted_by_contract"] = True
    refresh_commitments(empty)
    assert evaluate(empty)[0] == "CLOSED_FOR_DECLARED_RUN_MANIFESTS"

    print("PASS: transformation manifest known-answer digests, row-level closure and record-order invariance")
    print(f"PASS: all {len(RUN_RECEIPT_FIELDS)} run-receipt body fields tested with stale digests")
    print("PASS: duplicate JSON object keys and u64 overflow rejected")
    print("PASS: late/pre-completion receipt, duplicate IDs, unknown lineage, out-of-scope, non-reciprocal edge, strict-field and stale-body controls")
    print("LIMIT: consistency within declared manifests only; no source completeness, authenticity, authority or physical truth")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
