#!/usr/bin/env python3
"""Fail-closed AURORA mission-service binding validator (integration contract only)."""
from __future__ import annotations
import json
from pathlib import Path
from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "docs/tech/aurora-mission-service-bindings-v0.1.json"
SCHEMA = ROOT / "schemas/aurora-mission-service-bindings-v0.1.schema.json"
OWNER_LIVE = ROOT / "docs/tech/aurora-canonical-owner-registry-v0.1.json"
PROFILE_LIVE = ROOT / "docs/tech/aurora-mission-profiles-v0.1.json"
OWNERS = OWNER_LIVE if OWNER_LIVE.exists() else ROOT / "fixtures/owner-domain-snapshot.json"
PROFILES = PROFILE_LIVE if PROFILE_LIVE.exists() else ROOT / "fixtures/mission-profile-snapshot.json"
CRITICAL = {"crew_critical", "mission_critical"}
EXPERIMENTAL = {"experimental_augmentation", "destination_dependent_research"}

def load(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))

def validate(data: dict, owners: dict, profiles: dict) -> list[str]:
    errors: list[str] = []
    owner_domains = {x.get("domain") for x in owners.get("owners", []) if isinstance(x, dict)}
    profile_ids = {x.get("mission_id") for x in profiles.get("profiles", []) if isinstance(x, dict)}
    if data.get("schema_version") != "aurora-mission-service-bindings-v0.1":
        errors.append("unknown schema_version")
    if data.get("programme_id") != "AURORA-EXPEDITION-INTEGRATION-001":
        errors.append("wrong programme_id")
    policy = data.get("claim_policy", {})
    required_policy = {
        "mission_feasibility_established": False,
        "quantitative_service_closure_authorized": False,
        "unqualified_biology_crew_safety_credit": "zero",
        "experimental_electrochemistry_crew_safety_credit": "zero",
        "experimental_propulsion_operational_credit": "zero_until_independently_validated",
        "queued_or_pending_checks_count_as_pass": False,
        "resource_arithmetic_establishes_flight_feasibility": False,
        "weighted_score_may_compensate_critical_failure": False,
    }
    for key, value in required_policy.items():
        if policy.get(key) != value:
            errors.append(f"claim_policy.{key} must equal {value!r}")
    bindings = data.get("mission_service_bindings")
    if not isinstance(bindings, list) or not bindings:
        return errors + ["mission_service_bindings must be a non-empty array"]
    ids: list[str] = []
    for i, b in enumerate(bindings):
        if not isinstance(b, dict):
            errors.append(f"binding[{i}] must be an object")
            continue
        sid = b.get("service_id", f"index-{i}")
        ids.append(sid)
        unknown = set(b.get("owner_domains", [])) - owner_domains
        if unknown:
            errors.append(f"{sid}: unknown owner domains {sorted(unknown)}")
        unknown_profiles = set(b.get("mission_profiles", [])) - profile_ids
        if unknown_profiles:
            errors.append(f"{sid}: unknown mission profiles {sorted(unknown_profiles)}")
        if b.get("crew_safety_credit") is not False:
            errors.append(f"{sid}: v0.1 cannot grant AURORA crew-safety credit")
        if b.get("evidence_snapshot", {}).get("credit_for_promotion") is not False:
            errors.append(f"{sid}: evidence snapshot cannot grant promotion credit in v0.1")
        q = b.get("quantitative_closure", {})
        state = q.get("state")
        if state == "closed":
            errors.append(f"{sid}: v0.1 registry does not authorize quantitative closure")
        if state == "open" and not q.get("open_gaps"):
            errors.append(f"{sid}: open quantitative closure requires explicit open_gaps")
        if state == "zero_operational_credit" and not q.get("open_gaps"):
            errors.append(f"{sid}: zero operational credit requires explicit evidence gaps")
        fallback = b.get("fallback", {})
        criticality = b.get("criticality")
        if criticality in CRITICAL and (fallback.get("required") is not True or fallback.get("independent") is not True):
            errors.append(f"{sid}: critical service requires an independent fallback")
        if criticality in EXPERIMENTAL and b.get("independently_isolatable") is not True:
            errors.append(f"{sid}: experimental/destination-dependent process must be independently isolatable")
        if criticality in EXPERIMENTAL and fallback.get("required") is not True:
            errors.append(f"{sid}: experimental/destination-dependent process requires a fallback")
        e = b.get("evidence_snapshot", {})
        status = e.get("workflow_status")
        if status in {"queued", "pending", "not_run"} and e.get("credit_for_promotion") is True:
            errors.append(f"{sid}: queued/pending/not-run workflow cannot be credited")
        if status == "success" and (not e.get("exact_head_sha") or not e.get("workflow_run_id")):
            errors.append(f"{sid}: success snapshot requires exact head SHA and workflow run ID")
        if status != "success" and (e.get("exact_head_sha") or e.get("workflow_run_id")):
            errors.append(f"{sid}: exact-head CI identifiers require workflow_status=success")
    if len(ids) != len(set(ids)):
        errors.append("duplicate service_id")
    required_services = {"CABIN-ATMOSPHERE-CO2", "OXYGEN-GENERATION-AND-DELIVERY", "POTABLE-WATER-AND-RECOVERY", "FOOD-NUTRITION-AND-LOGISTICS"}
    by_id = {b.get("service_id"): b for b in bindings if isinstance(b, dict)}
    for mid in ("M3", "M4"):
        for sid in required_services:
            b = by_id.get(sid)
            if not b or mid not in b.get("mission_profiles", []):
                errors.append(f"{mid}: required crew service binding missing for {sid}")
            elif b.get("quantitative_closure", {}).get("state") == "closed":
                errors.append(f"{mid}: {sid} cannot be quantitatively closed in v0.1")
    return errors

def main() -> int:
    data, schema, owners, profiles = map(load, (REGISTRY, SCHEMA, OWNERS, PROFILES))
    errors = [f"schema: {e.message} at {list(e.path)}" for e in Draft202012Validator(schema).iter_errors(data)]
    errors.extend(validate(data, owners, profiles))
    if errors:
        for e in errors:
            print("FAIL:", e)
        return 1
    print("PASS: mission-service bindings reference valid canonical owners and M0-M4 profiles")
    print(f"bindings={len(data['mission_service_bindings'])}; quantitative_service_closure=OPEN_OR_ZERO_CREDIT; crew_safety_credit=0")
    print("scope=mission-level integration contract; no subsystem engine or mission-feasibility claim")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
