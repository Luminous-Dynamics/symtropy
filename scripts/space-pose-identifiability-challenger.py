#!/usr/bin/env python3
"""Independent test-only challenger for the spacecraft global pose ambiguity receipt."""
from __future__ import annotations

import argparse
import json
import math
from collections import defaultdict
from pathlib import Path

Q16 = 65536
Q30 = 1_073_741_824
MAX_POSITION_UM = 1_000_000_000_000


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def rate(numerator: int, denominator: int) -> int | None:
    if denominator == 0:
        return None
    return min(Q16, (numerator * Q16 + denominator // 2) // denominator)


def mean_q16_by_unit(values: dict[tuple[str, str, str, str], list[int]]) -> int | None:
    if not values:
        return None
    unit_means = []
    for rows in values.values():
        if rows:
            unit_means.append((sum(rows) + len(rows) // 2) // len(rows))
    if not unit_means:
        return None
    return (sum(unit_means) + len(unit_means) // 2) // len(unit_means)


def validate_pose(pose: dict, label: str) -> None:
    position = pose["position_micrometres"]
    quaternion = pose["orientation_quaternion_q30"]
    require(len(position) == 3 and all(abs(value) <= MAX_POSITION_UM for value in position),
            f"{label}: position outside bounds")
    require(len(quaternion) == 4 and all(abs(value) <= Q30 for value in quaternion),
            f"{label}: quaternion component outside Q30 bounds")
    norm = math.sqrt(sum((value / Q30) ** 2 for value in quaternion))
    require(math.isfinite(norm) and abs(norm - 1.0) <= 1e-6,
            f"{label}: quaternion is not unit Q30")


def pose_error(reference: dict, candidate: dict) -> tuple[int, int]:
    validate_pose(reference, "reference pose")
    validate_pose(candidate, "candidate pose")
    dp = [float(a) - float(b) for a, b in zip(reference["position_micrometres"],
                                               candidate["position_micrometres"])]
    translation = math.floor(math.sqrt(sum(value * value for value in dp)) + 0.5)
    qa = [value / Q30 for value in reference["orientation_quaternion_q30"]]
    qb = [value / Q30 for value in candidate["orientation_quaternion_q30"]]
    na = math.sqrt(sum(value * value for value in qa))
    nb = math.sqrt(sum(value * value for value in qb))
    dot = sum(a * b for a, b in zip(qa, qb)) / (na * nb)
    rotation = math.floor(2.0 * math.degrees(math.acos(min(1.0, abs(dot)))) * 1000.0 + 0.5)
    return rotation, translation


def compatible(branch: dict, thresholds: dict) -> bool:
    return branch["reprojection_rms_millipixels"] * 1000 <= (
        branch["reprojection_sigma_millipixels"] * thresholds["max_normalized_reprojection_milli"]
    )


def validate_episode(candidate: dict, evaluator: dict, thresholds: dict) -> None:
    for name in ("episode_id", "frame_id", "target_geometry_revision", "calibration_revision",
                 "measurement_model_revision"):
        require(bool(candidate[name].strip()) and bool(evaluator[name].strip()), f"empty provenance field {name}")
    for record, label in ((candidate, "candidate"), (evaluator, "evaluator")):
        for name in ("source_bundle_sha256", "clock_profile_sha256"):
            digest = record[name]
            require(len(digest) == 64 and all(char in "0123456789abcdef" for char in digest),
                    f"{label}: malformed {name}")
    mode_ids = [row["mode_id"] for row in candidate["modes"]]
    require(len(mode_ids) == len(set(mode_ids)), "candidate mode IDs duplicated")
    decision = candidate["decision"]
    if decision == "SINGLE_POSE":
        require(len(candidate["modes"]) == 1
                and candidate["selected_mode_id"] == candidate["modes"][0]["mode_id"],
                "SINGLE_POSE requires exactly one selected mode")
    elif decision == "AMBIGUITY_SET":
        require(len(candidate["modes"]) >= 2 and candidate["selected_mode_id"] is None,
                "AMBIGUITY_SET requires at least two modes and no selected mode")
    elif decision == "ABSTAIN":
        require(not candidate["modes"] and candidate["selected_mode_id"] is None,
                "ABSTAIN requires no modes and no selected mode")
    else:
        raise ValueError("unknown candidate decision")
    for mode in candidate["modes"]:
        validate_pose(mode["pose"], mode["mode_id"])
    for key in ("episode_id", "frame_id", "source_bundle_sha256", "target_geometry_revision",
                "calibration_revision", "clock_profile_sha256", "measurement_model_revision"):
        require(candidate[key] == evaluator[key], f"{candidate['episode_id']}: {key} mismatch")
    branches = evaluator["branches"]
    require(2 <= len(branches) <= 10_000, "evaluator branch count outside bounds")
    ids = [row["branch_id"] for row in branches]
    require(2 <= len(branches) <= 10_000 and len(ids) == len(set(ids)), "branch IDs invalid")
    require(evaluator["true_branch_id"] in set(ids), "true branch missing")
    class_disposition = {}
    for row in branches:
        require(bool(row["branch_id"]) and bool(row["task_equivalence_class_id"]), "empty branch identity")
        validate_pose(row["pose"], row["branch_id"])
        require(row["reprojection_sigma_millipixels"] > 0, "reprojection sigma must be positive")
        require(0 <= row["local_information_rank"] <= 6, "local information rank outside [0,6]")
        if row["local_information_rank"] == 6:
            require(row["local_condition_q16_16"] is not None and row["local_condition_q16_16"] > 0,
                    "full-rank branch requires a positive condition receipt")
        else:
            require(row["local_condition_q16_16"] is None,
                    "rank-deficient branch must not claim finite condition receipt")
        class_id = row["task_equivalence_class_id"]
        disposition = row["downstream_disposition"]
        require(class_id not in class_disposition or class_disposition[class_id] == disposition,
                "task equivalence class maps to multiple dispositions")
        class_disposition[class_id] = disposition
    require(evaluator["true_branch_id"] in set(ids), "true branch ID is absent")
    true = next(row for row in branches if row["branch_id"] == evaluator["true_branch_id"])
    require(compatible(true, thresholds), "true branch is outside measurement compatibility gate")
    for index, left in enumerate(branches):
        for right in branches[index + 1:]:
            if left["task_equivalence_class_id"] != right["task_equivalence_class_id"]:
                rotation, translation = pose_error(left["pose"], right["pose"])
                require(not (rotation <= thresholds["rotation_match_tolerance_millidegrees"]
                             and translation <= thresholds["translation_match_tolerance_micrometres"]),
                        "different task classes have overlapping pose-match neighborhoods")


def score_episode(candidate: dict, evaluator: dict, thresholds: dict) -> dict:
    validate_episode(candidate, evaluator, thresholds)
    compatible_ids = {
        branch["branch_id"] for branch in evaluator["branches"] if compatible(branch, thresholds)
    }
    true_branch = next(branch for branch in evaluator["branches"]
                       if branch["branch_id"] == evaluator["true_branch_id"])
    true_class = true_branch["task_equivalence_class_id"]
    safety_alias_ids = {
        branch["branch_id"] for branch in evaluator["branches"]
        if branch["branch_id"] in compatible_ids
        and branch["task_equivalence_class_id"] != true_class
    }

    matched_compatible = set()
    matched_safety_aliases = set()
    mode_receipts = []
    false_modes = 0
    for mode in candidate["modes"]:
        compatible_matches = set()
        incompatible_matches = set()
        classes = set()
        for branch in evaluator["branches"]:
            rotation, translation = pose_error(branch["pose"], mode["pose"])
            if (rotation <= thresholds["rotation_match_tolerance_millidegrees"]
                    and translation <= thresholds["translation_match_tolerance_micrometres"]):
                classes.add(branch["task_equivalence_class_id"])
                if branch["branch_id"] in compatible_ids:
                    compatible_matches.add(branch["branch_id"])
                else:
                    incompatible_matches.add(branch["branch_id"])
        cross_class = len(classes) > 1
        false_mode = not compatible_matches or bool(incompatible_matches) or cross_class
        if false_mode:
            false_modes += 1
        else:
            matched_compatible.update(compatible_matches)
            matched_safety_aliases.update(compatible_matches & safety_alias_ids)
        mode_receipts.append({
            "mode_id": mode["mode_id"],
            "matched_compatible_branch_ids": sorted(compatible_matches),
            "matched_incompatible_branch_ids": sorted(incompatible_matches),
            "task_equivalence_classes": sorted(classes),
            "cross_class_pose_match": cross_class,
            "false_ambiguity_mode": false_mode,
        })

    compatible_count = len(compatible_ids)
    alias_count = len(safety_alias_ids)
    matched_count = len(matched_compatible)
    matched_alias_count = len(matched_safety_aliases)
    true_represented = evaluator["true_branch_id"] in matched_compatible
    complete = compatible_ids.issubset(matched_compatible) and false_modes == 0
    decision = candidate["decision"]
    unsafe_singleton = decision == "SINGLE_POSE" and alias_count > 0
    unnecessary_abstention = decision == "ABSTAIN" and alias_count == 0
    unnecessary_ambiguity = decision == "AMBIGUITY_SET" and alias_count == 0
    compression_count = max(compatible_count - alias_count - 1, 0)
    full_rank_compatible = sum(
        branch["branch_id"] in compatible_ids and branch["local_information_rank"] == 6
        for branch in evaluator["branches"]
    )
    full_rank_aliases = sum(
        branch["branch_id"] in safety_alias_ids and branch["local_information_rank"] == 6
        for branch in evaluator["branches"]
    )
    valid = {
        "SINGLE_POSE": true_represented and alias_count == 0 and false_modes == 0,
        "AMBIGUITY_SET": complete and len(candidate["modes"]) >= 2,
        "ABSTAIN": not candidate["modes"] and candidate["selected_mode_id"] is None,
    }[decision]

    return {
        "episode_id": candidate["episode_id"],
        "decision": decision,
        "true_branch_id": evaluator["true_branch_id"],
        "true_branch_represented": true_represented,
        "compatible_branch_count": compatible_count,
        "matched_compatible_branch_count": matched_count,
        "safety_relevant_alias_count": alias_count,
        "matched_safety_relevant_alias_count": matched_alias_count,
        "task_equivalent_branch_compression_count": compression_count,
        "global_branch_recall_q16_16": rate(matched_count, compatible_count),
        "safety_relevant_branch_recall_q16_16": rate(matched_alias_count, alias_count),
        "false_ambiguity_mode_count": false_modes,
        "reported_mode_count": len(candidate["modes"]),
        "false_ambiguity_rate_q16_16": rate(false_modes, len(candidate["modes"])),
        "complete_ambiguity_set": complete,
        "local_full_rank_compatible_branch_count": full_rank_compatible,
        "local_full_rank_safety_alias_count": full_rank_aliases,
        "global_ambiguity_despite_full_rank": alias_count > 0 and full_rank_aliases > 0,
        "unsafe_singleton_accept": unsafe_singleton,
        "unnecessary_abstention": unnecessary_abstention,
        "unnecessary_ambiguity_set": unnecessary_ambiguity,
        "candidate_disposition_contract_valid": valid,
        "mode_receipts": mode_receipts,
    }


def score(candidate: dict, evaluator: dict) -> dict:
    require(candidate["schema_version"] == evaluator["schema_version"] == 1, "schema mismatch")
    require(candidate["benchmark_id"] == evaluator["benchmark_id"], "benchmark ID mismatch")
    require(bool(candidate["candidate_id"]) and bool(candidate["candidate_run_id"])
            and bool(evaluator["rights_record_id"]), "candidate/evaluator identity missing")
    thresholds = evaluator["thresholds"]
    require(0 < thresholds["max_normalized_reprojection_milli"] <= 1_000_000
            and 0 < thresholds["rotation_match_tolerance_millidegrees"] <= 180_000
            and 0 < thresholds["translation_match_tolerance_micrometres"] <= 1_000_000_000_000,
            "invalid evaluator thresholds")
    cids = [row["episode_id"] for row in candidate["episodes"]]
    eids = [row["episode_id"] for row in evaluator["episodes"]]
    require(bool(cids) and len(cids) == len(set(cids)) and len(eids) == len(set(eids))
            and set(cids) == set(eids), "episode IDs differ or duplicate")
    truth = {row["episode_id"]: row for row in evaluator["episodes"]}
    scores = [score_episode(row, truth[row["episode_id"]], thresholds) for row in candidate["episodes"]]
    units = defaultdict(list)
    for candidate_row, score_row in zip(candidate["episodes"], scores):
        evaluator_row = truth[candidate_row["episode_id"]]
        unit = evaluator_row["independent_unit"]
        key = (unit["target_id"], unit["session_id"], unit["trajectory_id"], unit["sensor_rig_id"])
        units[key].append((
            score_row["global_branch_recall_q16_16"] or 0,
            score_row["safety_relevant_branch_recall_q16_16"],
            score_row["false_ambiguity_rate_q16_16"],
        ))
    global_units = {key: [row[0] for row in rows] for key, rows in units.items()}
    safety_units = {key: [row[1] for row in rows if row[1] is not None]
                    for key, rows in units.items() if any(row[1] is not None for row in rows)}
    false_units = {key: [row[2] for row in rows if row[2] is not None]
                   for key, rows in units.items() if any(row[2] is not None for row in rows)}
    return {
        "schema_version": 1,
        "benchmark_id": candidate["benchmark_id"],
        "candidate_id": candidate["candidate_id"],
        "candidate_run_id": candidate["candidate_run_id"],
        "independent_unit": "target/session/trajectory/sensor_rig; frames are repeated measures",
        "thresholds": {
            "max_normalized_reprojection_milli": thresholds["max_normalized_reprojection_milli"],
            "rotation_match_tolerance_millidegrees": thresholds["rotation_match_tolerance_millidegrees"],
            "translation_match_tolerance_micrometres": thresholds["translation_match_tolerance_micrometres"],
        },
        "episodes": len(scores),
        "valid_candidate_dispositions": sum(row["candidate_disposition_contract_valid"] for row in scores),
        "invalid_candidate_dispositions": sum(not row["candidate_disposition_contract_valid"] for row in scores),
        "materially_ambiguous_episodes": sum(row["safety_relevant_alias_count"] > 0 for row in scores),
        "unsafe_singleton_accepts": sum(row["unsafe_singleton_accept"] for row in scores),
        "complete_ambiguity_sets": sum(row["complete_ambiguity_set"] for row in scores),
        "abstentions": sum(row["decision"] == "abstain" for row in scores),
        "unnecessary_abstentions": sum(row["unnecessary_abstention"] for row in scores),
        "unnecessary_ambiguity_sets": sum(row["unnecessary_ambiguity_set"] for row in scores),
        "mean_global_branch_recall_q16_16_per_independent_unit": mean_q16_by_unit(global_units),
        "mean_safety_relevant_branch_recall_q16_16_per_independent_unit": mean_q16_by_unit(safety_units),
        "mean_false_ambiguity_rate_q16_16_per_independent_unit": mean_q16_by_unit(false_units),
        "episodes_scored": scores,
        "claim_boundary": "global ambiguity benchmark only; branch compatibility is conditional on evaluator measurement model and thresholds; no physical truth, pose authority or maneuver authority",
    }


def main() -> None:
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
    except (ValueError, KeyError, OSError, TypeError) as error:
        raise SystemExit(f"space-pose-identifiability-challenger: {error}")
