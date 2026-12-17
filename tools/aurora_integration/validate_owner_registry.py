#!/usr/bin/env python3
"""Fail-closed canonical-owner and claim-boundary validator (stdlib only)."""
from __future__ import annotations
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "docs/tech/aurora-canonical-owner-registry-v0.1.json"
EXPECTED = {
    "eclss_supportability",
    "orbital_servicing_and_isam",
    "fluid_transfer_and_thermofluid",
    "repair_and_serviceability",
    "manufacturing_capacity_and_feasibility",
    "evidence_provenance_and_independence",
    "state_observation_and_identity",
    "safe_active_diagnosis",
    "mission_economics_and_logistics",
    "orbital_manufacturing_and_structural_acceptance",
    "habitat_bim_and_human_factors",
    "spatial_context",
    "experimental_energy_and_propulsion",
    "bioregenerative_facility_loop",
    "resource_to_product_and_energy_to_service",
    "no_resupply_continuity",
}
ALLOWED_ROLES = {
    "consume_and_integrate",
    "bounded_decision_support_only",
    "research_only_zero_operational_credit",
}


def load():
    with REGISTRY.open("r", encoding="utf-8") as f:
        return json.load(f)


def validate(data: dict) -> list[str]:
    errors: list[str] = []
    if data.get("schema_version") != "aurora-canonical-owner-registry-v0.1":
        errors.append("unknown schema_version")
    if data.get("programme_id") != "AURORA-EXPEDITION-INTEGRATION-001":
        errors.append("wrong programme_id")
    owners = data.get("owners")
    if not isinstance(owners, list):
        return errors + ["owners must be an array"]
    domains = [x.get("domain") for x in owners if isinstance(x, dict)]
    if len(domains) != len(set(domains)):
        errors.append("duplicate owner domain")
    if set(domains) != EXPECTED:
        errors.append(f"owner domains differ: missing={sorted(EXPECTED-set(domains))}, extra={sorted(set(domains)-EXPECTED)}")
    by_domain = {x.get("domain"): x for x in owners if isinstance(x, dict)}
    for item in owners:
        if not isinstance(item, dict):
            errors.append("owner entry must be an object")
            continue
        domain = item.get("domain", "<unknown>")
        if not item.get("canonical_owner") or item.get("canonical_owner") == "AURORA":
            errors.append(f"{domain}: missing or prohibited AURORA subsystem owner")
        if item.get("aurora_role") not in ALLOWED_ROLES:
            errors.append(f"{domain}: invalid AURORA role")
        if item.get("duplicate_engine_prohibited") is not True:
            errors.append(f"{domain}: duplicate domain engine must be prohibited")
        if not item.get("references") or any(not isinstance(r, str) or not r.strip() for r in item.get("references", [])):
            errors.append(f"{domain}: owner references must be nonempty")
        for field in ("evidence_boundary", "claim_ceiling", "observed_maturity"):
            if not isinstance(item.get(field), str) or len(item[field].strip()) < 3:
                errors.append(f"{domain}: {field} is required")
    policy = data.get("global_claim_policy", {})
    invariants = {
        "aurora_owns_mission_integration_only": True,
        "duplicate_domain_engines_permitted": False,
        "provenance_is_physical_truth": False,
        "state_graph_is_physical_truth": False,
        "diagnostic_plan_is_actuation_authority": False,
        "resource_arithmetic_establishes_flight_feasibility": False,
        "unqualified_biological_eclss_crew_safety_credit": "zero",
        "spark_exodus_operational_propulsion_credit": "zero_until_independently_validated",
    }
    for key, expected in invariants.items():
        if policy.get(key) != expected:
            errors.append(f"global claim policy violation: {key}")
    eclss = by_domain.get("eclss_supportability", {})
    if eclss.get("canonical_owner") != "Symtropy" or "issue#4298" not in eclss.get("references", []):
        errors.append("ECLSS must consume Symtropy #4298")
    provenance = by_domain.get("evidence_provenance_and_independence", {})
    if provenance.get("canonical_owner") != "Mycelix":
        errors.append("evidence provenance/independence must remain Mycelix-owned")
    diagnosis = by_domain.get("safe_active_diagnosis", {})
    if diagnosis.get("canonical_owner") != "Symthaea" or diagnosis.get("aurora_role") != "bounded_decision_support_only":
        errors.append("safe diagnosis must remain bounded Symthaea decision support")
    propulsion = by_domain.get("experimental_energy_and_propulsion", {})
    if propulsion.get("aurora_role") != "research_only_zero_operational_credit":
        errors.append("experimental propulsion must receive zero operational credit")
    spatial = by_domain.get("spatial_context", {})
    if spatial.get("repository") is not None:
        errors.append("unverified Sol-Atlas repository locator must remain null")
    return errors


def main() -> int:
    errors = validate(load())
    if errors:
        for error in errors:
            print(f"FAIL: {error}")
        return 1
    print("PASS: canonical owner uniqueness, required domains and claim boundaries")
    print(f"owners={len(EXPECTED)}; duplicate_domain_engines=prohibited; experimental_propulsion_credit=zero")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
