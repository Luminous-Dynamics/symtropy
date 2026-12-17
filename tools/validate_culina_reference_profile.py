#!/usr/bin/env python3
"""Fail-closed structural validator for the Culina Reference Kitchen profile.

A passing receipt proves manifest consistency only. It does not qualify a room,
appliance, person, ventilation system, hygiene process or building code.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

VERSION = "0.1.0"
STAGES = {"M0", "M1", "M2", "M3", "M4", "M5"}
EVIDENCE = {"declared", "synthetic_fixture", "observed_physical", "observed_human", "assayed", "derived_from_observations", "model_prediction", "simulation", "literature", "unknown"}
OWNER_KEYS = {"test_cell", "spatial", "kitchen_workcell", "metrology", "air_exposure", "hygiene", "planner", "culinary_experience"}
PROFILE_KEYS = {"enclosed_residential", "open_plan_residential", "shared_compact_residential", "food_service_separate_track"}

class ContractError(ValueError):
    pass

def fail(condition: bool, message: str, errors: list[str]) -> None:
    if not condition:
        errors.append(message)

def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()

def validate(profile: dict) -> list[str]:
    errors: list[str] = []
    fail(isinstance(profile, dict), "profile must be an object", errors)
    if not isinstance(profile, dict):
        return errors
    fail(profile.get("schema_version") == VERSION, "schema_version must be 0.1.0", errors)
    fail(profile.get("programme") == "CULINA-REFERENCE-KITCHEN-001", "programme ID mismatch", errors)
    fail(profile.get("status") == "draft_not_run", "v0.1 status must remain draft_not_run", errors)
    fail(isinstance(profile.get("claim_ceiling"), str) and len(profile["claim_ceiling"]) >= 20, "claim_ceiling required", errors)

    # Facility binding is deliberately unselected until the #4531 owner gate.
    facility = profile.get("facility_binding", {})
    fail(facility.get("geometry_status") == "not_selected", "geometry must remain not_selected in v0.1", errors)
    for key in ("geometry_revision", "geometry_digest", "coordinate_frame", "dimensions_m"):
        fail(facility.get(key) is None, f"facility_binding.{key} must remain null before exact geometry admission", errors)
    for key in ("constructed", "energised", "occupied_authority"):
        fail(facility.get(key) is False, f"facility_binding.{key} must be false", errors)
    fail(facility.get("physical_runs") == 0, "physical_runs must remain zero in v0.1", errors)

    claims = profile.get("initial_claims", {})
    zero_fields = ("physical_runs", "real_measurements", "instruments_selected", "calibration_verified_instruments")
    for key in zero_fields:
        fail(claims.get(key) == 0, f"initial_claims.{key} must be zero", errors)
    for key in ("geometry_selected", "procurement_authority", "construction_authority", "energisation_authority", "occupied_trial_authority"):
        fail(claims.get(key) is False, f"initial_claims.{key} must be false", errors)
    fail(claims.get("status") == "hypotheses_and_contract_only", "initial claim status mismatch", errors)

    owners = profile.get("owner_contracts", {})
    fail(set(owners.keys()) == OWNER_KEYS, "owner_contracts must contain exactly the eight declared owner keys", errors)
    for key, value in owners.items():
        fail(isinstance(value, dict) and bool(value.get("issue")), f"owner contract {key} requires issue reference", errors)
    workcell = owners.get("kitchen_workcell", {})
    for key in ("source_commit", "source_git_blob_sha"):
        value = workcell.get(key, "")
        fail(isinstance(value, str) and re.fullmatch(r"[0-9a-f]{40}", value) is not None, f"kitchen_workcell.{key} must be a pinned 40-hex git identity", errors)
    fail(workcell.get("declared_task_count") == 29, "workcell source task count pin mismatch", errors)
    fail(workcell.get("declared_metric_count") == 134, "workcell source metric count pin mismatch", errors)

    room_profiles = profile.get("room_profiles", [])
    room_ids = [x.get("profile_id") for x in room_profiles if isinstance(x, dict)]
    fail(set(room_ids) == PROFILE_KEYS and len(room_ids) == len(set(room_ids)), "room profile IDs must be the four declared unique profiles", errors)
    for room in room_profiles:
        rid = room.get("profile_id", "<unknown>")
        fail(room.get("geometry_status") == "not_selected", f"{rid}: geometry_status must remain not_selected", errors)
        fail(room.get("geometry_ref") is None, f"{rid}: geometry_ref must remain null in v0.1", errors)
        fail(isinstance(room.get("zones"), list) and len(room["zones"]) >= 2, f"{rid}: zone labels required", errors)
        fail(bool(room.get("claim_limit")), f"{rid}: claim_limit required", errors)
    food = next((x for x in room_profiles if x.get("profile_id") == "food_service_separate_track"), {})
    fail(food.get("status") == "future_track_blocked", "commercial track must remain blocked in v0.1", errors)

    tasks = profile.get("workcell_task_ids", [])
    metrics = profile.get("workcell_metric_ids", [])
    fail(bool(tasks) and len(tasks) == len(set(tasks)), "workcell_task_ids must be non-empty and unique", errors)
    fail(bool(metrics) and len(metrics) == len(set(metrics)), "workcell_metric_ids must be non-empty and unique", errors)
    profile_metrics = profile.get("profile_metrics", [])
    pm_ids = [x.get("metric_id") for x in profile_metrics if isinstance(x, dict)]
    fail(len(pm_ids) == len(set(pm_ids)), "profile metric IDs must be unique", errors)
    for item in profile_metrics:
        fail(item.get("owner") in {"spatial", "air_exposure", "metrology", "culinary_experience"}, f"profile metric {item.get('metric_id')} has unknown owner", errors)
        fail(bool(item.get("unit")) and bool(item.get("definition")), f"profile metric {item.get('metric_id')} needs unit and definition", errors)
    allowed_metrics = set(metrics) | set(pm_ids)
    allowed_tasks = set(tasks)
    allowed_owners = OWNER_KEYS

    scenarios = profile.get("scenarios", [])
    scenario_ids = [x.get("scenario_id") for x in scenarios if isinstance(x, dict)]
    fail(len(scenarios) == 12, "v0.1 must contain exactly twelve scenarios", errors)
    fail(len(scenario_ids) == len(set(scenario_ids)), "scenario IDs must be unique", errors)
    room_id_set = set(room_ids)
    for scenario in scenarios:
        sid = scenario.get("scenario_id", "<unknown>")
        stage = scenario.get("minimum_stage")
        fail(stage in STAGES, f"{sid}: invalid minimum_stage", errors)
        room_refs = scenario.get("room_profiles", [])
        fail(bool(room_refs) and set(room_refs).issubset(room_id_set), f"{sid}: unknown or missing room profile", errors)
        task_refs = scenario.get("task_ids", [])
        fail(set(task_refs).issubset(allowed_tasks), f"{sid}: task reference missing from pinned workcell IDs", errors)
        metric_refs = scenario.get("metric_ids", [])
        fail(bool(metric_refs) and set(metric_refs).issubset(allowed_metrics), f"{sid}: metric reference missing from workcell/profile registry", errors)
        owner_refs = scenario.get("owner_refs", [])
        fail(bool(owner_refs) and set(owner_refs).issubset(allowed_owners), f"{sid}: unknown owner reference", errors)
        for field in ("required_inputs", "evidence_required", "hard_gates", "adversarial_controls"):
            fail(isinstance(scenario.get(field), list) and bool(scenario[field]), f"{sid}: {field} must be non-empty", errors)
        fail(bool(scenario.get("claim_limit")), f"{sid}: claim_limit required", errors)
        ev = set(scenario.get("evidence_required", []))
        fail(ev.issubset(EVIDENCE) and "unknown" not in ev, f"{sid}: invalid/unknown required evidence class", errors)
        if "observed_human" in ev:
            fail(stage in {"M4", "M5"}, f"{sid}: human observation cannot begin before M4", errors)
        if "source_capture_efficiency_fraction" in metric_refs:
            fail("method_scope_match" in scenario.get("hard_gates", []), f"{sid}: source capture requires method-scope hard gate", errors)
            fail("air_exposure" in owner_refs and "metrology" in owner_refs, f"{sid}: source capture must compose air and metrology owners", errors)
        if "food_service_separate_track" in room_refs:
            fail(False, f"{sid}: commercial food-service track is blocked in v0.1", errors)
        if any(x.startswith("accessibility_") for x in metric_refs) or "resident_authored_task_completion_rate" in metric_refs:
            fail(stage in {"M4", "M5"}, f"{sid}: resident accessibility trials require M4 or later", errors)
        if "observed_physical" in ev:
            fail(stage in {"M3", "M4", "M5"}, f"{sid}: physical observation before M3", errors)
            fail("metrology" in owner_refs, f"{sid}: physical observation must bind metrology owner", errors)

    standards = profile.get("standards_applicability", [])
    standard_ids = {x.get("standard_id") for x in standards if isinstance(x, dict)}
    fail(standard_ids == {"ANSI/ASHRAE 62.2", "ASTM E3087", "ANSI/ASHRAE 55", "ISO 16000-9"}, "standards applicability register mismatch", errors)
    for item in standards:
        fail(item.get("status") in {"applicability_reference_only", "scope_limited_method_reference"}, f"{item.get('standard_id')}: invalid standards status", errors)
        fail(bool(item.get("scope_gate")) and bool(item.get("source_url")), f"{item.get('standard_id')}: scope gate/source URL required", errors)
    astm = next((x for x in standards if x.get("standard_id") == "ASTM E3087"), {})
    fail("recirculating" in astm.get("scope_gate", "").lower(), "ASTM scope exclusion for recirculating hoods must be explicit", errors)

    gates = profile.get("stage_gates", [])
    gate_stages = [x.get("stage") for x in gates]
    fail(gate_stages == ["M0", "M1", "M2", "M3", "M4", "M5"], "stage gates must be ordered M0 through M5", errors)
    fail(all(x.get("status") not in {"complete", "passed", "qualified"} for x in gates), "no stage may be marked complete/qualified in this draft", errors)
    return sorted(set(errors))

def make_receipt(profile: dict, errors: list[str], raw: bytes) -> dict:
    return {
        "tool": "validate_culina_reference_profile",
        "version": VERSION,
        "result": "pass" if not errors else "fail",
        "profile_id": profile.get("profile_id"),
        "scenario_count": len(profile.get("scenarios", [])),
        "room_profile_count": len(profile.get("room_profiles", [])),
        "workcell_task_reference_count": len(profile.get("workcell_task_ids", [])),
        "workcell_metric_reference_count": len(profile.get("workcell_metric_ids", [])),
        "profile_metric_count": len(profile.get("profile_metrics", [])),
        "source_sha256": digest(raw),
        "errors": errors,
        "claim_limit": "Contract consistency only. Does not qualify a room, appliance, ventilation system, accessibility, thermal comfort, hygiene, food safety, regulatory compliance or industry performance."
    }

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--validate", metavar="PROFILE", help="validate a profile JSON file")
    parser.add_argument("--output", help="optional JSON receipt output path")
    parser.add_argument("--test", action="store_true", help="run unit and negative-control tests")
    args = parser.parse_args()
    if args.test:
        sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tests"))
        import unittest
        from test_culina_reference_profile import ProfileTests
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(ProfileTests)
        return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1
    path = Path(args.validate) if args.validate else Path("benchmarks/culina-reference-kitchen/v0.1/profile.json")
    raw = path.read_bytes()
    profile = json.loads(raw)
    errors = validate(profile)
    receipt = make_receipt(profile, errors, raw)
    rendered = json.dumps(receipt, indent=2, sort_keys=True, allow_nan=False) + "\n"
    if args.output:
        Path(args.output).write_text(rendered)
    else:
        print(rendered, end="")
    return 0 if not errors else 1

if __name__ == "__main__":
    raise SystemExit(main())
