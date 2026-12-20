"""Minimal DynaSchedBench BaseAgent adapter for the Symtropy Rust ranker.

This module intentionally serializes a sanitized decision envelope rather than
passing DynaSchedBench's full Snapshot to the Rust policy. In particular,
pending_events, scenario_id, seed, config_hash and evaluator outcomes are never
included in the policy envelope.
"""
from __future__ import annotations

import json
import os
import subprocess
import tempfile
from pathlib import Path
from typing import Any


DEFAULT_UPSTREAM_COMMIT = "08975bf4a0473c5dff9177393bc6743db9ddc946"
DEFAULT_UPSTREAM_VERSION = "0.3.0"


def _plain_snapshot(snapshot: Any) -> dict[str, Any]:
    if isinstance(snapshot, dict):
        return snapshot
    model_dump = getattr(snapshot, "model_dump", None)
    if callable(model_dump):
        dumped = model_dump(mode="json")
        if isinstance(dumped, dict):
            return dumped
    raise TypeError("DynaSchedBench get_snapshot() must return a dict or Pydantic model")


def _require_mapping(value: Any, label: str) -> dict[str, Any]:
    if not isinstance(value, dict):
        raise TypeError(f"{label} must be a mapping")
    return value


def build_decision_envelope(
    observation: dict[str, Any],
    legal_actions: list[dict[str, Any]],
    snapshot: Any,
    *,
    episode_id: str,
    decision_index: int,
    observation_profile: str,
    upstream_package_version: str,
    upstream_commit_sha: str,
    emergency_job_ids: set[str] | None = None,
) -> dict[str, Any]:
    """Build a strictly minimized policy input from the public DSBX snapshot.

    L1 carries local ready-operation and machine-availability features.
    L2 additionally carries system progress and past-event counters.
    L3 additionally carries due-date and job-weight attributes for currently
    ready jobs. These are bridge-defined exposure tiers; they are not claimed
    to be byte-for-byte reproductions of any paper's prompt levels.
    """
    if observation_profile not in {"L1", "L2", "L3"}:
        raise ValueError("observation_profile must be L1, L2 or L3")
    obs = _require_mapping(observation, "observation")
    snapshot_dict = _plain_snapshot(snapshot)
    ready_raw = obs.get("ready_ops")
    if not isinstance(ready_raw, list):
        raise TypeError("observation.ready_ops must be a list")
    machines_raw = _require_mapping(obs.get("machines"), "observation.machines")

    ready_ops: list[dict[str, Any]] = []
    ready_job_ids: set[str] = set()
    emergency_ids = {str(job_id) for job_id in (emergency_job_ids or set())}
    for item in ready_raw:
        op = _require_mapping(item, "ready operation")
        job_id = str(op["job_id"])
        ready_job_ids.add(job_id)
        snapshot_job = next(
            (
                job
                for job in snapshot_dict.get("jobs", [])
                if str(job.get("job_id")) == job_id
            ),
            None,
        )
        if snapshot_job is None:
            raise ValueError(f"ready operation {job_id} is missing from the simulator snapshot")
        current_index = int(snapshot_job.get("current_op_index", -1))
        if current_index != int(op["operation"]):
            raise ValueError(f"ready operation index disagrees with snapshot for job {job_id}")
        job_ops = snapshot_job.get("ops")
        if not isinstance(job_ops, list) or current_index >= len(job_ops):
            raise ValueError(f"snapshot operation list is invalid for job {job_id}")
        remaining_after_current = sum(
            float(
                future_op.get(
                    "proc_time_realized",
                    future_op.get("proc_time_nominal", 0.0),
                )
            )
            for future_op in job_ops[current_index + 1 :]
        )
        projection = {
            "job_id": job_id,
            "operation": int(op["operation"]),
            "machine_group": str(op["machine_group"]),
            "process_time": float(op["process_time"]),
            "remaining_work": float(op["remaining_work"]),
            "remaining_work_after_current": remaining_after_current,
            "remaining_ops": int(op["remaining_ops"]),
            "flexibility": int(op["flexibility"]),
            "priority": float(op["priority"]),
            "release_time": float(op["release_time"]),
            "arrival_time": float(op["arrival_time"]),
            "is_emergency": job_id in emergency_ids,
        }
        ready_ops.append(projection)

    observation_projection: dict[str, Any] = {
        "time": float(obs["time"]),
        "ready_ops": ready_ops,
        "machines": {
            str(machine_id): float(available_from)
            for machine_id, available_from in machines_raw.items()
        },
    }

    stats = snapshot_dict.get("system_stats") or {}
    stats = _require_mapping(stats, "snapshot.system_stats")
    if observation_profile in {"L2", "L3"}:
        observation_projection["system_context"] = {
            "wip_count": int(stats.get("wip_count", 0)),
            "num_jobs_arrived": int(stats.get("num_jobs_arrived", 0)),
            "num_jobs_completed": int(stats.get("num_jobs_completed", 0)),
            "num_jobs_cancelled": int(stats.get("num_jobs_cancelled", 0)),
            "event_counters": {
                str(key): int(value)
                for key, value in (stats.get("event_counters") or {}).items()
            },
        }

    if observation_profile == "L3":
        attributes = []
        for job in snapshot_dict.get("jobs", []):
            if str(job.get("job_id")) in ready_job_ids:
                attributes.append(
                    {
                        "job_id": str(job["job_id"]),
                        "due_date": float(job["due_date"]),
                        "weight": float(job["weight"]),
                    }
                )
        observation_projection["job_attributes"] = attributes

    machine_states = []
    for machine in snapshot_dict.get("machines", []):
        machine_states.append(
            {
                "machine_id": str(machine["machine_id"]),
                "group": str(machine["group"]),
                "status": str(machine["status"]),
                "available_from": float(machine["available_from"]),
                "speed": float(machine["speed"]),
                "busy_time": sum(
                    max(0.0, float(segment["end"]) - float(segment["start"]))
                    for segment in machine.get("schedule_segments", [])
                ),
            }
        )

    legal_projection = []
    for action in legal_actions:
        action = _require_mapping(action, "legal action")
        legal_projection.append(
            {
                "job_id": str(action["job_id"]),
                "machine_group": str(action["machine_group"]),
                "machine_candidates": [str(value) for value in action["machine_candidates"]],
            }
        )

    return {
        "schema_id": "https://luminousdynamics.io/schemas/dsbx-policy-decision-envelope",
        "benchmark_id": "DynaSchedBench",
        "bridge_version": "symtropy-dsbx-bridge/0.1.0",
        "upstream_package_version": upstream_package_version,
        "upstream_commit_sha": upstream_commit_sha,
        "episode_id": episode_id,
        "decision_index": int(decision_index),
        "observation_profile": observation_profile,
        "observation": observation_projection,
        "legal_actions": legal_projection,
        "machine_states": machine_states,
        "claim_ceiling": "Sanitized DynaSchedBench policy decision only. This envelope contains no pending-event stream, scenario seed, scenario ID, evaluator label or external qualification proof; selected actions remain simulator proposals and are not production authorization.",
    }


