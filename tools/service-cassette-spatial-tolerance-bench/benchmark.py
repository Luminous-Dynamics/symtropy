#!/usr/bin/env python3
# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Synthetic baseline comparison: per-stage checks vs chain closure."""
from __future__ import annotations

import copy
import json
from pathlib import Path
import sys
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "tests"))
from test_tolerance_chain import fixture, NOW  # noqa: E402
from tolerance_chain import evaluate_chain  # noqa: E402

MANIFEST, OBSERVATIONS = fixture()


def candidate_validator(record, *, now_ns):
    admission = record.get("_test_admission", "METRIC_OBSERVATION_CANDIDATE")
    return SimpleNamespace(admission=admission, reasons=())


def stage_only_baseline(manifest, observations):
    """Deliberately limited baseline: independent stage and final bounds only.

    It does not reconcile the predicted stack against the final installed
    measurement and does not apply covariance guard bands.
    """
    by_id = {item["observation_id"]: item for item in observations}
    for interface in manifest["interfaces"]:
        for contributor in interface["contributors"]:
            record = by_id.get(contributor["observation_id"])
            if record is None:
                return False
            for axis in range(3):
                residual = abs(record["pose"]["translation"][axis] - contributor["nominal_translation_m"][axis])
                if residual > contributor["allocated_translation_tolerance_m"][axis]:
                    return False
        installed = interface["installed_measurement"]
        final_record = by_id.get(installed["observation_id"])
        if final_record is None:
            return False
        for axis in range(3):
            residual = abs(final_record["pose"]["translation"][axis] - installed["nominal_translation_m"][axis])
            if residual > interface["total_translation_tolerance_m"][axis]:
                return False
    return True


def run_case(name, mutate):
    manifest = copy.deepcopy(MANIFEST)
    observations = copy.deepcopy(OBSERVATIONS)
    mutate(manifest, observations)
    baseline = stage_only_baseline(manifest, observations)
    result = evaluate_chain(
        manifest,
        observations,
        now_ns=NOW,
        observation_validator=candidate_validator,
    )
    return {
        "case_id": name,
        "stage_only_baseline_accept": baseline,
        "srie_disposition": result.disposition,
        "reason_codes": list(result.reason_codes),
    }


def build_report():
    cases = [
        run_case("VALID_CHAIN", lambda manifest, observations: None),
        run_case(
            "FINAL_MEASUREMENT_DISAGREES_WITH_STACK",
            lambda manifest, observations: observations[-1]["pose"]["translation"].__setitem__(0, 0.007),
        ),
        run_case(
            "UNCERTAINTY_EXCEEDS_STAGE_BUDGET",
            lambda manifest, observations: observations[0]["uncertainty"]["matrix"][0].__setitem__(0, 1e-4),
        ),
        run_case(
            "FRAME_EPOCH_MISMATCH",
            lambda manifest, observations: observations[0]["frame"].__setitem__("frame_epoch", 8),
        ),
    ]
    return {
        "benchmark_id": "SERVICE-CASSETTE-SPATIAL-TOLERANCE-001",
        "classification": "synthetic_algorithmic_comparison_not_industry_measurement",
        "cases": cases,
        "summary": {
            "stage_only_baseline_accepts": sum(case["stage_only_baseline_accept"] for case in cases),
            "srie_accepts": sum(case["srie_disposition"] == "ACCEPT" for case in cases),
            "srie_defers": sum(case["srie_disposition"] == "DEFER" for case in cases),
            "srie_rejects": sum(case["srie_disposition"] == "REJECT" for case in cases),
        },
        "claim_ceiling": (
            "No claim of physical accuracy, metrology qualification, commercial product superiority, "
            "fit/function acceptance, or action authority."
        ),
    }


def main():
    report = build_report()
    print(json.dumps(report, indent=2, sort_keys=True, allow_nan=False))
    expected = {
        "stage_only_baseline_accepts": 4,
        "srie_accepts": 1,
        "srie_defers": 1,
        "srie_rejects": 2,
    }
    if report["summary"] != expected:
        raise SystemExit("BENCHMARK_KNOWN_ANSWER_MISMATCH")


if __name__ == "__main__":
    main()