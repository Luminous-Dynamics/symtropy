from __future__ import annotations

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "tools" / "verify-corridor-pilot.py"
SPEC = importlib.util.spec_from_file_location("corridor_pilot_verifier", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
verifier = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(verifier)

FIXTURE = ROOT / "benchmarks" / "workflow-tournament" / "fixtures" / "corridor-01"


class CorridorPilotVerifierTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.world = verifier.read_json(FIXTURE / "world.json")
        cls.initial = verifier.read_json(FIXTURE / "initial-state.json")
        cls.transition = verifier.read_json(FIXTURE / "transition-profile.json")
        cls.oracle = verifier.read_json(FIXTURE / "oracle.json")
        cls.identities = {
            "scenario_digest": verifier.canonical_scenario_digest(cls.world),
            "initial_state_digest": verifier.canonical_digest(cls.initial),
            "transition_profile_digest": verifier.canonical_digest(cls.transition),
        }

    def make_run(self, role: str) -> dict:
        return {
            "schema_version": "0.1",
            "run_id": f"run-{role}",
            "branch_role": role,
            "execution": {"status": "complete", "exit_code": 0},
            "identities": dict(self.identities),
            "intervention": (
                {"kind": "none", "target": None, "tick": None, "value": None}
                if role == "baseline"
                else {"kind": "set_door_open", "target": "door-main", "tick": 3, "value": True}
            ),
            "events": self.oracle["expected_events"][role],
            "trace": self.oracle["expected_trace"][role],
            "invariant_results": [
                {"invariant_id": item, "status": "pass"}
                for item in self.oracle["expected_invariant_ids"]
            ],
        }

    def test_operator_event_example_preserves_failed_and_complete_attempts(self) -> None:
        ledger_path = FIXTURE / "operator-events-example.json"
        summary = verifier.validate_operator_event_ledger(verifier.read_json(ledger_path))
        self.assertEqual(summary["attempt_count"], 2)
        self.assertEqual(summary["outcome_counts"]["failed"], 1)
        self.assertEqual(summary["outcome_counts"]["complete"], 1)
        self.assertTrue(summary["all_recorded_attempts_terminal"])
        self.assertEqual(
            summary["attempt_completeness"],
            "UNATTESTED_WITHOUT_INDEPENDENT_CUSTODY",
        )
        completed = summary["activity_ns_by_attempt"]["pilot-attempt-complete-002"]
        self.assertGreater(completed["waiting"], 0)
        self.assertEqual(sum(completed.values()), summary["elapsed_ns_by_attempt"]["pilot-attempt-complete-002"])
        self.assertEqual(completed["waiting"], 2_000_000_000)
        self.assertEqual(summary["elapsed_ns_by_attempt"]["pilot-attempt-complete-002"], 34_000_000_000)

    def test_operator_event_ledger_rejects_missing_terminal_attempt(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        ledger["events"] = [
            event for event in ledger["events"]
            if not (
                event["attempt_id"] == "pilot-attempt-failed-001"
                and event["event_type"] == "task_attempt_finished"
            )
        ]
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_operator_event_ledger_rejects_nonmonotonic_sequence(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        ledger["events"][1]["event_seq"] = ledger["events"][0]["event_seq"]
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_operator_event_ledger_rejects_extra_fields(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        ledger["events"][0]["raw_prompt"] = "not permitted"
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_operator_event_ledger_rejects_sequence_gaps(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        ledger["events"][1]["event_seq"] = 4
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_operator_event_ledger_rejects_unknown_event_type(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        ledger["events"][1]["event_type"] = "keystroke_logged"
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_operator_event_ledger_requires_explicit_pause_resume(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        pause = next(event for event in ledger["events"] if event["event_type"] == "work_paused")
        pause["activity_state"] = "active"
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_operator_event_ledger_requires_resume_before_complete(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        ledger["events"] = [
            event for event in ledger["events"]
            if not (
                event["attempt_id"] == "pilot-attempt-complete-002"
                and event["event_type"] == "work_resumed"
            )
        ]
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_operator_event_ledger_rejects_unclosed_stage(self) -> None:
        ledger = verifier.read_json(FIXTURE / "operator-events-example.json")
        ledger["events"] = [
            event for event in ledger["events"]
            if not (
                event["attempt_id"] == "pilot-attempt-complete-002"
                and event["event_type"] == "stage_completed"
                and event["stage"] == "reproduce"
            )
        ]
        with self.assertRaises(verifier.VerificationError):
            verifier.validate_operator_event_ledger(ledger)

    def test_semantic_digest_ignores_presentation_and_unordered_array_order(self) -> None:
        changed = json.loads(json.dumps(self.world))
        changed["title"] = "A different presentation title"
        changed["topology"]["walkable_cells"].reverse()
        changed["semantic_objects"].reverse()
        original_digest = verifier.canonical_scenario_digest(self.world)
        changed_digest = verifier.canonical_scenario_digest(changed)
        self.assertEqual(original_digest, changed_digest)
        self.assertEqual(
            changed["topology"]["walkable_cells"][0],
            self.world["topology"]["walkable_cells"][-1],
            "canonicalization must not mutate caller-owned input",
        )

    def test_semantic_digest_changes_when_semantic_object_moves(self) -> None:
        changed = json.loads(json.dumps(self.world))
        door = next(item for item in changed["semantic_objects"] if item["semantic_id"] == "door-main")
        door["tile"] = [5, 2]
        self.assertNotEqual(
            verifier.canonical_scenario_digest(self.world),
            verifier.canonical_scenario_digest(changed),
        )

    def test_disclosed_oracle_first_divergence_is_tick_three(self) -> None:
        baseline = self.oracle["expected_trace"]["baseline"]
        intervention = self.oracle["expected_trace"]["intervention"]
        first = next(index for index, (left, right) in enumerate(zip(baseline, intervention)) if left != right)
        self.assertEqual(first, 3)
        self.assertNotEqual(baseline[-1]["agent_tile"], self.oracle["goal_tile"])
        self.assertEqual(intervention[-1]["agent_tile"], self.oracle["goal_tile"])

    def test_verify_run_accepts_both_frozen_branches(self) -> None:
        verifier.verify_run(self.make_run("baseline"), "baseline", self.identities, self.oracle)
        verifier.verify_run(self.make_run("intervention"), "intervention", self.identities, self.oracle)

    def test_verify_run_rejects_nonzero_or_missing_exit_code(self) -> None:
        run = self.make_run("baseline")
        run["execution"]["exit_code"] = None
        with self.assertRaises(verifier.VerificationError):
            verifier.verify_run(run, "baseline", self.identities, self.oracle)

    def test_verify_run_rejects_changed_transition_profile_identity(self) -> None:
        run = self.make_run("intervention")
        run["identities"]["transition_profile_digest"] = "0" * 64
        with self.assertRaises(verifier.VerificationError):
            verifier.verify_run(run, "intervention", self.identities, self.oracle)

    def test_verify_run_rejects_failed_authored_invariant(self) -> None:
        run = self.make_run("baseline")
        run["invariant_results"][0]["status"] = "unsupported"
        with self.assertRaises(verifier.VerificationError):
            verifier.verify_run(run, "baseline", self.identities, self.oracle)

    def test_read_json_rejects_duplicate_keys(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "duplicate.json"
            path.write_text('{"run_id":"one","run_id":"two"}', encoding="utf-8")
            with self.assertRaises(verifier.VerificationError):
                verifier.read_json(path)

    def test_read_json_rejects_non_finite_numbers(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "non-finite.json"
            path.write_text('{"score":NaN}', encoding="utf-8")
            with self.assertRaises(verifier.VerificationError):
                verifier.read_json(path)


if __name__ == "__main__":
    unittest.main()
