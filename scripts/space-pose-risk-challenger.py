#!/usr/bin/env python3
"""Independent test-only challenger for spacecraft selective pose risk receipts."""
from __future__ import annotations

import argparse
import json
import math
from collections import defaultdict
from pathlib import Path

Q16 = 65536
BINS = 10
BOOTSTRAP = 10000
MASK = (1 << 64) - 1


def mean_u(values):
    return None if not values else (sum(values) + len(values) // 2) // len(values)


def p95(values):
    if not values:
        return None
    ordered = sorted(values)
    return ordered[((95 * len(ordered) + 99) // 100) - 1]


def rate(numerator, denominator):
    if denominator == 0:
        return None
    return min(Q16, (numerator * Q16 + denominator // 2) // denominator)


def round_positive(value):
    return int(math.floor(value + 0.5))


def qnorm(q):
    return math.sqrt(sum(x * x for x in q))


def rotation_error_mdeg(truth, estimate):
    a = truth["orientation_quaternion_wxyz"]
    b = estimate["orientation_quaternion_wxyz"]
    dot = sum(x * y for x, y in zip(a, b)) / (qnorm(a) * qnorm(b))
    return round_positive(2.0 * math.degrees(math.acos(min(1.0, abs(dot)))) * 1000.0)


def translation_error_um(truth, estimate):
    a = truth["position_metres"]
    b = estimate["position_metres"]
    return round_positive(math.sqrt(sum((x-y)**2 for x, y in zip(a,b))) * 1_000_000.0)


def xorshift(state):
    value = state
    value ^= value >> 12
    value ^= (value << 25) & MASK
    value ^= value >> 27
    state = value & MASK
    return (state, (state * 0x2545F4914F6CDD1D) & MASK)


def bootstrap(values, seed):
    if not values:
        return None
    state = seed if seed else 0x9E3779B97F4A7C15
    samples = []
    n = len(values)
    for _ in range(BOOTSTRAP):
        total = 0
        for _ in range(n):
            state, random_value = xorshift(state)
            total += values[random_value % n]
        samples.append((total + n // 2) // n)
    samples.sort()
    return [samples[((BOOTSTRAP - 1) * 25) // 1000],
            samples[((BOOTSTRAP - 1) * 975) // 1000]]


def calibration(rows):
    proposals = [row for row in rows if row["has_pose"] and row["confidence"] is not None]
    counts = [0] * BINS
    confidence_sums = [0] * BINS
    correct_sums = [0] * BINS
    squared_error_sum = 0
    for row in proposals:
        confidence = row["confidence"]
        target = Q16 if row["within"] else 0
        error = confidence - target
        squared_error_sum += error * error
        bin_index = min(BINS - 1, (confidence * BINS) // (Q16 + 1))
        counts[bin_index] += 1
        confidence_sums[bin_index] += confidence
        if row["within"]:
            correct_sums[bin_index] += 1
    bins = []
    for i in range(BINS):
        bins.append({
            "bin_index": i,
            "prediction_count": counts[i],
            "mean_confidence_q16_16": None if counts[i] == 0 else (confidence_sums[i] + counts[i] // 2) // counts[i],
            "observed_accuracy_q16_16": rate(correct_sums[i], counts[i]),
        })
    total = max(len(proposals), 1)
    brier = (squared_error_sum + Q16 * total // 2) // (Q16 * total)
    ece_sum = 0
    for row in bins:
        if row["mean_confidence_q16_16"] is not None and row["observed_accuracy_q16_16"] is not None:
            ece_sum += row["prediction_count"] * abs(row["mean_confidence_q16_16"] - row["observed_accuracy_q16_16"])
    ece = 0 if not proposals else (ece_sum + len(proposals) // 2) // len(proposals)
    return {
        "brier_score_q16_16": min(Q16, brier),
        "expected_calibration_error_q16_16": min(Q16, ece),
        "bins": bins,
    }


def score(candidate, evaluator):
    require(candidate["schema_version"] == evaluator["schema_version"] == 1, "schema mismatch")
    require(candidate["benchmark_id"] == evaluator["benchmark_id"], "benchmark mismatch")
    require(candidate["dataset_revision"] == evaluator["dataset_revision"], "dataset revision mismatch")
    require(len(candidate["episodes"]) == len(evaluator["episodes"]), "episode count mismatch")
    cand = {e["episode_id"]: e for e in candidate["episodes"]}
    truth = {e["episode_id"]: e for e in evaluator["episodes"]}
    require(len(cand) == len(candidate["episodes"]) and set(cand) == set(truth), "episode IDs mismatch")
    thresholds = evaluator["thresholds"]
    tol_r = round_positive(thresholds["in_tolerance_rotation_degrees"] * 1000)
    tol_t = round_positive(thresholds["in_tolerance_translation_metres"] * 1_000_000)
    cat = round_positive(thresholds["catastrophic_flip_rotation_degrees"] * 1000)
    evaluated = []
    for episode_id in sorted(cand):
        ce, ee = cand[episode_id], truth[episode_id]
        require(ce["input_bundle_sha256"] == ee["input_bundle_sha256"], f"{episode_id}: bundle mismatch")
        require(len(ce["predictions"]) == len(ee["frames"]), f"{episode_id}: frame count mismatch")
        unit = ee["independent_unit"]
        unit_key = (unit["target_id"], unit["session_id"], unit["trajectory_id"], unit["sensor_rig_id"])
        for p, t in zip(ce["predictions"], ee["frames"]):
            for key in ("frame_id", "sequence", "timestamp_us", "source_frame_sha256"):
                require(p[key] == t[key], f"{episode_id}: frame {key} mismatch")
            estimate = p["proposed_pose"]
            if estimate is None:
                rerr = terr = within = catastrophic = None
            else:
                rerr = rotation_error_mdeg(t["truth_pose"], estimate)
                terr = translation_error_um(t["truth_pose"], estimate)
                within = rerr <= tol_r and terr <= tol_t
                catastrophic = rerr >= cat
            evaluated.append({
                "unit": unit_key,
                "decision": p["decision"],
                "has_pose": estimate is not None,
                "confidence": p["confidence_q16_16"],
                "rotation": rerr,
                "translation": terr,
                "within": within,
                "catastrophic": catastrophic,
                "latency": None if p["latency_ms"] is None else round_positive(p["latency_ms"] * 1000),
                "energy": None if p["energy_mj"] is None else round_positive(p["energy_mj"] * 1000),
            })

    accepted = [r for r in evaluated if r["decision"] == "accept" and r["has_pose"]]
    accepted_errors = [r["rotation"] for r in accepted]
    accepted_translation = [r["translation"] for r in accepted]
    failures = sum(r["within"] is False for r in accepted)
    flips = sum(r["catastrophic"] is True for r in accepted)
    thresholds_curve = thresholds["confidence_thresholds_q16_16"]
    curve = []
    for threshold in thresholds_curve:
        gate = [r for r in evaluated if r["has_pose"] and r["confidence"] is not None and r["confidence"] >= threshold]
        rot = [r["rotation"] for r in gate]
        trans = [r["translation"] for r in gate]
        err = sum(r["within"] is False for r in gate)
        flip = sum(r["catastrophic"] is True for r in gate)
        gated_by_unit = {key: [] for key in {r["unit"] for r in evaluated}}
        frame_counts = defaultdict(int)
        for row in evaluated:
            frame_counts[row["unit"]] += 1
        for row in gate:
            gated_by_unit[row["unit"]].append(row)
        unit_coverage = []
        unit_risk = []
        unit_catastrophic = []
        for unit in sorted(gated_by_unit):
            rows = gated_by_unit[unit]
            unit_coverage.append(rate(len(rows), frame_counts[unit]) or 0)
            if rows:
                unit_failures = sum(r["within"] is False for r in rows)
                unit_flips = sum(r["catastrophic"] is True for r in rows)
                unit_risk.append(rate(unit_failures, len(rows)) or 0)
                unit_catastrophic.append(rate(unit_flips, len(rows)) or 0)
        curve_seed = 0x4355525645000000 ^ threshold
        curve.append({
            "confidence_threshold_q16_16": threshold,
            "accepted_proposals": len(gate),
            "coverage_q16_16": rate(len(gate), len(evaluated)) or 0,
            "selective_risk_q16_16": rate(err, len(gate)),
            "catastrophic_flip_count": flip,
            "catastrophic_flip_rate_q16_16": rate(flip, len(gate)),
            "mean_rotation_error_millidegrees": mean_u(rot),
            "p95_rotation_error_millidegrees": p95(rot),
            "mean_translation_error_micrometres": mean_u(trans),
            "independent_units": len(gated_by_unit),
            "units_with_gated_proposals": len(unit_risk),
            "coverage_95_percentile_ci_q16_16": bootstrap(unit_coverage, curve_seed ^ 0x434F564552414745),
            "selective_risk_95_percentile_ci_q16_16": bootstrap(unit_risk, curve_seed ^ 0x53454C4543544956),
            "catastrophic_flip_rate_95_percentile_ci_q16_16": bootstrap(unit_catastrophic, curve_seed ^ 0x434154415354524F),
        })

    semantics = candidate["confidence_semantics"]
    cal = calibration(evaluated) if semantics == "probability_of_joint_pose_within_tolerance" else None

    units = defaultdict(list)
    for row in evaluated:
        units[row["unit"]].append(row)
    unit_rates = []
    for key in sorted(units):
        rows = units[key]
        accepted_rows = [r for r in rows if r["decision"] == "accept" and r["has_pose"]]
        fail_n = sum(r["within"] is False for r in accepted_rows)
        flip_n = sum(r["catastrophic"] is True for r in accepted_rows)
        unit_rates.append({
            "coverage": rate(len(accepted_rows), len(rows)) or 0,
            "risk": rate(fail_n, len(accepted_rows)),
            "cat": rate(flip_n, len(accepted_rows)),
        })
    coverage_values = [r["coverage"] for r in unit_rates]
    risk_values = [r["risk"] for r in unit_rates if r["risk"] is not None]
    cat_values = [r["cat"] for r in unit_rates if r["cat"] is not None]
    boot = {
        "independent_trajectories": len(unit_rates),
        "replicates": BOOTSTRAP,
        "mean_trajectory_coverage_q16_16": mean_u(coverage_values) or 0,
        "trajectory_coverage_95_percentile_ci_q16_16": bootstrap(coverage_values, 0x53454C4543540001),
        "trajectories_with_accepted_poses": len(risk_values),
        "mean_trajectory_selective_risk_q16_16": mean_u(risk_values),
        "trajectory_selective_risk_95_percentile_ci_q16_16": bootstrap(risk_values, 0x53454C4543540002),
        "mean_trajectory_catastrophic_rate_q16_16": mean_u(cat_values),
        "trajectory_catastrophic_rate_95_percentile_ci_q16_16": bootstrap(cat_values, 0x53454C4543540003),
    }
    latency = [r["latency"] for r in evaluated if r["latency"] is not None]
    energy = [r["energy"] for r in evaluated if r["energy"] is not None]
    return {
        "schema_version": 1,
        "benchmark_id": candidate["benchmark_id"],
        "candidate_id": candidate["candidate_id"],
        "candidate_run_id": candidate["candidate_run_id"],
        "dataset_revision": candidate["dataset_revision"],
        "independent_unit": "target/session/trajectory/sensor_rig; frames are repeated measures",
        "thresholds": {
            "in_tolerance_rotation_millidegrees": tol_r,
            "in_tolerance_translation_micrometres": tol_t,
            "catastrophic_flip_rotation_millidegrees": cat,
            "confidence_thresholds_q16_16": thresholds_curve,
        },
        "total_frames": len(evaluated),
        "pose_proposals": sum(r["has_pose"] for r in evaluated),
        "accepted_frames": len(accepted),
        "abstained_frames": sum(r["decision"] == "abstain" for r in evaluated),
        "missing_pose_proposals": sum(not r["has_pose"] for r in evaluated),
        "operational_coverage_q16_16": rate(len(accepted), len(evaluated)) or 0,
        "operational_selective_risk_q16_16": rate(failures, len(accepted)),
        "operational_catastrophic_flip_count": flips,
        "operational_catastrophic_flip_rate_q16_16": rate(flips, len(accepted)),
        "operational_mean_rotation_error_millidegrees": mean_u(accepted_errors),
        "operational_p95_rotation_error_millidegrees": p95(accepted_errors),
        "operational_mean_translation_error_micrometres": mean_u(accepted_translation),
        "operational_p95_translation_error_micrometres": p95(accepted_translation),
        "risk_coverage_curve": curve,
        "confidence_semantics": semantics,
        "confidence_calibration": cal,
        "trajectory_cluster_bootstrap": boot,
        "mean_latency_microseconds_per_frame": mean_u(latency),
        "p95_latency_microseconds_per_frame": p95(latency),
        "mean_energy_microjoules_per_frame": mean_u(energy),
        "p95_energy_microjoules_per_frame": p95(energy),
        "claim_boundary": "benchmark diagnostic only; no pose authority, maneuver authority, flight qualification or physical truth claim",
    }


def require(condition, message):
    if not condition:
        raise ValueError(message)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--candidate", required=True, type=Path)
    parser.add_argument("--evaluator", required=True, type=Path)
    args = parser.parse_args()
    candidate = json.loads(args.candidate.read_text())
    evaluator = json.loads(args.evaluator.read_text())
    print(json.dumps(score(candidate, evaluator), indent=2))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError) as error:
        raise SystemExit(f"space-pose-risk-challenger: {error}")
