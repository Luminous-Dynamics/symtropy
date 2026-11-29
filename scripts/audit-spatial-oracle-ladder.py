#!/usr/bin/env python3
"""Metadata-only semantic audit for spatial-oracle-ladder-v0.1."""
from __future__ import annotations

import copy
import hashlib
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

FIXTURE = ROOT / "docs/research/spatial-oracle-ladder/room-oracle-mini-001.fixture.json"
TRUTH = ROOT / "docs/research/spatial-oracle-ladder/room-oracle-mini-001.evaluator-truth.json"
FIXTURE_SCHEMA = ROOT / "docs/research/spatial-oracle-ladder/room-oracle-mini-001.schema.json"


def canonical_sha256(value: object) -> str:
    encoded = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()


try:
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    truth = json.loads(TRUTH.read_text(encoding="utf-8"))
    fixture_schema = json.loads(FIXTURE_SCHEMA.read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as exc:
    fail(f"cannot read public development fixture/truth/schema: {exc}")

try:
    Draft202012Validator.check_schema(fixture_schema)
    fixture_errors = sorted(
        Draft202012Validator(fixture_schema).iter_errors(fixture),
        key=lambda error: (list(error.path), error.message),
    )
except Exception as exc:
    fail(f"development fixture JSON Schema validation could not complete: {exc}")
if fixture_errors:
    for error in fixture_errors:
        fail(f"development fixture schema error at {list(error.path)}: {error.message}")

if fixture.get("fixture_id") != "ROOM-ORACLE-MINI-001" or fixture.get("classification") != "public_development_only_not_blind":
    fail("development fixture identity/classification changed")
if fixture.get("condition_count") != 16 or len(fixture.get("conditions", [])) != 16:
    fail("ROOM-ORACLE-MINI-001 must contain exactly 16 conditions")
if fixture.get("purpose", "").find("no model is executed") < 0:
    fail("development fixture must state that no model is executed")
if truth.get("fixture_id") != fixture.get("fixture_id") or truth.get("classification") != "public_development_truth_not_blind":
    fail("development truth identity/classification does not match")
if canonical_sha256(truth) != fixture.get("evaluator_truth_sha256"):
    fail("separate evaluator truth digest mismatch")

cases = fixture["conditions"]
codes = [case.get("factorial_code") for case in cases]
expected_fixture_codes = {"".join(bits) for bits in itertools.product("01", repeat=4)}
if len(set(codes)) != 16 or set(codes) != expected_fixture_codes:
    fail("development fixture is not a complete, unique 2^4 factorial")
fixed_identity = fixture.get("fixed_episode_identity")
if not isinstance(fixed_identity, dict):
    fail("fixed episode identity is missing")
if canonical_sha256(fixture.get("conditions", [{}])[0].get("candidate_visible_upstream_bundle", {}).get("raw_observations")) != fixed_identity.get("observation_prefix_digest_sha256"):
    fail("observation prefix digest does not bind the fixed raw observation stream")

case_by_code = {}
for case in cases:
    code = case["factorial_code"]
    if case.get("episode_identity") != fixed_identity:
        fail(f"{case.get('condition_id')}: fixed task/query/model/prefix/cutoff/budget identity drifted")
    if case.get("condition_id") != f"ROOM-ORACLE-MINI-001-P{code[0]}F{code[1]}A{code[2]}M{code[3]}":
        fail(f"{code}: condition ID does not match factorial code")
    bundle = case.get("candidate_visible_upstream_bundle")
    if not isinstance(bundle, dict) or set(bundle) != {"raw_observations", "metric_measurements", "frame_transform", "associations"}:
        fail(f"{code}: unexpected upstream bundle shape")
    digest = canonical_sha256(bundle)
    if case.get("upstream_bundle_sha256") != digest or case.get("evaluator_intervention", {}).get("input_bundle_sha256") != digest:
        fail(f"{code}: canonical upstream bundle digest does not match evaluator control input")
    control = case.get("evaluator_intervention", {})
    if control.get("visibility") != "EVALUATOR_CONTROL_NOT_CANDIDATE_INPUT":
        fail(f"{code}: M control metadata must remain outside candidate-visible input")
    if control.get("execution_status") != "NOT_EXECUTED" or control.get("claims_emitted") != []:
        fail(f"{code}: development template cannot claim a model/reducer result")
    if control.get("implementation_id") != ("reference-map-reducer-v0" if code[3] == "1" else "candidate-map-reducer-v0"):
        fail(f"{code}: M intervention must change only the evaluator-selected reducer identity")
    obs_ids = {row["observation_id"] for row in bundle["raw_observations"]}
    if obs_ids != set(fixed_identity["observation_ids"]):
        fail(f"{code}: source observation identities changed")
    if any(row["capture_time_ms"] > fixed_identity["decision_cutoff_ms"] for row in bundle["raw_observations"]):
        fail(f"{code}: future observation crossed the decision cutoff")
    if any(row["source_observation_id"] not in obs_ids for row in bundle["metric_measurements"]):
        fail(f"{code}: measurement references an unknown source observation")
    if any(not row["candidate_entity_id"].startswith("hyp-") for row in bundle["associations"]):
        fail(f"{code}: association leaks a non-candidate-local identity")
    transform = bundle["frame_transform"]
    if transform.get("direction") != "T_parent_from_child" or transform.get("parent_frame_id") != "world-local" or transform.get("child_frame_id") != "camera-local":
        fail(f"{code}: transform direction/endpoints are not explicit")
    candidate_dump = json.dumps(bundle, sort_keys=True)
    if any(token in candidate_dump.lower() for token in ("world-object-", "answer_label", "evaluator_partition", "oracle", "reference-map")):
        fail(f"{code}: evaluator identity, arm label or answer metadata leaked into candidate bundle")
    case_by_code[code] = case

def without_axis(bundle: dict, axis: str) -> dict:
    clone = copy.deepcopy(bundle)
    field = {"P": "metric_measurements", "F": "frame_transform", "A": "associations"}[axis]
    clone.pop(field)
    return clone

for axis in ("P", "F", "A"):
    other_axes = [item for item in "PFA" if item != axis] + ["M"]
    for values in itertools.product("01", repeat=3):
        held = dict(zip(other_axes, values))
        zero = {**held, axis: "0"}
        one = {**held, axis: "1"}
        code0 = "".join(zero.get(key, "0") for key in "PFAM")
        code1 = "".join(one.get(key, "0") for key in "PFAM")
        left = case_by_code[code0]["candidate_visible_upstream_bundle"]
        right = case_by_code[code1]["candidate_visible_upstream_bundle"]
        if canonical_sha256(without_axis(left, axis)) != canonical_sha256(without_axis(right, axis)):
            fail(f"{axis}: intervention changed non-target upstream fields for {code0}/{code1}")
        field = {"P": "metric_measurements", "F": "frame_transform", "A": "associations"}[axis]
        if canonical_sha256(left[field]) == canonical_sha256(right[field]):
            fail(f"{axis}: intended intervention did not change its declared field for {code0}/{code1}")

# Map reducer contrast: each native/reference pair must consume the exact same P/F/A bundle.
for p, f, a in itertools.product("01", repeat=3):
    native = case_by_code[f"{p}{f}{a}0"]
    reference = case_by_code[f"{p}{f}{a}1"]
    if native["candidate_visible_upstream_bundle"] != reference["candidate_visible_upstream_bundle"]:
        fail(f"M: reducer contrast changes its upstream evidence bundle for P/F/A={p}{f}{a}")
    if native["upstream_bundle_sha256"] != reference["upstream_bundle_sha256"]:
        fail(f"M: reducer contrast has different upstream digests for P/F/A={p}{f}{a}")
    if native["evaluator_intervention"]["implementation_id"] == reference["evaluator_intervention"]["implementation_id"]:
        fail(f"M: evaluator-selected reducer implementation did not change for P/F/A={p}{f}{a}")
    if native["evaluator_intervention"]["visibility"] != "EVALUATOR_CONTROL_NOT_CANDIDATE_INPUT" or reference["evaluator_intervention"]["visibility"] != "EVALUATOR_CONTROL_NOT_CANDIDATE_INPUT":
        fail(f"M: intervention labels must not enter candidate-visible input for P/F/A={p}{f}{a}")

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
if len(targets) != 12:
    fail("expected twelve separate, prospective competitive target families")
target_ids = [target.get("id") for target in targets]
if len(set(target_ids)) != 12:
    fail("competitive target IDs must be unique")
for target in targets:
    if target.get("status") != "prospective_only":
        fail(f"{target.get('id')}: benchmark targets must remain prospective")
    if not target.get("conditions") or not target.get("safeguards"):
        fail(f"{target.get('id')}: targets need matched-protocol conditions and anti-gaming safeguards")
actspace_target = next((t for t in targets if t.get("id") == "ACTSPACE-ACTIVE-001"), None)
if not actspace_target or not any("correct rejection on masked-unanswerable questions >= 80%" in item for item in actspace_target["safeguards"]):
    fail("ActSpace target must require evidence-conditioned rejection on unanswerable questions")
if not any("answer coverage on answerable questions >= 80%" in item for item in actspace_target["safeguards"]):
    fail("ActSpace target must preserve answer coverage while improving abstention")
if not any("knowingly unsupported guesses <= 2%" in item for item in actspace_target["safeguards"]):
    fail("ActSpace target must directly bound guesses after admitting decisive evidence was not seen")
if not any("AR" in item and "Sel" in item and "Rej" in item for item in actspace_target["safeguards"]):
    fail("ActSpace target must report answer rate, selective accuracy and rejection separately")
if not any("active minus same-model, same-budget RW-40 >= 6 percentage points" in item for item in actspace_target["safeguards"]):
    fail("ActSpace target must beat its same-budget random-walk reference")
if not any("active minus same-model memory-matched RW-8 >= 15 percentage points" in item for item in actspace_target["safeguards"]):
    fail("ActSpace target must beat its memory-matched random-walk reference")
if actspace_target.get("current_anchor_pct") != 74 or actspace_target.get("target_pct") != 80:
    fail("ActSpace active-score anchor/target must remain tied to its strongest current protocol row")
roam_target = next((t for t in targets if t.get("id") == "ROAM-STRICT-001"), None)
if not roam_target or "corroboration coverage must not fall to game the conditional error" not in roam_target["safeguards"]:
    fail("ROAM conditional error target must protect corroboration coverage")
split_geometry = next((t for t in targets if t.get("id") == "SPLIT-GEOMETRY-001"), None)
if not split_geometry or split_geometry.get("current_anchor_value") != 0.46 or split_geometry.get("target_value_max") != 0.35:
    fail("SPLIT geometry target must bind the 0.46 m metric baseline and a stricter prospective bound")
if not any("tail error" in s and "unobservable cases" in s for s in split_geometry["safeguards"]):
    fail("SPLIT geometry target must prevent median-only / observability gaming")
split_efficiency = next((t for t in targets if t.get("id") == "SPLIT-EFFICIENCY-001"), None)
if not split_efficiency or split_efficiency.get("current_anchor_pct") != 75.9:
    fail("SPLIT efficiency comparator must bind the reported matched-analysis accuracy")
if split_efficiency.get("secondary_target", {}).get("target", {}).get("cost_usd_max") > 0.0729:
    fail("SPLIT cost target must not exceed the declared 20% reduction envelope")
if not any("all-in cost" in s for s in split_efficiency.get("safeguards", [])):
    fail("SPLIT efficiency must include all-in tool cost")
spacecast_target = next((t for t in targets if t.get("id") == "SPACECAST-PRED-001"), None)
if not spacecast_target or spacecast_target.get("current_anchor_pct") != 65.7 or spacecast_target.get("target_pct") != 70.0:
    fail("SpaceCast target must bind the fine-tuned in-domain baseline and a distinct prospective target")
if not any("OOD macro average >=45.0" in s for s in spacecast_target["safeguards"]):
    fail("SpaceCast target must protect out-of-domain transfer")
if not any("preserved-relation" in s for s in spacecast_target["safeguards"]):
    fail("SpaceCast target must protect relation-preservation controls")

axis_target = next((t for t in targets if t.get("id") == "AXIS-GEO-001"), None)
intel_target = next((t for t in targets if t.get("id") == "AXIS-INTEL-001"), None)
if not axis_target or axis_target.get("current_anchor_pct") != 86 or axis_target.get("target_pct") != 91 or not any("3.3 points" in s for s in axis_target["safeguards"]):
    fail("Axis Agent Index comparison must use the current 86 anchor and a target beyond task-sampling noise")
if not intel_target or intel_target.get("current_anchor_pct") != 88.7 or intel_target.get("target_pct") != 94 or not any("3.3 points" in s for s in intel_target["safeguards"]):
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

print("OK: 2^4 P/F/A/M metadata; 16-case public fixture; truth digest; P/F/A single-axis contrasts; M same-bundle reducer contrasts; candidate leakage/cutoff; target safeguards; rights/runtime claim ceiling.")
