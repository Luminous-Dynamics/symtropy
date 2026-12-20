#!/usr/bin/env python3
"""Independent arithmetic verifier for the frozen synthetic braking vectors.

This checks the CSV's analytic arithmetic only. It does not validate the
simplified rigid-planar model against a physical bicycle or qualify a brake.
"""
from __future__ import annotations

import csv
import math
from pathlib import Path

G = 9.80665
TOL = 1.0e-6
FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "braking-known-cases.csv"


def close(actual: float, expected: float, label: str) -> None:
    if not math.isfinite(actual) or abs(actual - expected) > TOL:
        raise AssertionError(f"{label}: actual={actual:.12f}, expected={expected:.12f}")


def evaluate(row: dict[str, str]) -> dict[str, float | bool]:
    m = float(row["mass_kg"])
    wheelbase = float(row["wheelbase_m"])
    x = float(row["cg_x_from_rear_m"])
    h = float(row["cg_height_m"])
    grade = float(row["grade_rad"])
    decel = float(row["net_deceleration_mps2"])
    share = float(row["front_brake_share"])
    mu_front = float(row["mu_front"])
    mu_rear = float(row["mu_rear"])

    normal_total = m * G * math.cos(grade)
    normal_front = (
        m * G * (x * math.cos(grade) + h * math.sin(grade)) / wheelbase
        + m * decel * h / wheelbase
    )
    normal_rear = normal_total - normal_front

    required_brake = m * max(0.0, decel + G * math.sin(grade))
    front_brake = required_brake * share
    rear_brake = required_brake - front_brake
    front_capacity = mu_front * max(0.0, normal_front)
    rear_capacity = mu_rear * max(0.0, normal_rear)

    feasible = (
        normal_front > 0.0
        and normal_rear > 0.0
        and front_brake <= front_capacity + 1.0e-9
        and rear_brake <= rear_capacity + 1.0e-9
    )

    return {
        "expected_front_normal_n": normal_front,
        "expected_rear_normal_n": normal_rear,
        "expected_brake_force_n": required_brake,
        "expected_front_force_n": front_brake,
        "expected_rear_force_n": rear_brake,
        "expected_front_capacity_n": front_capacity,
        "expected_rear_capacity_n": rear_capacity,
        "expected_friction_feasible": feasible,
        "expected_rear_contact": normal_rear > 0.0,
    }


def main() -> int:
    with FIXTURE.open(newline="", encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream))

    if len(rows) != 3:
        raise AssertionError(f"expected exactly 3 frozen cases, found {len(rows)}")

    numeric_fields = (
        "expected_front_normal_n",
        "expected_rear_normal_n",
        "expected_brake_force_n",
        "expected_front_force_n",
        "expected_rear_force_n",
        "expected_front_capacity_n",
        "expected_rear_capacity_n",
    )

    for row in rows:
        computed = evaluate(row)
        for field in numeric_fields:
            close(computed[field], float(row[field]), f"{row['case_id']}:{field}")
        if computed["expected_friction_feasible"] is not (
            row["expected_friction_feasible"].lower() == "true"
        ):
            raise AssertionError(f"{row['case_id']}: friction-feasible mismatch")
        if computed["expected_rear_contact"] is not (
            row["expected_rear_contact"].lower() == "true"
        ):
            raise AssertionError(f"{row['case_id']}: rear-contact mismatch")

    print(f"PASS: {len(rows)} synthetic braking vectors independently reproduced")
    print("Claim ceiling: analytic arithmetic only; no physical validation.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
