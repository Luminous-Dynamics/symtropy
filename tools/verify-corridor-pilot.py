#!/usr/bin/env python3
"""Verify the disclosed Corridor Pilot v0.1 transition oracle.

This script checks task semantics only. It deliberately delegates manifest
schema validation, evidence-byte integrity, path safety and metric-specific
comparability to the existing WORLD-EXPERIMENT-COMPARATOR.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from datetime import datetime
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "benchmarks" / "workflow-tournament" / "fixtures" / "corridor-01"


class VerificationError(Exception):
    pass


def reject_constant(value: str) -> None:
    raise VerificationError(f"non-standard JSON numeric constant: {value}")


def unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise VerificationError(f"duplicate JSON key: {key!r}")
        result[key] = value
    return result


def read_json(path: Path) -> dict[str, Any]:
    if path.is_symlink() or not path.is_file():
        raise VerificationError(f"not a regular non-symlink JSON file: {path}")
    if path.stat().st_size > 16 * 1024 * 1024:
        raise VerificationError(f"JSON input exceeds size limit: {path}")
    try:
        value = json.loads(
            path.read_text(encoding="utf-8"),
            object_pairs_hook=unique_object,
            parse_constant=reject_constant,
        )
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise VerificationError(f"cannot parse {path}: {exc}") from exc
    if not isinstance(value, dict):
        raise VerificationError(f"JSON root must be an object: {path}")
    return value


def validate_operator_event_ledger(ledger: dict[str, Any]) -> dict[str, Any]:
    require(ledger.get("schema_version") == "0.1", "unsupported operator event-ledger schema")
    require(ledger.get("task_id") == "corridor-author-branch-verify-v1", "operator event ledger has the wrong task id")
    events = ledger.get("events")
    require(isinstance(events, list) and events, "operator event ledger must contain events")

    attempts: dict[str, list[dict[str, Any]]] = {}
    expected_fields = {
        "event_seq", "attempt_id", "operator_id", "clock_domain_id", "timestamp_utc",
        "monotonic_ns", "event_type", "stage", "activity_state", "interaction_source",
        "engine", "engine_version", "adapter_version", "operation_class", "outcome",
        "error_code", "related_run_id",
    }
    for event in events:
        require(isinstance(event, dict), "every operator event must be an object")
        require(set(event) == expected_fields, "operator event has missing or unsupported fields")
        attempt_id = event.get("attempt_id")
        require(isinstance(attempt_id, str) and attempt_id, "operator event lacks attempt_id")
        attempts.setdefault(attempt_id, []).append(event)

    outcomes: dict[str, str] = {}
    durations: dict[str, int] = {}
    activity_durations: dict[str, dict[str, int]] = {}
    allowed_event_types = {
        "task_attempt_started", "task_attempt_finished", "stage_started", "stage_completed",
        "operation_performed", "error_observed", "recovery_started", "recovery_completed",
        "help_requested", "help_provided", "manual_intervention", "run_started", "run_completed",
        "comparison_completed", "artifact_created", "handoff_started", "handoff_completed",
        "reproduction_started", "reproduction_completed", "work_paused", "work_resumed",
    }
    allowed_stages = {"setup", "construct", "validate", "branch", "run", "compare", "verify", "handoff", "reproduce"}
    allowed_activity = {"active", "waiting", "paused"}
    allowed_sources = {"native_ui", "native_cli", "script", "plugin", "external_tool", "manual", "system"}
    for attempt_id, rows in attempts.items():
        first, last = rows[0], rows[-1]
        require(first.get("event_type") == "task_attempt_started", f"{attempt_id}: first event must start the attempt")
        require(last.get("event_type") == "task_attempt_finished", f"{attempt_id}: last event must finish the attempt")
        operator_id = first.get("operator_id")
        clock_domain = first.get("clock_domain_id")
        engine_context = (first.get("engine"), first.get("engine_version"), first.get("adapter_version"))
        require(isinstance(operator_id, str) and operator_id, f"{attempt_id}: missing pseudonymous operator id")
        require(isinstance(clock_domain, str) and clock_domain, f"{attempt_id}: missing clock domain")
        active_stage: str | None = None
        current_activity = "active"
        previous_seq = -1
        previous_time = -1
        for index, event in enumerate(rows):
            require(event.get("operator_id") == operator_id, f"{attempt_id}: operator id changed within attempt")
            require(event.get("clock_domain_id") == clock_domain, f"{attempt_id}: monotonic clock domain changed")
            require(
                (event.get("engine"), event.get("engine_version"), event.get("adapter_version")) == engine_context,
                f"{attempt_id}: engine/adapter identity changed within attempt",
            )
            seq = event.get("event_seq")
            monotonic = event.get("monotonic_ns")
            require(type(seq) is int and seq == index, f"{attempt_id}: event_seq must be contiguous from zero")
            require(type(monotonic) is int and monotonic > previous_time, f"{attempt_id}: monotonic_ns is not strictly increasing")
            previous_seq, previous_time = seq, monotonic
            try:
                stamp = datetime.fromisoformat(str(event.get("timestamp_utc")).replace("Z", "+00:00"))
                require(stamp.tzinfo is not None, f"{attempt_id}: timestamp_utc must include timezone")
            except ValueError as exc:
                raise VerificationError(f"{attempt_id}: invalid timestamp_utc") from exc

            event_type = event.get("event_type")
            stage = event.get("stage")
            require(event_type in allowed_event_types, f"{attempt_id}: unknown event_type {event_type!r}")
            require(stage in allowed_stages, f"{attempt_id}: unknown stage {stage!r}")
            activity = event.get("activity_state")
            require(activity in allowed_activity, f"{attempt_id}: invalid activity_state")
            require(event.get("interaction_source") in allowed_sources, f"{attempt_id}: invalid interaction_source")
            for key in ("engine", "engine_version", "adapter_version"):
                require(isinstance(event.get(key), str) and event[key], f"{attempt_id}: missing {key}")
            if event_type == "work_paused":
                require(current_activity == "active", f"{attempt_id}: work can only pause from active state")
                require(activity in ("waiting", "paused"), f"{attempt_id}: work_paused must enter waiting or paused state")
                current_activity = activity
            elif event_type == "work_resumed":
                require(current_activity in ("waiting", "paused"), f"{attempt_id}: work can only resume from waiting/paused state")
                require(activity == "active", f"{attempt_id}: work_resumed must enter active state")
                current_activity = "active"
            else:
                require(activity == current_activity, f"{attempt_id}: activity_state changed without a pause/resume event")
            if event_type == "stage_started":
                require(active_stage is None, f"{attempt_id}: overlapping stages are not allowed")
                active_stage = stage
            elif event_type == "stage_completed":
                require(active_stage == stage, f"{attempt_id}: stage completion does not match active stage")
                active_stage = None
            if event_type == "task_attempt_started":
                require(index == 0 and event.get("outcome") is None, f"{attempt_id}: invalid attempt start")
            if event_type == "task_attempt_finished":
                require(index == len(rows) - 1, f"{attempt_id}: attempt finish must be terminal")
                outcome = event.get("outcome")
                require(outcome in ("complete", "failed", "incomplete", "abandoned"), f"{attempt_id}: missing terminal outcome")
                if outcome == "complete":
                    require(active_stage is None, f"{attempt_id}: complete attempt finished with an active stage")
                    require(current_activity == "active", f"{attempt_id}: complete attempt finished while waiting or paused")
                outcomes[attempt_id] = outcome
            elif event.get("outcome") is not None:
                raise VerificationError(f"{attempt_id}: non-terminal event carries an attempt outcome")
            if event_type == "error_observed":
                require(isinstance(event.get("error_code"), str) and event["error_code"], f"{attempt_id}: error event has no error_code")
            if event_type == "operation_performed":
                require(isinstance(event.get("operation_class"), str) and event["operation_class"], f"{attempt_id}: operation lacks operation_class")
        durations[attempt_id] = last["monotonic_ns"] - first["monotonic_ns"]
        state_totals = {"active": 0, "waiting": 0, "paused": 0}
        for current, following in zip(rows, rows[1:]):
            delta_ns = following["monotonic_ns"] - current["monotonic_ns"]
            state_totals[current["activity_state"]] += delta_ns
        require(sum(state_totals.values()) == durations[attempt_id], f"{attempt_id}: activity durations do not sum to elapsed duration")
        activity_durations[attempt_id] = state_totals

    counts = {outcome: sum(value == outcome for value in outcomes.values()) for outcome in ("complete", "failed", "incomplete", "abandoned")}
    return {
        "attempt_count": len(attempts),
        "outcome_counts": counts,
        "elapsed_ns_by_attempt": durations,
        "activity_ns_by_attempt": activity_durations,
        "all_recorded_attempts_terminal": True,
        "attempt_completeness": "UNATTESTED_WITHOUT_INDEPENDENT_CUSTODY",
    }


def canonical_digest(value: Any) -> str:
    encoded = json.dumps(
        value, sort_keys=True, separators=(",", ":"), ensure_ascii=False,
        allow_nan=False,
    ).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()


def canonical_scenario_digest(world: dict[str, Any]) -> str:
    """Hash only semantic scenario fields; presentation labels are excluded."""
    semantic_fields = (
        "scenario_id", "revision", "coordinate_frame", "grid", "topology",
        "semantic_objects",
    )
    missing = [field for field in semantic_fields if field not in world]
    if missing:
        raise VerificationError(f"scenario is missing semantic fields: {', '.join(missing)}")
    projection = {field: world[field] for field in semantic_fields}

    topology = projection["topology"]
    if not isinstance(topology, dict) or not isinstance(topology.get("walkable_cells"), list):
        raise VerificationError("scenario topology.walkable_cells must be an array")
    topology = dict(topology)
    topology["walkable_cells"] = sorted(
        topology["walkable_cells"],
        key=lambda cell: (cell[0], cell[1]),
    )
    projection["topology"] = topology

    objects = projection["semantic_objects"]
    if not isinstance(objects, list):
        raise VerificationError("scenario semantic_objects must be an array")
    if any(not isinstance(item, dict) or not isinstance(item.get("semantic_id"), str) for item in objects):
        raise VerificationError("every semantic object must have a string semantic_id")
    projection["semantic_objects"] = sorted(
        (dict(item) for item in objects),
        key=lambda item: item["semantic_id"],
    )
    return canonical_digest(projection)


def require(condition: bool, message: str) -> None:
    if not condition:
        raise VerificationError(message)


def verify_run(run: dict[str, Any], role: str, expected_digest: dict[str, str], oracle: dict[str, Any]) -> None:
    require(run.get("schema_version") == "0.1", f"{role}: unsupported run-output schema")
    require(run.get("branch_role") == role, f"{role}: branch_role mismatch")
    require(isinstance(run.get("run_id"), str) and run["run_id"], f"{role}: missing run_id")

    execution = run.get("execution", {})
    require(execution.get("status") == "complete", f"{role}: execution is not complete")
    require(execution.get("exit_code") == 0, f"{role}: explicit zero exit code required")

    identities = run.get("identities", {})
    for key, expected in expected_digest.items():
        require(identities.get(key) == expected, f"{role}: {key} does not bind the frozen fixture bytes")

    expected_intervention = (
        {"kind": "none", "target": None, "tick": None, "value": None}
        if role == "baseline"
        else {"kind": "set_door_open", "target": "door-main", "tick": 3, "value": True}
    )
    require(run.get("intervention") == expected_intervention, f"{role}: intervention declaration mismatch")
    require(run.get("events") == oracle["expected_events"][role], f"{role}: intervention event lineage mismatch")
    require(run.get("trace") == oracle["expected_trace"][role], f"{role}: observed trace differs from the frozen oracle")

    actual_invariants = run.get("invariant_results")
    require(isinstance(actual_invariants, list), f"{role}: invariant_results must be an array")
    results: dict[str, str] = {}
    for row in actual_invariants:
        require(isinstance(row, dict), f"{role}: malformed invariant result")
        invariant_id, status = row.get("invariant_id"), row.get("status")
        require(isinstance(invariant_id, str) and invariant_id not in results, f"{role}: duplicate/invalid invariant id")
        results[invariant_id] = status
    require(set(results) == set(oracle["expected_invariant_ids"]), f"{role}: invariant result set is incomplete or unexpected")
    require(all(status == "pass" for status in results.values()), f"{role}: an authored invariant did not pass")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", required=True, type=Path)
    parser.add_argument("--intervention", required=True, type=Path)
    parser.add_argument("--comparison", required=True, type=Path)
    parser.add_argument("--attempt-ledger", required=True, type=Path)
    parser.add_argument("--fixture", type=Path, default=FIXTURE)
    args = parser.parse_args()

    try:
        world = read_json(args.fixture / "world.json")
        initial = read_json(args.fixture / "initial-state.json")
        transition = read_json(args.fixture / "transition-profile.json")
        oracle = read_json(args.fixture / "oracle.json")
        baseline = read_json(args.baseline)
        intervention = read_json(args.intervention)
        comparison = read_json(args.comparison)
        attempt_ledger = read_json(args.attempt_ledger)
        attempt_summary = validate_operator_event_ledger(attempt_ledger)

        expected_digest = {
            "scenario_digest": canonical_scenario_digest(world),
            "initial_state_digest": canonical_digest(initial),
            "transition_profile_digest": canonical_digest(transition),
        }
        verify_run(baseline, "baseline", expected_digest, oracle)
        verify_run(intervention, "intervention", expected_digest, oracle)

        require(baseline["run_id"] != intervention["run_id"], "baseline and intervention run ids must differ")
        require(baseline["trace"][0] == intervention["trace"][0], "pre-intervention state differs at tick 0")
        require(
            baseline["trace"][2] == intervention["trace"][2],
            "branches are not identical through the pre-intervention cutoff at tick 2",
        )

        first_divergence = next(
            (
                index for index, (left, right) in enumerate(zip(baseline["trace"], intervention["trace"]))
                if left != right
            ),
            None,
        )
        require(first_divergence == oracle["expected_first_divergence_tick"], "first divergence tick is incorrect")

        require(comparison.get("schema_version") == "0.1", "unsupported comparator report schema")
        auditor = comparison.get("auditor", {})
        require(auditor.get("name") == "symtropy-world-experiment-comparator", "unexpected comparator identity")
        build_digest = auditor.get("build_digest")
        require(
            isinstance(build_digest, str) and len(build_digest) == 64
            and all(char in "0123456789abcdef" for char in build_digest),
            "comparator report has no valid comparator build digest",
        )
        left_ref = comparison.get("left_manifest_ref", {})
        right_ref = comparison.get("right_manifest_ref", {})
        require(left_ref.get("kind") == "run_manifest", "comparator left reference is not a run manifest")
        require(right_ref.get("kind") == "run_manifest", "comparator right reference is not a run manifest")

        report_metric = next(
            (item for item in comparison.get("metrics", []) if item.get("metric_id") == "task-success"),
            None,
        )
        require(report_metric is not None, "comparator report has no task-success metric")
        require(report_metric.get("disposition") == "COMPARABLE", "task-success pair is not COMPARABLE")
        require(comparison.get("left_run_id") == baseline["run_id"], "comparator left run id is not the baseline")
        require(comparison.get("right_run_id") == intervention["run_id"], "comparator right run id is not the intervention")

        goal_tile = oracle["goal_tile"]
        require(intervention["trace"][-1]["agent_tile"] == goal_tile, "intervention did not reach the goal")
        require(baseline["trace"][-1]["agent_tile"] != goal_tile, "baseline unexpectedly reached the goal")

        print(json.dumps({
            "result": "CORRIDOR_PILOT_PASS",
            "baseline_run_id": baseline["run_id"],
            "intervention_run_id": intervention["run_id"],
            "first_divergence_tick": first_divergence,
            "goal_reached_in_intervention": True,
            "goal_reached_in_baseline": False,
            "comparator_task_success_disposition": report_metric["disposition"],
            "attempt_ledger": attempt_summary,
            "claim_ceiling": "discrete symbolic transition and workflow conformance only"
        }, sort_keys=True, indent=2))
        return 0
    except (VerificationError, OSError, KeyError, TypeError, ValueError) as exc:
        print(f"VERIFY_ERROR: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
