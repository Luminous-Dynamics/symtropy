#!/usr/bin/env python3
"""Descriptive audit of pinned Ecoforecast Africa Jonkershoek CSV snapshots.

No cleaning, interpolation, calibration, forecasting, or warning-threshold
qualification is performed. Missing observations and time gaps remain explicit.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import statistics
from collections import Counter
from datetime import date, datetime, timedelta
from pathlib import Path
from typing import Any

PINNED_COMMIT = "78dd4a990a041ce9dd82a855bd2c2673bc94b034"
DEFAULT_THRESHOLD_M3S = 4.076


def git_blob_sha1(path: Path) -> str:
    """Git blob object ID (SHA-1 over 'blob <size>\\0' + bytes), not plain SHA-1."""
    raw = path.read_bytes()
    return hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest()


def number(value: str | None) -> float | None:
    if value is None or value.strip() in {"", "NA", "NaN", "nan", "NULL"}:
        return None
    result = float(value)
    return result if math.isfinite(result) else None


def order_statistic(values: list[float], p: float) -> float | None:
    if not values:
        return None
    values = sorted(values)
    return values[math.floor(p * (len(values) - 1))]


def load_csv(path: Path) -> tuple[list[str], list[dict[str, str]]]:
    with path.open("r", encoding="utf-8-sig", newline="") as handle:
        reader = csv.DictReader(handle)
        if not reader.fieldnames:
            raise ValueError("CSV has no header")
        fields = list(reader.fieldnames)
        rows = list(reader)
    if any(None in row for row in rows):
        raise ValueError("CSV contains rows with extra fields beyond the header")
    return fields, rows


def missing_counts(rows: list[dict[str, str]], fields: list[str]) -> dict[str, int]:
    return {
        field: sum((not row.get(field)) if field == "Date" else number(row.get(field)) is None for row in rows)
        for field in fields
    }


def correlation(pairs: list[tuple[float, float]]) -> float | None:
    if len(pairs) < 3:
        return None
    xs, ys = zip(*pairs)
    mx, my = statistics.fmean(xs), statistics.fmean(ys)
    vx = sum((x - mx) ** 2 for x in xs)
    vy = sum((y - my) ** 2 for y in ys)
    if vx <= 0 or vy <= 0:
        return None
    return sum((x - mx) * (y - my) for x, y in pairs) / math.sqrt(vx * vy)


def audit_hourly(path: Path, threshold: float = DEFAULT_THRESHOLD_M3S) -> dict[str, Any]:
    fields, rows = load_csv(path)
    if not {"Date", "Streamflow"}.issubset(fields):
        raise ValueError("Hourly CSV requires Date and Streamflow columns")
    parsed: list[tuple[datetime, float | None]] = []
    for row in rows:
        ts = datetime.fromisoformat(row["Date"].replace("Z", "+00:00"))
        if ts.tzinfo is None or ts.utcoffset() is None:
            raise ValueError(f"Naive timestamp not accepted: {row['Date']}")
        parsed.append((ts, number(row.get("Streamflow"))))

    interval_counts: Counter[str] = Counter()
    missing_hour_slots = 0.0
    for (left, _), (right, _) in zip(parsed, parsed[1:]):
        minutes = (right - left).total_seconds() / 60
        key = str(int(minutes)) if minutes.is_integer() else str(minutes)
        interval_counts[key] += 1
        if minutes > 60:
            missing_hour_slots += max(0.0, minutes / 60 - 1)

    flows = [flow for _, flow in parsed if flow is not None]
    exceedances = [(ts, flow) for ts, flow in parsed if flow is not None and flow > threshold]
    episodes: list[dict[str, Any]] = []
    current: dict[str, Any] | None = None
    previous_time: datetime | None = None
    for ts, flow in parsed:
        if flow is None or flow <= threshold:
            if current is not None:
                episodes.append(current)
            current, previous_time = None, None
            continue
        if current is None or previous_time is None or (ts - previous_time).total_seconds() != 3600:
            if current is not None:
                episodes.append(current)
            current = {"start": ts.isoformat(), "end": ts.isoformat(), "peak_m3s": flow,
                       "peak_time": ts.isoformat(), "observations": 1}
        else:
            current["end"] = ts.isoformat()
            current["observations"] += 1
            if flow > current["peak_m3s"]:
                current["peak_m3s"], current["peak_time"] = flow, ts.isoformat()
        previous_time = ts
    if current is not None:
        episodes.append(current)

    maximum = max(flows) if flows else None
    return {
        "dataset_kind": "hourly_processed_snapshot",
        "source_commit": PINNED_COMMIT,
        "source_path": path.name,
        "bytes": path.stat().st_size,
        "git_blob_sha1": git_blob_sha1(path),
        "rows": len(rows),
        "columns": fields,
        "timestamp_start": parsed[0][0].isoformat() if parsed else None,
        "timestamp_end": parsed[-1][0].isoformat() if parsed else None,
        "timestamp_duplicates": sum(parsed[i][0] == parsed[i - 1][0] for i in range(1, len(parsed))),
        "non_monotone_or_duplicate_transitions": sum(parsed[i][0] <= parsed[i - 1][0] for i in range(1, len(parsed))),
        "timestamp_minute_30_count": sum(ts.minute == 30 for ts, _ in parsed),
        "interval_minutes": dict(sorted(interval_counts.items(), key=lambda item: float(item[0]))),
        "missing_expected_hour_slots_between_records": int(missing_hour_slots) if missing_hour_slots.is_integer() else missing_hour_slots,
        "missing_by_column": missing_counts(rows, fields),
        "streamflow_m3s": {
            "n_valid": len(flows),
            "mean": statistics.fmean(flows) if flows else None,
            "population_sd": statistics.pstdev(flows) if len(flows) > 1 else None,
            "min": min(flows) if flows else None,
            "median_order_statistic": order_statistic(flows, 0.5),
            "q90_order_statistic": order_statistic(flows, 0.9),
            "q95_order_statistic": order_statistic(flows, 0.95),
            "q99_order_statistic": order_statistic(flows, 0.99),
            "max": maximum,
            "max_time": next((ts.isoformat() for ts, flow in parsed if flow == maximum), None),
        },
        "source_defined_threshold_proxy_m3s": threshold,
        "threshold_observations": len(exceedances),
        "observed_threshold_episodes": episodes,
        "episode_definition": "consecutive observed exceedances exactly 60 minutes apart; missing values and larger gaps break episodes",
        "claim_ceiling": "Processed-snapshot descriptive audit only; not a validated flood-warning threshold or operational forecast.",
    }


def audit_daily(path: Path, threshold: float = DEFAULT_THRESHOLD_M3S) -> dict[str, Any]:
    fields, rows = load_csv(path)
    required = {"Date", "Streamflow Ave", "Rainfall Total"}
    if not required.issubset(fields):
        raise ValueError(f"Daily CSV requires {sorted(required)}")
    parsed: list[tuple[date, float | None, float | None]] = []
    for row in rows:
        parsed.append((date.fromisoformat(row["Date"]), number(row.get("Streamflow Ave")), number(row.get("Rainfall Total"))))

    dates = [item[0] for item in parsed]
    gaps: Counter[int] = Counter()
    missing_days = 0
    for left, right in zip(dates, dates[1:]):
        gap = (right - left).days
        gaps[gap] += 1
        if gap > 1:
            missing_days += gap - 1

    flows = [q for _, q, _ in parsed if q is not None]
    by_day = {day: (q, rain) for day, q, rain in parsed}
    lag_corr = []
    for lag in range(8):
        pairs = []
        for day, q, _ in parsed:
            prior = by_day.get(day - timedelta(days=lag))
            if q is not None and prior is not None and prior[1] is not None:
                pairs.append((q, prior[1]))
        lag_corr.append({"rainfall_lead_days": lag, "n": len(pairs), "pearson": correlation(pairs)})

    maximum = max(flows) if flows else None
    return {
        "dataset_kind": "daily_processed_snapshot",
        "source_commit": PINNED_COMMIT,
        "source_path": path.name,
        "bytes": path.stat().st_size,
        "git_blob_sha1": git_blob_sha1(path),
        "rows": len(rows),
        "columns": fields,
        "date_start": dates[0].isoformat() if dates else None,
        "date_end": dates[-1].isoformat() if dates else None,
        "unique_dates": len(set(dates)),
        "duplicate_dates": len(dates) - len(set(dates)),
        "non_monotone_or_duplicate_transitions": sum(dates[i] <= dates[i - 1] for i in range(1, len(dates))),
        "gap_days_between_records": dict(sorted(gaps.items())),
        "missing_calendar_days_between_records": missing_days,
        "missing_by_column": missing_counts(rows, fields),
        "streamflow_daily_mean_m3s": {
            "n_valid": len(flows),
            "mean": statistics.fmean(flows) if flows else None,
            "min": min(flows) if flows else None,
            "median_order_statistic": order_statistic(flows, 0.5),
            "q90_order_statistic": order_statistic(flows, 0.9),
            "q95_order_statistic": order_statistic(flows, 0.95),
            "q99_order_statistic": order_statistic(flows, 0.99),
            "max": maximum,
            "max_date": next((day.isoformat() for day, q, _ in parsed if q == maximum), None),
        },
        "source_defined_threshold_proxy_m3s": threshold,
        "days_with_daily_mean_above_threshold": sum(q is not None and q > threshold for _, q, _ in parsed),
        "rainfall_lag_correlations": lag_corr,
        "claim_ceiling": "Daily descriptive aggregation only; daily means cannot establish absence of intraday exceedances.",
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kind", choices=["hourly", "daily"], required=True)
    parser.add_argument("--csv", type=Path, required=True, help="Local copy of the pinned processed CSV")
    parser.add_argument("--threshold", type=float, default=DEFAULT_THRESHOLD_M3S)
    parser.add_argument("--expected-git-blob-sha1")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()

    blob_sha = git_blob_sha1(args.csv)
    if args.expected_git_blob_sha1 and blob_sha != args.expected_git_blob_sha1:
        raise SystemExit(f"Git blob mismatch: expected {args.expected_git_blob_sha1}; got {blob_sha}")
    result = audit_hourly(args.csv, args.threshold) if args.kind == "hourly" else audit_daily(args.csv, args.threshold)
    result["expected_blob_check"] = "PASS" if args.expected_git_blob_sha1 else "NOT_SUPPLIED"
    encoded = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded, encoding="utf-8")
    else:
        print(encoded, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
