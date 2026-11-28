#!/usr/bin/env python3
"""Metadata-only semantic audit for spatial-oracle-ladder-v0.1."""
from __future__ import annotations

import itertools
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "docs/research/spatial-oracle-ladder-v0.1.json"
SCHEMA = ROOT / "docs/research/spatial-oracle-ladder-v0.1.schema.json"


def fail(message: str) -> None:
    raise SystemExit(f"FAIL: {message}")


try:
    data = json.loads(MANIFEST.read_text(encoding="utf-8"))
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as exc:
    fail(f"cannot read manifest/schema: {exc}")

try:
    from jsonschema import Draft202012Validator
except ImportError as exc:
    fail(f"pinned jsonschema dependency is unavailable: {exc}")

try:
    Draft202012Validator.check_schema(schema)
    schema_errors = sorted(
        Draft202012Validator(schema).iter_errors(data),
        key=lambda error: (list(error.path), error.message),
    )
except Exception as exc:  # schema/validator failures must fail closed
    fail(f"JSON Schema validation could not complete: {exc}")

if schema_errors:
    for error in schema_errors:
        fail(f"JSON Schema error at {list(error.path)}: {error.message}")

if data.get("schema_version") != "0.1.0":
    fail("unexpected schema_version")
if data.get("benchmark_id") != "spatial-oracle-ladder-v0.1" or data.get("issue") != 7977:
    fail("benchmark identity does not match issue #7977")
if data.get("status") != "proposed_metadata_only" or data.get("official_spatial_benchmark_score") is not False:
    fail("metadata-only / non-official score boundary changed")

axes = data.get("axes")
axis_order = ["P", "F", "A", "M"]
if not isinstance(axes, list) or [axis.get("id") for axis in axes] != axis_order:
    fail("axis definitions must be unique and ordered P/F/A/M")
for axis in axes:
    if not axis.get("oracle_scope") or not axis.get("oracle_forbidden"):
        fail(f"axis {axis.get('id')} needs both an admitted scope and forbidden information")

factorial = data.get("factorial", {})
if factorial.get("axis_order") != axis_order or factorial.get("condition_count") != 16:
    fail("factorial declaration must be the complete 2^4 design")
conditions = factorial.get("conditions")
if not isinstance(conditions, list) or len(conditions) != 16:
    fail("expected exactly 16 factorial condition templates")

expected_codes = {"".join(bits) for bits in itertools.product("01", repeat=4)}
actual_codes = [case.get("factorial_code") for case in conditions]
if set(actual_codes) != expected_codes or len(set(actual_codes)) != 16:
    fail("conditions must contain every 4-bit P/F/A/M combination exactly once")

seen_ids = set()
for case in conditions:
    cid = case.get("condition_id")
    if not isinstance(cid, str) or cid in seen_ids:
        fail("condition IDs must be non-empty and unique")
    seen_ids.add(cid)
    bits = case["factorial_code"]
    levels = case.get("levels", {})
    if [str(levels.get(axis)) for axis in axis_order] != list(bits):
        fail(f"{cid}: factorial code and axis levels disagree")
    native = bits == "0000"
    if case.get("candidate_leaderboard_eligible") is not native:
        fail(f"{cid}: only the all-native arm may be leaderboard eligible")
    if case.get("oracle_diagnostic_only") is not (not native):
        fail(f"{cid}: oracle conditions must be diagnostic-only")
    expected_oracles = [axis for axis, bit in zip(axis_order, bits) if bit == "1"]
    if case.get("oracle_axes") != expected_oracles:
        fail(f"{cid}: oracle_axes does not match the intervention bits")
    if case.get("fixture_binding_status") != "unbound_until_M1":
        fail(f"{cid}: metadata-only templates must not masquerade as bound episodes")

independence = data.get("axis_independence_contract", {})
for field in ("principle", "P", "F", "A", "M", "non_identifiable"):
    if not isinstance(independence.get(field), str) or len(independence[field]) < 20:
        fail(f"axis-isolation contract missing or underspecified: {field}")
if "same canonical digest" not in independence["M"]:
    fail("M intervention must bind native/oracle reducers to the same upstream bundle")
if "NOT_IDENTIFIABLE" not in independence["non_identifiable"]:
    fail("unavailable upstream bundle identity must remain NOT_IDENTIFIABLE")
