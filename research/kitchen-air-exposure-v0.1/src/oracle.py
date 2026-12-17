#!/usr/bin/env python3
"""Culina Air Exposure Oracle 001.

Calculates occupied-zone concentration-time proxies from interval-mean zone
samples and declared occupant zone traces. Not CFD, personal exposure, inhaled
dose, health-risk assessment, ventilation certification or code compliance.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import math
from pathlib import Path

VERSION = "1.2.0"
ALLOWED_EVIDENCE = {"observed_physical", "simulation", "synthetic_fixture", "literature", "unknown"}

class ContractError(ValueError):
    pass

def need(ok: bool, message: str) -> None:
    if not ok:
        raise ContractError(message)

def finite_nonnegative(x, where: str) -> float:
    need(isinstance(x, (int, float)) and not isinstance(x, bool), f"{where}: numeric value required")
    x = float(x)
    need(math.isfinite(x) and x >= 0.0, f"{where}: finite non-negative value required")
    return x

def sha256(value) -> str:
    raw = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False).encode()
    return hashlib.sha256(raw).hexdigest()

def validate(case: dict) -> None:
    def finite_tree(value, path="case"):
        if isinstance(value, float):
            need(math.isfinite(value), f"{path}: non-finite number")
        elif isinstance(value, dict):
            for k, v in value.items():
                finite_tree(v, f"{path}.{k}")
        elif isinstance(value, list):
            for i, v in enumerate(value):
                finite_tree(v, f"{path}[{i}]")
    finite_tree(case)
    need(case.get("schema_version") == VERSION, "unsupported schema_version")
    need(isinstance(case.get("case_id"), str) and case["case_id"].strip(), "case_id required")
    p = case.get("protocol")
    need(isinstance(p, dict), "protocol object required")
    for key in ("protocol_id", "comparison_group_id", "occupancy_profile_id", "boundary_id",
                "alignment_anchor", "comparison_variable_id"):
        need(isinstance(p.get(key), str) and p[key].strip(), f"protocol.{key} required")
    n, dt = p.get("interval_count"), p.get("interval_s")
    need(isinstance(n, int) and not isinstance(n, bool) and n >= 2, "interval_count must be integer >= 2")
    need(isinstance(dt, int) and not isinstance(dt, bool) and dt > 0, "interval_s must be positive integer")
    need(p.get("sample_semantics") == "interval_mean", "sample_semantics must be interval_mean")
    need(p.get("uncertainty_aggregation") == "linear_sum_conservative_envelope", "unsupported uncertainty aggregation")
    need(finite_nonnegative(p.get("uncertainty_coverage_factor"), "uncertainty_coverage_factor") > 0, "coverage factor must be > 0")

    pair = case.get("pairing")
    need(isinstance(pair, dict), "pairing object required")
    need(isinstance(pair.get("matched_pair_id"), str) and pair["matched_pair_id"], "matched_pair_id required")
    need(pair.get("case_role") in {"baseline", "candidate"}, "case_role must be baseline or candidate")
    need(isinstance(pair.get("run_order"), int) and not isinstance(pair["run_order"], bool) and pair["run_order"] > 0, "run_order must be positive integer")
    need(pair.get("order_randomized") is True, "paired runs must declare randomized/counterbalanced order")
    need(isinstance(pair.get("randomization_reference"), str) and pair["randomization_reference"].strip(),
         "pairing.randomization_reference required")

    evidence = case.get("evidence")
    need(isinstance(evidence, dict), "evidence object required")
    eclass = evidence.get("class")
    need(eclass in ALLOWED_EVIDENCE and eclass != "unknown", "unknown/unsupported evidence blocks")
    for key in ("source_description", "claim_limit"):
        need(isinstance(evidence.get(key), str) and evidence[key].strip(), f"evidence.{key} required")

    zones = case.get("zones")
    need(isinstance(zones, list) and zones and all(isinstance(z, str) and z for z in zones), "zones required")
    need(len(zones) == len(set(zones)), "zone IDs must be unique")
    pollutants = case.get("pollutants")
    need(isinstance(pollutants, list) and pollutants, "pollutants required")
    pids = [x.get("id") for x in pollutants if isinstance(x, dict)]
    need(len(pids) == len(pollutants) and all(isinstance(x, str) and x for x in pids), "pollutant IDs required")
    need(len(pids) == len(set(pids)), "pollutant IDs must be unique")
    for x in pollutants:
        need(isinstance(x.get("unit"), str) and x["unit"], f"pollutant {x.get('id')} unit required")

    occupants = case.get("occupants")
    need(isinstance(occupants, list) and occupants, "occupants required")
    oids = [x.get("occupant_id") for x in occupants if isinstance(x, dict)]
    need(len(oids) == len(occupants) and all(isinstance(x, str) and x for x in oids), "occupant IDs required")
    need(len(oids) == len(set(oids)), "occupant IDs must be unique")
    for x in occupants:
        trace = x.get("zone_by_interval")
        need(isinstance(trace, list) and len(trace) == n, f"{x['occupant_id']}: occupancy trace length mismatch")
        need(all(z in zones for z in trace), f"{x['occupant_id']}: unknown occupancy zone")

    controlled = case.get("controlled_context_by_interval")
    intervention = case.get("intervention_state_by_interval")
    need(isinstance(controlled, list) and len(controlled) == n and all(isinstance(x, dict) for x in controlled),
         "controlled context intervals invalid")
    need(isinstance(intervention, list) and len(intervention) == n and all(isinstance(x, dict) for x in intervention),
         "intervention state intervals invalid")

    registry = case.get("instrument_registry")
    need(isinstance(registry, list), "instrument_registry must be an array")
    instruments = {}
    for item in registry:
        need(isinstance(item, dict) and isinstance(item.get("instrument_id"), str), "invalid instrument record")
        iid = item["instrument_id"]
        need(iid not in instruments, f"duplicate instrument {iid}")
        instruments[iid] = item

    series = case.get("measurements")
    need(isinstance(series, list) and series, "measurements required")
    observed = set()
    for m in series:
        need(isinstance(m, dict), "measurement record must be object")
        pid, zone = m.get("pollutant_id"), m.get("zone_id")
        need(pid in pids and zone in zones, "measurement references unknown pollutant/zone")
        key = (pid, zone)
        need(key not in observed, f"duplicate measurement series {key}")
        observed.add(key)
        need(isinstance(m.get("measurement_method"), str) and m["measurement_method"], "measurement_method required")
        vals, unc = m.get("interval_means"), m.get("expanded_uncertainty")
        need(isinstance(vals, list) and len(vals) == n, f"{key}: interval values missing")
        need(isinstance(unc, list) and len(unc) == n, f"{key}: uncertainty series missing")
        for i, x in enumerate(vals): finite_nonnegative(x, f"{key}.interval_means[{i}]")
        for i, x in enumerate(unc): finite_nonnegative(x, f"{key}.expanded_uncertainty[{i}]")
        ref = m.get("instrument_ref")
        if eclass == "observed_physical":
            need(isinstance(ref, str) and ref in instruments, f"{key}: registered instrument required")
            inst = instruments[ref]
            need(inst.get("calibration_status") == "calibration_verified", f"{ref}: calibration not verified")
            need(inst.get("calibration_valid_at_trial") is True, f"{ref}: calibration not valid at trial time")
            need(isinstance(inst.get("calibration_reference"), str) and inst["calibration_reference"], f"{ref}: calibration reference required")
            need(isinstance(inst.get("model"), str) and inst["model"], f"{ref}: model required")
            need(isinstance(inst.get("serial_number"), str) and inst["serial_number"], f"{ref}: serial_number required")
        else:
            need(ref is None or isinstance(ref, str), f"{key}: instrument_ref must be null or string")
    expected = {(pid, z) for pid in pids for z in zones}
    need(observed == expected, f"pollutant-zone coverage incomplete: missing {sorted(expected-observed)}")

def calculate(case: dict) -> dict:
    validate(case)
    p = case["protocol"]
    dt_h = p["interval_s"] / 3600.0
    series = {(m["pollutant_id"], m["zone_id"]): m for m in case["measurements"]}
    output = []
    zone_results = []
    for pollutant in case["pollutants"]:
        pid, unit = pollutant["id"], pollutant["unit"]
        for zone in case["zones"]:
            m = series[(pid, zone)]
            vals = [float(x) for x in m["interval_means"]]
            unc = [float(x) for x in m["expanded_uncertainty"]]
            total = sum(vals) * dt_h
            envelope = sum(unc) * dt_h
            ordered = sorted(vals)
            p95 = ordered[max(0, math.ceil(0.95 * len(ordered)) - 1)]
            zone_results.append({
                "pollutant_id": pid, "unit": unit, "zone_id": zone,
                "mean_zone_concentration": sum(vals) / len(vals),
                "peak_interval_mean_concentration": max(vals),
                "p95_interval_mean_concentration_nearest_rank": p95,
                "concentration_time_integral": total,
                "conservative_arithmetic_envelope_lower": max(0.0, total - envelope),
                "conservative_arithmetic_envelope_upper": total + envelope,
                "concentration_time_unit": f"{unit}·h", "interval_count": len(vals)
            })
        for occupant in case["occupants"]:
            vals, uncertainty = [], []
            for i, zone in enumerate(occupant["zone_by_interval"]):
                m = series[(pid, zone)]
                vals.append(float(m["interval_means"][i]))
                uncertainty.append(float(m["expanded_uncertainty"][i]))
            total = sum(vals) * dt_h
            envelope = sum(uncertainty) * dt_h
            ordered = sorted(vals)
            p95 = ordered[max(0, math.ceil(0.95 * len(ordered)) - 1)]
            output.append({
                "pollutant_id": pid, "unit": unit, "occupant_id": occupant["occupant_id"],
                "metric_kind": "occupied_zone_concentration_time_proxy",
                "mean_occupied_zone_concentration": sum(vals) / len(vals),
                "peak_interval_mean_concentration": max(vals),
                "p95_interval_mean_concentration_nearest_rank": p95,
                "concentration_time_integral": total, "concentration_time_unit": f"{unit}·h",
                "conservative_arithmetic_envelope_lower": max(0.0, total - envelope),
                "conservative_arithmetic_envelope_upper": total + envelope,
                "occupied_duration_s": len(vals) * p["interval_s"]
            })
    return {
        "receipt_version": VERSION, "case_id": case["case_id"],
        "matched_pair_id": case["pairing"]["matched_pair_id"],
        "case_role": case["pairing"]["case_role"], "protocol_id": p["protocol_id"],
        "evidence_class": case["evidence"]["class"], "case_sha256": sha256(case),
        "uncertainty_aggregation": p["uncertainty_aggregation"],
        "uncertainty_coverage_factor": p["uncertainty_coverage_factor"],
        "status": "computed_descriptive_only", "zone_results": zone_results, "occupant_results": output,
        "claim_limit": "Occupied-zone concentration-time proxy only; not personal breathing-zone exposure, inhaled dose, health risk, compliance, source capture, or causal effect beyond the declared case."
    }

def compare(baseline: dict, candidate: dict) -> dict:
    b, c = calculate(baseline), calculate(candidate)
    need(baseline["pairing"]["case_role"] == "baseline", "first case must be baseline")
    need(candidate["pairing"]["case_role"] == "candidate", "second case must be candidate")
    need(baseline["pairing"]["matched_pair_id"] == candidate["pairing"]["matched_pair_id"], "matched pair ID mismatch")
    need(baseline["pairing"]["run_order"] != candidate["pairing"]["run_order"], "paired run_order values must differ")
    bp, cp = baseline["protocol"], candidate["protocol"]
    fields = ("protocol_id","comparison_group_id","occupancy_profile_id","boundary_id","alignment_anchor",
              "comparison_variable_id","interval_s","interval_count","sample_semantics",
              "uncertainty_aggregation","uncertainty_coverage_factor")
    need(all(bp.get(k) == cp.get(k) for k in fields), "paired protocol mismatch")
    need(baseline["evidence"]["class"] == candidate["evidence"]["class"], "evidence class mismatch")
    for key in ("zones", "pollutants", "controlled_context_by_interval"):
        need(baseline[key] == candidate[key], f"paired {key} mismatch")
    need([(x["occupant_id"],x["zone_by_interval"]) for x in baseline["occupants"]] ==
         [(x["occupant_id"],x["zone_by_interval"]) for x in candidate["occupants"]], "occupancy trace mismatch")
    bm = {(x["pollutant_id"],x["zone_id"]):x for x in baseline["measurements"]}
    cm = {(x["pollutant_id"],x["zone_id"]):x for x in candidate["measurements"]}
    need(set(bm) == set(cm), "measurement series mismatch")
    for key in bm:
        need(bm[key]["measurement_method"] == cm[key]["measurement_method"], f"{key}: method mismatch")
        need(bm[key].get("instrument_ref") == cm[key].get("instrument_ref"), f"{key}: instrument mismatch")
    need(baseline["intervention_state_by_interval"] != candidate["intervention_state_by_interval"],
         "baseline and candidate have no declared intervention contrast")
    old = {(x["pollutant_id"],x["occupant_id"]):x for x in b["occupant_results"]}
    new = {(x["pollutant_id"],x["occupant_id"]):x for x in c["occupant_results"]}
    changes = []
    for key in sorted(old):
        a, z = old[key]["concentration_time_integral"], new[key]["concentration_time_integral"]
        delta = z-a
        changes.append({"pollutant_id":key[0],"occupant_id":key[1],
                        "baseline_concentration_time":a,"candidate_concentration_time":z,
                        "absolute_change":delta,"percent_change":None if a == 0 else delta/a*100.0})
    bz = {(x["pollutant_id"], x["zone_id"]): x for x in b["zone_results"]}
    cz = {(x["pollutant_id"], x["zone_id"]): x for x in c["zone_results"]}
    zone_changes = []
    for key in sorted(bz):
        old_zone, new_zone = bz[key], cz[key]
        delta = new_zone["concentration_time_integral"] - old_zone["concentration_time_integral"]
        zone_changes.append({
            "pollutant_id": key[0], "zone_id": key[1],
            "baseline_concentration_time": old_zone["concentration_time_integral"],
            "candidate_concentration_time": new_zone["concentration_time_integral"],
            "absolute_change": delta,
            "percent_change": None if old_zone["concentration_time_integral"] == 0 else delta / old_zone["concentration_time_integral"] * 100.0,
            "baseline_peak_interval_mean": old_zone["peak_interval_mean_concentration"],
            "candidate_peak_interval_mean": new_zone["peak_interval_mean_concentration"]
        })
    return {"comparison_version":VERSION,"status":"comparable_descriptive_pair",
            "matched_pair_id":baseline["pairing"]["matched_pair_id"],
            "comparison_variable_id":bp["comparison_variable_id"],
            "baseline_case_sha256":b["case_sha256"],"candidate_case_sha256":c["case_sha256"],
            "evidence_class":b["evidence_class"],"zone_changes":zone_changes,"occupant_changes":changes,
            "claim_limit":"Paired occupied-zone proxy only. Synthetic fixtures are contract tests, not measurements; no dose, health, compliance or causal claim."}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--test", action="store_true")
    parser.add_argument("--compare", nargs=2, metavar=("BASELINE", "CANDIDATE"))
    parser.add_argument("--case")
    parser.add_argument("--output")
    args = parser.parse_args()
    if args.test:
        import sys
        sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
        import unittest
        from tests.test_oracle import OracleTests
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(OracleTests)
        return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1
    if args.compare:
        result = compare(json.loads(Path(args.compare[0]).read_text()), json.loads(Path(args.compare[1]).read_text()))
    elif args.case:
        result = calculate(json.loads(Path(args.case).read_text()))
    else:
        parser.print_help(); return 0
    encoded = json.dumps(result, indent=2, sort_keys=True, allow_nan=False) + "\n"
    Path(args.output).write_text(encoded) if args.output else print(encoded, end="")
    return 0

if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except ContractError as exc:
        raise SystemExit(json.dumps({"status":"blocked","reason":str(exc)}, sort_keys=True))
