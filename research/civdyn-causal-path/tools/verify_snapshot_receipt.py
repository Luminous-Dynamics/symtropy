#!/usr/bin/env python3
"""Independent SHA-256 receipt for the synthetic CivDyn water causal-path run."""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import re
from collections import Counter
from pathlib import Path

SNAPSHOT_FIELDS = (
    "snapshot_schema_version", "snapshot_scenario_id", "snapshot_time_basis",
    "snapshot_initial_tick", "snapshot_region_count", "snapshot_water_unit",
    "snapshot_energy_unit", "snapshot_food_unit",
    "snapshot_region_0_id", "snapshot_region_0_population",
    "snapshot_region_0_opening_water_m3", "snapshot_region_0_opening_energy_kwh",
    "snapshot_region_0_opening_food_kg", "snapshot_region_0_demand_water_m3_per_capita",
    "snapshot_region_0_demand_energy_kwh_per_capita", "snapshot_region_0_demand_food_kg_per_capita",
    "snapshot_region_1_id", "snapshot_region_1_population",
    "snapshot_region_1_opening_water_m3", "snapshot_region_1_opening_energy_kwh",
    "snapshot_region_1_opening_food_kg", "snapshot_region_1_demand_water_m3_per_capita",
    "snapshot_region_1_demand_energy_kwh_per_capita", "snapshot_region_1_demand_food_kg_per_capita",
    "snapshot_production_region_0_id", "snapshot_production_region_0_water_m3",
    "snapshot_production_region_0_energy_kwh", "snapshot_production_region_0_food_kg",
    "snapshot_production_region_1_id", "snapshot_production_region_1_water_m3",
    "snapshot_production_region_1_energy_kwh", "snapshot_production_region_1_food_kg",
    "snapshot_transfer_policy", "snapshot_step_count",
)
EXPECTED_SNAPSHOT = {
    "snapshot_schema_version":"civdyn-water-exogenous-v1",
    "snapshot_scenario_id":"water-safeguard-one-tick-v1",
    "snapshot_time_basis":"one_discrete_ledger_tick",
    "snapshot_initial_tick":"0", "snapshot_region_count":"2",
    "snapshot_water_unit":"m3", "snapshot_energy_unit":"kWh", "snapshot_food_unit":"kg",
    "snapshot_region_0_id":"regional_reservoir", "snapshot_region_0_population":"0.000000",
    "snapshot_region_0_opening_water_m3":"20.000000",
    "snapshot_region_0_opening_energy_kwh":"0.000000",
    "snapshot_region_0_opening_food_kg":"0.000000",
    "snapshot_region_0_demand_water_m3_per_capita":"0.000000",
    "snapshot_region_0_demand_energy_kwh_per_capita":"0.000000",
    "snapshot_region_0_demand_food_kg_per_capita":"0.000000",
    "snapshot_region_1_id":"household_1", "snapshot_region_1_population":"1.000000",
    "snapshot_region_1_opening_water_m3":"0.000000",
    "snapshot_region_1_opening_energy_kwh":"0.000000",
    "snapshot_region_1_opening_food_kg":"0.000000",
    "snapshot_region_1_demand_water_m3_per_capita":"10.000000",
    "snapshot_region_1_demand_energy_kwh_per_capita":"0.000000",
    "snapshot_region_1_demand_food_kg_per_capita":"0.000000",
    "snapshot_production_region_0_id":"regional_reservoir",
    "snapshot_production_region_0_water_m3":"0.000000",
    "snapshot_production_region_0_energy_kwh":"0.000000",
    "snapshot_production_region_0_food_kg":"0.000000",
    "snapshot_production_region_1_id":"household_1",
    "snapshot_production_region_1_water_m3":"0.000000",
    "snapshot_production_region_1_energy_kwh":"0.000000",
    "snapshot_production_region_1_food_kg":"0.000000",
    "snapshot_transfer_policy":"unrestricted", "snapshot_step_count":"1",
}
EXPECTED_ARMS = {"control", "treatment", "negative_control", "mechanism_ablation"}


class VerificationError(ValueError):
    pass


