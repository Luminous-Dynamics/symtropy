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
            "claim_ceiling": "discrete symbolic transition and workflow conformance only"
        }, sort_keys=True, indent=2))
        return 0
    except (VerificationError, OSError, KeyError, TypeError, ValueError) as exc:
        print(f"VERIFY_ERROR: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
