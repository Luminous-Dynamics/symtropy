from __future__ import annotations

import hashlib
import json
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import core
import compare

PNG_1X1 = (
    b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01"
    b"\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\x0bIDAT"
    b"\x08\xd7c\xf8\xcf\xc0\xf0\x1f\x00\x05\x00\x01\xff\x89\x99="
    b"\x1d\x00\x00\x00\x00IEND\xaeB`\x82"
)


class ComparatorTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        (self.root / "evidence").mkdir()
        self.artifact_counter = 0

    def tearDown(self) -> None:
        self.temp.cleanup()

    def artifact(self, kind: str, data: bytes, media_type: str = "application/json", visibility: str = "owner_internal") -> dict[str, Any]:
        self.artifact_counter += 1
        name = f"evidence/artifact-{self.artifact_counter}.bin"
        path = self.root / name
        path.write_bytes(data)
        return {
            "artifact_id": f"artifact-{self.artifact_counter}",
            "kind": kind,
            "uri": name,
            "sha256": hashlib.sha256(data).hexdigest(),
            "media_type": media_type,
            "visibility": visibility,
        }

    def manifest(self, run_id: str, *, intervention: bool = False, image: bool = False) -> dict[str, Any]:
        qualification = self.artifact("checkpoint", b"qualified initial-state receipt")
        profile = self.artifact("observation_profile", b"camera profile", visibility="public_metadata")
        budget = self.artifact("budget_profile", b"matched budget")
        scenario_ref = self.artifact("scenario", b"corridor fixture revision 1")
        state_ref = self.artifact("initial_state", b"world-start state bytes")
        build_ref = self.artifact("build", b"build receipt bytes")
        physics_ref = self.artifact("physics_profile", b"physics settings bytes")
        toolchain_ref = self.artifact("toolchain_lock", b"Cargo.lock fixture bytes")
        schedule_ref = self.artifact("observation_schedule", b"observation schedule bytes")
        candidate_refs = []
        artifacts = [scenario_ref, state_ref, build_ref, physics_ref, toolchain_ref, schedule_ref]
        if image:
            frame = self.artifact("render_capture", PNG_1X1, "image/png", "candidate_visible")
            candidate_refs.append(frame)
            artifacts.append(frame)
        else:
            obs = self.artifact("other", b"candidate observations", "application/octet-stream", "candidate_visible")
            candidate_refs.append(obs)
        intervention_ref = self.artifact("intervention", b"open door intervention") if intervention else None
        causal_ref = self.artifact("causal_contract", b"declared causal contract") if intervention else None
        return {
            "schema_version": "0.1",
            "experiment_id": "fixture-experiment",
            "run_id": run_id,
            "parent_run_id": None,
            "scenario": {
                "scenario_id": "corridor-01", "revision": "1", "family_id": "corridor-family",
                "content_digest": scenario_ref["sha256"], "generator_digest": None,
            },
            "execution": {"status": "complete", "started_at": None, "finished_at": None, "exit_code": 0, "disposition_reason": None},
            "build": {
                "source_commit": "a" * 40, "build_digest": build_ref["sha256"], "target": "x86_64-unknown-linux-gnu",
                "engine": {"name": "Bevy", "version": "0.19.0"},
                "physics": {"name": "Rapier", "version": "0.30.0", "settings_digest": physics_ref["sha256"]},
                "toolchain": {"compiler": "rustc", "version": "1.96.0", "lockfile_digest": toolchain_ref["sha256"]},
            },
            "initial_state": {
                "mode": "checkpoint", "identity": "world-start-001", "state_digest": state_ref["sha256"],
                "qualification_status": "qualified", "qualification_ref": qualification,
            },
            "policy": {
                "kind": "none", "revision": "no-policy", "policy_artifact_ref": None,
                "recurrent_state_digest": None,
                "candidate_input_privileges": ["declared_observations", "public_action_schema"],
            },
            "observation": {
                "profile_ref": profile, "schedule_digest": schedule_ref["sha256"],
                "candidate_input_refs": candidate_refs, "evaluator_only_refs": [],
            },
            "intervention": {
                "kind": "environment" if intervention else "none",
                "declaration_ref": intervention_ref,
                "changed_input_digest": "7" * 64 if intervention else None,
                "causal_contract_ref": causal_ref,
                "action_space_ref": None,
            },
            "randomness": {
                "mode": "none", "namespace": None, "coupling_status": "not_paired",
                "coupling_profile_ref": None, "draw_ledger_ref": None,
            },
            "fidelity": {"status": "unknown", "profile_ref": None, "validity_domain_ref": None, "out_of_domain_policy": "flag"},
            "budget": {"profile_ref": budget, "training_data_ref": None, "resource_receipt_ref": None},
            "artifacts": artifacts + [self.artifact("evaluation_report", b"metric evaluation result", visibility="owner_internal")],
            "claims": [],
        }

    def write_manifest(self, name: str, value: dict[str, Any]) -> str:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value, sort_keys=True), encoding="utf-8")
        return name

    def compare(self, left: dict[str, Any], right: dict[str, Any], metric: str = "task-success") -> dict[str, Any]:
        left_name = self.write_manifest("runs/left.json", left)
        right_name = self.write_manifest("runs/right.json", right)
        return compare.compare_files(self.root, left_name, right_name, [metric])

    def add_action_prediction(self, manifest: dict[str, Any], data: bytes | None = None, visibility: str = "candidate_visible") -> None:
        action_space = manifest["intervention"]["action_space_ref"]
        if data is None:
            payload = {
                "schema_version": "0.1",
                "run_id": manifest["run_id"],
                "model_id": "fixture-model",
                "model_digest": "a" * 64,
                "action_space_digest": action_space["sha256"],
                "utility_metric_id": "task-utility",
                "decisions": [{
                    "decision_id": "decision-001",
                    "observation_prefix_digest": "b" * 64,
                    "candidate_set_digest": "c" * 64,
                    "actions": [
                        {"action_id": "action-left", "predicted_utility": 0.25},
                        {"action_id": "action-right", "predicted_utility": 0.75},
                    ],
                }],
            }
            data = json.dumps(payload, sort_keys=True).encode("utf-8")
        manifest["artifacts"].append(
            self.artifact("action_prediction", data, "application/json", visibility)
        )

    def test_task_success_pair_is_comparable_with_declared_intervention(self) -> None:
        report = self.compare(self.manifest("left"), self.manifest("right", intervention=True))
        self.assertEqual(report["metrics"][0]["disposition"], "COMPARABLE")
        self.assertEqual(report["metrics"][0]["causal_delta"][0]["category"], "declared_intervention")
        self.assertEqual(report["left_manifest_ref"]["kind"], "run_manifest")
        self.assertEqual(len(report["left_manifest_ref"]["sha256"]), 64)

    def test_declared_intervention_evidence_kind_is_allowed_by_pair_schema(self) -> None:
        schema = json.loads(compare.PAIR_SCHEMA.read_text(encoding="utf-8"))
        allowed = schema["$defs"]["evidenceRef"]["properties"]["kind"]["enum"]
        self.assertIn("intervention", allowed)
        report = self.compare(self.manifest("left"), self.manifest("right", intervention=True))
        causal_ref = report["metrics"][0]["causal_delta"][0]["evidence_ref"]
        self.assertIsInstance(causal_ref, dict)
        self.assertEqual(causal_ref["kind"], "intervention")


    def test_manifest_parser_rejects_duplicate_keys_and_non_finite_numbers(self) -> None:
        cases = (
            b'{"run_id":"left","run_id":"attacker-controlled"}',
            b'{"score":NaN}',
            b'{"score":Infinity}',
            b'{"score":-Infinity}',
        )
        for index, payload in enumerate(cases):
            with self.subTest(index=index):
                path = self.root / f"runs/strict-json-{index}.json"
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(payload)
                with self.assertRaises(core.ComparatorError):
                    core.load_json_file(path, core.MAX_MANIFEST_BYTES, self.root)

    def test_complete_run_requires_explicit_zero_exit_code(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["execution"]["exit_code"] = None
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("exit_code=None" in reason for reason in result["reasons"]))

    def test_budget_profile_reference_requires_budget_profile_kind(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["budget"]["profile_ref"]["kind"] = "other"
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("budget.profile_ref has evidence kind" in reason for reason in result["reasons"]))

    def test_scenario_digest_must_bind_to_typed_scenario_artifact(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["scenario"]["content_digest"] = "0" * 64
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("scenario.content_digest does not match" in reason for reason in result["reasons"]))

    def test_build_mismatch_is_non_comparable(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        right["build"]["engine"]["version"] = "0.20.0"
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "NON_COMPARABLE")
        self.assertTrue(any("build.engine.version" in reason for reason in result["reasons"]))

    def test_metric_rejects_scope_outside_its_contract(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        result = compare.compare_files(self.root, self.write_manifest("runs/a.json", left), self.write_manifest("runs/b.json", right), ["task-success"], {"task-success": "cross_platform"})["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("scope" in reason for reason in result["reasons"]))

    def test_unqualified_initial_state_is_unsupported(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["initial_state"]["qualification_status"] = "unknown"
        left["initial_state"]["qualification_ref"] = None
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")

    def test_duplicate_reference_does_not_hash_or_budget_the_same_artifact_twice(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        original = core.sha256_file
        with patch("core.sha256_file", wraps=original) as baseline_hasher:
            self.compare(left, right)
        baseline_calls = baseline_hasher.call_count

        left["artifacts"].append(left["budget"]["profile_ref"])
        with patch("core.sha256_file", wraps=original) as duplicate_hasher:
            self.compare(left, right)
        self.assertEqual(duplicate_hasher.call_count, baseline_calls)

    def test_corrupt_artifact_digest_is_invalid(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["budget"]["profile_ref"]["sha256"] = "0" * 64
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("SHA-256 mismatch" in reason for reason in result["reasons"]))

    def test_path_traversal_is_invalid(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["budget"]["profile_ref"]["uri"] = "../outside.json"
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("unsafe artifact path" in reason for reason in result["reasons"]))

    def test_repeated_separator_path_is_invalid(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["budget"]["profile_ref"]["uri"] = "evidence//artifact-3.bin"
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("unsafe artifact path" in reason for reason in result["reasons"]))

    def test_cli_writes_atomic_report_and_returns_comparability_exit_code(self) -> None:
        with tempfile.TemporaryDirectory() as output_dir:
            output = Path(output_dir) / "comparison.json"
            report = {
                "schema_version": "0.1",
                "comparison_id": "comparison-fixture",
                "left_run_id": "left",
                "right_run_id": "right",
                "auditor": {"name": "test", "version": "0.1", "build_digest": "a" * 64},
                "left_manifest_ref": {
                    "artifact_id": "left", "kind": "run_manifest", "uri": "runs/left.json",
                    "sha256": "b" * 64, "media_type": "application/json", "visibility": "owner_internal",
                },
                "right_manifest_ref": {
                    "artifact_id": "right", "kind": "run_manifest", "uri": "runs/right.json",
                    "sha256": "c" * 64, "media_type": "application/json", "visibility": "owner_internal",
                },
                "metrics": [{"metric_id": "task-success", "disposition": "COMPARABLE"}],
            }
            with patch("compare.compare_files", return_value=report):
                exit_code = compare.main([
                    "--evidence-root", str(self.root), "--left", "runs/left.json",
                    "--right", "runs/right.json", "--metric", "task-success", "--out", str(output),
                ])
            self.assertEqual(exit_code, 0)
            self.assertEqual(json.loads(output.read_text(encoding="utf-8")), report)
            self.assertEqual(list(output.parent.glob("*.tmp")), [])

    def test_cli_refuses_output_inside_immutable_evidence_root(self) -> None:
        output = self.root / "reports" / "comparison.json"
        report = {
            "schema_version": "0.1",
            "comparison_id": "comparison-fixture",
            "left_run_id": "left",
            "right_run_id": "right",
            "auditor": {"name": "test", "version": "0.1", "build_digest": "a" * 64},
            "left_manifest_ref": {
                "artifact_id": "left", "kind": "run_manifest", "uri": "runs/left.json",
                "sha256": "b" * 64, "media_type": "application/json", "visibility": "owner_internal",
            },
            "right_manifest_ref": {
                "artifact_id": "right", "kind": "run_manifest", "uri": "runs/right.json",
                "sha256": "c" * 64, "media_type": "application/json", "visibility": "owner_internal",
            },
            "metrics": [{"metric_id": "task-success", "disposition": "COMPARABLE"}],
        }
        with patch("compare.compare_files", return_value=report):
            exit_code = compare.main([
                "--evidence-root", str(self.root), "--left", "runs/left.json",
                "--right", "runs/right.json", "--metric", "task-success", "--out", str(output),
            ])
        self.assertEqual(exit_code, 2)
        self.assertFalse(output.exists())

    def test_comparator_build_digest_binds_cli_module(self) -> None:
        source = Path(compare.__file__).with_name("core.py").read_text(encoding="utf-8")
        self.assertIn('with_name("compare.py")', source)
        self.assertEqual(len(compare.comparator_build_digest()), 64)

    def test_demo_fixture_bundle_verifies_and_compares_end_to_end(self) -> None:
        fixture_root = Path(compare.__file__).parent / "fixtures" / "paired-corridor"
        report = compare.compare_files(
            fixture_root, "control.json", "intervention.json", ["task-success"]
        )
        metric = report["metrics"][0]
        self.assertEqual(metric["disposition"], "COMPARABLE")
        self.assertEqual(metric["causal_delta"][0]["category"], "declared_intervention")
        self.assertEqual(report["left_run_id"], "paired-corridor-control")
        self.assertEqual(report["right_run_id"], "paired-corridor-intervention")



    def test_remote_artifact_uri_is_unsupported_without_network_access(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        left["budget"]["profile_ref"]["uri"] = "https://example.invalid/budget.json"
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("non-local artifact URI" in reason for reason in result["reasons"]))

    def test_render_context_does_not_claim_pixel_equality(self) -> None:
        left = self.manifest("left", image=True)
        right = self.manifest("right", image=True, intervention=True)
        result = self.compare(left, right, "render-context")["metrics"][0]
        self.assertEqual(result["disposition"], "COMPARABLE")
        self.assertIn("does not decode images", result["claim_ceiling"])

    def test_render_context_rejects_missing_capture_reference(self) -> None:
        result = self.compare(self.manifest("left"), self.manifest("right"), "render-context")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")

    def test_render_context_requires_candidate_visible_captures(self) -> None:
        left = self.manifest("left", image=True)
        right = self.manifest("right", image=True)
        left["observation"]["candidate_input_refs"][0]["visibility"] = "public_metadata"
        right["observation"]["candidate_input_refs"][0]["visibility"] = "public_metadata"
        result = self.compare(left, right, "render-context")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")

    def test_task_success_rejects_candidate_visible_evaluation_report(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        report = next(ref for ref in left["artifacts"] if ref["kind"] == "evaluation_report")
        report["visibility"] = "candidate_visible"
        result = self.compare(left, right, "task-success")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("evaluation_report is candidate-visible" in reason for reason in result["reasons"]))

    def test_action_utility_rejects_privileged_policy_inputs(self) -> None:
        left, right = self.manifest("left"), self.manifest("right", intervention=True)
        # Make both branches explicit candidate actions for this test, while
        # retaining the privileged-input violation as the only intended failure.
        left["intervention"] = right["intervention"].copy()
        left["intervention"]["declaration_ref"] = self.artifact("intervention", b"left action")
        left["intervention"]["changed_input_digest"] = "8" * 64
        shared_causal = self.artifact("causal_contract", b"shared action contract")
        left["intervention"]["causal_contract_ref"] = shared_causal
        right["intervention"]["causal_contract_ref"] = shared_causal
        right["intervention"]["kind"] = "action"
        left["intervention"]["kind"] = "action"
        shared_action_space = self.artifact("action_schema", b"same action interface", visibility="candidate_visible")
        left["intervention"]["action_space_ref"] = shared_action_space
        right["intervention"]["action_space_ref"] = shared_action_space
        for item in (left, right):
            self.add_action_prediction(item)
            item["policy"]["candidate_input_privileges"].append("evaluator_truth")
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("evaluator_truth" in reason for reason in result["reasons"]))

    def test_physical_metric_requires_qualified_fidelity_and_measurements(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        result = self.compare(left, right, "physical-fidelity")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")

    def test_physical_fidelity_rejects_public_measurement_artifacts(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item, engine in ((left, "Isaac Sim"), (right, "Genesis")):
            item["fidelity"] = {
                "status": "qualified",
                "profile_ref": self.artifact("fidelity_profile", b"profile"),
                "validity_domain_ref": self.artifact("fidelity_domain", b"domain"),
                "out_of_domain_policy": "reject",
            }
            item["artifacts"].append(self.artifact("measurement", b"physical measurement", "application/octet-stream", "public_metadata"))
            item["artifacts"].append(self.artifact("simulation_output", (engine + " result").encode(), "application/octet-stream"))
            item["build"]["engine"]["name"] = engine
        result = self.compare(left, right, "physical-fidelity")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("not confined" in reason for reason in result["reasons"]))

    def test_replay_metric_rejects_sequential_prng_assumption(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item in (left, right):
            item["randomness"] = {
                "mode": "sequential_stream", "namespace": "same-seed",
                "coupling_status": "branch_local", "coupling_profile_ref": None, "draw_ledger_ref": None,
            }
            item["artifacts"].append(self.artifact("execution_trace", b"trace"))
        result = self.compare(left, right, "replay-equivalence")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")

    def test_symlinked_artifact_is_invalid(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        target = self.root / "evidence" / "target.json"
        target.write_bytes(b"valid")
        link = self.root / "evidence" / "link.json"
        try:
            link.symlink_to(target)
        except (OSError, NotImplementedError) as exc:
            self.skipTest(f"symlink creation is unavailable on this runner: {exc}")
        left["budget"]["profile_ref"]["uri"] = "evidence/link.json"
        left["budget"]["profile_ref"]["sha256"] = hashlib.sha256(b"valid").hexdigest()
        result = self.compare(left, right)["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("symlinked" in reason for reason in result["reasons"]))

    def test_symlink_swap_after_resolution_is_rejected(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        uri = left["budget"]["profile_ref"]["uri"]
        path = core.safe_relative_file(self.root, uri, limit=core.MAX_EVIDENCE_BYTES)
        outside = self.root / "outside-artifact.bin"
        outside.write_bytes(b"valid")
        self.addCleanup(lambda: outside.unlink(missing_ok=True))
        path.unlink()
        try:
            path.symlink_to(outside)
        except (OSError, NotImplementedError) as exc:
            self.skipTest(f"symlink creation is unavailable on this runner: {exc}")
        with self.assertRaises(core.ComparatorError):
            core.sha256_file(path, core.MAX_EVIDENCE_BYTES, self.root)

    def test_parent_symlink_swap_after_resolution_is_rejected(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        uri = left["budget"]["profile_ref"]["uri"]
        path = core.safe_relative_file(self.root, uri, limit=core.MAX_EVIDENCE_BYTES)
        evidence_dir = self.root / "evidence"
        backup_dir = self.root / "evidence-original"
        outside_dir = self.root / "outside-directory"
        outside_dir.mkdir()
        (outside_dir / path.name).write_bytes(path.read_bytes())
        self.addCleanup(lambda: __import__("shutil").rmtree(outside_dir, ignore_errors=True))
        evidence_dir.rename(backup_dir)
        try:
            evidence_dir.symlink_to(outside_dir, target_is_directory=True)
        except (OSError, NotImplementedError) as exc:
            backup_dir.rename(evidence_dir)
            self.skipTest(f"directory symlink creation is unavailable on this runner: {exc}")
        with self.assertRaises(core.ComparatorError):
            core.sha256_file(path, core.MAX_EVIDENCE_BYTES, self.root)

    def test_action_utility_accepts_distinct_declared_actions_without_privilege_leaks(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"candidate-action-left"), (right, b"candidate-action-right")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared action contract")
        action_space = self.artifact("action_schema", b"same action interface", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "COMPARABLE")

    def test_action_utility_requires_candidate_visible_predictions(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
        left["artifacts"] = [ref for ref in left["artifacts"] if ref["kind"] != "action_prediction"]
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("candidate-visible action_prediction" in reason for reason in result["reasons"]))

    def test_action_utility_rejects_evaluator_only_action_predictions(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item, visibility="evaluator_only")
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("must remain candidate-visible" in reason for reason in result["reasons"]))

    def test_action_prediction_rejects_malformed_json(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item, data=b"{not-json")
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")

    def test_action_prediction_rejects_run_id_mismatch(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
        prediction = next(ref for ref in left["artifacts"] if ref["kind"] == "action_prediction")
        prediction_path = self.root / prediction["uri"]
        payload = json.loads(prediction_path.read_text(encoding="utf-8"))
        payload["run_id"] = "some-other-run"
        prediction_path.write_text(json.dumps(payload, sort_keys=True), encoding="utf-8")
        prediction["sha256"] = hashlib.sha256(prediction_path.read_bytes()).hexdigest()
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("different run_id" in reason for reason in result["reasons"]))

    def test_action_prediction_rejects_action_space_digest_mismatch(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
        prediction = next(ref for ref in left["artifacts"] if ref["kind"] == "action_prediction")
        prediction_path = self.root / prediction["uri"]
        payload = json.loads(prediction_path.read_text(encoding="utf-8"))
        payload["action_space_digest"] = "d" * 64
        prediction_path.write_text(json.dumps(payload, sort_keys=True), encoding="utf-8")
        prediction["sha256"] = hashlib.sha256(prediction_path.read_bytes()).hexdigest()
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("does not bind the manifest action-space digest" in reason for reason in result["reasons"]))

    def test_action_prediction_rejects_duplicate_action_ids(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
        prediction = next(ref for ref in left["artifacts"] if ref["kind"] == "action_prediction")
        prediction_path = self.root / prediction["uri"]
        payload = json.loads(prediction_path.read_text(encoding="utf-8"))
        payload["decisions"][0]["actions"][1]["action_id"] = "action-left"
        prediction_path.write_text(json.dumps(payload, sort_keys=True), encoding="utf-8")
        prediction["sha256"] = hashlib.sha256(prediction_path.read_bytes()).hexdigest()
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("duplicate action_id" in reason for reason in result["reasons"]))

    def test_action_prediction_rejects_non_finite_utility(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
        prediction = next(ref for ref in left["artifacts"] if ref["kind"] == "action_prediction")
        prediction_path = self.root / prediction["uri"]
        raw = prediction_path.read_text(encoding="utf-8").replace('"predicted_utility": 0.25', '"predicted_utility": 1e999')
        prediction_path.write_text(raw, encoding="utf-8")
        prediction["sha256"] = hashlib.sha256(prediction_path.read_bytes()).hexdigest()
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "INVALID")
        self.assertTrue(any("non-finite predicted utility" in reason for reason in result["reasons"]))

    def test_action_utility_rejects_candidate_visible_evaluation_report(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        action_space = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
        report = next(ref for ref in left["artifacts"] if ref["kind"] == "evaluation_report")
        report["visibility"] = "candidate_visible"
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("evaluation_report is candidate-visible/public" in reason for reason in result["reasons"]))

    def test_action_utility_requires_explicit_action_on_both_sides(self) -> None:
        left, right = self.manifest("left"), self.manifest("right", intervention=True)
        right["intervention"]["kind"] = "action"
        right["intervention"]["action_space_ref"] = self.artifact("action_schema", b"same declared action space", visibility="candidate_visible")
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")

    def test_physical_fidelity_allows_engine_identity_to_vary(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item, engine in ((left, "Isaac Sim"), (right, "Genesis")):
            profile = self.artifact("fidelity_profile", b"qualified profile")
            domain = self.artifact("fidelity_domain", b"declared right-body domain")
            measurement = self.artifact("measurement", b"same held-out physical trial", "application/octet-stream", "evaluator_only")
            item["fidelity"] = {
                "status": "qualified", "profile_ref": profile,
                "validity_domain_ref": domain, "out_of_domain_policy": "reject",
            }
            item["artifacts"].append(measurement)
            item["artifacts"].append(self.artifact("simulation_output", (engine + " sim output").encode(), "application/octet-stream", "owner_internal"))
            # Engine-specific physics settings must bind to the exact typed
            # evidence artifact, not merely replace the manifest digest.
            previous_physics = next(
                ref for ref in item["artifacts"] if ref["kind"] == "physics_settings"
            )
            item["artifacts"].remove(previous_physics)
            physics_settings = self.artifact(
                "physics_settings",
                (engine + " physics settings").encode(),
                "application/octet-stream",
            )
            item["artifacts"].append(physics_settings)
            item["build"]["engine"]["name"] = engine
            item["build"]["engine"]["version"] = "pinned"
            item["build"]["physics"]["name"] = engine + " physics"
            item["build"]["physics"]["settings_digest"] = physics_settings["sha256"]
        result = self.compare(left, right, "physical-fidelity")["metrics"][0]
        self.assertEqual(result["disposition"], "COMPARABLE")
        self.assertTrue(any(row["status"] == "not_applicable" and row["path"] == "build.engine.name" for row in result["invariants"]))

    def test_shared_randomness_emits_typed_full_evidence_reference(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item in (left, right):
            item["randomness"] = {
                "mode": "event_addressed", "namespace": "world-exo-v1",
                "coupling_status": "qualified_shared",
                "coupling_profile_ref": self.artifact("randomness_coupling", b"coupling contract"),
                "draw_ledger_ref": self.artifact("randomness_draw_ledger", b"draw ledger"),
            }
        result = self.compare(left, right, "task-success")["metrics"][0]
        ref = next(row["evidence_ref"] for row in result["causal_delta"] if row["category"] == "qualified_shared_exogenous")
        self.assertIsInstance(ref, dict)
        self.assertEqual(ref["kind"], "randomness_coupling")
        self.assertEqual(len(ref["sha256"]), 64)

    def test_replay_equivalence_accepts_matching_event_addressed_draw_ledger(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item in (left, right):
            item["randomness"] = {
                "mode": "event_addressed", "namespace": "world-exo-v1",
                "coupling_status": "qualified_shared",
                "coupling_profile_ref": self.artifact("randomness_coupling", b"coupling-contract"),
                "draw_ledger_ref": self.artifact("randomness_draw_ledger", b"draw-ledger"),
            }
            item["artifacts"].append(self.artifact("execution_trace", b"same replay trace"))
        result = self.compare(left, right, "replay-equivalence")["metrics"][0]
        self.assertEqual(result["disposition"], "COMPARABLE")

    def test_replay_equivalence_rejects_unqualified_randomness_ledger(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item in (left, right):
            item["randomness"] = {
                "mode": "event_addressed", "namespace": "world-exo-v1",
                "coupling_status": "unknown",
                "coupling_profile_ref": None,
                "draw_ledger_ref": self.artifact("randomness_draw_ledger", b"unqualified ledger"),
            }
            item["artifacts"].append(self.artifact("execution_trace", b"same replay trace"))
        result = self.compare(left, right, "replay-equivalence")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("qualified shared or branch-local" in reason for reason in result["reasons"]))

    def test_replay_equivalence_rejects_candidate_visible_draw_ledger(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item in (left, right):
            item["randomness"] = {
                "mode": "event_addressed", "namespace": "world-exo-v1",
                "coupling_status": "qualified_shared",
                "coupling_profile_ref": self.artifact("randomness_coupling", b"coupling-contract"),
                "draw_ledger_ref": self.artifact(
                    "randomness_draw_ledger", b"draw-ledger", visibility="candidate_visible"
                ),
            }
            item["artifacts"].append(self.artifact("execution_trace", b"same replay trace"))
        result = self.compare(left, right, "replay-equivalence")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("draw ledgers must remain evaluator/owner-internal" in reason for reason in result["reasons"]))

    def test_replay_equivalence_rejects_different_execution_trace_bytes(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        for item, trace in ((left, b"left replay trace"), (right, b"right replay trace")):
            item["randomness"] = {
                "mode": "event_addressed", "namespace": "world-exo-v1",
                "coupling_status": "qualified_shared",
                "coupling_profile_ref": self.artifact("randomness_coupling", b"coupling-contract"),
                "draw_ledger_ref": self.artifact("randomness_draw_ledger", b"draw-ledger"),
            }
            item["artifacts"].append(self.artifact("execution_trace", trace))
        result = self.compare(left, right, "replay-equivalence")["metrics"][0]
        self.assertEqual(result["disposition"], "NON_COMPARABLE")
        self.assertTrue(any("Execution-trace" in reason for reason in result["reasons"]))

    def test_action_utility_allows_model_variant_but_requires_same_action_schema(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        common_action_schema = self.artifact("action_schema", b"same action space", visibility="candidate_visible")
        for item in (left, right):
            item["intervention"]["action_space_ref"] = common_action_schema
            self.add_action_prediction(item)
        right["policy"] = {
            "kind": "learned", "revision": "candidate-model-v2",
            "policy_artifact_ref": self.artifact("policy", b"different candidate model"),
            "recurrent_state_digest": "9" * 64,
            "candidate_input_privileges": ["declared_observations", "public_action_schema"],
        }
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "COMPARABLE")
        self.assertNotIn("policy.revision", [row["path"] for row in result["invariants"]])

    def test_action_utility_rejects_different_action_schemas(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        for item, payload in ((left, b"left action"), (right, b"right action")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = self.artifact("causal_contract", b"shared causal contract")
        left["intervention"]["action_space_ref"] = self.artifact("action_schema", b"action space A", visibility="candidate_visible")
        right["intervention"]["action_space_ref"] = self.artifact("action_schema", b"action space B", visibility="candidate_visible")
        self.add_action_prediction(left)
        self.add_action_prediction(right)
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "NON_COMPARABLE")
        self.assertTrue(any("action-space" in reason for reason in result["reasons"]))

    def test_action_utility_rejects_sequential_prng_even_with_shared_coupling_label(self) -> None:
        left, right = self.manifest("left", intervention=True), self.manifest("right", intervention=True)
        action_space = self.artifact("action_schema", b"same candidate action interface", visibility="candidate_visible")
        causal = self.artifact("causal_contract", b"same causal contract")
        coupling = self.artifact("randomness_coupling", b"claimed shared coupling")
        draw_ledger = self.artifact("randomness_draw_ledger", b"shared-looking sequential draw ledger")
        for item, payload in ((left, b"action-left"), (right, b"action-right")):
            item["intervention"]["kind"] = "action"
            item["intervention"]["declaration_ref"] = self.artifact("intervention", payload)
            item["intervention"]["changed_input_digest"] = hashlib.sha256(payload).hexdigest()
            item["intervention"]["causal_contract_ref"] = causal
            item["intervention"]["action_space_ref"] = action_space
            self.add_action_prediction(item)
            item["randomness"] = {
                "mode": "sequential_stream", "namespace": "same-seed",
                "coupling_status": "qualified_shared", "coupling_profile_ref": coupling,
                "draw_ledger_ref": draw_ledger,
            }
        result = self.compare(left, right, "action-utility")["metrics"][0]
        self.assertEqual(result["disposition"], "UNSUPPORTED")
        self.assertTrue(any("Sequential PRNG streams" in reason for reason in result["reasons"]))

    def test_physical_fidelity_requires_same_declared_budget_profile(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        fidelity_profile = self.artifact("fidelity_profile", b"qualified profile")
        domain = self.artifact("fidelity_domain", b"declared rigid-body domain")
        measurement = self.artifact("measurement", b"same held-out physical trial", "application/octet-stream", "evaluator_only")
        for item, engine in ((left, "Isaac Sim"), (right, "Genesis")):
            item["fidelity"] = {
                "status": "qualified", "profile_ref": fidelity_profile,
                "validity_domain_ref": domain, "out_of_domain_policy": "reject",
            }
            item["artifacts"].append(measurement)
            item["artifacts"].append(self.artifact("simulation_output", (engine + " output").encode(), "application/octet-stream"))
            item["build"]["engine"]["name"] = engine
        right["budget"]["profile_ref"] = self.artifact("budget_profile", b"different calibration/resource budget")
        result = self.compare(left, right, "physical-fidelity")["metrics"][0]
        self.assertEqual(result["disposition"], "NON_COMPARABLE")
        self.assertTrue(any("budget.profile_ref.sha256" in reason for reason in result["reasons"]))

    def test_replay_equivalence_requires_matching_action_space_schema(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        action_payload = b"same action event"
        action_digest = hashlib.sha256(action_payload).hexdigest()
        declaration = self.artifact("intervention", action_payload)
        causal = self.artifact("causal_contract", b"same replay causal contract")
        coupling = self.artifact("randomness_coupling", b"same event-addressed coupling")
        draws = self.artifact("randomness_draw_ledger", b"same event-addressed draw ledger")
        trace = self.artifact("execution_trace", b"same replay trace")
        for item in (left, right):
            item["intervention"] = {
                "kind": "action", "declaration_ref": declaration,
                "changed_input_digest": action_digest, "causal_contract_ref": causal,
                "action_space_ref": None,
            }
            item["randomness"] = {
                "mode": "event_addressed", "namespace": "world-exo-v1",
                "coupling_status": "qualified_shared", "coupling_profile_ref": coupling,
                "draw_ledger_ref": draws,
            }
            item["artifacts"].append(trace)
        left["intervention"]["action_space_ref"] = self.artifact("action_schema", b"action interface A", visibility="candidate_visible")
        right["intervention"]["action_space_ref"] = self.artifact("action_schema", b"action interface B", visibility="candidate_visible")
        result = self.compare(left, right, "replay-equivalence")["metrics"][0]
        self.assertEqual(result["disposition"], "NON_COMPARABLE")
        self.assertTrue(any("intervention.action_space_ref.sha256" in reason for reason in result["reasons"]))

    def test_pair_report_is_deterministic_for_identical_manifest_bytes(self) -> None:
        left, right = self.manifest("left"), self.manifest("right")
        l = self.write_manifest("runs/left.json", left)
        r = self.write_manifest("runs/right.json", right)
        first = compare.compare_files(self.root, l, r, ["task-success"])
        second = compare.compare_files(self.root, l, r, ["task-success"])
        self.assertEqual(first, second)


if __name__ == "__main__":
    unittest.main()
