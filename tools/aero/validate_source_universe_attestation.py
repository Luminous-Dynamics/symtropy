#!/usr/bin/env python3
"""Independent CI oracle for AERO source-scoped dependency inventory closure v0.1.

This oracle checks deterministic commitments and adversarial receipt semantics.
It does not prove that a declared query captures every real-world dependency.
"""
from __future__ import annotations

import copy
import hashlib
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[2]
AVIATION = ROOT / "docs" / "research" / "aviation"
SCHEMA = AVIATION / "schemas" / "aero_source_universe_attestation_v0_1.schema.json"
FIXTURE = AVIATION / "examples" / "aero_source_universe_attestation_v0_1.json"
CANON = "rust-serde-json-struct-order-v1"


def sha_bytes(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def sha_json(value: Any) -> str:
    return sha_bytes(json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


OWNER_RECEIPT_FIELDS = (
    "status", "owner_namespace", "source_system_ref", "scope_id", "claim_id",
    "subject_ref", "configuration_ref", "query_commitment_sha256",
    "projection_profile_sha256", "exclusion_policy_sha256", "snapshot_ref",
    "page_manifest_sha256", "inventory_manifest_sha256", "inventory_root_sha256",
    "exclusion_manifest_sha256", "inventory_count", "exclusion_count",
    "sequence_start_exclusive", "sequence_end_inclusive",
    "receiver_first_seen_at_unix_ms", "authority_effective_from_unix_ms",
    "authority_effective_until_unix_ms",
)
RECONCILIATION_FIELDS = (
    "status", "observer_namespace", "source_system_ref", "snapshot_ref",
    "query_commitment_sha256", "projection_profile_sha256", "exclusion_policy_sha256",
    "page_manifest_sha256", "inventory_manifest_sha256", "exclusion_manifest_sha256",
    "matched_count", "owner_only_count", "observer_only_count",
    "receiver_first_seen_at_unix_ms",
)


def owner_receipt_body(receipt: dict[str, Any]) -> dict[str, Any]:
    # Field order intentionally mirrors the Rust serde struct, not the input JSON key order.
    return {
        "schema": "AeroSourceUniverseOwnerReceiptV0_1",
        "canonicalization_profile": CANON,
        **{field: receipt[field] for field in OWNER_RECEIPT_FIELDS},
    }


def reconciliation_body(receipt: dict[str, Any]) -> dict[str, Any]:
    return {
        "schema": "AeroSourceUniverseReconciliationV0_1",
        "canonicalization_profile": CANON,
        **{field: receipt[field] for field in RECONCILIATION_FIELDS},
    }


def owner_receipt_sha256(receipt: dict[str, Any]) -> str:
    return sha_json(owner_receipt_body(receipt))


def reconciliation_sha256(receipt: dict[str, Any]) -> str:
    return sha_json(reconciliation_body(receipt))


def page_body(page: dict[str, Any]) -> dict[str, Any]:
    return {
        "page_index": page["page_index"],
        "cursor_in_sha256": page["cursor_in_sha256"],
        "cursor_out_sha256": page["cursor_out_sha256"],
        "sequence_start_exclusive": page["sequence_start_exclusive"],
        "sequence_end_inclusive": page["sequence_end_inclusive"],
        "record_refs": page["record_refs"],
    }


def page_sha256(page: dict[str, Any]) -> str:
    return sha_json(page_body(page))


def page_manifest(source: dict[str, Any]) -> str:
    return sha_json({
        "schema": "AeroSourceUniversePageManifestV0_1",
        "canonicalization_profile": CANON,
        "snapshot_ref": source["snapshot"]["snapshot_ref"],
        "pages": sorted(source["snapshot"]["pages"], key=lambda x: x["page_index"]),
    })


def inventory_manifest(source: dict[str, Any]) -> str:
    return sha_json({
        "schema": "AeroSourceUniverseInventoryManifestV0_1",
        "canonicalization_profile": CANON,
        "scope": source["scope"],
        "snapshot_ref": source["snapshot"]["snapshot_ref"],
        "records": sorted(source["snapshot"]["records"], key=lambda x: x["record_ref"]),
    })


def exclusion_manifest(source: dict[str, Any]) -> str:
    return sha_json({
        "schema": "AeroSourceUniverseExclusionManifestV0_1",
        "canonicalization_profile": CANON,
        "scope": source["scope"],
        "snapshot_ref": source["snapshot"]["snapshot_ref"],
        "exclusions": sorted(source["snapshot"]["exclusions"], key=lambda x: x["record_ref"]),
    })


def inventory_root(records: list[dict[str, Any]]) -> str:
    if not records:
        return sha_bytes(b"AERO_SOURCE_UNIVERSE_EMPTY_V0_1")
    level = [
        hashlib.sha256(json.dumps(
            {"domain": "AERO_SOURCE_UNIVERSE_LEAF_V0_1", "entry": record},
            ensure_ascii=False, separators=(",", ":"),
        ).encode("utf-8")).digest()
        for record in sorted(records, key=lambda x: x["record_ref"])
    ]
    while len(level) > 1:
        next_level = []
        for index in range(0, len(level), 2):
            left = level[index]
            right = level[index + 1] if index + 1 < len(level) else left
            next_level.append(hashlib.sha256(
                b"AERO_SOURCE_UNIVERSE_NODE_V0_1" + left + right
            ).digest())
        level = next_level
    return level[0].hex()


def evaluate(source: dict[str, Any]) -> tuple[list[str], str]:
    errors: list[str] = []
    reasons: set[str] = set()
    scope = source["scope"]
    snapshot = source["snapshot"]
    receipt = source["owner_receipt"]
    cutoff = scope["as_known_at_unix_ms"]
    rejected = out_of_scope = unverified = incomplete = False

    if source["schema"] != "AeroSourceUniverseAttestationV0_1":
        rejected = True
        errors.append("schema mismatch")

    expected_receipt_pairs = {
        "owner_namespace": scope["owner_namespace"],
        "source_system_ref": scope["source_system_ref"],
        "scope_id": scope["scope_id"],
        "claim_id": scope["claim_id"],
        "subject_ref": scope["subject_ref"],
        "configuration_ref": scope["configuration_ref"],
        "query_commitment_sha256": scope["query_commitment_sha256"],
        "projection_profile_sha256": scope["projection_profile_sha256"],
        "exclusion_policy_sha256": scope["exclusion_policy_sha256"],
        "snapshot_ref": snapshot["snapshot_ref"],
    }
    if any(receipt[key] != expected for key, expected in expected_receipt_pairs.items()):
        rejected = True
        errors.append("owner receipt scope mismatch")
    if owner_receipt_sha256(receipt) != receipt["receipt_sha256"]:
        rejected = True
        errors.append("owner receipt commitment mismatch")

    if receipt["status"] == "FAILED":
        rejected = True
        errors.append("owner receipt failed")
    elif receipt["status"] == "UNVERIFIED":
        unverified = True
        errors.append("owner receipt unverified")

    if snapshot["consistency"] != scope["required_consistency"]:
        out_of_scope = True
        errors.append("snapshot consistency mode mismatch")
    if snapshot["consistency"] == "UNVERIFIED":
        unverified = True
        errors.append("snapshot consistency unverified")

    if snapshot["created_at_unix_ms"] > cutoff or receipt["receiver_first_seen_at_unix_ms"] > cutoff:
        unverified = True
        errors.append("owner receipt not known at historical cutoff")
    if not (receipt["authority_effective_from_unix_ms"] <= cutoff < receipt["authority_effective_until_unix_ms"]):
        unverified = True
        errors.append("owner authority not effective at cutoff")

    if (snapshot["cursor"] != "EXHAUSTED" or snapshot["page_count"] == 0
            or snapshot["page_count"] != snapshot["expected_page_count"]
            or len(snapshot["pages"]) != snapshot["page_count"]):
        incomplete = True
        errors.append("enumeration not closed")

    expected_cursor = None
    expected_sequence = snapshot["sequence_start_exclusive"]
    paged_refs: set[str] = set()
    for index, page in enumerate(snapshot["pages"]):
        if (page["page_index"] != index or page["cursor_in_sha256"] != expected_cursor
                or (index + 1 == len(snapshot["pages"]) and page["cursor_out_sha256"] is not None)
                or (index + 1 < len(snapshot["pages"]) and page["cursor_out_sha256"] is None)):
            incomplete = True
            errors.append("page cursor chain not closed")
        if (page["sequence_start_exclusive"] != expected_sequence
                or page["sequence_end_inclusive"] <= page["sequence_start_exclusive"]):
            incomplete = True
            errors.append("page sequence partition not closed")
        for cursor_digest in (page["cursor_in_sha256"], page["cursor_out_sha256"]):
            if cursor_digest is not None and (len(cursor_digest) != 64 or any(c not in "0123456789abcdef" for c in cursor_digest)):
                rejected = True
                errors.append("invalid page cursor digest")
        if page_sha256(page) != page["page_sha256"]:
            rejected = True
            errors.append("page commitment mismatch")
        for ref in page["record_refs"]:
            if ref in paged_refs:
                rejected = True
                errors.append(f"record assigned to multiple pages: {ref}")
            paged_refs.add(ref)
        for record in snapshot["records"]:
            if record["record_ref"] in page["record_refs"]:
                if not (page["sequence_start_exclusive"] < record["source_sequence"] <= page["sequence_end_inclusive"]):
                    out_of_scope = True
                    errors.append(f"record outside page sequence: {record['record_ref']}")
        expected_cursor = page["cursor_out_sha256"]
        expected_sequence = page["sequence_end_inclusive"]

    if (paged_refs != {record["record_ref"] for record in snapshot["records"]}
            or expected_sequence != snapshot["sequence_end_inclusive"]):
        incomplete = True
        errors.append("page record partition not closed")
    if (not snapshot["sequence_range_contiguous"]
            or snapshot["sequence_start_exclusive"] != scope["sequence_start_exclusive"]
            or snapshot["sequence_end_inclusive"] != scope["sequence_end_inclusive"]):
        incomplete = True
        errors.append("sequence range not closed")
    if (receipt["sequence_start_exclusive"] != snapshot["sequence_start_exclusive"]
            or receipt["sequence_end_inclusive"] != snapshot["sequence_end_inclusive"]):
        rejected = True
        errors.append("receipt sequence range mismatch")

    record_refs: set[str] = set()
    for record in snapshot["records"]:
        ref = record["record_ref"]
        if ref in record_refs:
            rejected = True
            errors.append(f"duplicate record: {ref}")
        record_refs.add(ref)
        for key in ("owner_namespace", "source_system_ref", "claim_id", "subject_ref", "configuration_ref"):
            if record[key] != scope[key]:
                out_of_scope = True
                errors.append(f"record scope mismatch: {ref}/{key}")
        if (record["source_sequence"] <= scope["sequence_start_exclusive"]
                or record["source_sequence"] > scope["sequence_end_inclusive"]
                or record["effective_from_unix_ms"] >= record["effective_until_unix_ms"]):
            out_of_scope = True
            errors.append(f"record outside declared range: {ref}")

    excluded_refs: set[str] = set()
    for item in snapshot["exclusions"]:
        ref = item["record_ref"]
        if ref in excluded_refs or ref in record_refs:
            rejected = True
            errors.append(f"duplicate or overlapping exclusion: {ref}")
        excluded_refs.add(ref)
        if not (scope["sequence_start_exclusive"] < item["source_sequence"] <= scope["sequence_end_inclusive"]):
            out_of_scope = True
            errors.append(f"exclusion outside declared range: {ref}")

    if (receipt["inventory_count"] != len(snapshot["records"])
            or receipt["exclusion_count"] != len(snapshot["exclusions"])):
        rejected = True
        errors.append("owner receipt counts mismatch")

    expected_pages = page_manifest(source)
    expected_inventory = inventory_manifest(source)
    expected_root = inventory_root(snapshot["records"])
    expected_exclusions = exclusion_manifest(source)
    if (receipt["page_manifest_sha256"] != expected_pages
            or receipt["inventory_manifest_sha256"] != expected_inventory
            or receipt["inventory_root_sha256"] != expected_root
            or receipt["exclusion_manifest_sha256"] != expected_exclusions):
        rejected = True
        errors.append("owner inventory commitments mismatch")

    reconciliation = source["reconciliation"]
    if reconciliation is not None:
        if reconciliation_sha256(reconciliation) != reconciliation["receipt_sha256"]:
            rejected = True
            errors.append("independent reconciliation commitment mismatch")
        if reconciliation["status"] == "FAILED":
            rejected = True
            errors.append("independent reconciliation failed")
        elif reconciliation["status"] == "UNVERIFIED":
            unverified = True
            errors.append("independent reconciliation unverified")
        if (reconciliation["observer_namespace"] == scope["owner_namespace"]
                or reconciliation["source_system_ref"] != scope["source_system_ref"]
                or reconciliation["snapshot_ref"] != snapshot["snapshot_ref"]
                or reconciliation["query_commitment_sha256"] != scope["query_commitment_sha256"]
                or reconciliation["projection_profile_sha256"] != scope["projection_profile_sha256"]
                or reconciliation["exclusion_policy_sha256"] != scope["exclusion_policy_sha256"]
                or reconciliation["page_manifest_sha256"] != expected_pages
                or reconciliation["inventory_manifest_sha256"] != expected_inventory
                or reconciliation["exclusion_manifest_sha256"] != expected_exclusions
                or reconciliation["matched_count"] != len(snapshot["records"])
                or reconciliation["owner_only_count"] != 0
                or reconciliation["observer_only_count"] != 0):
            rejected = True
            errors.append("independent reconciliation mismatch")
        if reconciliation["receiver_first_seen_at_unix_ms"] > cutoff:
            unverified = True
            errors.append("independent reconciliation not known at cutoff")
    elif scope["require_independent_reconciliation"]:
        incomplete = True
        errors.append("required independent reconciliation missing")

    if rejected:
        disposition = "REJECTED"
    elif out_of_scope:
        disposition = "OUT_OF_SCOPE"
    elif unverified:
        disposition = "UNVERIFIED"
    elif incomplete:
        disposition = "INCOMPLETE"
    else:
        disposition = "BOUND_FOR_DECLARED_QUERY"
    return errors, disposition


def main() -> int:
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    source = json.loads(FIXTURE.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    schema_errors = sorted(validator.iter_errors(source), key=lambda e: (list(map(str, e.absolute_path)), e.message))
    if schema_errors:
        for error in schema_errors:
            print(f"SCHEMA FAIL /{'/'.join(map(str, error.absolute_path))}: {error.message}")
        return 1

    for receipt_name in ("owner_receipt", "reconciliation"):
        missing_digest = copy.deepcopy(source)
        del missing_digest[receipt_name]["receipt_sha256"]
        if not list(validator.iter_errors(missing_digest)):
            raise SystemExit(f"FAIL: schema accepted missing {receipt_name}.receipt_sha256")
        malformed_digest = copy.deepcopy(source)
        malformed_digest[receipt_name]["receipt_sha256"] = "not-a-sha256"
        if not list(validator.iter_errors(malformed_digest)):
            raise SystemExit(f"FAIL: schema accepted malformed {receipt_name}.receipt_sha256")

    # The Rust typed input denies unknown fields at every nested struct;
    # the JSON Schema oracle must reject the same uncommitted extension points.
    unknown_field_paths = (
        ("envelope", ()),
        ("scope", ("scope",)),
        ("snapshot", ("snapshot",)),
        ("page", ("snapshot", "pages", 0)),
        ("record", ("snapshot", "records", 0)),
        ("exclusion", ("snapshot", "exclusions", 0)),
        ("owner receipt", ("owner_receipt",)),
        ("observer receipt", ("reconciliation",)),
    )
    for label, path in unknown_field_paths:
        mutated = copy.deepcopy(source)
        target = mutated
        for component in path:
            target = target[component]
        target["unbound_extension"] = "not-covered-by-v0.1"
        if not list(validator.iter_errors(mutated)):
            raise SystemExit(f"FAIL: schema accepted unknown field at {label}")

    # Rust uses deny_unknown_fields on every input struct; mirror the same
    # strictness at every JSON object boundary in this independent schema oracle.
    unknown_paths = (
        ("top-level", ()),
        ("scope", ("scope",)),
        ("snapshot", ("snapshot",)),
        ("page", ("snapshot", "pages", 0)),
        ("record", ("snapshot", "records", 0)),
        ("exclusion", ("snapshot", "exclusions", 0)),
        ("owner receipt", ("owner_receipt",)),
        ("observer receipt", ("reconciliation",)),
    )
    for label, path in unknown_paths:
        mutated = copy.deepcopy(source)
        target = mutated
        for part in path:
            target = target[part]
        target["unbound_extension"] = "not-covered-by-v0.1-commitment"
        if not list(validator.iter_errors(mutated)):
            raise SystemExit(f"FAIL: schema accepted unknown field at {label}")

    errors, result = evaluate(source)
    if errors or result != "BOUND_FOR_DECLARED_QUERY":
        for error in errors:
            print(f"CONTRACT FAIL: {error}")
        raise SystemExit(f"FAIL: baseline source-universe result is {result}")

    # Independent mutation / permutation controls.
    mutations = []
    case = copy.deepcopy(source)
    case["snapshot"]["cursor"] = "OPEN"
    mutations.append(("open cursor", case, "INCOMPLETE"))
    case = copy.deepcopy(source)
    case["snapshot"]["page_count"] -= 1
    mutations.append(("missing page", case, "INCOMPLETE"))
    case = copy.deepcopy(source)
    case["snapshot"]["sequence_range_contiguous"] = False
    mutations.append(("sequence gap", case, "INCOMPLETE"))
    case = copy.deepcopy(source)
    case["snapshot"]["pages"][1]["cursor_in_sha256"] = "2" * 64
    for page in case["snapshot"]["pages"]:
        page["page_sha256"] = page_sha256(page)
    case["owner_receipt"]["page_manifest_sha256"] = page_manifest(case)
    case["reconciliation"]["page_manifest_sha256"] = case["owner_receipt"]["page_manifest_sha256"]
    case["owner_receipt"]["receipt_sha256"] = owner_receipt_sha256(case["owner_receipt"])
    case["reconciliation"]["receipt_sha256"] = reconciliation_sha256(case["reconciliation"])
    mutations.append(("disconnected page cursor", case, "INCOMPLETE"))
    case = copy.deepcopy(source)
    case["snapshot"]["pages"][0]["page_sha256"] = "2" * 64
    mutations.append(("tampered page commitment", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["owner_receipt"]["receiver_first_seen_at_unix_ms"] += 10
    case["owner_receipt"]["receipt_sha256"] = owner_receipt_sha256(case["owner_receipt"])
    mutations.append(("late owner receipt with valid commitment", case, "UNVERIFIED"))
    case = copy.deepcopy(source)
    case["reconciliation"]["receiver_first_seen_at_unix_ms"] = source["scope"]["as_known_at_unix_ms"] + 1
    case["reconciliation"]["receipt_sha256"] = reconciliation_sha256(case["reconciliation"])
    mutations.append(("late observer receipt with valid commitment", case, "UNVERIFIED"))
    case = copy.deepcopy(source)
    case["owner_receipt"]["status"] = "UNVERIFIED"
    case["owner_receipt"]["receipt_sha256"] = owner_receipt_sha256(case["owner_receipt"])
    mutations.append(("owner status unverified with valid commitment", case, "UNVERIFIED"))
    case = copy.deepcopy(source)
    case["owner_receipt"]["query_commitment_sha256"] = "7" * 64
    mutations.append(("wrong query commitment", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["reconciliation"]["query_commitment_sha256"] = "7" * 64
    mutations.append(("observer checked a different query", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["reconciliation"]["exclusion_manifest_sha256"] = "7" * 64
    mutations.append(("observer has a different exclusion set", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["snapshot"]["records"][0]["record_sha256"] = "8" * 64
    mutations.append(("mutated record", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["snapshot"]["records"].pop()
    case["reconciliation"]["matched_count"] -= 1
    mutations.append(("omitted record versus independent observer", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["reconciliation"] = None
    mutations.append(("missing required reconciliation", case, "INCOMPLETE"))

    def mutate_receipt_field(value: Any) -> Any:
        if isinstance(value, bool):
            return not value
        if isinstance(value, int):
            return value + 1
        if value in ("VERIFIED", "UNVERIFIED", "FAILED"):
            return "UNVERIFIED" if value != "UNVERIFIED" else "FAILED"
        if isinstance(value, str) and len(value) == 64 and all(c in "0123456789abcdef" for c in value):
            return ("0" if value[0] != "0" else "1") + value[1:]
        return f"{value}-tampered"

    # Each body-field mutation deliberately retains the old digest.
    for field in OWNER_RECEIPT_FIELDS:
        case = copy.deepcopy(source)
        case["owner_receipt"][field] = mutate_receipt_field(case["owner_receipt"][field])
        mutations.append((f"owner receipt stale body field: {field}", case, "REJECTED"))
    for field in RECONCILIATION_FIELDS:
        case = copy.deepcopy(source)
        case["reconciliation"][field] = mutate_receipt_field(case["reconciliation"][field])
        mutations.append((f"observer receipt stale body field: {field}", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["owner_receipt"]["receipt_sha256"] = "0" * 64
    mutations.append(("owner receipt digest field mutation", case, "REJECTED"))
    case = copy.deepcopy(source)
    case["reconciliation"]["receipt_sha256"] = "0" * 64
    mutations.append(("observer receipt digest field mutation", case, "REJECTED"))

    for name, mutant, expected in mutations:
        mutant_errors, mutant_result = evaluate(mutant)
        if mutant_result != expected or not mutant_errors:
            raise SystemExit(f"FAIL: {name} expected {expected}, got {mutant_result}: {mutant_errors}")

    permuted = copy.deepcopy(source)
    permuted["snapshot"]["records"].reverse()
    permuted["snapshot"]["exclusions"].reverse()
    if evaluate(permuted) != evaluate(source):
        raise SystemExit("FAIL: order-only permutation changed the source-universe result")
    if inventory_manifest(permuted) != inventory_manifest(source):
        raise SystemExit("FAIL: record order changed inventory manifest")
    if inventory_root(permuted["snapshot"]["records"]) != inventory_root(source["snapshot"]["records"]):
        raise SystemExit("FAIL: record order changed Merkle root")

    print("PASS: source-universe schema, owner/observer receipt commitments, inventory/exclusion commitments, Merkle root")
    print(f"PASS: {len(mutations)} fail-closed and stale-receipt field mutations plus order-invariance controls")
    print("LIMIT: completeness is asserted only for the declared query; global universe and physical truth remain unproven")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
