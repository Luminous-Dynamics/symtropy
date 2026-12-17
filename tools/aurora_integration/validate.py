#!/usr/bin/env python3
"""Fail-closed validator for AURORA's mission profile registry (stdlib only)."""
from __future__ import annotations
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROFILE_PATH = ROOT / "docs/tech/aurora-mission-profiles-v0.1.json"
SCHEMA_PATH = ROOT / "schemas/aurora-mission-profiles-v0.1.schema.json"
EXPECTED = {
    "M0": (0, 0, "ground_demonstrator"),
    "M1": (0, 180, "uncrewed_orbital_pathfinder"),
    "M2": (8, 90, "crewed_precursor"),
    "M3": (100, 180, "crewed_expedition"),
    "M4": (100, 900, "long_duration_stress_case"),
}


def load(path: Path):
    with path.open("r", encoding="utf-8") as f:
        return json.load(f)


def validate(data: dict, schema: dict) -> list[str]:
    errors: list[str] = []
    if data.get("schema_version") != "aurora-mission-profiles-v0.1":
        errors.append("unknown schema_version")
    if data.get("programme_id") != "AURORA-EXPEDITION-INTEGRATION-001":
        errors.append("wrong programme_id")
    profiles = data.get("profiles")
    if not isinstance(profiles, list) or len(profiles) != 5:
        errors.append("exactly five mission profiles are required")
        return errors
    ids = [p.get("mission_id") for p in profiles if isinstance(p, dict)]
    if len(ids) != len(set(ids)):
        errors.append("duplicate mission_id")
    if set(ids) != set(EXPECTED):
        errors.append("mission profile set must be exactly M0-M4")
    for p in profiles:
        if not isinstance(p, dict):
            errors.append("profile must be an object")
            continue
        mid = p.get("mission_id")
        if mid not in EXPECTED:
            continue
        crew, days, klass = EXPECTED[mid]
        if p.get("crew_count") != crew:
            errors.append(f"{mid}: crew_count must be {crew}")
        if p.get("duration_days") != days:
            errors.append(f"{mid}: duration_days must be {days} in this baseline")
        if p.get("mission_class") != klass:
            errors.append(f"{mid}: mission_class mismatch")
        if not p.get("primary_purpose") or not p.get("destination_or_environment"):
            errors.append(f"{mid}: purpose and environment must be declared")
        if not p.get("not_claimed"):
            errors.append(f"{mid}: explicit claim ceiling required")
        if mid in ("M3", "M4") and p.get("evidence_ceiling") != "mission_feasibility_not_established":
            errors.append(f"{mid}: cannot imply mission feasibility")
        if mid == "M0" and "inert media only" not in p.get("destination_or_environment", ""):
            errors.append("M0 must be restricted to inert media")
    policy = data.get("claim_policy", {})
    if policy.get("experimental_propulsion_credit") != "zero_until_independently_validated":
        errors.append("experimental propulsion must receive zero operational credit")
    if policy.get("unqualified_biological_safety_credit") != "zero":
        errors.append("unqualified biological processes must receive zero crew-safety credit")
    if policy.get("flight_feasibility_from_resource_closure") is not False:
        errors.append("resource arithmetic alone cannot establish flight feasibility")
    allowed = set(schema.get("properties", {}))
    unknown = set(data) - allowed
    if unknown:
        errors.append(f"unknown top-level keys: {sorted(unknown)}")
    required = set(schema.get("required", []))
    missing = required - set(data)
    if missing:
        errors.append(f"missing top-level keys: {sorted(missing)}")
    return errors


def main() -> int:
    schema = load(SCHEMA_PATH)
    data = load(PROFILE_PATH)
    errors = validate(data, schema)
    if errors:
        for e in errors:
            print(f"FAIL: {e}")
        return 1
    print("PASS: AURORA M0-M4 profile invariants and claim policy")
    print(f"profiles={len(data['profiles'])}; crew_M3={EXPECTED['M3'][0]}; days_M3={EXPECTED['M3'][1]}; crew_M4={EXPECTED['M4'][0]}; days_M4={EXPECTED['M4'][1]}")
    print("scope=mission-integration-contract; no mission-feasibility claim")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())