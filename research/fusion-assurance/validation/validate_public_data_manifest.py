#!/usr/bin/env python3
"""Static validator for the registered public Fusion Equilibrium Challenge manifest.

This validates our registry and protocol metadata. It does not download the
98-GB dataset, apply its data fixes, or reproduce any model score.
"""
from __future__ import annotations

import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MANIFEST = ROOT / "docs/research/fusion/fec_2026_dataset_manifest.json"
BENCHMARKS = ROOT / "docs/research/fusion/public_data_benchmarks.csv"
NEGATIVE_CONTROLS = ROOT / "docs/research/fusion/public_data_negative_controls.csv"


def read_csv(path: Path) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as stream:
        return list(csv.DictReader(stream))


def main() -> None:
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    assert manifest["manifest_version"] == "0.1"
    assert manifest["dataset_id"] == "Sophelio/fusion-equilibrium-challenge"
    assert manifest["license"] == "CC-BY-4.0"
    assert manifest["ingestion_status"] == "registered_not_downloaded"
    assert manifest["full_corpus_size_gb"] == 98
    assert manifest["target"]["grid"] == [65, 65]
    assert manifest["split_rule"] == "shot_level_only_never_timestep_level"
    assert manifest["resampling_rule"] == "resample_inputs_to_efit_times_never_interpolate_targets"

    roles = {item["name"]: item for item in manifest["split_roles"]}
    assert set(roles) == {"diii_d_train", "diii_d_public_test", "mast_public_test"}
    assert roles["diii_d_train"]["shots"] == 7041
    assert roles["diii_d_public_test"]["shots"] == 874
    assert roles["mast_public_test"]["shots"] == 1206
    assert roles["mast_public_test"]["role"] == "zero_shot_transfer_inputs_targets_withheld"
    assert sum(item["shots"] for item in roles.values()) == 9121
    assert not any("mast_train" in item["name"] for item in manifest["split_roles"])

    errata = {item["id"]: item for item in manifest["documented_errata"]}
    d3d = errata["FEC-ERRATA-D3D-IP-TIME"]
    assert d3d["affected_train_shots"] == 4930
    assert d3d["affected_public_test_shots"] == 586
    assert "fix_d3d_ip_times" in d3d["fix"]
    mast = errata["FEC-ERRATA-MAST-THOMSON-CORE"]
    assert "align_mast_thomson_core" in mast["fix"]

    sota = manifest["published_sota"]
    assert abs(sota["d3d_composite"] - 0.997330) < 1e-12
    assert abs(sota["d3d_r2_psi"] - 0.999949) < 1e-12
    assert abs(sota["mast_composite"] - 0.876103) < 1e-12
    assert manifest["proposed_targets"]["status"] == "aspirational_not_measured"

    benchmarks = read_csv(BENCHMARKS)
    benchmark_ids = [row["id"] for row in benchmarks]
    assert len(benchmark_ids) == len(set(benchmark_ids))
    assert {"FA-DATA-002", "FA-DATA-004", "FA-DATA-006", "FA-DATA-008"} <= set(benchmark_ids)

    controls = read_csv(NEGATIVE_CONTROLS)
    control_ids = [row["id"] for row in controls]
    assert len(control_ids) == len(set(control_ids))
    assert len(controls) >= 8
    assert {"FA-NC-DATA-001", "FA-NC-DATA-006", "FA-NC-DATA-008"} <= set(control_ids)

    print("VALID: public dataset registry, split contract, errata, SOTA and control mapping")
    print(f"DATASET: {sum(item['shots'] for item in roles.values())} shots declared; not downloaded")
    print(f"BENCHMARKS: {len(benchmarks)}; NEGATIVE_CONTROLS: {len(controls)}")


if __name__ == "__main__":
    main()
