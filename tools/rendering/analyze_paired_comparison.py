#!/usr/bin/env python3
"""Paired-run performance comparison with deterministic bootstrap intervals.

This tool analyzes summaries from independently validated render evidence
receipts. It does not validate the underlying receipt bundles itself.
"""

from __future__ import annotations

import json
import math
import random
import statistics
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker
from jsonschema.exceptions import ValidationError

ROOT = Path(__file__).resolve().parents[2]
SCHEMA_PATH = ROOT / "docs/schemas/render-comparison-v1.schema.json"
DEFAULT_FIXTURE = (
    ROOT / "benchmarks/rendering/comparisons/synthetic-paired-comparison-v0.1.json"
)


def load_json(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as stream:
        value = json.load(stream)
    if not isinstance(value, dict):
        raise ValueError(f"{path} must contain a JSON object")
    return value


def require_fingerprint(value: Any, label: str) -> str:
    if (
        not isinstance(value, str)
        or len(value) != 64
        or any(char not in "0123456789abcdef" for char in value)
    ):
        raise ValueError(f"{label} must be a lowercase 64-character hex fingerprint")
    return value


def validate_comparison(data: dict[str, Any]) -> None:
    if data.get("schema") != "symtropy.render-comparison/1":
        raise ValueError("unsupported render comparison schema")
    for field in ("comparison_id", "baseline_lane_id", "candidate_lane_id"):
        if not isinstance(data.get(field), str) or not data[field].strip():
            raise ValueError(f"{field} must be non-empty")
    if data["baseline_lane_id"] == data["candidate_lane_id"]:
        raise ValueError("baseline and candidate lane IDs must differ")

    for field in ("scenario_fingerprint", "profile_fingerprint", "device_fingerprint"):
        require_fingerprint(data.get(field), field)

    minimum_pairs = data.get("minimum_pairs")
    pairs = data.get("pairs")
    if not isinstance(pairs, list) or not isinstance(minimum_pairs, int):
        raise ValueError("pairs and integer minimum_pairs are required")
    if minimum_pairs < 5 or len(pairs) < minimum_pairs:
        raise ValueError("paired comparison requires at least five complete run pairs")
    if len(pairs) < 2:
        raise ValueError("paired comparison requires multiple run-order assignments")

    resamples = data.get("bootstrap_resamples")
    if not isinstance(resamples, int) or resamples < 1000:
        raise ValueError("bootstrap_resamples must be an integer >= 1000")
    seed = data.get("bootstrap_seed")
    if not isinstance(seed, int) or seed < 0:
        raise ValueError("bootstrap_seed must be a non-negative integer")
    confidence = data.get("confidence_level")
    if (
        not isinstance(confidence, (int, float))
        or isinstance(confidence, bool)
        or not 0.5 < confidence < 1.0
    ):
        raise ValueError("confidence_level must be between 0.5 and 1")
    materiality = data.get("material_improvement_fraction")
    if (
        not isinstance(materiality, (int, float))
        or isinstance(materiality, bool)
        or not 0.0 < materiality < 1.0
    ):
        raise ValueError("material_improvement_fraction must be between 0 and 1")

    memory_budget = data.get("usable_gpu_memory_budget_bytes")
    if not isinstance(memory_budget, int) or memory_budget <= 0:
        raise ValueError("usable_gpu_memory_budget_bytes must be a positive integer")

    pairing_keys: set[str] = set()
    receipt_ids: set[str] = set()
    orders: set[str] = set()
    expected = {
        "scenario_fingerprint": data["scenario_fingerprint"],
        "profile_fingerprint": data["profile_fingerprint"],
        "device_fingerprint": data["device_fingerprint"],
    }
    for index, pair in enumerate(pairs):
        label = f"pairs[{index}]"
        key = require_fingerprint(pair.get("pairing_key"), f"{label}.pairing_key")
        if key in pairing_keys:
            raise ValueError(f"duplicate pairing key: {key}")
        pairing_keys.add(key)

        order = pair.get("scheduled_order")
        if order not in ("baseline_first", "candidate_first"):
            raise ValueError(f"{label}.scheduled_order is invalid")
        orders.add(order)

        for lane_name in ("baseline", "candidate"):
            lane = pair.get(lane_name)
            if not isinstance(lane, dict):
                raise ValueError(f"{label}.{lane_name} is required")
            receipt_id = lane.get("receipt_id")
            if not isinstance(receipt_id, str) or not receipt_id.strip():
                raise ValueError(f"{label}.{lane_name}.receipt_id is required")
            if receipt_id in receipt_ids:
                raise ValueError(f"receipt ID is reused across paired runs: {receipt_id}")
            receipt_ids.add(receipt_id)

            if lane.get("evidence_status") != "validated":
                raise ValueError(
                    f"{label}.{lane_name} must reference an independently validated receipt"
                )
            for field, expected_value in expected.items():
                actual = require_fingerprint(
                    lane.get(field), f"{label}.{lane_name}.{field}"
                )
                if actual != expected_value:
                    raise ValueError(
                        f"{label}.{lane_name}.{field} differs from comparison identity"
                    )
            if lane.get("visual_quality_status") not in (
                "passed",
                "failed",
                "inconclusive",
            ):
                raise ValueError(f"{label}.{lane_name}.visual_quality_status is invalid")
            metrics = lane.get("metrics")
            if not isinstance(metrics, dict):
                raise ValueError(f"{label}.{lane_name}.metrics is required")
            for metric in ("p95_frame_time_ms", "p99_frame_time_ms"):
                value = metrics.get(metric)
                if (
                    not isinstance(value, (int, float))
                    or isinstance(value, bool)
                    or not math.isfinite(float(value))
                    or value <= 0
                ):
                    raise ValueError(f"{label}.{lane_name}.{metric} must be finite and positive")
            memory = metrics.get("gpu_memory_peak_bytes")
            if not isinstance(memory, int) or memory < 0:
                raise ValueError(
                    f"{label}.{lane_name}.gpu_memory_peak_bytes must be a non-negative integer"
                )
    if len(orders) < 2:
        raise ValueError("paired runs must include both baseline-first and candidate-first order")


def nearest_rank(values: list[float], percentile: float) -> float:
    ordered = sorted(values)
    rank = max(1, math.ceil(percentile * len(ordered)))
    return ordered[rank - 1]


def bootstrap_ratio_interval(
    ratios: list[float],
    resamples: int,
    seed: int,
    confidence: float,
) -> dict[str, float]:
    log_ratios = [math.log(value) for value in ratios]
    estimate = math.exp(statistics.fmean(log_ratios))
    rng = random.Random(seed)
    samples: list[float] = []
    for _ in range(resamples):
        draw = [log_ratios[rng.randrange(len(log_ratios))] for _ in log_ratios]
        samples.append(math.exp(statistics.fmean(draw)))
    alpha = 1.0 - confidence
    return {
        "geometric_mean_ratio": estimate,
        "confidence_level": confidence,
        "lower_bound": nearest_rank(samples, alpha / 2.0),
        "upper_bound": nearest_rank(samples, 1.0 - alpha / 2.0),
    }


def classify_interval(
    interval: dict[str, float], material_improvement_fraction: float
) -> str:
    lower = interval["lower_bound"]
    upper = interval["upper_bound"]
    if upper < 1.0 - material_improvement_fraction:
        return "materially_faster"
    if upper < 1.0:
        return "faster"
    if lower > 1.0:
        return "slower"
    return "inconclusive"


def analyze(data: dict[str, Any]) -> dict[str, Any]:
    validate_comparison(data)
    pairs = data["pairs"]
    resamples = data["bootstrap_resamples"]
    seed = data["bootstrap_seed"]
    confidence = float(data["confidence_level"])
    materiality = float(data["material_improvement_fraction"])

    metric_results: dict[str, Any] = {}
    for metric in ("p95_frame_time_ms", "p99_frame_time_ms"):
        ratios = [
            float(pair["candidate"]["metrics"][metric])
            / float(pair["baseline"]["metrics"][metric])
            for pair in pairs
        ]
        interval = bootstrap_ratio_interval(
            ratios, resamples, seed + (0 if metric == "p95_frame_time_ms" else 1), confidence
        )
        interval["paired_run_ratios"] = ratios
        interval["classification"] = classify_interval(interval, materiality)
        metric_results[metric] = interval

    candidate_memory_peak = max(
        pair["candidate"]["metrics"]["gpu_memory_peak_bytes"] for pair in pairs
    )
    baseline_memory_peak = max(
        pair["baseline"]["metrics"]["gpu_memory_peak_bytes"] for pair in pairs
    )
    memory_passed = candidate_memory_peak <= data["usable_gpu_memory_budget_bytes"]

    quality_states = [
        lane["visual_quality_status"]
        for pair in pairs
        for lane in (pair["baseline"], pair["candidate"])
    ]
    if "failed" in quality_states:
        quality_state = "failed"
    elif "inconclusive" in quality_states:
        quality_state = "inconclusive"
    else:
        quality_state = "passed"

    classifications = [
        metric_results["p95_frame_time_ms"]["classification"],
        metric_results["p99_frame_time_ms"]["classification"],
    ]
    if quality_state == "failed" or not memory_passed:
        overall = "rejected"
    elif quality_state != "passed":
        overall = "inconclusive"
    elif all(item == "materially_faster" for item in classifications):
        overall = "materially_faster"
    elif all(item in ("materially_faster", "faster") for item in classifications):
        overall = "faster"
    elif any(item == "slower" for item in classifications):
        overall = "slower_or_mixed"
    else:
        overall = "inconclusive"

    return {
        "schema": "symtropy.render-comparison-result/1",
        "comparison_id": data["comparison_id"],
        "paired_run_count": len(pairs),
        "bootstrap_resamples": resamples,
        "bootstrap_seed": seed,
        "memory": {
            "baseline_peak_bytes": baseline_memory_peak,
            "candidate_peak_bytes": candidate_memory_peak,
            "usable_budget_bytes": data["usable_gpu_memory_budget_bytes"],
            "candidate_within_budget": memory_passed,
        },
        "visual_quality_gate": quality_state,
        "metrics": metric_results,
        "overall_classification": overall,
        "limitations": [
            "Bootstrap resampling is performed over paired runs, not individual frames.",
            "The analyzer assumes receipt bundles were independently validated before comparison.",
            "A performance win is rejected when visual quality fails or candidate memory exceeds the declared usable budget.",
            "Synthetic fixtures demonstrate arithmetic only and are not renderer performance results.",
        ],
    }


def main() -> int:
    schema = load_json(SCHEMA_PATH)
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())

    data = load_json(DEFAULT_FIXTURE)
    validator.validate(data)
    result = analyze(data)

    # Structural negative control must fail before semantic analysis.
    invalid_schema_fixture = json.loads(json.dumps(data))
    invalid_schema_fixture["baseline_lane_id"] = ""
    try:
        validator.validate(invalid_schema_fixture)
    except ValidationError:
        pass
    else:
        raise AssertionError("comparison schema accepted an empty baseline lane ID")
    if result["overall_classification"] != "faster":
        raise AssertionError(
            "synthetic expected-result fixture must demonstrate a consistent speedup: "
            + result["overall_classification"]
        )

    # Negative controls: quality regression and insufficient paired sample count.
    bad_quality = json.loads(json.dumps(data))
    bad_quality["pairs"][0]["candidate"]["visual_quality_status"] = "failed"
    if analyze(bad_quality)["overall_classification"] != "rejected":
        raise AssertionError("visual-quality negative control did not reject the candidate")

    too_few = json.loads(json.dumps(data))
    too_few["pairs"] = too_few["pairs"][:4]
    try:
        analyze(too_few)
    except ValueError:
        pass
    else:
        raise AssertionError("four-pair negative control unexpectedly passed")

    memory_overrun = json.loads(json.dumps(data))
    memory_overrun["usable_gpu_memory_budget_bytes"] = 1
    if analyze(memory_overrun)["overall_classification"] != "rejected":
        raise AssertionError("memory-budget negative control did not reject the candidate")

    print(
        "paired comparison: synthetic fixture validated; p95/p99 run-paired "
        "bootstrap intervals recomputed; quality, sample-count and memory "
        "negative controls rejected"
    )
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"paired render comparison failed: {error}", file=sys.stderr)
        raise
