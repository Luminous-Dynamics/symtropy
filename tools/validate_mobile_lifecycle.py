#!/usr/bin/env python3
"""Validate the Mobile Lifecycle research schemas, fixtures and benchmark CSV."""
from __future__ import annotations

import csv
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
OPS = ROOT / "docs" / "ops"

def load(name: str):
    return json.loads((OPS / name).read_text(encoding="utf-8"))

def fail(message: str) -> None:
    raise SystemExit(f"FAIL: {message}")

def main() -> int:
    repair_schema = load("MOBILE_SERVICEABILITY_ATTEMPT_SCHEMA_V0_1.json")
    support_schema = load("MOBILE_COMPONENT_SUPPORT_GRAPH_SCHEMA_V0_1.json")
    source_snapshot_schema = load("MOBILE_COMPETITOR_SOURCE_SNAPSHOT_SCHEMA_V0_1.json")
    obligation_matrix_schema = load("MOBILE_REPAIR_OBLIGATION_MATRIX_SCHEMA_V0_1.json")
    for name, schema in [
        ("serviceability", repair_schema),
        ("component-support", support_schema),
        ("competitor-source-snapshot", source_snapshot_schema),
        ("repair-obligation-matrix", obligation_matrix_schema),
    ]:
        Draft202012Validator.check_schema(schema)
        print(f"PASS schema structure: {name}")

    checker = FormatChecker()
    repair_validator = Draft202012Validator(repair_schema, format_checker=checker)
    support_validator = Draft202012Validator(support_schema, format_checker=checker)

    repair_attempt = {
        "schema_version": "0.1",
        "attempt_id": "synthetic-repair-001",
        "obligation_matrix_ref": "synthetic:repair-matrix-v1",
        "obligation_matrix_digest": "sha256:" + "e" * 64,
        "required_checks": [
            "data_integrity", "boot_attestation", "identity_continuity",
            "firmware_support", "ingress", "return_to_service",
        ],
        "device": {
            "manufacturer": "Synthetic",
            "model": "Lifecycle Fixture",
            "sku": "SYN-001",
            "physical_unit_ref": "synthetic:unit-001",
            "hardware_revision": "rev-a",
            "configuration_digest": "sha256:" + "a" * 64,
        },
        "stratum": {
            "failure_class": "battery",
            "repair_actor_class": "owner",
            "region": "ZA-GP",
            "currency": "ZAR",
        },
        "repair_actor": {
            "actor_ref": "synthetic:owner",
            "skill_or_authorization_basis": "controlled fixture",
        },
        "attempt_state": "completed",
        "opened_at": "2026-12-16T08:00:00Z",
        "outcome": {
            "functional_state": "restored",
            "data_integrity_state": "verified",
            "boot_attestation_state": "verified",
            "identity_continuity_state": "verified",
            "firmware_support_state": "supported",
            "ingress_state": "requalified_for_declared_profile",
            "return_to_service_state": "approved_by_authorized_role",
            "induced_damage": False,
        },
        "evidence_refs": ["synthetic:evidence-001"],
    }
    repair_validator.validate(repair_attempt)
    malformed_repair = dict(repair_attempt)
    malformed_repair["unexpected_authority"] = True
    if not list(repair_validator.iter_errors(malformed_repair)):
        fail("repair schema accepted an unknown property")
    bad_digest = json.loads(json.dumps(repair_attempt))
    bad_digest["device"]["configuration_digest"] = "not-a-digest"
    if not list(repair_validator.iter_errors(bad_digest)):
        fail("repair schema accepted malformed configuration digest")
    print("PASS repair schema positive and negative fixtures")

    support_graph = {
        "schema_version": "0.1",
        "device_sku": "SYN-001",
        "configuration_digest": "sha256:" + "b" * 64,
        "as_of": "2026-12-16",
        "expected_critical_component_ids": ["ap", "bms"],
        "inventory_freeze": {
            "source_ref": "synthetic:frozen-bom",
            "manifest_digest": "sha256:" + "c" * 64,
            "frozen_at": "2026-12-15T12:00:00Z",
        },
        "critical_component_inventory": [
            {
                "component_id": component_id,
                "role": role,
                "hardware_revision": "rev-a",
                "criticality": "security_critical",
                "firmware_presence": "present",
                "firmware_identity": "fw-1.0",
                "firmware_digest": "sha256:" + "d" * 64,
                "support_state": "contracted",
                "support_start": "2026-01-01",
                "support_end": support_end,
                "supplier": "Synthetic Supplier",
                "upstream_party": "Synthetic Upstream",
                "update_channel": "signed",
                "vulnerability_contact": "security@example.invalid",
                "evidence_refs": ["synthetic:commitment"],
            }
            for component_id, role, support_end in [
                ("ap", "application_processor", "2038-01-01"),
                ("bms", "battery_management", "2034-06-30"),
            ]
        ],
        "dependencies": [
            {
                "from_component_id": "ap",
                "depends_on_component_id": "bms",
                "dependency_kind": "power",
            }
        ],
    }
    support_validator.validate(support_graph)
    malformed_support = json.loads(json.dumps(support_graph))
    malformed_support["expected_critical_component_ids"].append("ap")
    if not list(support_validator.iter_errors(malformed_support)):
        fail("support graph schema accepted duplicate expected inventory IDs")
    print("PASS support graph schema positive and negative fixtures")

    source_validator = Draft202012Validator(source_snapshot_schema, format_checker=checker)
    source_set = load("MOBILE_EPReL_REFERENCE_SNAPSHOTS_V0_1.json")
    records = source_set.get("records", [])
    record_ids = [record.get("snapshot_id") for record in records]
    if len(records) != 3 or len(set(record_ids)) != len(record_ids):
        fail("competitor source snapshot set must contain three unique records")
    for record in records:
        source_validator.validate(record)
    by_id = {record["snapshot_id"]: record for record in records}
    for record in records:
        prior = record.get("supersedes_snapshot_id")
        if prior and prior not in by_id:
            fail(f"source snapshot points to unknown prior record: {prior}")
    current_fp6 = by_id.get("EPREL-2372958-20261216")
    old_fp6 = by_id.get("FP6-PIS-2025-06")
    if not current_fp6 or not old_fp6:
        fail("corrected FP6 EPREL record and historical supplier sheet are both required")
    current_index = next(item["value"] for item in current_fp6["field_records"] if item["field_id"] == "repairability_index")
    old_index = next(item["value"] for item in old_fp6["field_records"] if item["field_id"] == "repairability_index")
    if current_index != 4.16 or old_index != 4.77:
        fail("FP6 source correction values do not match the pinned historical/current records")
    if current_fp6["source"]["revision_state"] != "corrected" or current_fp6["source"]["last_corrected_date"] != "2026-07-15":
        fail("current FP6 record must preserve the supplier correction date")
    print("PASS dated competitor snapshots and correction lineage")

    comparator_panel = load("MOBILE_INDUSTRY_COMPARATOR_PANEL_V0_1.json")
    comparator_records = comparator_panel.get("records", [])
    comparator_ids = [record.get("snapshot_id") for record in comparator_records]
    if len(comparator_records) != 7 or len(set(comparator_ids)) != len(comparator_ids):
        fail("industry comparator panel must contain five unique source records")
    for record in comparator_records:
        source_validator.validate(record)
    required_comparator_ids = {
        "IFIXIT-FP5-20261216",
        "IFIXIT-FP6-20261216",
        "IFIXIT-PIXEL10-20261216",
        "GOOGLE-PIXEL11-SPECS-20261216",
        "SAMSUNG-GALAXY-S26-SUPPORT-20261216",
        "EPREL-2708774-20261216",
        "ONEPLUS-NORD6-OEM-SUPPORT-20261216",
    }
    if set(comparator_ids) != required_comparator_ids:
        fail("industry comparator panel missing a required reference profile")
    source_index = {record["snapshot_id"]: record for record in records + comparator_records}
    for record in comparator_records:
        for related in record.get("related_snapshot_ids", []):
            if related not in source_index:
                fail(f"comparator record references unknown EPREL source snapshot: {related}")
    fp5_ifixit = next(r for r in comparator_records if r["snapshot_id"] == "IFIXIT-FP5-20261216")
    fp6_ifixit = next(r for r in comparator_records if r["snapshot_id"] == "IFIXIT-FP6-20261216")
    for item in [fp5_ifixit, fp6_ifixit]:
        score = next(field["value"] for field in item["field_records"] if field["field_id"] == "ifixit_repairability_score")
        if score != 10:
            fail("Fairphone independent teardown score snapshot changed")
    oneplus = next(r for r in comparator_records if r["snapshot_id"] == "EPREL-2708774-20261216")
    oneplus_fields = {field["field_id"]: field["value"] for field in oneplus["field_records"]}
    if oneplus_fields.get("battery_cycles_to_80pct") != 1600 or oneplus_fields.get("repairability_index") != 5.0:
        fail("OnePlus Nord 6 EPREL cycle/index reference changed")
    if oneplus_fields.get("battery_user_replaceable") is not False or oneplus_fields.get("repeated_free_fall") != 164:
        fail("OnePlus Nord 6 replaceability/drop trade-off missing")
    print("PASS industry comparator panel: seven source records with OnePlus Nord 6 trade-off")

    obligation_validator = Draft202012Validator(obligation_matrix_schema, format_checker=checker)
    obligation_fixture = load("MOBILE_REPAIR_OBLIGATION_MATRIX_SYNTHETIC_FIXTURE_V0_1.json")
    obligation_validator.validate(obligation_fixture)
    invalid_obligation = json.loads(json.dumps(obligation_fixture))
    invalid_obligation["required_checks"].remove("firmware_support")
    if not list(obligation_validator.iter_errors(invalid_obligation)):
        fail("repair obligation matrix accepted a profile without mandatory firmware support")
    print("PASS repair obligation matrix schema and negative fixture")

    fixture = load("MOBILE_LIFECYCLE_ADVERSARIAL_FIXTURES_V0_1.json")
    cases = fixture.get("cases", [])
    case_ids = [item.get("case_id") for item in cases]
    if fixture.get("maturity") != "synthetic_only":
        fail("adversarial fixtures must remain synthetic_only")
    if len(cases) != 14 or len(set(case_ids)) != len(case_ids) or None in case_ids:
        fail("adversarial fixture IDs must be 14 unique non-empty values")
    if not all(str(case_id).startswith("MLR-NEG-") for case_id in case_ids):
        fail("unexpected adversarial fixture ID namespace")
    print(f"PASS adversarial fixtures: {len(cases)} unique synthetic cases")

    csv_path = OPS / "MOBILE_LIFECYCLE_BENCHMARKS_V0_1.csv"
    with csv_path.open(newline="", encoding="utf-8") as handle:
        reader = csv.DictReader(handle, strict=True)
        required = {
            "benchmark_id", "track", "metric", "unit", "direction",
            "hard_gate", "target_or_rule", "evidence_class", "notes",
        }
        if set(reader.fieldnames or []) != required:
            fail("benchmark CSV header does not match the frozen field set")
        rows = list(reader)
    ids = [row["benchmark_id"] for row in rows]
    if len(rows) != 21 or len(set(ids)) != len(ids) or any(not value for value in ids):
        fail("benchmark CSV must contain 21 unique non-empty benchmark IDs")
    if any(None in row or any(value is None for value in row.values()) for row in rows):
        fail("benchmark CSV contains shifted or missing fields")
    if any(row["hard_gate"] not in {"yes", "no"} for row in rows):
        fail("hard_gate must be yes or no")
    expected_ids = {f"MLR-{index:03d}" for index in range(1, 22)}
    if set(ids) != expected_ids:
        fail("benchmark IDs must cover MLR-001 through MLR-020 without gaps")
    print(f"PASS benchmark CSV: {len(rows)} rows, fixed columns, no shifted fields")

    print("Mobile lifecycle contract validation PASSED")
    return 0

if __name__ == "__main__":
    sys.exit(main())