def canonical_snapshot(snapshot: dict[str, str]) -> bytes:
    if set(snapshot) != set(SNAPSHOT_FIELDS):
        raise VerificationError("snapshot field set does not match schema")
    if any(not isinstance(value, str) or value == "" for value in snapshot.values()):
        raise VerificationError("snapshot fields must be non-empty strings")
    return json.dumps(snapshot, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def verify_rows(rows: list[dict[str, str]]) -> tuple[dict[str, str], str]:
    arms = [row for row in rows if row.get("record_type") == "arm_outcome"]
    ids = [row.get("arm_id", "") for row in arms]
    if len(arms) != 4 or set(ids) != EXPECTED_ARMS or len(set(ids)) != 4:
        raise VerificationError(f"expected four unique arms {sorted(EXPECTED_ARMS)}, got {ids}")
    snapshots = [{field: row.get(field, "") for field in SNAPSHOT_FIELDS} for row in arms]
    payloads = [canonical_snapshot(item) for item in snapshots]
    if any(payload != payloads[0] for payload in payloads[1:]):
        raise VerificationError("exogenous inputs differ across the four arms")
    if snapshots[0] != EXPECTED_SNAPSHOT:
        raise VerificationError("emitted exogenous input does not match the frozen synthetic fixture")
    return snapshots[0], hashlib.sha256(payloads[0]).hexdigest()


def build_receipt(csv_path: Path, source_commit: str) -> dict:
    if not re.fullmatch(r"[0-9a-f]{40}", source_commit):
        raise VerificationError("source commit must be a full lowercase Git SHA")
    data = csv_path.read_bytes()
    with csv_path.open("r", encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames is None or len(reader.fieldnames) != len(set(reader.fieldnames)):
            raise VerificationError("missing or duplicate CSV columns")
        if set(SNAPSHOT_FIELDS) - set(reader.fieldnames):
            raise VerificationError("CSV header is missing exogenous snapshot columns")
        rows = list(reader)
        columns = reader.fieldnames
    if len(columns) != 29 + len(SNAPSHOT_FIELDS):
        raise VerificationError(f"expected 63 CSV columns, got {len(columns)}")
    if len(rows) != 11:
        raise VerificationError(f"expected 11 result rows, got {len(rows)}")
    if not rows or any(None in row or any(value is None for value in row.values()) for row in rows):
        raise VerificationError("CSV contains empty or malformed rows")
    snapshot, snapshot_sha = verify_rows(rows)
    verifier_path = Path(__file__).resolve()
    counts = Counter(row.get("record_type", "") for row in rows)
    expected_counts = {
        "arm_outcome": 4,
        "path_edge": 4,
        "paired_effect": 1,
        "negative_control": 1,
        "mechanism_ablation": 1,
    }
    if dict(counts) != expected_counts:
        raise VerificationError(f"unexpected result record types/counts: {dict(counts)}")
    return {
        "receipt_schema":"civdyn-causal-path-integrity-receipt-v1",
        "claim_ceiling":"synthetic_model_path_conformance_only",
        "source_commit":source_commit,
        "experiment_id":"CIVDYN-CAUSAL-PATH-001-water-safeguard",
        "canonicalization":{
            "profile":"sorted-key-compact-utf8-json-string-values-v1",
            "sha256":snapshot_sha, "field_count":len(SNAPSHOT_FIELDS),
            "fields":list(SNAPSHOT_FIELDS), "payload":snapshot,
        },
        "arms":{"count":len(EXPECTED_ARMS),"ids":sorted(EXPECTED_ARMS),"identical_exogenous_snapshot":True},
        "output_artifact":{
            "path":csv_path.name,"media_type":"text/csv; charset=utf-8",
            "byte_size":len(data),"sha256":hashlib.sha256(data).hexdigest(),
            "record_count":len(rows),"column_count":len(columns),
            "record_type_counts":dict(sorted(counts.items())),
        },
        "verifier":{"path":verifier_path.name,"sha256":hashlib.sha256(verifier_path.read_bytes()).hexdigest()},
        "limitations":[
            "SHA-256 establishes byte identity, not publisher identity or truth.",
            "The snapshot is the declared one-tick synthetic water fixture only.",
            "No empirical calibration or real-world causal identification is established.",
        ],
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", required=True, type=Path)
    parser.add_argument("--receipt", required=True, type=Path)
    parser.add_argument("--source-commit", required=True)
    args = parser.parse_args()
    try:
        receipt = build_receipt(args.csv, args.source_commit)
        args.receipt.parent.mkdir(parents=True, exist_ok=True)
        args.receipt.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    except (OSError, csv.Error, VerificationError) as exc:
        raise SystemExit(f"snapshot receipt verification failed: {exc}") from exc
    print(
        "Verified exogenous snapshot SHA-256 "
        f"{receipt['canonicalization']['sha256']} and output artifact SHA-256 "
        f"{receipt['output_artifact']['sha256']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
