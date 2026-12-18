#!/usr/bin/env python3
"""Independent exact-integer/rational oracle for the sodium-ion Rust run report."""
from __future__ import annotations
import hashlib
import json
import os
import sys
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker

def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()

def main() -> int:
    if len(sys.argv) != 5:
        raise SystemExit("usage: verify_sodium_ion_report.py <run> <report> <run-schema> <report-schema>")
    run_path, report_path, run_schema_path, report_schema_path = map(Path, sys.argv[1:])
    run = json.loads(run_path.read_text())
    report = json.loads(report_path.read_text())
    for schema_path, data in (
        (run_schema_path, run),
        (report_schema_path, report),
    ):
        schema = json.loads(schema_path.read_text())
        Draft202012Validator.check_schema(schema)
        Draft202012Validator(schema, format_checker=FormatChecker()).validate(data)

    artifact_dir = run_path.parent
    assert sha(artifact_dir / "sodium-ion-synthetic-raw.csv") == run["source"]["raw_source_sha256"]
    calibration_digest = sha(artifact_dir / "sodium-ion-calibration-synthetic-v0.1.json")
    assert all(item["evidence_sha256"] == calibration_digest for item in run["calibrations"])
    clock_digest = sha(artifact_dir / "sodium-ion-clock-alignment-synthetic-v0.1.json")
    assert run["clock_alignment"]["evidence_sha256"] == clock_digest

    # Exact accumulated integer numerators: do not reduce fractions before
    # checking quotient/remainder semantics of the Rust fixed-point reference.
    charge_capacity_numerator = 0
    discharge_capacity_numerator = 0
    charge_energy_numerator = 0
    discharge_energy_numerator = 0
    peak_charge = 0
    peak_discharge = 0
    for segment in run["phase_segments"]:
        if segment["phase"] == "rest":
            continue
        for index in range(segment["start_sample_index"], segment["end_sample_index"]):
            left, right = run["samples"][index:index+2]
            dt = right["elapsed_ms"] - left["elapsed_ms"]
            assert dt > 0
            i0, i1 = abs(left["cell_current_m_a"]), abs(right["cell_current_m_a"])
            v0, v1 = left["cell_voltage_m_v"], right["cell_voltage_m_v"]
            capacity_area = (i0 + i1) * dt
            energy_shape = 2*v0*i0 + v0*i1 + v1*i0 + 2*v1*i1
            energy_area = energy_shape * dt
            if segment["phase"] == "charge":
                charge_capacity_numerator += capacity_area
                charge_energy_numerator += energy_area
                peak_charge = max(peak_charge, v0*i0, v1*i1)
            else:
                discharge_capacity_numerator += capacity_area
                discharge_energy_numerator += energy_area
                peak_discharge = max(peak_discharge, v0*i0, v1*i1)

    canonical_input = json.dumps(run, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
    assert hashlib.sha256(canonical_input).hexdigest() == report["canonical_input_sha256"]

    for key, numerator, denominator in (
        ("charge_capacity_u_ah", charge_capacity_numerator, 7200),
        ("discharge_capacity_u_ah", discharge_capacity_numerator, 7200),
        ("charge_energy_u_wh", charge_energy_numerator, 21_600_000),
        ("discharge_energy_u_wh", discharge_energy_numerator, 21_600_000),
    ):
        whole, remainder = divmod(numerator, denominator)
        assert report[key] == whole, (key, report[key], whole)
        remainder_key = key.replace("_u_ah", "_remainder_numerator").replace("_u_wh", "_remainder_numerator")
        assert report[remainder_key] == remainder, (remainder_key, report[remainder_key], remainder)

    assert report["max_sampled_endpoint_charge_power_u_w"] == peak_charge
    assert report["max_sampled_endpoint_discharge_power_u_w"] == peak_discharge
    assert report["minimum_sampled_cell_temperature_m_c"] == min(x["cell_temperature_m_c"] for x in run["samples"])
    assert report["maximum_sampled_cell_temperature_m_c"] == max(x["cell_temperature_m_c"] for x in run["samples"])
    assert report["sample_count"] == len(run["samples"])
    assert report["max_observed_gap_ms"] == max(
        b["elapsed_ms"] - a["elapsed_ms"] for a, b in zip(run["samples"], run["samples"][1:])
    )
    assert report["coulombic_efficiency_ppm"] == discharge_capacity_numerator * 1_000_000 // charge_capacity_numerator
    assert report["energy_efficiency_ppm"] == discharge_energy_numerator * 1_000_000 // charge_energy_numerator
    report_for_digest = dict(report)
    expected_report_digest = report_for_digest["report_sha256"]
    report_for_digest["report_sha256"] = ""
    report_bytes = json.dumps(report_for_digest, separators=(",", ":"), ensure_ascii=False).encode()
    assert hashlib.sha256(report_bytes).hexdigest() == expected_report_digest
    assert report["source"]["raw_source_sha256"] == run["source"]["raw_source_sha256"]
    if run["reference_capacity"] is None:
        assert report["reference_run_id"] is None
        assert report["reference_report_sha256"] is None
        assert report["reference_discharge_capacity_u_ah"] is None
    else:
        assert report["reference_run_id"] == run["reference_capacity"]["reference_run_id"]
        assert report["reference_report_sha256"] == run["reference_capacity"]["reference_report_sha256"]
        assert report["reference_discharge_capacity_u_ah"] == run["reference_capacity"]["reference_discharge_capacity_u_ah"]
    assert report["cell"]["cell_id"] == run["cell"]["cell_id"]
    assert report["protocol"]["protocol_id"] == run["protocol"]["protocol_id"]
    assert report["clock_alignment"] == run["clock_alignment"]
    assert report["claim_ceiling"].startswith("cell_terminal_accounting_under_declared_samples")
    print("PASS: independent integer oracle, raw-source/calibration/clock hashes, schemas and report consistency")

if __name__ == "__main__":
    raise SystemExit(main())
