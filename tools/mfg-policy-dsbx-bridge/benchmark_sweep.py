"""Paired multi-seed DynaSchedBench comparison for native PDR vs Symtropy.

This is an experiment runner, not a CI performance assertion. For every seed it
generates and hashes the DynaSchedBench event stream twice, then runs each
native/Symtropy policy pair on deep copies of the exact same event objects.
Raw trajectories and per-seed evaluator outputs are retained.
"""
from __future__ import annotations

import argparse
import copy
import csv
import hashlib
import json
import math
import os
import random
import tempfile
from collections import defaultdict
from pathlib import Path
from statistics import mean, stdev
from typing import Any, Iterable

from dsbx.Agents.PDRs.agent import PDRAgent
from dsbx.Env import DynaSchedEnv
from dsbx.Eval.Metrics import evaluate_trajectory
from dsbx.Gen import FastPathConstructor, SeedManager, load_input_model

from agent import SymtropyDynaSchedAgent


UPSTREAM_COMMIT = "08975bf4a0473c5dff9177393bc6743db9ddc946"
UPSTREAM_VERSION = "0.3.0"
NATIVE_OPERATION_RULES = ("SPT", "LPT", "MWKR", "LWKR", "MOPNR", "LOPNR", "FIFO", "LIFO")
MACHINE_RULES = ("LIT", "LWL", "SPT")
METRICS = (
    "makespan",
    "total_flow_time",
    "total_tardiness",
    "total_weighted_tardiness",
    "throughput",
    "avg_utilization_global",
    "reschedule_steps",
    "reschedule_frequency",
    "avg_changed_ops_ratio",
    "avg_start_time_shift",
    "schedule_edit_intensity",
)


def _json_default(value: Any) -> Any:
    if hasattr(value, "item"):
        return value.item()
    if hasattr(value, "model_dump"):
        return value.model_dump(mode="json")
    raise TypeError(f"not JSON serializable: {type(value)!r}")


def canonical_digest(value: Any) -> str:
    payload = json.dumps(
        value,
        ensure_ascii=False,
        sort_keys=True,
        separators=(",", ":"),
        default=_json_default,
    ).encode("utf-8")
    return hashlib.sha256(payload).hexdigest()


def event_payload(events: list[Any]) -> list[dict[str, Any]]:
    payload: list[dict[str, Any]] = []
    for event in events:
        model_dump = getattr(event, "model_dump", None)
        if callable(model_dump):
            item = model_dump(mode="json")
        elif isinstance(event, dict):
            item = event
        else:
            raise TypeError(f"unsupported DynaSchedBench event: {type(event)!r}")
        if not isinstance(item, dict):
            raise TypeError("event did not serialize as an object")
        payload.append(item)
    return payload


def csv_values(value: str, *, uppercase: bool = False) -> list[str]:
    items = [item.strip() for item in value.split(",") if item.strip()]
    return [item.upper() for item in items] if uppercase else items


