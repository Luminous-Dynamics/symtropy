#!/usr/bin/env python3
"""Validate the pinned Fusion Equilibrium Challenge starter checkout and six LFS samples.

This is an ingestion gate, not a model run. It refuses Git LFS pointer files when
--require-lfs is set, verifies exact upstream commit/blob/LFS identities, reads
all six Parquet samples, and applies the upstream's official data-fix helpers.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import subprocess
import sys
from pathlib import Path

PINNED_COMMIT = "823f6eef1f527e1b5566a8fc1e952da6e2fadf43"

TEXT_BLOBS = {
    "README.md": "1df99e0712fcefb974a33f933335848ddf688cec",
    "LICENSE": "dc8c86e74ead049856cc29729c4469bc38f91792",
    "data_fixes.py": "0bde4e84ce12cc6373fbe4d185fa9a820638e504",
    "local_score.py": "cbd366b9732cb35f059932e28e2fbc99befe14d4",
    "experiments.py": "e6ae3e367755a237d4ad37defabb608ec88295ba",
    "experiments_torch.py": "7b67a0e3755418264e61372ab1dd2c0a07d375a7",
    "submission_skeleton.py": "9cf3b884d7d4b11b2e13ab6c4ab69d3257c93fe1",
    "fusion_scoring/common.py": "4a2f75e46f264f09821e7e87142f9aa8a1fab98c",
    ".gitattributes": "390137f8c73f3bca296ed891c642b85f063f84cb",
}

LFS_OBJECTS = {
    "parquet_data/d3d_shot_203702.parquet": (
        "27be021f76fe61e7ade1ab2b31219223c810d792",
        "bc02cff08cc024290fee5c8b8ac1b98cf4d3bd4137a4f8bfc4de9fc6e19fd48d",
        18_694_193,
        "DIII-D",
    ),
    "parquet_data/d3d_shot_203703.parquet": (
        "357e877e8f2b285a15db46e5c014007661f4f764",
        "c050ffc12cc0160655899ba06794bf6bec52d4b322c8ef1ba63fffd65d3cb19a",
        18_706_775,
        "DIII-D",
    ),
    "parquet_data/d3d_shot_203704.parquet": (
        "f12be49db6549238eac7d921408650be44bd8695",
        "1272a1fafa0d9a6634a0338688740998e35b2c654b4759b9c911e1a6ab5b0a3d",
        18_402_857,
        "DIII-D",
    ),
    "parquet_data/mast_shot_28348.parquet": (
        "225f5829843b138388e2d926accb63c4c4528101",
        "302bf9e8bf6b3031c59975e90f7fbb360f2e19609ebbf7aa8355b252bff003fd",
        4_899_292,
        "MAST",
    ),
    "parquet_data/mast_shot_28350.parquet": (
        "8a27145b338e6138cfc6b836208480e61f55600c",
        "0b7d875f4fab26900c28c0e5b065f7011a378855a4bdb68b65c23ecfd94858d7",
        5_000_099,
        "MAST",
    ),
    "parquet_data/mast_shot_28351.parquet": (
        "0e87a5a652f9b704f60b2e9c8803e26de9a3bf20",
        "d6659f8c963cb9f5dbcb2206ca15914db1a4aed579d3f04b097fc4fa1bc1ed52",
        4_913_546,
        "MAST",
    ),
}


def git(starter: Path, *args: str) -> str:
    result = subprocess.run(
        ["git", "-C", str(starter), *args],
        check=True,
        capture_output=True,
        text=True,
    )
    return result.stdout.strip()


def git_blob_sha(starter: Path, path: str) -> str:
    line = git(starter, "ls-tree", "HEAD", "--", path)
    fields = line.split()
    if len(fields) < 3 or fields[1] != "blob":
        raise RuntimeError(f"expected tracked Git blob for {path}: {line!r}")
    return fields[2]


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def lfs_pointer(path: Path) -> tuple[str, int] | None:
    raw = path.read_bytes()[:512]
    if not raw.startswith(b"version https://git-lfs.github.com/spec/v1"):
        return None
    fields = {}
    for line in raw.decode("ascii", errors="replace").splitlines():
        key, _, value = line.partition(" ")
        fields[key] = value
    oid = fields.get("oid", "")
    size = fields.get("size", "")
    if not oid.startswith("sha256:") or not size.isdigit():
        raise RuntimeError(f"malformed Git LFS pointer: {path}")
    return oid.removeprefix("sha256:"), int(size)


def load_data_fixes(starter: Path):
    spec = importlib.util.spec_from_file_location("fec_data_fixes", starter / "data_fixes.py")
    if spec is None or spec.loader is None:
        raise RuntimeError("could not load pinned upstream data_fixes.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def inspect_parquet_samples(starter: Path) -> None:
    try:
        import numpy as np
        import pandas as pd
    except ImportError as exc:
        raise RuntimeError(
            "numpy and pandas are required; run uv sync --locked in the starter checkout"
        ) from exc

    fixes = load_data_fixes(starter)
    for relative, (_, expected_oid, expected_size, machine) in LFS_OBJECTS.items():
        path = starter / relative
        frame = pd.read_parquet(path)
        if len(frame) != 1:
            raise RuntimeError(f"{relative}: expected one shot row, found {len(frame)}")
        row = frame.iloc[0]
        source = str(row.get("source", machine))
        if machine not in source:
            raise RuntimeError(f"{relative}: source field {source!r} disagrees with {machine}")
        efit_times = np.asarray(row["efit_times"], dtype=np.float64)
        psi = np.asarray(row["efit_psirz"], dtype=np.float32)
        if efit_times.ndim != 1 or len(efit_times) == 0:
            raise RuntimeError(f"{relative}: invalid efit_times shape {efit_times.shape}")
        if psi.ndim != 3 or psi.shape[0] != len(efit_times) or psi.shape[1:] != (65, 65):
            raise RuntimeError(f"{relative}: invalid efit_psirz shape {psi.shape}")
        if not np.isfinite(efit_times).all() or not np.isfinite(psi).all():
            raise RuntimeError(f"{relative}: non-finite EFIT reference values")


        geometry_fields = (
            "coil_R", "coil_Z", "coil_width", "coil_height",
            "coil_angle1", "coil_angle2", "coil_name", "coil_input_column",
        )
        missing_geometry = [field for field in geometry_fields if field not in row.index]
        if missing_geometry:
            raise RuntimeError(f"{relative}: missing coil-geometry fields {missing_geometry}")

        geometry_arrays = {field: np.asarray(row[field]) for field in geometry_fields}
        geometry_lengths = {field: len(value) for field, value in geometry_arrays.items()}
        if len(set(geometry_lengths.values())) != 1:
            raise RuntimeError(f"{relative}: coil geometry arrays have different lengths: {geometry_lengths}")
        expected_coils = 19 if machine == "DIII-D" else 812
        coil_count = next(iter(geometry_lengths.values()))
        if coil_count != expected_coils:
            raise RuntimeError(
                f"{relative}: expected {expected_coils} geometry rows for {machine}, found {coil_count}"
            )

        for field in ("coil_R", "coil_Z", "coil_width", "coil_height", "coil_angle1", "coil_angle2"):
            values = np.asarray(geometry_arrays[field], dtype=np.float64)
            if not np.isfinite(values).all():
                raise RuntimeError(f"{relative}: non-finite values in {field}")
        if np.any(np.asarray(geometry_arrays["coil_R"], dtype=np.float64) <= 0.0):
            raise RuntimeError(f"{relative}: coil radii must be positive")
        if np.any(np.asarray(geometry_arrays["coil_width"], dtype=np.float64) <= 0.0):
            raise RuntimeError(f"{relative}: coil widths must be positive")
        if np.any(np.asarray(geometry_arrays["coil_height"], dtype=np.float64) <= 0.0):
            raise RuntimeError(f"{relative}: coil heights must be positive")

        input_columns = [
            "" if pd.isna(value) else str(value) for value in geometry_arrays["coil_input_column"]
        ]
        coil_names = ["" if pd.isna(value) else str(value) for value in geometry_arrays["coil_name"]]
        if any(not value.strip() for value in coil_names):
            raise RuntimeError(f"{relative}: empty coil name")
        active_columns = [name for name in input_columns if name.strip()]
        missing_signals = sorted({name for name in active_columns if name not in row.index})
        if missing_signals:
            raise RuntimeError(f"{relative}: coil_input_column references missing signals {missing_signals}")

        from collections import Counter
        rows_per_input = Counter(active_columns)
        af2 = np.asarray(geometry_arrays["coil_angle2"], dtype=np.float64)
        af2_nonzero = int(np.count_nonzero(np.abs(af2) > 1.0e-12))
        print(
            f"COIL GEOMETRY: {relative} rows={coil_count} active_rows={len(active_columns)} "
            f"unique_input_columns={len(rows_per_input)} "
            f"max_rows_per_input={max(rows_per_input.values(), default=0)} "
            f"AF2_nonzero={af2_nonzero}"
        )

        if machine == "DIII-D":
            corrected = np.asarray(fixes.fix_d3d_ip_times(row), dtype=np.float64)
            original = np.asarray(row["magnetics_plasma_current_times"], dtype=np.float64)
            if corrected.shape != original.shape or corrected.ndim != 1:
                raise RuntimeError(f"{relative}: DIII-D current timebase shape changed")
            if not np.isfinite(corrected).all() or np.any(np.diff(corrected) < 0):
                raise RuntimeError(f"{relative}: corrected DIII-D current timebase invalid")
        else:
            radius, te, ne = fixes.align_mast_thomson_core(row)
            if np.asarray(radius).shape != (130,):
                raise RuntimeError(f"{relative}: MAST Thomson radius shape is not (130,)")
            if np.asarray(te).ndim != 2 or np.asarray(te).shape[1] != 130:
                raise RuntimeError(f"{relative}: aligned MAST Te shape invalid: {np.asarray(te).shape}")
            if np.asarray(ne).ndim != 2 or np.asarray(ne).shape[1] != 130:
                raise RuntimeError(f"{relative}: aligned MAST ne shape invalid: {np.asarray(ne).shape}")

        if path.stat().st_size != expected_size or sha256_file(path) != expected_oid:
            raise RuntimeError(f"{relative}: content changed after initial LFS verification")
        print(
            f"VALID PARQUET: {relative} machine={machine} T={len(efit_times)} "
            f"file_bytes={expected_size} oid={expected_oid[:12]}..."
        )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--starter-dir", type=Path, required=True)
    parser.add_argument(
        "--require-lfs",
        action="store_true",
        help="fail if any sample is still a Git LFS pointer instead of its Parquet object",
    )
    parser.add_argument(
        "--metadata-only",
        action="store_true",
        help="verify commit, Git blob IDs and pointer OIDs without Parquet dependencies",
    )
    args = parser.parse_args()
    starter = args.starter_dir.resolve()

    actual_commit = git(starter, "rev-parse", "HEAD")
    if actual_commit != PINNED_COMMIT:
        raise RuntimeError(
            f"starter commit mismatch: expected {PINNED_COMMIT}, got {actual_commit}"
        )
    print(f"VALID STARTER COMMIT: {actual_commit}")

    for relative, expected_blob in TEXT_BLOBS.items():
        actual_blob = git_blob_sha(starter, relative)
        if actual_blob != expected_blob:
            raise RuntimeError(
                f"starter blob mismatch for {relative}: expected {expected_blob}, got {actual_blob}"
            )
    print(f"VALID UPSTREAM BLOBS: {len(TEXT_BLOBS)}")

    lfs_materialized = 0
    lfs_pointers = 0
    for relative, (expected_blob, expected_oid, expected_size, _) in LFS_OBJECTS.items():
        if git_blob_sha(starter, relative) != expected_blob:
            raise RuntimeError(f"Git LFS pointer blob mismatch for {relative}")
        path = starter / relative
        if not path.exists():
            raise RuntimeError(f"missing sample file: {path}")
        pointer = lfs_pointer(path)
        if pointer is not None:
            lfs_pointers += 1
            if pointer != (expected_oid, expected_size):
                raise RuntimeError(f"LFS pointer identity mismatch for {relative}: {pointer}")
            print(f"VALID LFS POINTER (not data): {relative} oid={expected_oid[:12]}... size={expected_size}")
            continue
        actual_size = path.stat().st_size
        actual_sha = sha256_file(path)
        if actual_size != expected_size or actual_sha != expected_oid:
            raise RuntimeError(
                f"LFS object mismatch for {relative}: size={actual_size} sha256={actual_sha}"
            )
        lfs_materialized += 1
        print(f"VALID LFS OBJECT: {relative} size={actual_size} sha256={actual_sha}")

    if args.require_lfs and lfs_pointers:
        raise RuntimeError(
            f"{lfs_pointers} Git LFS pointer(s) remain; run git lfs install && git lfs pull"
        )
    if args.metadata_only:
        print(
            f"VALID METADATA ONLY: {lfs_materialized} LFS objects materialized, "
            f"{lfs_pointers} pointers remain"
        )
        return 0
    if lfs_pointers:
        print("PARQUET INSPECTION SKIPPED: Git LFS objects are not materialized")
        return 0

    inspect_parquet_samples(starter)
    print("PASS: pinned starter, LFS hashes, Parquet schemas and official data-fix helpers")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (RuntimeError, OSError, subprocess.CalledProcessError) as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        raise SystemExit(1)
