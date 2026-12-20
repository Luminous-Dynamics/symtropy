"""Unit and optional Rust-CLI integration tests for the DynaSchedBench bridge."""
from __future__ import annotations

import os
import unittest
from pathlib import Path
from typing import Any

from agent import (
    DEFAULT_UPSTREAM_COMMIT,
    DEFAULT_UPSTREAM_VERSION,
    SymtropyDynaSchedAgent,
    build_decision_envelope,
)


def fixture_observation() -> dict[str, Any]:
    return {
        "time": 10.0,
        "ready_ops": [
            {
                "job_id": "JOB-1",
                "operation": 0,
                "machine_group": "CUT",
                "process_time": 4.0,
                "remaining_work": 10.0,
                "remaining_work_after_current": 5.0,
                "remaining_ops": 2,
                "flexibility": 2,
                "priority": 1.0,
                "release_time": 0.0,
                "arrival_time": 0.0,
            },
            {
                "job_id": "JOB-2",
                "operation": 0,
                "machine_group": "CUT",
                "process_time": 5.0,
                "remaining_work": 5.0,
                "remaining_work_after_current": 0.0,
                "remaining_ops": 1,
                "flexibility": 1,
                "priority": 2.0,
                "release_time": 2.0,
                "arrival_time": 2.0,
            },
        ],
        "machines": {"M-1": 12.0, "M-2": 10.0},
        # These richer observation fields must not be forwarded implicitly.
        "dynamic_summary": {
            "scenario": {"seed": 123456, "scenario_id": "SECRET-SCENARIO"},
            "events": {"breakdown": 2},
            "pending_events": [{"time": 11.0, "event_type": "BREAKDOWN"}],
        },
    }


def fixture_snapshot() -> dict[str, Any]:
    return {
        "time": 10.0,
        "scenario_id": "SECRET-SCENARIO",
        "seed": 123456,
        "config_hash": "SECRET-CONFIG",
        "pending_events": [
            {"time": 11.0, "event_type": "BREAKDOWN", "machine_id": "M-2"}
        ],
        "dynamic_scenarios": {"breakdown_probability": 0.9},
        "system_stats": {
            "wip_count": 2,
            "num_jobs_arrived": 2,
            "num_jobs_completed": 0,
            "num_jobs_cancelled": 0,
            "event_counters": {"arrival": 2, "breakdown": 0},
        },
        "jobs": [
            {
                "job_id": "JOB-1",
                "current_op_index": 0,
                "ops": [
                    {"proc_time_realized": 4.0},
                    {"proc_time_realized": 5.0}
                ],
                "due_date": 24.0,
                "weight": 1.0,
                "current_op_index": 0,
                "ops": [
                    {"proc_time_realized": 4.0},
                    {"proc_time_realized": 5.0}
                ],
                "status": "waiting",
            },
            {
                "job_id": "JOB-2",
                "current_op_index": 0,
                "ops": [{"proc_time_realized": 5.0}],
                "due_date": 16.0,
                "weight": 5.0,
                "current_op_index": 0,
                "ops": [{"proc_time_realized": 5.0}],
                "status": "waiting",
            },
            {
                "job_id": "FUTURE-JOB",
                "current_op_index": 0,
                "ops": [{"proc_time_realized": 1.0}],
                "due_date": 12.0,
                "weight": 1000.0,
                "current_op_index": 0,
                "ops": [{"proc_time_realized": 1.0}],
                "status": "not_arrived",
            },
        ],
        "machines": [
            {
                "machine_id": "M-1",
                "group": "CUT",
                "status": "busy",
                "available_from": 12.0,
                "speed": 0.5,
                "busy_time": 999.0,
                "schedule_segments": [{"start": 0.0, "end": 4.0}],
                "queue": [{"job_id": "FUTURE-JOB"}],
            },
            {
                "machine_id": "M-2",
                "group": "CUT",
                "status": "idle",
                "available_from": 10.0,
                "speed": 2.0,
                "busy_time": 999.0,
                "schedule_segments": [],
                "queue": [],
            },
        ],
    }


def fixture_legal_actions() -> list[dict[str, Any]]:
    return [
        {
            "job_id": "JOB-1",
            "machine_group": "CUT",
            "machine_candidates": ["M-1", "M-2"],
        },
        {
            "job_id": "JOB-2",
            "machine_group": "CUT",
            "machine_candidates": ["M-1"],
        },
    ]