def write_seed_model(source: Path, destination: Path, seed: int) -> str:
    data = json.loads(source.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise TypeError("input model root must be a JSON object")
    data.setdefault("meta", {})
    data["meta"]["seed"] = int(seed)
    destination.write_text(
        json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    return hashlib.sha256(destination.read_bytes()).hexdigest()


def build_event_stream(model_path: Path) -> tuple[list[Any], str, int]:
    model = load_input_model(model_path)
    seed = int(model.meta.seed)
    constructor = FastPathConstructor(model, SeedManager(seed))
    events = constructor.generate_events()
    payload = event_payload(events)
    return events, canonical_digest(payload), seed


class PublicSnapshotOnlyAgentView:
    """Expose only the public snapshot interface to the native PDR comparator.

    DynaSchedEnv also exposes get_light_state(); the upstream PDRAgent prefers
    that path and then inspects env._sim for per-machine processing-time maps.
    This view intentionally hides both so the comparator uses the same public
    snapshot information boundary as the Symtropy bridge.
    """

    def __init__(self, environment: Any) -> None:
        self.__environment = environment

    def get_snapshot(self) -> Any:
        snapshot = self.__environment.get_snapshot()
        from types import SimpleNamespace

        jobs = []
        for job in snapshot.jobs:
            operations = [
                SimpleNamespace(
                    index=operation.index,
                    machine_group=operation.machine_group,
                    proc_time_nominal=operation.proc_time_nominal,
                    proc_time_realized=operation.proc_time_realized,
                )
                for operation in job.ops
            ]
            jobs.append(
                SimpleNamespace(
                    job_id=job.job_id,
                    release_time=job.release_time,
                    due_date=job.due_date,
                    total_ops=job.total_ops,
                    total_work_content=job.total_work_content,
                    remaining_work_content=job.remaining_work_content,
                    priority=job.priority,
                    current_op_index=job.current_op_index,
                    ops=operations,
                )
            )

        machines = []
        for machine in snapshot.machines:
            segments = [
                SimpleNamespace(start=segment.start, end=segment.end)
                for segment in machine.schedule_segments
            ]
            machines.append(
                SimpleNamespace(
                    machine_id=machine.machine_id,
                    available_from=machine.available_from,
                    speed=machine.speed,
                    schedule_segments=segments,
                )
            )
        return SimpleNamespace(time=snapshot.time, jobs=jobs, machines=machines)


def run_episode(
    agent: Any,
    model_path: Path,
    events: list[Any],
    *,
    max_decisions: int,
    trajectory_path: Path,
    native_tie_seed: int | None = None,
    snapshot_only_agent_view: bool = False,
) -> tuple[dict[str, Any], int, str]:
    model = load_input_model(model_path)
    env = DynaSchedEnv(model, events=copy.deepcopy(events))
    observation = env.reset()
    dynamic_summary = observation.get("dynamic_summary", {}) if isinstance(observation, dict) else {}
    scenario_context = (
        dynamic_summary.get("scenario", {})
        if isinstance(dynamic_summary, dict)
        else {}
    )
    scenario_info = dict(scenario_context) if isinstance(scenario_context, dict) else {}
    emergency_jobs = (
        dynamic_summary.get("emergency_jobs", [])
        if isinstance(dynamic_summary, dict)
        else []
    )
    scenario_info["emergency_jobs"] = list(emergency_jobs or [])
    # Seed Python's global tie-break stream only after environment reset, so
    # simulator setup cannot perturb the native PDR's random-choice sequence.
    if native_tie_seed is not None:
        random.seed(native_tie_seed)
    agent.reset(scenario_info)
    done = False
    decision_count = 0
    action_count = 0

    while not done:
        decision_count += 1
        if decision_count > max_decisions:
            raise RuntimeError(
                f"episode exceeded max_decisions={max_decisions}; no performance result recorded"
            )
        legal_actions = env.legal_actions()
        if not legal_actions:
            observation = env.advance_if_idle()
            continue

        agent_environment = (
            PublicSnapshotOnlyAgentView(env) if snapshot_only_agent_view else env
        )
        action = agent.act(observation, legal_actions, agent_environment)
        if action is None:
            raise AssertionError("agent returned no action for a non-empty legal-action set")
        is_legal = any(
            candidate.get("job_id") == action.get("job_id")
            and candidate.get("machine_group") == action.get("machine_group")
            and action.get("machine_id") in candidate.get("machine_candidates", [])
            for candidate in legal_actions
        )
        if not is_legal:
            raise AssertionError("agent returned an action outside the supplied legal-action set")
        observation, _reward, done, _info = env.step(action)
        action_count += 1

    trajectory = env.get_trajectory()
    metrics = evaluate_trajectory(trajectory)
    if not isinstance(metrics, dict) or not metrics:
        raise AssertionError("DynaSchedBench evaluator returned no metrics")
    if action_count == 0:
        raise AssertionError("episode completed without scheduling an action")

    trajectory_path.parent.mkdir(parents=True, exist_ok=True)
    trajectory_obj = trajectory.model_dump(mode="json")
    trajectory_bytes = json.dumps(
        trajectory_obj,
        ensure_ascii=False,
        sort_keys=True,
        separators=(",", ":"),
        default=_json_default,
    ).encode("utf-8")
    trajectory_path.write_bytes(trajectory_bytes)
    trajectory_digest = hashlib.sha256(trajectory_bytes).hexdigest()
    return metrics, action_count, trajectory_digest


def mean_ci95(values: list[float]) -> tuple[float, float, float]:
    if not values:
        raise ValueError("cannot summarize an empty sample")
    center = mean(values)
    if len(values) < 2:
        return center, center, center
    half_width = 1.96 * stdev(values) / math.sqrt(len(values))
    return center, center - half_width, center + half_width


def run_sweep(args: argparse.Namespace) -> None:
    upstream_repo = Path(os.environ["DSBX_REPOSITORY"])
    source_model = upstream_repo / "docs" / "examples" / "minimal_input_model.json"
    if not source_model.is_file():
        raise FileNotFoundError(source_model)
    binary = Path(args.bridge_binary)
    if not binary.is_file():
        raise FileNotFoundError(binary)

    operation_rules = csv_values(args.operation_rules, uppercase=True)
    machine_rules = csv_values(args.machine_rules, uppercase=True)
    profiles = csv_values(args.profiles, uppercase=True)
    seeds = [int(value) for value in csv_values(args.seeds)]

    unknown_ops = set(operation_rules) - set(NATIVE_OPERATION_RULES)
    unknown_machines = set(machine_rules) - set(MACHINE_RULES)
    unknown_profiles = set(profiles) - {"L1", "L2", "L3"}
    if unknown_ops or unknown_machines or unknown_profiles:
        raise ValueError(
            f"unsupported grid: operations={sorted(unknown_ops)}, "
            f"machines={sorted(unknown_machines)}, profiles={sorted(unknown_profiles)}"
        )
    if not seeds or not operation_rules or not machine_rules or not profiles:
        raise ValueError("seeds, operation rules, machine rules and profiles must be non-empty")

    output = Path(args.output_dir)
    output.mkdir(parents=True, exist_ok=True)
    raw_dir = output / "trajectories"
    raw_dir.mkdir(parents=True, exist_ok=True)
    results_path = output / "episodes.jsonl"
    if results_path.exists() and not args.overwrite:
        raise FileExistsError(f"{results_path} already exists; pass --overwrite to replace it")
    if args.overwrite:
        results_path.unlink(missing_ok=True)

    event_manifest: dict[str, dict[str, Any]] = {}
    aggregate: dict[tuple[str, str, str], dict[str, list[float]]] = defaultdict(
        lambda: defaultdict(list)
    )

    with tempfile.TemporaryDirectory(prefix="symtropy-dsbx-sweep-") as temp:
        temp_dir = Path(temp)
        for seed in seeds:
            seed_model = temp_dir / f"input-model-{seed}.json"
            input_digest = write_seed_model(source_model, seed_model, seed)
            events, event_digest, actual_seed = build_event_stream(seed_model)
            repeat_events, repeat_digest, repeated_seed = build_event_stream(seed_model)
            if actual_seed != seed or repeated_seed != seed or event_digest != repeat_digest:
                raise RuntimeError(
                    f"seeded event generation was not reproducible for seed={seed}: "
                    f"{event_digest}/{repeat_digest}"
                )
            if event_payload(events) != event_payload(repeat_events):
                raise RuntimeError(f"event payload mismatch for repeat generation, seed={seed}")
            event_path = output / f"events-seed-{seed}.json"
            event_path.write_text(
                json.dumps(event_payload(events), ensure_ascii=False, indent=2, sort_keys=True) + "\n",
                encoding="utf-8",
            )
            event_manifest[str(seed)] = {
                "input_model_sha256": input_digest,
                "event_stream_sha256": event_digest,
                "event_count": len(events),
                "events_path": event_path.name,
                "repeated_generation_digest_match": True,
            }

            for operation_rule in operation_rules:
                for machine_rule in machine_rules:
                    native = PDRAgent(
                        op_rule=operation_rule,
                        machine_rule=machine_rule,
                        random_seed=args.native_tie_seed,
                    )
                    native_path = (
                        raw_dir
                        / f"seed-{seed}"
                        / f"native-{operation_rule}-{machine_rule}.json"
                    )
                    native_metrics, native_actions, native_traj_digest = run_episode(
                        native,
                        seed_model,
                        events,
                        max_decisions=args.max_decisions,
                        trajectory_path=native_path,
                        native_tie_seed=args.native_tie_seed,
                        snapshot_only_agent_view=True,
                    )

                    for profile in profiles:
                        cli_rule = operation_rule.lower()
                        bridge = SymtropyDynaSchedAgent(
                            policy=cli_rule,
                            machine_rule=machine_rule,
                            binary_path=binary,
                            observation_profile=profile,
                            upstream_package_version=UPSTREAM_VERSION,
                            upstream_commit_sha=UPSTREAM_COMMIT,
                            episode_id=f"DSBX-{seed}-{operation_rule}-{machine_rule}-{profile}",
                            timeout_seconds=args.action_timeout,
                        )
                        bridge_path = (
                            raw_dir
                            / f"seed-{seed}"
                            / f"symtropy-{operation_rule}-{machine_rule}-{profile}.json"
                        )
                        bridge_metrics, bridge_actions, bridge_traj_digest = run_episode(
                            bridge,
                            seed_model,
                            events,
                            max_decisions=args.max_decisions,
                            trajectory_path=bridge_path,
                            native_tie_seed=None,
                            snapshot_only_agent_view=False,
                        )

                        deltas: dict[str, float | None] = {}
                        for metric in METRICS:
                            native_value = native_metrics.get(metric)
                            bridge_value = bridge_metrics.get(metric)
                            if isinstance(native_value, (int, float)) and isinstance(
                                bridge_value, (int, float)
                            ):
                                deltas[metric] = float(bridge_value) - float(native_value)
                                aggregate[(operation_rule, machine_rule, profile)][metric].append(
                                    float(bridge_value) - float(native_value)
                                )
                            else:
                                deltas[metric] = None

                        record = {
                            "seed": seed,
                            "input_model_sha256": input_digest,
                            "event_stream_sha256": event_digest,
                            "event_count": len(events),
                            "operation_rule": operation_rule,
                            "machine_rule": machine_rule,
                            "observation_profile": profile,
                            "native_baseline_interface": "PUBLIC_SNAPSHOT_ONLY_PDRAgent",
                            "native_tie_protocol": "UPSTREAM_PYTHON_RANDOM_CHOICE_SEEDED",
                            "native_tie_seed": args.native_tie_seed,
                            "symtropy_tie_protocol": (
                                "DETERMINISTIC_JOB_ID_OPERATION_INDEX_GROUP_THEN_LEGAL_MACHINE_ORDER"
                            ),
                            "native_action_count": native_actions,
                            "symtropy_action_count": bridge_actions,
                            "native_trajectory_sha256": native_traj_digest,
                            "symtropy_trajectory_sha256": bridge_traj_digest,
                            "native_trajectory_path": str(native_path.relative_to(output)),
                            "symtropy_trajectory_path": str(bridge_path.relative_to(output)),
                            "native_metrics": native_metrics,
                            "symtropy_metrics": bridge_metrics,
                            "paired_deltas_symtropy_minus_native": deltas,
                        }
                        with results_path.open("a", encoding="utf-8") as handle:
                            handle.write(
                                json.dumps(
                                    record,
                                    ensure_ascii=False,
                                    sort_keys=True,
                                    default=_json_default,
                                )
                                + "\n"
                            )
                        print(
                            json.dumps(
                                {
                                    "seed": seed,
                                    "operation_rule": operation_rule,
                                    "machine_rule": machine_rule,
                                    "profile": profile,
                                    "event_digest": event_digest,
                                    "actions": [native_actions, bridge_actions],
                                    "delta": {
                                        key: deltas[key]
                                        for key in (
                                            "makespan",
                                            "total_flow_time",
                                            "total_tardiness",
                                        )
                                    },
                                },
                                sort_keys=True,
                            ),
                            flush=True,
                        )

    summary: list[dict[str, Any]] = []
    for (operation_rule, machine_rule, profile), metric_values in sorted(aggregate.items()):
        row: dict[str, Any] = {
            "operation_rule": operation_rule,
            "machine_rule": machine_rule,
            "observation_profile": profile,
            "paired_seed_count": len(seeds),
            "tie_protocol_note": (
                "Native PDR uses seeded Python random.choice; Symtropy uses deterministic "
                "identity/order tie-breaking. Treat deltas as policy-plus-tie-protocol comparison."
            ),
        }
        for metric, values in sorted(metric_values.items()):
            center, lower, upper = mean_ci95(values)
            row[f"{metric}_delta_mean"] = center
            row[f"{metric}_delta_ci95_low_normal_approx"] = lower
            row[f"{metric}_delta_ci95_high_normal_approx"] = upper
        summary.append(row)

    summary_path = output / "paired_summary.json"
    summary_path.write_text(
        json.dumps(summary, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    manifest = {
        "benchmark": "DynaSchedBench",
        "upstream_repository": "https://github.com/dsbx7/DynaSchedBench",
        "upstream_commit": UPSTREAM_COMMIT,
        "upstream_version": UPSTREAM_VERSION,
        "seed_event_streams": event_manifest,
        "operation_rules": operation_rules,
        "machine_rules": machine_rules,
        "observation_profiles": profiles,
        "seeds": seeds,
        "native_tie_seed": args.native_tie_seed,
        "native_baseline_interface": "PUBLIC_SNAPSHOT_ONLY_PDRAgent",
        "primary_metrics": list(METRICS),
        "raw_episodes": results_path.name,
        "summary": summary_path.name,
        "claim_ceiling": (
            "Paired benchmark results for the declared task/model/seeds only. No SOTA or "
            "industrial superiority claim. Native and Symtropy tie-breaking protocols differ."
        ),
    }
    (output / "manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(
        json.dumps(
            {
                "completed_pairs": len(seeds) * len(operation_rules) * len(machine_rules) * len(profiles),
                "output_dir": str(output),
                "manifest": "manifest.json",
                "summary": "paired_summary.json",
            },
            sort_keys=True,
        ),
        flush=True,
    )


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seeds", default="42,43,44", help="comma-separated model seeds")
    parser.add_argument(
        "--operation-rules",
        default="SPT,MWKR,FIFO",
        help="comma-separated native PDR operation rules; choose all eight for full grid",
    )
    parser.add_argument(
        "--machine-rules",
        default="LIT,LWL,SPT",
        help="comma-separated native PDR machine rules",
    )
    parser.add_argument(
        "--profiles",
        default="L1",
        help="comma-separated Symtropy bridge profiles: L1,L2,L3",
    )
    parser.add_argument("--output-dir", required=True)
    parser.add_argument(
        "--bridge-binary",
        default=os.environ.get("SYMTROPY_DSBX_BRIDGE_BIN", "target/release/mfg-policy-dsbx-bridge"),
    )
    parser.add_argument(
        "--native-tie-seed",
        type=int,
        default=424242,
        help="independent Python random seed for upstream native PDR tie-breaking",
    )
    parser.add_argument("--action-timeout", type=float, default=3.0)
    parser.add_argument("--max-decisions", type=int, default=10_000)
    parser.add_argument("--overwrite", action="store_true")
    return parser.parse_args()


if __name__ == "__main__":
    run_sweep(parse_args())