class SymtropyDynaSchedAgent:
    """DynaSchedBench-compatible policy wrapper around the Rust bridge CLI.

    env.get_snapshot() is used only to create a sanitized projection. The raw
    environment object is never passed to the Rust ranker.
    """

    def __init__(
        self,
        policy: str = "spt",
        *,
        machine_rule: str = "LIT",
        binary_path: str | Path | None = None,
        observation_profile: str = "L1",
        upstream_package_version: str = DEFAULT_UPSTREAM_VERSION,
        upstream_commit_sha: str = DEFAULT_UPSTREAM_COMMIT,
        episode_id: str = "episode",
        timeout_seconds: float = 0.5,
    ) -> None:
        if observation_profile not in {"L1", "L2", "L3"}:
            raise ValueError("observation_profile must be L1, L2 or L3")
        if machine_rule.upper() not in {"LIT", "LWL", "SPT"}:
            raise ValueError("machine_rule must be LIT, LWL or SPT")
        if len(upstream_commit_sha) != 40 or any(
            character not in "0123456789abcdef" for character in upstream_commit_sha
        ):
            raise ValueError("upstream_commit_sha must be a 40-character lowercase git SHA")
        self.policy = policy
        self.machine_rule = machine_rule.upper()
        self.binary_path = Path(
            binary_path
            or os.environ.get(
                "SYMTROPY_DSBX_BRIDGE_BIN",
                "target/release/mfg-policy-dsbx-bridge",
            )
        )
        self.observation_profile = observation_profile
        self.upstream_package_version = upstream_package_version
        self.upstream_commit_sha = upstream_commit_sha
        self.episode_id = episode_id
        self.timeout_seconds = timeout_seconds
        self.decision_index = 0
        self.emergency_job_ids: set[str] = set()

    def reset(self, scenario_info: dict[str, Any] | None = None) -> None:
        self.decision_index = 0
        if isinstance(scenario_info, dict):
            if scenario_info.get("episode_id"):
                self.episode_id = str(scenario_info["episode_id"])
            raw_emergency_jobs = scenario_info.get("emergency_jobs", [])
            if not isinstance(raw_emergency_jobs, (list, tuple, set)):
                raise TypeError("scenario_info.emergency_jobs must be a list")
            self.emergency_job_ids = {str(job_id) for job_id in raw_emergency_jobs}
        else:
            self.emergency_job_ids = set()

    def act(
        self,
        obs: dict[str, Any],
        legal_actions: list[dict[str, Any]],
        env: Any,
    ) -> dict[str, Any] | None:
        if not legal_actions:
            return None
        get_snapshot = getattr(env, "get_snapshot", None)
        if not callable(get_snapshot):
            raise RuntimeError("DynaSchedBench environment does not expose public get_snapshot()")
        snapshot = get_snapshot()
        envelope = build_decision_envelope(
            obs,
            legal_actions,
            snapshot,
            episode_id=self.episode_id,
            decision_index=self.decision_index,
            observation_profile=self.observation_profile,
            upstream_package_version=self.upstream_package_version,
            upstream_commit_sha=self.upstream_commit_sha,
            emergency_job_ids=self.emergency_job_ids,
        )
        self.decision_index += 1

        with tempfile.TemporaryDirectory(prefix="symtropy-dsbx-") as tmp:
            envelope_path = Path(tmp) / "decision-envelope.json"
            envelope_path.write_text(
                json.dumps(envelope, ensure_ascii=False, separators=(",", ":")),
                encoding="utf-8",
            )
            try:
                result = subprocess.run(
                    [
                        str(self.binary_path),
                        self.policy,
                        self.machine_rule,
                        str(envelope_path),
                    ],
                    check=False,
                    capture_output=True,
                    text=True,
                    timeout=self.timeout_seconds,
                )
            except subprocess.TimeoutExpired as error:
                raise RuntimeError(
                    "Symtropy DynaSchedBench policy timed out; no action proposed"
                ) from error
        if result.returncode != 0:
            raise RuntimeError(f"Symtropy DynaSchedBench policy failed: {result.stderr.strip()}")
        selection = json.loads(result.stdout)
        if selection.get("status") == "NO_ACTION":
            return None
        if selection.get("selected_action_is_legal") is not True:
            raise RuntimeError("Symtropy bridge returned a selection not marked legal")
        action = selection.get("selected_action")
        if not isinstance(action, dict):
            raise RuntimeError("Symtropy bridge omitted selected_action")

        # Independent call-site check: never return an action absent from the
        # exact legal-action set given to this method.
        matched = any(
            item.get("job_id") == action.get("job_id")
            and item.get("machine_group") == action.get("machine_group")
            and action.get("machine_id") in item.get("machine_candidates", [])
            for item in legal_actions
        )
        if not matched:
            raise RuntimeError("Symtropy bridge selected an action outside legal_actions")
        return action