def make_envelope(profile: str) -> dict[str, Any]:
    return build_decision_envelope(
        fixture_observation(),
        fixture_legal_actions(),
        fixture_snapshot(),
        episode_id="EPISODE-TEST-01",
        decision_index=4,
        observation_profile=profile,
        upstream_package_version=DEFAULT_UPSTREAM_VERSION,
        upstream_commit_sha=DEFAULT_UPSTREAM_COMMIT,
    )


class EnvelopeProjectionTests(unittest.TestCase):
    def test_l1_contains_only_local_operational_features(self) -> None:
        envelope = make_envelope("L1")
        observation = envelope["observation"]
        self.assertEqual(set(observation), {"time", "ready_ops", "machines"})
        self.assertNotIn("job_attributes", observation)
        self.assertNotIn("system_context", observation)

    def test_lwl_workload_is_derived_from_schedule_segments(self) -> None:
        envelope = make_envelope("L1")
        machine_states = {
            machine["machine_id"]: machine
            for machine in envelope["machine_states"]
        }
        self.assertEqual(machine_states["M-1"]["busy_time"], 4.0)
        self.assertEqual(machine_states["M-2"]["busy_time"], 0.0)

    def test_l2_adds_past_system_counters_but_not_due_dates(self) -> None:
        envelope = make_envelope("L2")
        observation = envelope["observation"]
        self.assertIn("system_context", observation)
        self.assertNotIn("job_attributes", observation)
        self.assertEqual(observation["system_context"]["event_counters"]["arrival"], 2)

    def test_l3_due_date_and_weight_are_limited_to_ready_jobs(self) -> None:
        envelope = make_envelope("L3")
        attributes = envelope["observation"]["job_attributes"]
        self.assertEqual({item["job_id"] for item in attributes}, {"JOB-1", "JOB-2"})
        self.assertNotIn("FUTURE-JOB", {item["job_id"] for item in attributes})

    def test_suffix_work_falls_back_to_nominal_when_realized_time_is_null(self) -> None:
        snapshot = fixture_snapshot()
        snapshot["jobs"][0]["ops"][1].pop("proc_time_realized")
        snapshot["jobs"][0]["ops"][1]["proc_time_nominal"] = 7.0
        envelope = build_decision_envelope(
            fixture_observation(),
            fixture_legal_actions(),
            snapshot,
            episode_id="EPISODE-TEST-01",
            decision_index=4,
            observation_profile="L1",
            upstream_package_version=DEFAULT_UPSTREAM_VERSION,
            upstream_commit_sha=DEFAULT_UPSTREAM_COMMIT,
        )
        self.assertEqual(
            envelope["observation"]["ready_ops"][0]["remaining_work_after_current"],
            7.0,
        )

    def test_no_pending_event_seed_or_evaluator_fields_cross_the_boundary(self) -> None:
        for profile in ("L1", "L2", "L3"):
            with self.subTest(profile=profile):
                envelope = make_envelope(profile)
                serialized = repr(envelope).lower()
                forbidden_keys = {
                    "pending_events",
                    "scenario_id",
                    "seed",
                    "config_hash",
                    "dynamic_scenarios",
                }

                def collect_keys(value: Any) -> set[str]:
                    if isinstance(value, dict):
                        keys = {str(key).lower() for key in value}
                        for child in value.values():
                            keys.update(collect_keys(child))
                        return keys
                    if isinstance(value, list):
                        keys: set[str] = set()
                        for child in value:
                            keys.update(collect_keys(child))
                        return keys
                    return set()

                projected_keys = collect_keys(envelope)
                self.assertTrue(forbidden_keys.isdisjoint(projected_keys))
                for secret_value in ("secret-scenario", "secret-config", "123456", "future-job"):
                    self.assertNotIn(secret_value, serialized)
        self.assertEqual(envelope["upstream_commit_sha"], DEFAULT_UPSTREAM_COMMIT)

    def test_legal_actions_are_copied_without_expanding_the_action_set(self) -> None:
        envelope = make_envelope("L1")
        self.assertEqual(envelope["legal_actions"], fixture_legal_actions())
        self.assertEqual(
            envelope["observation"]["ready_ops"][0]["remaining_work_after_current"],
            5.0,
        )

    def test_snapshot_only_native_view_hides_light_state_and_private_sim(self) -> None:
        from benchmark_sweep import PublicSnapshotOnlyAgentView

        class FakeEnvironment:
            _sim = object()

            def get_snapshot(self) -> Any:
                from types import SimpleNamespace

                return SimpleNamespace(jobs=[], machines=[], time=0.0)

            def get_light_state(self) -> dict[str, Any]:
                raise AssertionError("private light-state path must be hidden")

        view = PublicSnapshotOnlyAgentView(FakeEnvironment())
        self.assertFalse(hasattr(view, "get_light_state"))
        self.assertFalse(hasattr(view, "_sim"))
        snapshot = view.get_snapshot()
        self.assertEqual(snapshot.time, 0.0)

    def test_invalid_profile_is_rejected(self) -> None:
        with self.assertRaises(ValueError):
            make_envelope("L4")

    def test_no_legal_action_returns_none_without_querying_hidden_state(self) -> None:
        class NoSnapshotEnv:
            def get_snapshot(self) -> dict[str, Any]:
                raise AssertionError("get_snapshot must not be called for an empty legal set")

        agent = SymtropyDynaSchedAgent(binary_path="/missing/binary")
        self.assertIsNone(agent.act(fixture_observation(), [], NoSnapshotEnv()))

    def test_projection_marks_only_scenario_declared_emergency_jobs(self) -> None:
        envelope = build_decision_envelope(
            fixture_observation(),
            fixture_legal_actions(),
            fixture_snapshot(),
            episode_id="EPISODE-TEST-01",
            decision_index=4,
            observation_profile="L1",
            upstream_package_version=DEFAULT_UPSTREAM_VERSION,
            upstream_commit_sha=DEFAULT_UPSTREAM_COMMIT,
            emergency_job_ids={"JOB-2"},
        )
        marks = {
            item["job_id"]: item["is_emergency"]
            for item in envelope["observation"]["ready_ops"]
        }
        self.assertEqual(marks, {"JOB-1": False, "JOB-2": True})

    def test_reset_restarts_decision_index_and_accepts_episode_and_emergency_context(self) -> None:
        agent = SymtropyDynaSchedAgent(binary_path="/missing/binary")
        agent.decision_index = 9
        agent.reset({"episode_id": "EPISODE-NEW", "emergency_jobs": ["JOB-2"]})
        self.assertEqual(agent.decision_index, 0)
        self.assertEqual(agent.episode_id, "EPISODE-NEW")
        self.assertEqual(agent.emergency_job_ids, {"JOB-2"})

    def test_reset_rejects_malformed_emergency_job_context(self) -> None:
        agent = SymtropyDynaSchedAgent(binary_path="/missing/binary")
        with self.assertRaises(TypeError):
            agent.reset({"emergency_jobs": "JOB-2"})


