#!/usr/bin/env python3
"""Independent test-only challenger for CFI-Space temporal observer receipts.

This is not a production scorer. It intentionally re-parses the source bundle,
joins evaluator-side provenance, and independently recomputes trajectory-clustered
diagnostic summaries for parity with the Rust adapter.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from collections import defaultdict
from pathlib import Path

PROFILE_ID = "symthaea-spacecraft-temporal-observer-v0.1"
PRODUCER = "symthaea-vision-manifold"
HORIZONS = [33_000, 100_000, 500_000, 1_000_000]
SCHEMA_VERSION = 3
MAX_PATCH_CELLS = 1_048_576
MAX_PATCH_TOP_K = 128


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def sha256(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def mean_u(values: list[int]) -> int | None:
    if not values:
        return None
    return (sum(values) + len(values) // 2) // len(values)


def mean_i(values: list[int]) -> int | None:
    if not values:
        return None
    total = sum(values)
    count = len(values)
    if total >= 0:
        return (total + count // 2) // count
    return -((-total + count // 2) // count)


def bundle_payload_digests(root: Path, episode: dict) -> dict[str, str]:
    rel = Path(episode["input_bundle_path"])
    require(not rel.is_absolute() and all(part not in ("", ".", "..") for part in rel.parts),
            f"{episode['episode_id']}: unsafe bundle path")
    resolved_root = root.resolve(strict=True)
    path = (resolved_root / rel).resolve(strict=True)
    require(path.is_relative_to(resolved_root), f"{episode['episode_id']}: bundle escaped root")
    data = path.read_bytes()
    require(sha256(data) == episode["input_bundle_sha256"], f"{episode['episode_id']}: bundle digest mismatch")
    lines = data.decode("utf-8").splitlines()
    expected = [
        "CFI_SPACE_SYNTHETIC_NON_IMAGE_PAYLOAD_V1",
        f"episode={episode['episode_id']}",
        "frame_budget={};expected_frame_count={};first_sequence={};horizon_us={}".format(
            episode["frame_budget"], episode["expected_frame_count"],
            episode["first_sequence"], episode["horizon_us"]
        ),
    ]
    require(lines[:3] == expected, f"{episode['episode_id']}: bundle header mismatch")
    require(len(lines) == 3 + len(episode["frames"]), f"{episode['episode_id']}: source frame count mismatch")
    output = {}
    for index, frame in enumerate(episode["frames"]):
        modalities = ",".join(frame["modalities"])
        prefix = (
            f"frame={index};frame_id={frame['frame_id']};sequence={frame['sequence']};"
            f"timestamp_us={frame['timestamp_us']};modalities={modalities};payload="
        )
        row = lines[index + 3]
        require(row.startswith(prefix) and len(row) > len(prefix),
                f"{episode['episode_id']}: frame {index} metadata/payload mismatch")
        require(frame["frame_id"] not in output, f"{episode['episode_id']}: duplicate frame ID")
        output[frame["frame_id"]] = sha256(row[len(prefix):].encode())
    return output


def validate_witness(w: dict, episode: dict, ledger_row: dict, contract: dict,
                     frame: dict, binding: dict, index: int, raw_digest: str) -> None:
    require(w["schema_version"] == SCHEMA_VERSION and w["producer"] == PRODUCER,
            f"{episode['episode_id']}: producer/schema mismatch")
    require(bool(w["producer_version"].strip()), "empty producer version")
    require(w["observer_profile_id"] == contract["observer_profile_id"] == PROFILE_ID,
            "observer profile ID mismatch")
    require(w["observer_profile_sha256"] == contract["observer_profile_sha256"], "profile digest mismatch")
    require(w["frozen_model_sha256"] == contract["frozen_model_sha256"], "model digest mismatch")
    for key in ("observer_profile_sha256", "frozen_model_sha256", "raw_frame_sha256"):
        value = w[key]
        require(len(value) == 64 and all(c in "0123456789abcdef" for c in value), f"malformed {key}")
    require(w["raw_frame_sha256"] == raw_digest, "raw frame digest does not match source payload")
    require(w["observer_only"] and w["learning_frozen"] and not w["raw_frame_retained"]
            and not w["actuation_authority"] and not w["pose_probability_claim"]
            and not w["source_authentication_claim"] and not w["physical_truth_claim"],
            "observer-only claim boundary violated")
    require(w["width"] == contract["width"] and w["height"] == contract["height"]
            and w["channels"] == contract["channels"], "observer geometry mismatch")
    require(w["accepted_frame_count"] == index + 1
            and w["expected_frame_count"] == contract["expected_frame_count"]
            and w["fixed_horizon_us"] == contract["fixed_horizon_us"], "observer count/horizon mismatch")
    elapsed = frame["timestamp_us"] - episode["frames"][0]["timestamp_us"]
    require(elapsed >= 0 and w["horizon_elapsed_us"] == elapsed
            and elapsed <= contract["fixed_horizon_us"], "stale/out-of-scope horizon elapsed")
    expected_status = "warming_up" if index == 0 else "observed"
    require(w["status"] == expected_status, "warm-up/observed status mismatch")

    identity = w["identity"]
    unit = ledger_row["independent_unit"]
    expected_identity = {
        "episode_id": episode["episode_id"],
        "target_id": unit["target_id"],
        "session_id": unit["session_id"],
        "trajectory_id": unit["trajectory_id"],
        "frame_id": frame["frame_id"],
        "sensor_id": binding["sensor_id"],
        "source_evidence_id": binding["source_evidence_id"],
        "sequence": frame["sequence"],
        "timestamp_us": frame["timestamp_us"],
        "modality": "Visible",
        "clock_profile_sha256": binding["clock_profile_sha256"],
        "calibration_sha256": binding["calibration_sha256"],
        "roi_sha256": binding["roi_sha256"],
        "preprocessing_sha256": binding["preprocessing_sha256"],
    }
    require(identity == expected_identity, "identity/provenance join mismatch")
    require("rgb" in frame["modalities"], "witness frame lacks visible RGB source")


def validate_metrics(metrics: dict, status: str, accepted: int, episode_id: str, frame_id: str) -> None:
    n = len(HORIZONS)
    arrays = [
        metrics["horizon_prediction_error_q16_16"],
        metrics["horizon_persistence_error_q16_16"],
        metrics["horizon_relative_skill_q16_16"],
        metrics["horizon_sample_counts"],
        metrics["horizon_mean_lateness_us"],
        metrics["horizon_dropped_forecasts"],
        metrics["horizon_expired_forecasts"],
    ]
    require(all(len(row) == n for row in arrays), f"{episode_id}/{frame_id}: horizon array length mismatch")
    if status == "warming_up":
        require(metrics["prediction_error_q16_16"] is None
                and metrics["cross_scale_prediction_error_q16_16"] is None
                and all(value == 0 for value in metrics["horizon_sample_counts"]),
                f"{episode_id}/{frame_id}: warming-up metrics contain forecast history")

    rows = metrics["patch_grid_rows"]
    cols = metrics["patch_grid_cols"]
    cells = rows * cols
    require(rows > 0 and cols > 0 and metrics["patch_size_pixels"] > 0
            and cells <= MAX_PATCH_CELLS
            and metrics["patch_surprise_nonzero_count"] <= cells
            and metrics["salient_patch_count"] <= cells
            and len(metrics["patch_surprise_top_k"]) <= MAX_PATCH_TOP_K
            and len(metrics["patch_surprise_top_k"]) <= metrics["patch_surprise_nonzero_count"],
            f"{episode_id}/{frame_id}: patch bounds invalid")
    seen = set()
    previous = None
    for patch in metrics["patch_surprise_top_k"]:
        require(0 <= patch["row"] < rows and 0 <= patch["col"] < cols and patch["value_q16_16"] > 0,
                f"{episode_id}/{frame_id}: patch coordinate/value invalid")
        linear = patch["row"] * cols + patch["col"]
        require(linear not in seen, f"{episode_id}/{frame_id}: duplicate patch coordinate")
        seen.add(linear)
        key = (patch["value_q16_16"], linear)
        require(previous is None or not (key[0] > previous[0] or (key[0] == previous[0] and key[1] < previous[1])),
                f"{episode_id}/{frame_id}: top-k ordering invalid")
        previous = key

    for i in range(n):
        count = metrics["horizon_sample_counts"][i]
        error = metrics["horizon_prediction_error_q16_16"][i]
        persistence = metrics["horizon_persistence_error_q16_16"][i]
        skill = metrics["horizon_relative_skill_q16_16"][i]
        lateness = metrics["horizon_mean_lateness_us"][i]
        dropped = metrics["horizon_dropped_forecasts"][i]
        expired = metrics["horizon_expired_forecasts"][i]
        require(count + dropped + expired <= accepted,
                f"{episode_id}/{frame_id}: forecast outcomes exceed accepted frames")
        if count == 0:
            require(error is None and persistence is None and skill is None and lateness is None,
                    f"{episode_id}/{frame_id}: zero-sample fields must be null")
        else:
            require(error is not None and persistence is not None and skill is not None and lateness is not None,
                    f"{episode_id}/{frame_id}: matured sample lacks a metric")
            require(-65536 <= skill <= 65536, f"{episode_id}/{frame_id}: skill outside [-1,1]")
            delta = error - persistence
            require(not (delta < -4 and skill < 0) and not (delta > 4 and skill > 0),
                    f"{episode_id}/{frame_id}: skill sign contradicts persistence error")


def score(manifest: dict, ledger: dict, predictions: dict, root: Path) -> dict:
    require(manifest["schema_version"] == ledger["schema_version"] == predictions["schema_version"] == 1,
            "unsupported input schema")
    require(manifest["benchmark_id"] == ledger["benchmark_id"] == predictions["benchmark_id"],
            "benchmark ID mismatch")
    candidate = {row["episode_id"]: row for row in manifest["episodes"]}
    truth = {row["episode_id"]: row for row in ledger["episodes"]}
    pred = {row["episode_id"]: row for row in predictions["predictions"]}
    require(len(candidate) == len(manifest["episodes"]) and set(candidate) == set(truth) == set(pred),
            "episode identity sets mismatch or duplicate")

    episode_rows = []
    witness_frames = 0
    warming = 0
    observed = 0
    dropped_total = 0
    expired_total = 0
    for episode_id in sorted(candidate):
        c = candidate[episode_id]
        l = truth[episode_id]
        p = pred[episode_id]
        require(p["input_bundle_sha256"] == c["input_bundle_sha256"], f"{episode_id}: prediction digest mismatch")
        witnesses = p.get("temporal_observer_witnesses", [])
        if not witnesses:
            continue
        contract = l.get("temporal_observer")
        require(contract is not None, f"{episode_id}: witnesses lack evaluator contract")
        require(contract["observer_profile_id"] == PROFILE_ID
                and contract["prediction_horizons_us"] == HORIZONS
                and contract["fixed_horizon_us"] > 0
                and contract["expected_frame_count"] == c["expected_frame_count"] == len(c["frames"])
                and len(contract["frame_bindings"]) == len(c["frames"]),
                f"{episode_id}: observer contract mismatch")
        for name in ("observer_profile_sha256", "frozen_model_sha256"):
            value = contract[name]
            require(len(value) == 64 and all(ch in "0123456789abcdef" for ch in value),
                    f"{episode_id}: malformed contract digest {name}")
        payloads = bundle_payload_digests(root, c)
        require(len(witnesses) == len(c["frames"]) and all("rgb" in f["modalities"] for f in c["frames"]),
                f"{episode_id}: incomplete visible witness coverage")
        require(c["frame_budget"] == c["expected_frame_count"] and c["frames"], f"{episode_id}: frame count invalid")
        frame_ids = set()
        prev_timestamp = None
        for i, (frame, binding, witness) in enumerate(zip(c["frames"], contract["frame_bindings"], witnesses)):
            require(frame["sequence"] == c["first_sequence"] + i and frame["timestamp_us"] > (prev_timestamp or 0)
                    and frame["frame_id"] not in frame_ids, f"{episode_id}: candidate frame order invalid")
            frame_ids.add(frame["frame_id"])
            prev_timestamp = frame["timestamp_us"]
            require(binding["frame_id"] == frame["frame_id"], f"{episode_id}: binding frame order mismatch")
            for key in ("clock_profile_sha256", "calibration_sha256", "roi_sha256", "preprocessing_sha256"):
                value = binding[key]
                require(len(value) == 64 and all(ch in "0123456789abcdef" for ch in value),
                        f"{episode_id}: malformed frame digest {key}")
            validate_witness(witness, c, l, contract, frame, binding, i, payloads[frame["frame_id"]])
            validate_metrics(witness["metrics"], witness["status"], witness["accepted_frame_count"], episode_id, frame["frame_id"])
            witness_frames += 1
            if witness["status"] == "warming_up":
                warming += 1
            else:
                observed += 1
        last = witnesses[-1]
        metrics = last["metrics"]
        dropped_total += sum(metrics["horizon_dropped_forecasts"])
        expired_total += sum(metrics["horizon_expired_forecasts"])
        denom = max(last["accepted_frame_count"], 1)
        episode_horizons = []
        for i in range(len(HORIZONS)):
            count = metrics["horizon_sample_counts"][i]
            if count == 0:
                episode_horizons.append(None)
            else:
                episode_horizons.append({
                    "forecast_error": metrics["horizon_prediction_error_q16_16"][i],
                    "persistence_error": metrics["horizon_persistence_error_q16_16"][i],
                    "relative_skill": metrics["horizon_relative_skill_q16_16"][i],
                    "sample_count": count,
                    "dropped": metrics["horizon_dropped_forecasts"][i],
                    "expired": metrics["horizon_expired_forecasts"][i],
                    "lateness_us": metrics["horizon_mean_lateness_us"][i],
                })
        unit = l["independent_unit"]
        episode_rows.append({
            "unit": (unit["target_id"], unit["session_id"], unit["trajectory_id"], unit["sensor_rig_id"]),
            "motion_surprise": metrics["motion_surprise_q16_16"],
            "manifold_coherence": metrics["manifold_coherence_q16_16"],
            "attention_entropy": metrics["attention_entropy_q16_16"],
            "encode_time_per_frame": metrics["encode_time_us"] // denom,
            "evolve_time_per_frame": metrics["evolve_time_us"] // denom,
            "horizons": episode_horizons,
        })

    def cluster_scalar(field: str) -> int | None:
        units = defaultdict(list)
        for row in episode_rows:
            units[row["unit"]].append(row[field])
        unit_means = [mean_u(values) for values in units.values()]
        return mean_u([v for v in unit_means if v is not None])

    horizon_rows = []
    for index, horizon in enumerate(HORIZONS):
        by_unit = defaultdict(list)
        episodes_with_samples = 0
        matured_samples = 0
        dropped = 0
        expired = 0
        for row in episode_rows:
            sample = row["horizons"][index]
            if sample is not None:
                by_unit[row["unit"]].append(sample)
                episodes_with_samples += 1
                matured_samples += sample["sample_count"]
                dropped += sample["dropped"]
                expired += sample["expired"]
        means_forecast = []
        means_persistence = []
        means_skill = []
        means_lateness = []
        for rows in by_unit.values():
            means_forecast.append(mean_u([r["forecast_error"] for r in rows]))
            means_persistence.append(mean_u([r["persistence_error"] for r in rows]))
            means_skill.append(mean_i([r["relative_skill"] for r in rows]))
            means_lateness.append(mean_u([r["lateness_us"] for r in rows]))
        horizon_rows.append({
            "horizon_us": horizon,
            "independent_units": len(by_unit),
            "episodes_with_matured_samples": episodes_with_samples,
            "matured_forecast_samples": matured_samples,
            "mean_forecast_error_q16_16_per_independent_unit": mean_u([x for x in means_forecast if x is not None]),
            "mean_persistence_error_q16_16_per_independent_unit": mean_u([x for x in means_persistence if x is not None]),
            "mean_relative_skill_q16_16_per_independent_unit": mean_i([x for x in means_skill if x is not None]),
            "dropped_forecasts_latest_per_episode": dropped,
            "expired_forecasts_latest_per_episode": expired,
            "mean_lateness_us_per_independent_unit": mean_u([x for x in means_lateness if x is not None]),
        })

    return {
        "schema_version": 1,
        "lane": "symthaea_temporal_observer_diagnostic",
        "episodes_with_witness": len(episode_rows),
        "witness_frames": witness_frames,
        "warming_up_frames": warming,
        "observed_frames": observed,
        "horizons": horizon_rows,
        "mean_motion_surprise_q16_16_per_independent_unit": cluster_scalar("motion_surprise"),
        "mean_manifold_coherence_q16_16_per_independent_unit": cluster_scalar("manifold_coherence"),
        "mean_attention_entropy_q16_16_per_independent_unit": cluster_scalar("attention_entropy"),
        "mean_encode_time_us_per_frame_per_independent_unit": cluster_scalar("encode_time_per_frame"),
        "mean_evolve_time_us_per_frame_per_independent_unit": cluster_scalar("evolve_time_per_frame"),
        "total_dropped_forecasts_latest_per_episode": dropped_total,
        "total_expired_forecasts_latest_per_episode": expired_total,
        "claim_boundary": "diagnostic only; not pose probability, pose qualification, physical truth, source authentication, sensor independence or maneuver authority",
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--ledger", required=True, type=Path)
    parser.add_argument("--predictions", required=True, type=Path)
    parser.add_argument("--bundle-root", required=True, type=Path)
    args = parser.parse_args()
    manifest = json.loads(args.manifest.read_text())
    ledger = json.loads(args.ledger.read_text())
    predictions = json.loads(args.predictions.read_text())
    report = score(manifest, ledger, predictions, args.bundle_root)
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError, KeyError, OSError) as error:
        raise SystemExit(f"cfi-space-temporal-observer-challenger: {error}")
