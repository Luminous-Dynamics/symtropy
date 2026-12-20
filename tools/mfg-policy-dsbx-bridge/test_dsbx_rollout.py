"""Pinned end-to-end rollout against the real DynaSchedBench simulator."""
from __future__ import annotations

import os
from pathlib import Path
from typing import Any

from dsbx.Agents.PDRs.agent import PDRAgent
from dsbx.Env import DynaSchedEnv
from dsbx.Eval.Metrics import evaluate_trajectory
from dsbx.Gen import load_input_model

from agent import SymtropyDynaSchedAgent


UPSTREAM_COMMIT = "08975bf4a0473c5dff9177393bc6743db9ddc946"


def run_episode(agent: Any, input_model: Path) -> tuple[dict[str, Any], int]:
    model = load_input_model(input_model)
    env = DynaSchedEnv(model)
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
            raise AssertionError("bridge/native PDR returned no action for a non-empty legal set")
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

    native = PDRAgent(op_rule="SPT", machine_rule="LIT", random_seed=42)
    bridge = SymtropyDynaSchedAgent(
        policy="spt",
        machine_rule="LIT",
        binary_path=binary,
        observation_profile="L1",
        upstream_package_version="0.3.0",
        upstream_commit_sha=UPSTREAM_COMMIT,
        episode_id="PINNED-DSBX-MINIMAL",
        timeout_seconds=3.0,
    )

    native_metrics, native_actions = run_episode(native, input_model)
    bridge_metrics, bridge_actions = run_episode(bridge, input_model)
    print(
        {
            "upstream_commit": UPSTREAM_COMMIT,
            "native_pdr_spt_lit": {
                "actions": native_actions,
                "metrics": native_metrics,
            },
            "symtropy_spt_lit": {
                "actions": bridge_actions,
                "metrics": bridge_metrics,
            },
        }
    )


if __name__ == "__main__":
    main()
