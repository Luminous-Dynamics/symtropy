#!/usr/bin/env python3
"""One-hour-ahead baselines for the pinned Jonkershoek processed hourly CSV.

No interpolation, same-timestep predictors, model tuning or operational warning
qualification is performed. Gaps break lagged pairs.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import statistics
from dataclasses import dataclass
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any

PINNED_COMMIT = "78dd4a990a041ce9dd82a855bd2c2673bc94b034"
DEFAULT_THRESHOLD = 4.076
HOUR = timedelta(hours=1)
DAY = timedelta(days=1)


def git_blob_sha1(path: Path) -> str:
    raw = path.read_bytes()
    return hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest()


def parse_timestamp(value: str) -> datetime:
    ts = datetime.fromisoformat(value.replace("Z", "+00:00"))
    if ts.tzinfo is None or ts.utcoffset() is None:
        raise ValueError(f"Timezone-aware timestamp required: {value}")
    return ts.astimezone(timezone.utc)


def parse_number(value: str | None) -> float | None:
    if value is None or value.strip() in {"", "NA", "NaN", "nan", "NULL"}:
        return None
    x = float(value)
    return x if math.isfinite(x) else None


@dataclass(frozen=True)
class Observation:
    timestamp: datetime
    flow: float | None


def read_observations(path: Path) -> list[Observation]:
    with path.open("r", encoding="utf-8-sig", newline="") as handle:
        reader = csv.DictReader(handle)
        if not reader.fieldnames or not {"Date", "Streamflow"}.issubset(reader.fieldnames):
            raise ValueError("Hourly CSV must contain Date and Streamflow columns")
        observations = [
            Observation(parse_timestamp(row["Date"]), parse_number(row.get("Streamflow")))
            for row in reader
        ]
    for left, right in zip(observations, observations[1:]):
        if right.timestamp <= left.timestamp:
            raise ValueError("Timestamps must be strictly increasing and unique")
    return observations


def summarize_predictions(
    pairs: list[tuple[float, float, float]], threshold: float, train_event_rate: float
) -> dict[str, Any]:
    """Each tuple is (observed flow, predicted flow, predicted event probability)."""
    if not pairs:
        return {"n": 0, "status": "NOT_RUN_NO_ELIGIBLE_PAIRS"}
    errors = [forecast - observed for observed, forecast, _ in pairs]
    mae = statistics.fmean(abs(e) for e in errors)
    rmse = math.sqrt(statistics.fmean(e * e for e in errors))
    bias = statistics.fmean(errors)
    labels = [int(observed > threshold) for observed, _, _ in pairs]
    probs = [prob for _, _, prob in pairs]
    brier = statistics.fmean((p - y) ** 2 for p, y in zip(probs, labels))
    reference = statistics.fmean((train_event_rate - y) ** 2 for y in labels)
    predicted = [int(p >= 0.5) for p in probs]
    tp = sum(p == 1 and y == 1 for p, y in zip(predicted, labels))
    fp = sum(p == 1 and y == 0 for p, y in zip(predicted, labels))
    fn = sum(p == 0 and y == 1 for p, y in zip(predicted, labels))
    tn = sum(p == 0 and y == 0 for p, y in zip(predicted, labels))
    n_events = sum(labels)
    return {
        "n": len(pairs),
        "mae_m3s": mae,
        "rmse_m3s": rmse,
        "bias_m3s_forecast_minus_observation": bias,
        "observed_proxy_exceedances": n_events,
        "observed_proxy_event_rate": n_events / len(pairs),
        "brier_score_proxy_event": brier,
        "brier_score_training_climatology_reference": reference,
        "brier_skill_vs_training_climatology": 1.0 - brier / reference if reference > 0 else None,
        "binary_confusion_at_probability_0_5": {"tp": tp, "fp": fp, "fn": fn, "tn": tn},
    }


def run_benchmark(
    path: Path,
    cutoff_text: str = "2022-01-01T00:00:00+02:00",
    threshold: float = DEFAULT_THRESHOLD,
    expected_git_blob_sha1: str | None = None,
) -> dict[str, Any]:
    cutoff = parse_timestamp(cutoff_text)
    obs = read_observations(path)
    blob = git_blob_sha1(path)
    if expected_git_blob_sha1 and blob != expected_git_blob_sha1:
        raise ValueError(f"Git blob mismatch: expected {expected_git_blob_sha1}, got {blob}")

    train_flows = [x.flow for x in obs if x.timestamp < cutoff and x.flow is not None]
    if not train_flows:
        raise ValueError("No valid training streamflow before chronological cutoff")
    train_mean = statistics.fmean(train_flows)
    train_event_rate = sum(x > threshold for x in train_flows) / len(train_flows)

    by_time = {x.timestamp: x.flow for x in obs}
    test = [x for x in obs if x.timestamp >= cutoff and x.flow is not None]
    persistence: list[tuple[float, float, float]] = []
    mean: list[tuple[float, float, float]] = []
    seasonal: list[tuple[float, float, float]] = []

    for target in test:
        y = target.flow
        assert y is not None
        mean.append((y, train_mean, train_event_rate))
        previous = by_time.get(target.timestamp - HOUR)
        if previous is not None:
            persistence.append((y, previous, float(previous > threshold)))
        previous_day = by_time.get(target.timestamp - DAY)
        if previous_day is not None:
            seasonal.append((y, previous_day, float(previous_day > threshold)))

    return {
        "benchmark": "JONKERSHOEK_ONE_STEP_AHEAD_BASELINES_V0_1",
        "source_commit": PINNED_COMMIT,
        "source_file": path.name,
        "source_file_bytes": path.stat().st_size,
        "source_git_blob_sha1": blob,
        "source_sha_check": "PASS" if expected_git_blob_sha1 else "NOT_SUPPLIED",
        "split": {
            "method": "single_chronological_holdout",
            "training_before": cutoff.isoformat(),
            "test_at_or_after": cutoff.isoformat(),
            "valid_training_flow_count": len(train_flows),
            "valid_test_flow_rows": len(test),
        },
        "target": "Langrivier streamflow at next observed hourly timestamp",
        "issue_time_rule": "Only preceding exact timestamp and training-only statistics are used.",
        "threshold_proxy_m3s": threshold,
        "training_reference": {
            "mean_flow_m3s": train_mean,
            "proxy_event_count": sum(x > threshold for x in train_flows),
            "proxy_event_rate": train_event_rate,
        },
        "baselines": {
            "persistence_1h": summarize_predictions(persistence, threshold, train_event_rate),
            "training_mean": summarize_predictions(mean, threshold, train_event_rate),
            "seasonal_naive_24h": summarize_predictions(seasonal, threshold, train_event_rate),
        },
        "claim_ceiling": (
            "One-step hindcast baseline comparison on a pinned processed snapshot. "
            "Not a prospective operational forecast, flood-warning qualification, raw SAEON "
            "reproduction, causal result, or SOTA claim. Threshold is a project-defined proxy."
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", type=Path, required=True)
    parser.add_argument("--cutoff", default="2022-01-01T00:00:00+02:00")
    parser.add_argument("--threshold", type=float, default=DEFAULT_THRESHOLD)
    parser.add_argument("--expected-git-blob-sha1")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    result = run_benchmark(args.csv, args.cutoff, args.threshold, args.expected_git_blob_sha1)
    encoded = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded, encoding="utf-8")
    else:
        print(encoded, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
