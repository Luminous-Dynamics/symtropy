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
CORE_BENCHMARKS = ROOT / "docs/research/fusion/benchmark_manifest.csv"
NEGATIVE_CONTROLS = ROOT / "docs/research/fusion/public_data_negative_controls.csv"
PRECURSOR_MANIFEST = ROOT / "docs/research/fusion/open_density_limit_dataset_manifest.json"
PRECURSOR_BENCHMARKS = ROOT / "docs/research/fusion/precursor_benchmarks.csv"
PRECURSOR_CONTROLS = ROOT / "docs/research/fusion/precursor_negative_controls.csv"
STARTER_MANIFEST = ROOT / "docs/research/fusion/fec_starter_kit_manifest.json"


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
    assert manifest["official_scorer_version"] == "3.2.0"
    assert manifest["official_challenge_2_diii_d_admissibility_gate"] == 0.85
    assert manifest["final_award_podium_secondary_diii_d_floor"] == 0.90

    starter = json.loads(STARTER_MANIFEST.read_text(encoding="utf-8"))
    assert starter["starter_kit"]["commit"] == "823f6eef1f527e1b5566a8fc1e952da6e2fadf43"
    assert starter["starter_kit"]["upstream_code_license"] == "MIT"
    assert starter["starter_kit"]["license_file_git_blob"] == "dc8c86e74ead049856cc29729c4469bc38f91792"
    assert starter["starter_kit"]["license_scope"].startswith("MIT applies to starter-kit code only")
    assert starter["starter_kit"]["official_scorer"]["version"] == manifest["official_scorer_version"]
    assert starter["starter_kit"]["official_scorer"]["challenge_2_official_diii_d_gate"] == 0.85
    assert starter["starter_kit"]["official_scorer"]["result_award_additional_diii_d_floor"] == 0.90
    lfs_objects = starter["lfs_sample_objects"]
    assert len(lfs_objects) == 6
    assert sum(item["size_bytes"] for item in lfs_objects) == starter["lfs_total_bytes"]
    assert starter["lfs_total_bytes"] == 70_616_762
    assert sum(item["machine"] == "DIII-D" for item in lfs_objects) == 3
    assert sum(item["machine"] == "MAST" for item in lfs_objects) == 3
    assert all(len(item["lfs_oid_sha256"]) == 64 for item in lfs_objects)
    assert len({item["path"] for item in lfs_objects}) == 6
    assert "data_fixes.py" in starter["starter_kit"]["tracked_file_blobs"]
    assert "fusion_scoring/common.py" in starter["starter_kit"]["tracked_file_blobs"]
    geometry = starter["coil_geometry"]
    assert geometry["elements_by_machine"]["DIII_D"]["count"] == 19
    assert geometry["elements_by_machine"]["MAST"]["count"] == 812
    assert geometry["ampere_turn_allocation"]["no_default_equal_split"] is True
    assert geometry["ampere_turn_allocation"]["weights_key"] == "geometry-row-order"
    assert "coil_name may repeat" in geometry["ampere_turn_allocation"]["row_order_rule"]
    assert "magnetics_sol_current" in geometry["current_conventions"]["plain_kiloamperes_excluded"][1]["signals"]
    assert "magnetics_p{2-6}{l,u}_current" in [
        entry["signals"] for entry in geometry["current_conventions"]["total_kiloampere_turns"]
    ]
    assert geometry["angle_conventions"]["angle2"].startswith("EFIT AF2")

    benchmarks = read_csv(BENCHMARKS)
    core_benchmarks = read_csv(CORE_BENCHMARKS)
    core_benchmark_ids = [row["id"] for row in core_benchmarks]
    assert len(core_benchmark_ids) == len(set(core_benchmark_ids))
    assert {"FA-EN-007", "FA-UQ-005", "FA-EV-008"} <= set(core_benchmark_ids)
    assert {f"FA-UQ-{index:03d}" for index in range(6, 16)} <= set(core_benchmark_ids)
    shot_conformal_benchmarks = read_csv(ROOT / "docs/research/fusion/shot_conformal_benchmarks.csv")
    shot_conformal_ids = [row["id"] for row in shot_conformal_benchmarks]
    assert len(shot_conformal_ids) == len(set(shot_conformal_ids))
    assert {f"FA-UQ-{index:03d}" for index in range(6, 16)} <= set(shot_conformal_ids)
    temporal_benchmarks = read_csv(ROOT / "docs/research/fusion/temporal_equilibrium_benchmarks.csv")
    temporal_ids = [row["id"] for row in temporal_benchmarks]
    assert len(temporal_ids) == len(set(temporal_ids))
    assert {f"FA-TEMP-{index:03d}" for index in range(1, 19)} <= set(temporal_ids)
    benchmark_ids = [row["id"] for row in benchmarks]
    assert len(benchmark_ids) == len(set(benchmark_ids))
    assert {"FA-DATA-002", "FA-DATA-004", "FA-DATA-006", "FA-DATA-008"} <= set(benchmark_ids)

    controls = read_csv(NEGATIVE_CONTROLS)
    control_ids = [row["id"] for row in controls]
    assert len(control_ids) == len(set(control_ids))
    assert len(controls) >= 8
    assert {"FA-NC-DATA-001", "FA-NC-DATA-006", "FA-NC-DATA-008"} <= set(control_ids)
    fusion_controls = read_csv(ROOT / "docs/research/fusion/negative_controls.csv")
    fusion_control_ids = [row["id"] for row in fusion_controls]
    assert {"FA-NC-029", "FA-NC-030", "FA-NC-031", "FA-NC-032"} <= set(fusion_control_ids)
    assert {f"FA-NC-CHB-{index:03d}" for index in range(1, 9)} <= set(fusion_control_ids)
    channel_basis_benchmarks = read_csv(ROOT / "docs/research/fusion/input_channel_basis_benchmarks.csv")
    channel_basis_ids = [row["id"] for row in channel_basis_benchmarks]
    assert len(channel_basis_ids) == len(set(channel_basis_ids))
    assert {f"FA-CHB-{index:03d}" for index in range(1, 13)} <= set(channel_basis_ids)
    channel_basis_controls = read_csv(ROOT / "docs/research/fusion/input_channel_basis_negative_controls.csv")
    channel_basis_control_ids = [row["id"] for row in channel_basis_controls]
    assert len(channel_basis_control_ids) == len(set(channel_basis_control_ids))
    assert {f"FA-NC-CHB-{index:03d}" for index in range(1, 9)} <= set(channel_basis_control_ids)
    assert {f"FA-NC-UQ-{index:03d}" for index in range(1, 9)} <= set(fusion_control_ids)
    shot_conformal_controls = read_csv(ROOT / "docs/research/fusion/shot_conformal_negative_controls.csv")
    shot_conformal_control_ids = [row["id"] for row in shot_conformal_controls]
    assert len(shot_conformal_control_ids) == len(set(shot_conformal_control_ids))
    assert {f"FA-NC-UQ-{index:03d}" for index in range(1, 9)} <= set(shot_conformal_control_ids)
    temporal_controls = read_csv(ROOT / "docs/research/fusion/temporal_equilibrium_negative_controls.csv")
    temporal_control_ids = [row["id"] for row in temporal_controls]
    assert len(temporal_control_ids) == len(set(temporal_control_ids))
    assert {f"FA-NC-TEMP-{index:03d}" for index in range(1, 13)} <= set(temporal_control_ids)
    assert {f"FA-NC-COIL-{index:03d}" for index in range(1, 10)} <= set(fusion_control_ids)
    rectangular_benchmarks = read_csv(ROOT / "docs/research/fusion/rectangular_coil_benchmarks.csv")
    rectangular_ids = [row["id"] for row in rectangular_benchmarks]
    assert len(rectangular_ids) == len(set(rectangular_ids))
    assert {f"FA-RECT-{index:03d}" for index in range(1, 16)} <= set(rectangular_ids)

    rectangular_controls = read_csv(ROOT / "docs/research/fusion/rectangular_coil_negative_controls.csv")
    rectangular_control_ids = [row["id"] for row in rectangular_controls]
    assert len(rectangular_control_ids) == len(set(rectangular_control_ids))
    assert {f"FA-NC-RECT-{index:03d}" for index in range(1, 13)} <= set(rectangular_control_ids)

    coil_benchmarks = read_csv(ROOT / "docs/research/fusion/circular_coil_benchmarks.csv")
    coil_ids = [row["id"] for row in coil_benchmarks]
    assert len(coil_ids) == len(set(coil_ids))
    assert {f"FA-COIL-{index:03d}" for index in range(1, 13)} <= set(coil_ids)
    assert "FA-COIL-013" in set(coil_ids)
    assert "FA-NC-COIL-010" in set(fusion_control_ids)

    basis_benchmarks = read_csv(ROOT / "docs/research/fusion/vacuum_basis_benchmarks.csv")
    basis_ids = [row["id"] for row in basis_benchmarks]
    assert len(basis_ids) == len(set(basis_ids))
    assert {f"FA-BASIS-{index:03d}" for index in range(1, 16)} <= set(basis_ids)
    assert {"FA-BASIS-011", "FA-BASIS-013", "FA-BASIS-014"} <= set(basis_ids)

    gs_benchmarks = read_csv(ROOT / "docs/research/fusion/grad_shafranov_benchmarks.csv")
    gs_ids = [row["id"] for row in gs_benchmarks]
    assert len(gs_ids) == len(set(gs_ids))
    assert {f"FA-GS-{index:03d}" for index in range(1, 12)} <= set(gs_ids)

    gs_controls = read_csv(ROOT / "docs/research/fusion/grad_shafranov_negative_controls.csv")
    gs_control_ids = [row["id"] for row in gs_controls]
    assert len(gs_control_ids) == len(set(gs_control_ids))
    assert {f"FA-NC-GS-{index:03d}" for index in range(1, 10)} <= set(gs_control_ids)

    precursor = json.loads(PRECURSOR_MANIFEST.read_text(encoding="utf-8"))
    assert precursor["dataset_id"] == "MIT-PSFC/open_density_limit_database"
    assert precursor["data_license"] == "CC-BY"
    assert precursor["code_license"] == "MIT"
    assert precursor["grouping_key"] == "discharge_ID"
    assert precursor["timebase_ms"] == 10
    assert precursor["label"]["name"] == "density_limit_phase"
    assert any("subset" in item for item in precursor["known_scope_limitations"])

    precursor_benchmarks = read_csv(PRECURSOR_BENCHMARKS)
    precursor_ids = [row["id"] for row in precursor_benchmarks]
    assert len(precursor_ids) == len(set(precursor_ids))
    assert {"FA-PREC-001", "FA-PREC-006", "FA-PREC-008"} <= set(precursor_ids)

    precursor_controls = read_csv(PRECURSOR_CONTROLS)
    precursor_control_ids = [row["id"] for row in precursor_controls]
    assert len(precursor_control_ids) == len(set(precursor_control_ids))
    assert len(precursor_controls) >= 7

    print("VALID: equilibrium + precursor registries, pinned starter/LFS metadata, splits, errata, SOTA and controls")
    print("STARTER:", starter["starter_kit"]["commit"], "sample LFS bytes:", starter["lfs_total_bytes"], "(payload not downloaded by this validator)")
    print(f"DATASET: {sum(item['shots'] for item in roles.values())} shots declared; not downloaded")
    print(f"BENCHMARKS: {len(core_benchmarks) + len(benchmarks) + len(precursor_benchmarks) + len(coil_benchmarks) + len(rectangular_benchmarks) + len(basis_benchmarks) + len(gs_benchmarks) + len(shot_conformal_benchmarks) + len(channel_basis_benchmarks) + len(temporal_benchmarks)}; NEGATIVE_CONTROLS: {len(fusion_controls) + len(controls) + len(precursor_controls) + len(rectangular_controls) + len(gs_controls) + len(shot_conformal_controls) + len(channel_basis_controls) + len(temporal_controls)}")


if __name__ == "__main__":
    main()
