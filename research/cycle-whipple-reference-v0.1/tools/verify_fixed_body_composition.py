#!/usr/bin/env python3
"""Independent standard-library known-answer check for fixed rear-frame composition."""
from __future__ import annotations

import csv
import math
from pathlib import Path

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "fixed-rear-frame-body-expected.csv"
TOL = 1.0e-12


def main() -> int:
    with FIXTURE.open(newline="", encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream))
    if len(rows) != 2:
        raise AssertionError(f"expected base frame plus one body, found {len(rows)}")
    bodies = [
        {
            "m": float(row["mass_kg"]),
            "x": float(row["com_x_m"]),
            "z": float(row["com_z_m"]),
            "ixx": float(row["ixx_kg_m2"]),
            "ixz": float(row["ixz_kg_m2"]),
            "izz": float(row["izz_kg_m2"]),
        }
        for row in rows
    ]
    total_mass = sum(body["m"] for body in bodies)
    x_bar = sum(body["m"] * body["x"] for body in bodies) / total_mass
    z_bar = sum(body["m"] * body["z"] for body in bodies) / total_mass

    ixx = sum(body["ixx"] + body["m"] * (body["z"] - z_bar) ** 2 for body in bodies)
    ixz = sum(body["ixz"] - body["m"] * (body["x"] - x_bar) * (body["z"] - z_bar) for body in bodies)
    izz = sum(body["izz"] + body["m"] * (body["x"] - x_bar) ** 2 for body in bodies)

    actual = {"mass": total_mass, "x": x_bar, "z": z_bar, "ixx": ixx, "ixz": ixz, "izz": izz}
    expected = {"mass": 100.0, "x": 0.3675, "z": -0.8325, "ixx": 11.981875, "ixz": -0.166875, "izz": 5.981875}

    for name, expected_value in expected.items():
        if not math.isfinite(actual[name]) or abs(actual[name] - expected_value) > TOL:
            raise AssertionError(f"{name}: got {actual[name]:.15g}, expected {expected_value:.15g}")
        print(f"PASS {name}: {actual[name]:.12g}")

    print("PASS: independent parallel-axis known-answer vector.")
    print("Claim ceiling: planar rear-frame composition arithmetic only.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
