"""Pinned end-to-end rollout against the real DynaSchedBench simulator.

The generator is run twice to verify that its seeded event stream is stable.
Both policies then receive deep copies of that exact same event stream; neither
policy is permitted to auto-generate its own comparison instance.
"""
from __future__ import annotations

import copy
import hashlib
import json
import os
from pathlib import Path
from typing import Any

from dsbx.Agents.PDRs.agent import PDRAgent
from dsbx.Env import DynaSchedEnv
from dsbx.Eval.Metrics import evaluate_trajectory
from dsbx.Gen import FastPathConstructor, SeedManager, load_input_model

from agent import SymtropyDynaSchedAgent


UPSTREAM_COMMIT = "08975bf4a0473c5dff9177393bc6743db9ddc946"


def event_payload(events: list[Any]) -> list[dict[str, Any]]:
    payload: list[dict[str, Any]] = []
    for event in events:
        model_dump = getattr(event, "model_dump", None)
        if callable(model_dump):
            item = model_dump(mode="json")
        elif isinstance(event, dict):
            item = event
        else:
            raise TypeError(f"Unsupported DynaSchedBench event representation: {type(event)!r}")
        if not isinstance(item, dict):
            raise TypeError("DynaSchedBench event did not serialize as an object")
        payload.append(item)
    return payload


def digest_json(value: Any) -> str:
    canonical = json.dumps(
        value,
        ensure_ascii=False,
        sort_keys=True,
        separators=(",", ":"),
    ).encode("utf-8")
    return hashlib.sha256(canonical).hexdigest()


def generate_event_stream(input_model: Path) -> tuple[list[Any], str, int]:
    model = load_input_model(input_model)
    constructor = FastPathConstructor(model, SeedManager(int(model.meta.seed)))
    events = constructor.generate_events()
    payload = event_payload(events)
    return events, digest_json(payload), int(model.meta.seed)


def run_episode(
    agent: Any,
    input_model: Path,
    events: list[Any],
) -> tuple[dict[str, Any], int]:
    model = load_input_model(input_model)
    env = DynaSchedEnv(model, events=copy.deepcopy(events))
    agent.reset({})
    observation = env.reset()
    done = False
    decision_count = 0
    action_count = 0

    while not done:
        decision_count += 1
        if decision_count > 10_000:
            raise RuntimeError("DynaSchedBench episode exceeded 10,000 decisions")
        legal_actions = env.legal_actions()
        if not legal_actions:
            observation = env.advance_if_idle()
            continue

        action = agent.act(observation, legal_actions, env)
        if action is None:
            raise AssertionError("agent returned no action for a non-empty legal set")
        legal = any(
            candidate.get("job_id") == action.get("job_id")
            and candidate.get("machine_group") == action.get("machine_group")
            and action.get("machine_id") in candidate.get("machine_candidates", [])
            for candidate in legal_actions
        )
        if not legal:
            raise AssertionError("agent returned an action outside the simulator legal-action set")
        observation, reward, done, info = env.step(action)
        action_count += 1

    trajectory = env.get_trajectory()
    metrics = evaluate_trajectory(trajectory)
    if not isinstance(metrics, dict) or not metrics:
        raise AssertionError("DynaSchedBench evaluator returned no metrics")
    if action_count == 0:
        raise AssertionError("episode completed without scheduling any actions")
    return metrics, action_count


def main() -> None:
    repo = Path(os.environ["DSBX_REPOSITORY"])
    input_model = repo / "docs" / "examples" / "minimal_input_model.json"
    if not input_model.is_file():
        raise FileNotFoundError(input_model)
    binary = Path(os.environ["SYMTROPY_DSBX_BRIDGE_BIN"])
    if not binary.is_file():
        raise FileNotFoundError(binary)

    model_sha256 = hashlib.sha256(input_model.read_bytes()).hexdigest()
    events, event_digest, seed = generate_event_stream(input_model)
    repeated_events, repeated_digest, repeated_seed = generate_event_stream(input_model)
    if event_digest != repeated_digest or seed != repeated_seed:
        raise RuntimeError(
            "DynaSchedBench event generation was not reproducible for the same input seed: "
            f"first={event_digest}/{seed}, repeat={repeated_digest}/{repeated_seed}"
        )
    if event_payload(events) != event_payload(repeated_events):
        raise RuntimeError("DynaSchedBench event payload changed despite an identical digest")

    native = PDRAgent(op_rule="SPT", machine_rule="LIT", random_seed=42)
    bridge = SymtropyDynaSchedAgent(
        policy="spt",
        machine_rule="LIT",
        binary_path=binary,
        observation_profile="L1",
        upstream_package_version="0.3.0",
        upstream_commit_sha=UPSTREAM_COMMIT,
        episode_id=f"PINNED-DSBX-MINIMAL-SEED-{seed}",
        timeout_seconds=3.0,
    )

    native_metrics, native_actions = run_episode(native, input_model, events)
    bridge_metrics, bridge_actions = run_episode(bridge, input_model, events)

    parity_metrics = (
        "makespan",
        "total_flow_time",
        "total_tardiness",
        "throughput",
        "avg_utilization_global",
        "reschedule_steps",
        "schedule_edit_intensity",
    )
    mismatches = {
        metric: {
            "native": native_metrics.get(metric),
            "symtropy": bridge_metrics.get(metric),
        }
        for metric in parity_metrics
        if native_metrics.get(metric) != bridge_metrics.get(metric)
    }
    print(
        json.dumps(
            {
                "upstream_commit": UPSTREAM_COMMIT,
                "input_model_sha256": model_sha256,
                "event_stream_sha256": event_digest,
                "event_count": len(events),
                "seed": seed,
                "event_generation_reproducible": True,
                "native_pdr_spt_lit": {
                    "actions": native_actions,
                    "metrics": native_metrics,
                },
                "symtropy_spt_lit": {
                    "actions": bridge_actions,
                    "metrics": bridge_metrics,
                },
                "parity_metrics": list(parity_metrics),
                "parity_mismatches": mismatches,
            },
            sort_keys=True,
            indent=2,
        )
    )
    if mismatches or native_actions != bridge_actions:
        raise AssertionError(
            "Symtropy SPT/LIT smoke diverged from pinned native PDR on the shared event stream: "
            f"{mismatches}; actions={native_actions}/{bridge_actions}"
        )


if __name__ == "__main__":
    main()