if "hidden-world canonical map" not in data["axes"][3]["oracle_forbidden"][1]:
    fail("map oracle must explicitly forbid using hidden-world canonical map to fill upstream gaps")

fixed = data.get("fixed_within_episode_identity_fields", [])
required_fixed = {
    "task_identity", "query_digest", "decision_policy_digest",
    "reasoner_model_and_config_digest", "observation_prefix_digest",
    "decision_cutoff_and_clock_domain", "action_budget",
    "compute_and_latency_budget"
}
if not required_fixed.issubset(set(fixed)):
    fail("paired conditions do not freeze task/query/policy/reasoner/prefix/cutoff/budgets")

lanes = data.get("execution_lanes", {})
if lanes.get("candidate_leaderboard", {}).get("eligible_conditions") != ["SOL001-P0F0A0M0"]:
    fail("candidate leaderboard must contain only the all-native arm")
if lanes.get("oracle_diagnostic", {}).get("eligible_conditions") != "All remaining 15 factorial conditions":
    fail("oracle diagnostic lane declaration changed")

visibility = data.get("candidate_visibility_contract", {})
for field in ("no_future_observations", "no_hidden_world_ids", "no_answer_labels_or_evaluator_partitions"):
    if visibility.get(field) is not True:
        fail(f"candidate visibility boundary missing: {field}")
if visibility.get("missing_reference_measurement") != "NOT_AVAILABLE":
    fail("missing reference measurements must remain NOT_AVAILABLE")

scorecard = data.get("scorecard", {})
if scorecard.get("composite_score") is not False:
    fail("do not collapse the diagnostics into a composite score")
if not scorecard.get("dimensions") or "paired_P_F_A_M_main_effects_and_interactions" not in scorecard["dimensions"]:
    fail("scorecard must retain component effects and interactions")

targets = data.get("competitive_targets", [])
if len(targets) != 9:
    fail("expected nine separate, prospective competitive target families")
target_ids = [target.get("id") for target in targets]
if len(set(target_ids)) != 8:
    fail("competitive target IDs must be unique")
for target in targets:
    if target.get("status") != "prospective_only":
        fail(f"{target.get('id')}: benchmark targets must remain prospective")
    if not target.get("conditions") or not target.get("safeguards"):
        fail(f"{target.get('id')}: targets need matched-protocol conditions and anti-gaming safeguards")
actspace_target = next((t for t in targets if t.get("id") == "ACTSPACE-ACTIVE-001"), None)
if not actspace_target or "selective risk at equal coverage must improve over strongest baseline" not in actspace_target["safeguards"]:
    fail("ActSpace target must qualify evidence-conditioned selective risk, not accuracy alone")
roam_target = next((t for t in targets if t.get("id") == "ROAM-STRICT-001"), None)
if not roam_target or "corroboration coverage must not fall to game the conditional error" not in roam_target["safeguards"]:
    fail("ROAM conditional error target must protect corroboration coverage")
axis_target = next((t for t in targets if t.get("id") == "AXIS-GEO-001"), None)
intel_target = next((t for t in targets if t.get("id") == "AXIS-INTEL-001"), None)
if not axis_target or not any("variance" in s or "noise" in s for s in axis_target["safeguards"]):
    fail("Axis Agent Index comparison must account for uncertainty")
if not intel_target or intel_target.get("current_anchor_pct") != 89 or not any("3.3 points" in s for s in intel_target["safeguards"]):
    fail("Axis Intelligence Index must remain distinct and account for pairwise noise")

rights = data.get("rights_and_custody", {})
if rights.get("scene_media_downloaded") is not False or rights.get("third_party_scene_assets_admitted") is not False:
    fail("unreviewed scene media/assets cannot be admitted")
state = data.get("evaluation_state", {})
for field in ("metadata_integrity_qualified", "synthetic_fixture_rendered", "candidate_native_run", "oracle_diagnostic_run", "heldout_confirmation", "physical_validation"):
    if state.get(field) is not False:
        fail(f"metadata-only manifest cannot claim {field}")
if state.get("manifest_created") is not True:
    fail("manifest_created must be true")

print("OK: 2^4 P/F/A/M condition templates, native/oracle lane separation, fixed paired identities, candidate leakage boundary, scorecard and rights/runtime claim ceiling.")