class RustCliIntegrationTests(unittest.TestCase):
    def test_agent_calls_compiled_ranker_and_returns_a_legal_action(self) -> None:
        binary = os.environ.get("SYMTROPY_DSBX_BRIDGE_BIN")
        if not binary:
            self.skipTest("SYMTROPY_DSBX_BRIDGE_BIN not configured")
        self.assertTrue(Path(binary).is_file(), f"bridge binary not found: {binary}")

        class FakeEnv:
            def get_snapshot(self) -> dict[str, Any]:
                return fixture_snapshot()

        agent = SymtropyDynaSchedAgent(
            policy="spt",
            binary_path=binary,
            observation_profile="L1",
            episode_id="EPISODE-CLI-SMOKE",
        )
        action = agent.act(
            fixture_observation(),
            fixture_legal_actions(),
            FakeEnv(),
        )
        self.assertIsNotNone(action)
        self.assertEqual(action["job_id"], "JOB-1")
        self.assertEqual(action["machine_group"], "CUT")
        self.assertEqual(action["machine_id"], "M-2")
        self.assertIn(
            action["machine_id"],
            next(
                item["machine_candidates"]
                for item in fixture_legal_actions()
                if item["job_id"] == action["job_id"]
            ),
        )


if __name__ == "__main__":
    unittest.main()
