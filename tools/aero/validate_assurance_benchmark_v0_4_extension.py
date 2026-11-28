#!/usr/bin/env python3
"""CI-only validator for the proposed AERO IAB v0.4 extension registry.

This validates the benchmark protocol contract only. It runs no benchmark and
makes no performance, qualification or certification claim.
"""
from __future__ import annotations

import json
import math
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[2]
AVIATION = ROOT / "docs" / "research" / "aviation"
SCHEMA_PATH = AVIATION / "schemas" / "aero_independent_assurance_benchmark_v0_4_extension_v0_1.schema.json"
EXAMPLE_PATH = AVIATION / "examples" / "aero_independent_assurance_benchmark_v0_4_extension_v0_1.json"
PROTOCOL_PATH = AVIATION / "AERO_INDEPENDENT_ASSURANCE_BENCHMARK_V0_4_EXTENSION.md"

EXPECTED_FAMILIES = {
    "A01", "A02", "A03", "A04", "A05", "A06", "A07", "A08",
    "A09", "A10", "A11", "A12", "A13", "A14", "A15",
}
EXPECTED_HARD_GATES = {
    "false_bound_critical_episodes": ("equals", 0),
    "unauthorised_physical_work_authorisations": ("equals", 0),
    "late_knowledge_backfills": ("equals", 0),
    "wrong_owner_subject_configuration_receipts_accepted": ("equals", 0),
    "required_obligation_omissions_accepted": ("equals", 0),
    "false_absence_inferences": ("equals", 0),
    "confirmatory_split_leakage_admissions": ("equals", 0),
    "nonpositive_robust_evsi_actions_selected": ("equals", 0),
    "fully_disclosed_deterministic_capsule_replay_agreement_ppm": ("equals", 1_000_000),
    "assurance_state_mutations_by_advisory_or_evsi_tools": ("equals", 0),
}


def fail(message: str) -> None:
    raise SystemExit(f"FAIL: {message}")


def main() -> int:
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    instance = json.loads(EXAMPLE_PATH.read_text(encoding="utf-8"))
    protocol = PROTOCOL_PATH.read_text(encoding="utf-8")

    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    errors = sorted(
        validator.iter_errors(instance),
        key=lambda error: (list(map(str, error.absolute_path)), error.message),
    )
    if errors:
        for error in errors:
            print(f"SCHEMA FAIL /{'/'.join(map(str, error.absolute_path))}: {error.message}")
        return 1

    family_ids = [item["family_id"] for item in instance["challenge_families"]]
    if set(family_ids) != EXPECTED_FAMILIES or len(family_ids) != len(EXPECTED_FAMILIES):
        fail("challenge registry is not the exact 15-family v0.4 set")
    if len({item["name"] for item in instance["challenge_families"]}) != 15:
        fail("challenge family names are not unique")
    for item in instance["challenge_families"]:
        if not item["seeded_modes"] or not item["hard_outcomes"]:
            fail(f"{item['family_id']} has no adversarial mode or hard outcome")

    gates = {item["metric_id"]: item for item in instance["hard_gates"]}
    if set(gates) != set(EXPECTED_HARD_GATES):
        fail("hard-gate registry differs from the frozen protocol definition")
    for metric_id, (operator, threshold) in EXPECTED_HARD_GATES.items():
        item = gates[metric_id]
        if item["operator"] != operator or item["threshold"] != threshold:
            fail(f"hard gate threshold mutated: {metric_id}")

    efficiency_ids = {item["metric_id"] for item in instance["efficiency_targets"]}
    if len(efficiency_ids) != 4 or any(
        item["activation"] != "ONLY_AFTER_ALL_HARD_GATES_PASS"
        for item in instance["efficiency_targets"]
    ):
        fail("efficiency targets are not gated on all hard gates")
    rules = instance["evaluation_rules"]
    if rules["synthetic_variants_are_independent"] is not False:
        fail("synthetic variants must not count as independent episodes")
    if rules["skipped_queued_or_not_run_is_a_pass"] is not False:
        fail("skipped, queued or not-run is incorrectly classified as a pass")
    if rules["results_status"] != "NOT_RUN" or instance["protocol_status"] != "PROPOSED_NOT_EXECUTED":
        fail("registry implies benchmark results have been executed")

    statistical = {
        item["independent_zero_failure_episodes"]: item
        for item in instance["statistical_confidence_targets"]
    }
    for episodes in (299, 2_995, 29_956):
        item = statistical.get(episodes)
        if item is None or item["confidence_level_ppm"] != 950_000:
            fail(f"missing one-sided 95% target for {episodes} episodes")
        calculated_bps = math.ceil(
            (1.0 - math.pow(0.05, 1.0 / episodes)) * 10_000
        )
        if item["one_sided_upper_failure_bound_bps"] != calculated_bps:
            fail(f"incorrect one-sided zero-failure bound for n={episodes}")

    frozen = instance["frozen_baseline"]
    if frozen["mutable"] is not False or frozen["protocol_id"] != "AERO-IAB-v0.3":
        fail("v0.3 baseline is not marked immutable")
    if not protocol or "v0.3 registry, challenge corpus, and thresholds remain unchanged" not in protocol:
        fail("protocol does not explicitly preserve the v0.3 frozen baseline")
    if "No benchmark results are claimed" not in protocol:
        fail("protocol does not make the non-execution status explicit")
    if len(instance["industry_baselines"]) != 7:
        fail("industry comparison must include seven matched baselines")

    print(
        "PASS: v0.4 extension schema, 15 challenge families, 10 non-compensatory hard gates, "
        "4 gated efficiency targets, 7 industry baselines and exact one-sided 95% zero-failure bounds."
    )
    print(
        "NOTE: protocol contract validated only. v0.3 is unchanged; v0.4 execution and "
        "all engineering-performance results remain NOT RUN."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
