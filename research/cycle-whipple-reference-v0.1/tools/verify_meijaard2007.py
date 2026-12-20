#!/usr/bin/env python3
"""Independent standard-library-only verifier for the Meijaard 2007 benchmark.

The canonical coefficient matrices in the public BicycleParameters example
are published to three decimal places. Eigenvalue comparisons therefore use a
0.03 1/s absolute tolerance, not a false claim of full-precision agreement.

This script independently:
- forms the 2x2 quadratic matrix pencil;
- expands its determinant to a quartic;
- finds the four roots using Durand-Kerner iteration;
- compares the unordered root set to the published eigenvalues at 0, 2, 5,
  and 8 m/s.

It does not validate cargo-cycle physics or a physical bicycle.
"""
from __future__ import annotations

import csv
import cmath
import itertools
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EIGEN_FILE = ROOT / "fixtures" / "published-eigenvalues.csv"
GRAVITY = 9.81
ROOT_TOLERANCE = 0.03
M = ((80.817, 2.319), (2.319, 0.298))
C1 = ((0.0, 33.866), (-0.850, 1.685))
K0 = ((-80.950, -2.600), (-2.600, -0.803))
K2 = ((0.0, 76.597), (0.0, 2.654))


def convolution(left: list[float], right: list[float]) -> list[float]:
    result = [0.0] * (len(left) + len(right) - 1)
    for i, a in enumerate(left):
        for j, b in enumerate(right):
            result[i + j] += a * b
    return result


def characteristic_coefficients(speed: float) -> list[float]:
    stiffness = [
        [
            GRAVITY * K0[i][j] + speed * speed * K2[i][j]
            for j in range(2)
        ]
        for i in range(2)
    ]
    damping = [
        [
            speed * C1[i][j]
            for j in range(2)
        ]
        for i in range(2)
    ]

    # Every matrix-pencil entry is [constant, lambda, lambda^2].
    q = [
        [
            [stiffness[i][j], damping[i][j], M[i][j]]
            for j in range(2)
        ]
        for i in range(2)
    ]
    positive = convolution(q[0][0], q[1][1])
    negative = convolution(q[0][1], q[1][0])
    return [positive[i] - negative[i] for i in range(5)]


def evaluate_polynomial(coefficients: list[complex], value: complex) -> complex:
    result = 0j
    for coefficient in reversed(coefficients):
        result = result * value + coefficient
    return result


def durand_kerner(
    coefficients: list[float],
    radius: float = 25.0,
    tolerance: float = 1.0e-12,
    max_iterations: int = 3_000,
) -> list[complex]:
    degree = len(coefficients) - 1
    leading = coefficients[-1]
    if leading == 0.0 or not math.isfinite(leading):
        raise ValueError("characteristic polynomial has invalid leading coefficient")

    monic = [complex(value / leading) for value in coefficients]
    roots = [
        radius * cmath.exp(2j * math.pi * (index + 0.5) / degree)
        for index in range(degree)
    ]

    for _ in range(max_iterations):
        next_roots = roots.copy()
        max_change = 0.0

        for index, root in enumerate(roots):
            denominator = 1 + 0j
            for other_index, other_root in enumerate(roots):
                if index != other_index:
                    denominator *= root - other_root

            if abs(denominator) < 1.0e-30:
                raise ArithmeticError("Durand-Kerner denominator approached zero")

            change = evaluate_polynomial(monic, root) / denominator
            next_roots[index] = root - change
            max_change = max(max_change, abs(change))

        roots = next_roots
        if max_change < tolerance:
            return roots

    raise RuntimeError("Durand-Kerner iteration did not converge")


def unordered_root_error(actual: list[complex], expected: list[complex]) -> float:
    best = math.inf
    for permutation in itertools.permutations(expected):
        error = max(abs(a - e) for a, e in zip(actual, permutation))
        best = min(best, error)
    return best


def load_expected() -> dict[float, list[complex]]:
    grouped: dict[float, list[complex]] = {}
    with EIGEN_FILE.open(newline="", encoding="utf-8") as stream:
        for row in csv.DictReader(stream):
            speed = float(row["speed_mps"])
            grouped.setdefault(speed, []).append(
                complex(float(row["real_per_s"]), float(row["imag_per_s"]))
            )
    return grouped


def main() -> int:
    expected = load_expected()
    if set(expected) != {0.0, 2.0, 5.0, 8.0}:
        raise AssertionError("published fixture must contain exactly 0, 2, 5 and 8 m/s")
    for speed, published_roots in sorted(expected.items()):
        coefficients = characteristic_coefficients(speed)
        if len(coefficients) != 5 or not all(math.isfinite(x) for x in coefficients):
            raise AssertionError(f"invalid quartic coefficients at {speed} m/s")
        roots = durand_kerner(coefficients)
        error = unordered_root_error(roots, published_roots)
        if error > ROOT_TOLERANCE:
            raise AssertionError(
                f"{speed} m/s root-set error {error:.6f} exceeds {ROOT_TOLERANCE}"
            )
        print(
            f"PASS {speed:>3.0f} m/s: four roots reproduced; "
            f"max unordered root error {error:.6f} 1/s"
        )

    print(
        "PASS: standard-library independent quartic verifier completed. "
        "Claim ceiling: rounded linear benchmark only."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
