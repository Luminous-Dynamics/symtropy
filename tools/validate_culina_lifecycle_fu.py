#!/usr/bin/env python3
"""Fail-closed structural validator for the Culina lifecycle service FU contract.

A pass means the protocol is internally coherent. It is not an LCA result,
independent review, product footprint, service-life finding or physical result.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import sys
from pathlib import Path

VERSION = "0.1.0"
EXPECTED_UNITS = {"meal_service", "accepted_serving", "service_window"}
EXPECTED_ALLOCATIONS = {
    "measured_use_share", "reserved_capacity_share",
    "time_share", "physical_causal_flow_share",
}
EXPECTED_STAGES = {
    "raw_material_and_component_production",
    "manufacturing_and_assembly",
    "packaging_and_distribution",
    "installation_and_commissioning",
    "operation_per_meal",
    "cleaning_and_consumables",
    "inspection_and_preventive_maintenance",
    "repair_and_spare_parts",
    "module_and_full_product_replacement",
    "reuse_refurbishment_remanufacture",
    "parts_harvest_recycling_recovery",
    "residual_disposal",
}

def validate(protocol: dict) -> list[str]:
    errors: list[str] = []
    if not isinstance(protocol, dict):
        return ["protocol must be an object"]
    if protocol.get("schema_version") != VERSION:
        errors.append("schema_version mismatch")
    if protocol.get("protocol_id") != "kitchen-lifecycle-service-functional-unit-v0.1":
        errors.append("protocol_id mismatch")
    if protocol.get("status") != "draft_not_run":
        errors.append("status must remain draft_not_run")
    ceiling = protocol.get("claim_ceiling")
    if not isinstance(ceiling, str) or len(ceiling) < 20:
        errors.append("claim_ceiling required")

    units = protocol.get("functional_units", [])
    unit_ids = [x.get("id") for x in units if isinstance(x, dict)]
    if set(unit_ids) != EXPECTED_UNITS or len(unit_ids) != len(set(unit_ids)):
        errors.append("functional_units must contain the three unique declared unit IDs")
    for unit in units:
        if not isinstance(unit, dict):
            errors.append("functional unit entry must be an object")
            continue
        if not unit.get("definition"):
            errors.append(f"{unit.get('id')}: definition required")
        if unit.get("denominator") not in {
            "accepted_meal_services",
            "accepted_servings",
            "accepted_meal_services_within_window",
        }:
            errors.append(f"{unit.get('id')}: denominator must be accepted service output")
        if not unit.get("required_identity_fields"):
            errors.append(f"{unit.get('id')}: exact identity fields required")
        if not unit.get("acceptance_evidence"):
            errors.append(f"{unit.get('id')}: acceptance evidence required")
        prohibited = set(unit.get("prohibited_denominators", []))
        if not prohibited or not any(any(term in x for term in ("planned", "nominal", "assumed", "raw")) for x in prohibited):
            errors.append(f"{unit.get('id')}: non-accepted denominator exclusions required")

    eq = protocol.get("equivalence_requirements", {})
    if eq.get("no_global_weighted_score") is not True:
        errors.append("global weighted score must remain prohibited")
    if "same" not in eq.get("primary_comparison_unit", ""):
        errors.append("primary comparison unit must bind equivalent units")
    if not eq.get("matched_fields") or not eq.get("pooling_rule"):
        errors.append("matched fields and meal-family pooling rule required")
    if "only" not in eq.get("acceptance_rule", "").lower():
        errors.append("accepted output must be the only functional-unit denominator")

    boundary = protocol.get("lifecycle_boundary", {})
    stages = boundary.get("required_stages", [])
    if set(stages) != EXPECTED_STAGES or len(stages) != len(set(stages)):
        errors.append("lifecycle stages must cover the 12 unique declared stages")
    if not boundary.get("stage_record_fields"):
        errors.append("lifecycle stage record fields required")
    if "unknown" not in boundary.get("missing_data_policy", "").lower() or "zero" not in boundary.get("missing_data_policy", "").lower():
        errors.append("missing data policy must preserve unknown and prohibit zero-fill")

    allocation = protocol.get("allocation_policy", {})
    permitted = set(allocation.get("permitted_primary_bases", []))
    if not permitted or not permitted.issubset(EXPECTED_ALLOCATIONS):
        errors.append("allocation basis contains unknown or missing primary basis")
    if "arbitrary_economic_value_share" not in allocation.get("prohibited_undisclosed_primary_basis", []):
        errors.append("undisclosed economic allocation must be explicitly prohibited")
    for field in ("shared_asset_rule", "multi_functional_product_rule", "repair_rule", "end_of_life_rule"):
        if not allocation.get(field):
            errors.append(f"allocation_policy.{field} required")

    vector = protocol.get("impact_vector", [])
    impact_ids = [x.get("id") for x in vector if isinstance(x, dict)]
    if not vector or len(impact_ids) != len(set(impact_ids)):
        errors.append("impact_vector must have unique entries")
    if any(x in {"sustainability_score", "overall_sustainability_score"} for x in impact_ids):
        errors.append("global sustainability score is prohibited")
    for item in vector:
        if item.get("method_status") not in {"not_selected", "owner_native_mass_accounting", "owner_native_cost_accounting"}:
            errors.append(f"{item.get('id')}: invalid method status")
        if not item.get("claim_limit") or not item.get("unit"):
            errors.append(f"{item.get('id')}: unit and claim limit required")

    scenarios = protocol.get("allocation_scenarios", {})
    for key in ("lifetime_cases", "utilization_cases", "failure_cases", "energy_cases", "end_of_life_cases"):
        values = scenarios.get(key, [])
        if len(values) < 3 or len(values) != len(set(values)):
            errors.append(f"allocation_scenarios.{key} must contain at least three unique cases")
    if not scenarios.get("rule"):
        errors.append("allocation scenario rule required")

    uncertainty = protocol.get("uncertainty_requirements", {})
    if not uncertainty.get("include") or not uncertainty.get("report"):
        errors.append("uncertainty inputs and reporting fields required")
    mc_rule = uncertainty.get("monte_carlo_rule", "").lower()
    if "correlation" not in mc_rule or "source" not in mc_rule:
        errors.append("probabilistic analysis must require defensible source and correlation basis")
    if uncertainty.get("no_false_precision") is not True:
        errors.append("no_false_precision must remain true")

    gates = protocol.get("evidence_gates", [])
    if len(gates) < 8 or len(gates) != len(set(gates)):
        errors.append("evidence gates must be present and unique")

    standards = protocol.get("standards", {})
    if "14044" not in standards.get("lca_method", ""):
        errors.append("ISO 14040/14044 LCA method reference required")
    if "climate" not in standards.get("carbon_footprint", "").lower():
        errors.append("carbon footprint must be scoped to climate only")
    if "14071" not in standards.get("critical_review", ""):
        errors.append("ISO 14071 critical-review reference required")
    if "no single weighted score" not in standards.get("weighting", "").lower():
        errors.append("single weighted score prohibition required")

    fixtures = protocol.get("synthetic_test_cases", [])
    fixture_ids = [x.get("id") for x in fixtures if isinstance(x, dict)]
    if len(fixture_ids) != 12 or len(fixture_ids) != len(set(fixture_ids)):
        errors.append("exactly 12 unique synthetic negative-control cases required")
    expected_dispositions = {"pass", "fail", "indeterminate"}
    if any(x.get("expected") not in expected_dispositions for x in fixtures):
        errors.append("fixture expected disposition must be pass, fail or indeterminate")

    food_loss = protocol.get("food_loss_measurement", {})
    food_classes = set(food_loss.get("measurement_classes", []))
    if not {"directly_weighed", "self_reported", "modelled", "unknown"}.issubset(food_classes):
        errors.append("food-loss evidence must distinguish weighed, self-reported, modelled and unknown")
    food_rules = " ".join(food_loss.get("rules", [])).lower()
    if "quick-entry" not in food_rules or "not direct measurements" not in food_rules:
        errors.append("quick-entry diary quantities must not be promoted to directly measured mass")
    if "tare" not in food_loss.get("primary_confirmatory_basis", "").lower():
        errors.append("confirmatory food-loss measurement requires tare-aware direct weighing")
    if not food_loss.get("required_fields") or not food_loss.get("source_note"):
        errors.append("food-loss measurement provenance and source note required")

    refs = protocol.get("research_references", [])
    ref_ids = [x.get("id") for x in refs if isinstance(x, dict)]
    if len(ref_ids) < 6 or len(ref_ids) != len(set(ref_ids)):
        errors.append("at least six unique research references required")
    if any(not x.get("url") or not x.get("relevance") for x in refs):
        errors.append("each research reference needs URL and relevance")

    pins = protocol.get("source_bindings", {}).get("kitchen_workcell_manifest", {})
    for key in ("commit", "blob_sha"):
        value = pins.get(key, "")
        if not isinstance(value, str) or len(value) != 40 or any(c not in "0123456789abcdef" for c in value):
            errors.append(f"workcell manifest {key} must be pinned to a 40-hex identity")
    if pins.get("metric_count") != 134:
        errors.append("workcell metric catalogue pin mismatch")
    native_ids = protocol.get("source_bindings", {}).get("native_metric_catalogue", {}).get("metric_ids", [])
    if len(native_ids) < 10 or len(native_ids) != len(set(native_ids)):
        errors.append("native metric bindings must be unique and sufficiently populated")

    return sorted(set(errors))

def make_receipt(protocol: dict, errors: list[str], raw: bytes) -> dict:
    return {
        "tool": "validate_culina_lifecycle_service_fu",
        "version": VERSION,
        "result": "pass" if not errors else "fail",
        "protocol_id": protocol.get("protocol_id"),
        "functional_unit_count": len(protocol.get("functional_units", [])),
        "lifecycle_stage_count": len(protocol.get("lifecycle_boundary", {}).get("required_stages", [])),
        "impact_dimension_count": len(protocol.get("impact_vector", [])),
        "synthetic_case_count": len(protocol.get("synthetic_test_cases", [])),
        "source_sha256": hashlib.sha256(raw).hexdigest(),
        "errors": errors,
        "claim_limit": "Protocol consistency only. No product footprint, LCA result, repair/lifetime claim or physical performance is qualified."
    }

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--validate", metavar="PROTOCOL", help="protocol JSON path")
    parser.add_argument("--output", help="optional JSON receipt path")
    parser.add_argument("--test", action="store_true", help="run positive and negative controls")
    args = parser.parse_args()
    if args.test:
        sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tests"))
        import unittest
        from test_culina_lifecycle_service_fu import LifecycleFuTests
        result = unittest.TextTestRunner(verbosity=2).run(
            unittest.defaultTestLoader.loadTestsFromTestCase(LifecycleFuTests)
        )
        return 0 if result.wasSuccessful() else 1
    path = Path(args.validate) if args.validate else Path("benchmarks/culina-reference-kitchen/v0.1/lifecycle-service-fu.json")
    raw = path.read_bytes()
    protocol = json.loads(raw)
    errors = validate(protocol)
    receipt = make_receipt(protocol, errors, raw)
    rendered = json.dumps(receipt, indent=2, sort_keys=True, allow_nan=False) + "\n"
    if args.output:
        Path(args.output).write_text(rendered)
    else:
        print(rendered, end="")
    return 0 if not errors else 1

if __name__ == "__main__":
    raise SystemExit(main())
