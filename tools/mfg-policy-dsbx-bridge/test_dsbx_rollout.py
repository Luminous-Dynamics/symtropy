"""Pinned paired DynaSchedBench rollout using the sweep runner's exact fixture path."""
from __future__ import annotations

import json
import os
import tempfile
from pathlib import Path

from dsbx.Agents.PDRs.agent import PDRAgent

from agent import SymtropyDynaSchedAgent
from benchmark_sweep import build_event_stream, event_payload, run_episode, write_seed_model


UPSTREAM_COMMIT = "08975bf4a0473c5dff9177393bc6743db9ddc946"
SEED = 42
NATIVE_TIE_SEED = 424242


def main() -> None:
    upstream_repo = Path(os.environ["DSBX_REPOSITORY"])
    source_model = upstream_repo / "docs" / "examples" / "minimal_input_model.json"
    if not source_model.is_file():
        raise FileNotFoundError(source_model)

    binary = Path(os.environ["SYMTROPY_DSBX_BRIDGE_BIN"])
    if not binary.is_file():
        raise FileNotFoundError(binary)

    with tempfile.TemporaryDirectory(prefix="symtropy-dsbx-parity-") as temp:
        temp_dir = Path(temp)
        seed_model = temp_dir / f"input-model-{SEED}.json"
        input_digest = write_seed_model(source_model, seed_model, SEED)

        events, event_digest, actual_seed = build_event_stream(seed_model)
        repeated_events, repeated_digest, repeated_seed = build_event_stream(seed_model)
        if actual_seed != SEED or repeated_seed != SEED or event_digest != repeated_digest:
            raise RuntimeError(
                "DynaSchedBench event generation was not reproducible for the same "
                f"seeded input: first={event_digest}/{actual_seed}, "
                f"repeat={repeated_digest}/{repeated_seed}"
            )
        if event_payload(events) != event_payload(repeated_events):
            raise RuntimeError("repeat event generation changed the event payload")

        native = PDRAgent(op_rule="SPT", machine_rule="LIT", random_seed=NATIVE_TIE_SEED)
        bridge = SymtropyDynaSchedAgent(
            policy="spt",
            machine_rule="LIT",
            binary_path=binary,
            observation_profile="L1",
            upstream_package_version="0.3.0",
            upstream_commit_sha=UPSTREAM_COMMIT,
            episode_id=f"PINNED-DSBX-MINIMAL-SEED-{SEED}",
            timeout_seconds=3.0,
        )

        native_metrics, native_actions, native_trajectory_digest = run_episode(
            native,
            seed_model,
            events,
            max_decisions=10_000,
            trajectory_path=temp_dir / "native-trajectory.json",
            native_tie_seed=NATIVE_TIE_SEED,
            snapshot_only_agent_view=True,
        )
        bridge_metrics, bridge_actions, bridge_trajectory_digest = run_episode(
            bridge,
            seed_model,
            events,
            max_decisions=10_000,
            trajectory_path=temp_dir / "symtropy-trajectory.json",
        )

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
                    "input_model_sha256": input_digest,
                    "event_stream_sha256": event_digest,
                    "event_count": len(events),
                    "seed": SEED,
                    "event_generation_reproducible": True,
                    "fixture_generator": "benchmark_sweep.build_event_stream",
                    "native_baseline_interface": "PUBLIC_SNAPSHOT_ONLY_PDRAgent",
                    "native_tie_protocol": "UPSTREAM_PYTHON_RANDOM_CHOICE_SEEDED",
                    "native_tie_seed": NATIVE_TIE_SEED,
                    "symtropy_tie_protocol": "DETERMINISTIC_JOB_ID_OPERATION_INDEX_GROUP_THEN_LEGAL_MACHINE_ORDER",
                    "native_pdr_spt_lit": {
                        "actions": native_actions,
                        "trajectory_sha256": native_trajectory_digest,
                        "metrics": native_metrics,
                    },
                    "symtropy_spt_lit": {
                        "actions": bridge_actions,
                        "trajectory_sha256": bridge_trajectory_digest,
                        "metrics": bridge_metrics,
                    },
                    "parity_metrics": list(parity_metrics),
                    "parity_mismatches": mismatches,
                },
                sort_keys=True,
                indent=2,
            )
        )
        # The official PDR uses seeded random tie-breaking while Symtropy
        # deliberately uses deterministic identity/order ties. Different valid
        # schedules are a benchmark observation, not a bridge integration failure.
        # Illegal actions, incomplete episodes and absent metrics already fail in
        # run_episode(); report all metric deltas for downstream analysis.


if __name__ == "__main__":
    main()
