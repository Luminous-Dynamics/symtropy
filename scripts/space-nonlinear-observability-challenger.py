# SPDX-License-Identifier: AGPL-3.0-or-later
#!/usr/bin/env python3
"""Independent scalar nonlinear-observability challenger for CFI-Space."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from typing import Any

TOLERANCE = 1.0e-11


def quantize(value: float, scale: float, label: str) -> int:
    if not math.isfinite(value):
        raise ValueError(f"{label} must be finite")
    scaled = abs(value) * scale
    result = math.floor(scaled + 0.5)
    return result if value >= 0.0 else -result


def measurement(scenario: dict[str, Any], x: float) -> float:
    return (
        scenario["linear_coefficient"] * x
        + scenario["quadratic_coefficient"] * x * x
    )


def sigma_point_weights(parameters: dict[str, float]) -> dict[str, float]:
    alpha = parameters["alpha"]
    beta = parameters["beta"]
    kappa = parameters["kappa"]
    if not math.isfinite(alpha) or alpha <= 0.0:
        raise ValueError("sigma-point alpha must be finite and positive")
    if not math.isfinite(beta) or not math.isfinite(kappa):
        raise ValueError("sigma-point beta and kappa must be finite")
    lam = alpha * alpha * (1.0 + kappa) - 1.0
    denominator = 1.0 + lam
    if not math.isfinite(denominator) or denominator <= 0.0:
        raise ValueError("invalid sigma-point n + lambda")
    wm0 = lam / denominator
    wc0 = wm0 + 1.0 - alpha * alpha + beta
    side = 1.0 / (2.0 * denominator)
    return {
        "lambda": lam,
        "wm0": wm0,
        "wc0": wc0,
        "side": side,
        "spread": denominator,
    }


def sp_eog_sensitivity(
    scenario: dict[str, Any], weights: dict[str, float]
) -> float:
    spread = math.sqrt(weights["spread"] * scenario["variance"])
    mean = scenario["mean"]
    x0 = mean
    xp = mean + spread
    xm = mean - spread
    y0 = measurement(scenario, x0)
    yp = measurement(scenario, xp)
    ym = measurement(scenario, xm)
    ybar = weights["wm0"] * y0 + weights["side"] * yp + weights["side"] * ym
    pxz = (
        weights["wc0"] * 0.0 * (y0 - ybar)
        + weights["side"] * spread * (yp - ybar)
        + weights["side"] * -spread * (ym - ybar)
    )
    result = pxz / scenario["variance"]
    if not math.isfinite(result):
        raise ValueError("non-finite SP-EOG effective sensitivity")
    return result


def epsilon_star(first_order: float, second_order: float) -> tuple[str, float | None]:
    if second_order <= TOLERANCE:
        if first_order <= TOLERANCE:
            return "UNDEFINED", None
        return "UNBOUNDED", None
    if first_order <= TOLERANCE:
        return "ZERO", 0.0
    return "FINITE", 2.0 * first_order / second_order


def curvature_exposure(
    gamma: float, standard_deviation: float, disposition: str, epsilon: float | None
) -> tuple[str, float | None]:
    if disposition == "FINITE" and epsilon is not None and epsilon > TOLERANCE:
        return "FINITE", gamma * standard_deviation / epsilon
    if disposition == "ZERO":
        return "UNBOUNDED", None
    if disposition == "UNBOUNDED":
        return "ZERO", 0.0
    return "UNDEFINED", None


def evaluate_scenario(
    fixture: dict[str, Any],
    scenario: dict[str, Any],
    weights: dict[str, float],
) -> dict[str, Any]:
    exact_sensitivity = (
        scenario["linear_coefficient"]
        + 2.0 * scenario["quadratic_coefficient"] * scenario["mean"]
    )
    second_derivative = 2.0 * scenario["quadratic_coefficient"]
    first_order = abs(exact_sensitivity) / scenario["measurement_sigma"]
    second_order = abs(second_derivative) / scenario["measurement_sigma"]
    sp_sensitivity = sp_eog_sensitivity(scenario, weights)
    sp_matches = abs(sp_sensitivity - exact_sensitivity) <= (
        TOLERANCE * max(abs(exact_sensitivity), 1.0)
    )
    epsilon_disposition, epsilon = epsilon_star(first_order, second_order)
    exposure_disposition, exposure_ratio = curvature_exposure(
        scenario["gamma"], math.sqrt(scenario["variance"]), epsilon_disposition, epsilon
    )

    alias_partner: float | None = None
    alias_separation: float | None = None
    alias_pair = False
    if abs(scenario["quadratic_coefficient"]) > TOLERANCE:
        alias_partner = (
            -scenario["linear_coefficient"] / scenario["quadratic_coefficient"]
            - scenario["alias_probe_x"]
        )
        alias_separation = abs(
            measurement(scenario, scenario["alias_probe_x"])
            - measurement(scenario, alias_partner)
        ) / scenario["measurement_sigma"]
        alias_pair = (
            abs(alias_partner - scenario["alias_probe_x"]) > TOLERANCE
            and alias_separation <= 1.0e-9
        )

    first_disposition = (
        "LINEARLY_INFORMATIVE"
        if first_order > TOLERANCE
        else "FIRST_ORDER_NULL"
    )
    curvature_disposition = (
        "SECOND_ORDER_INFORMATIVE"
        if second_order > TOLERANCE
        else "NO_SECOND_ORDER_RESPONSE"
    )
    branch_disposition = (
        "RETAIN_BOTH" if alias_pair else "NO_DISTINCT_QUADRATIC_ALIAS"
    )
    q = fixture["quantization"]
    first_micro = quantize(first_order, q["response_per_unit"], "first-order response")
    sensitivity_nano = quantize(
        sp_sensitivity, q["sensitivity_per_unit"], "sigma-point sensitivity"
    )
    second_micro = quantize(
        second_order, q["response_per_unit"], "second-order response"
    )
    epsilon_micro = (
        quantize(epsilon, q["epsilon_per_unit"], "epsilon star")
        if epsilon is not None
        else None
    )
    exposure_nano = (
        quantize(exposure_ratio, q["ratio_per_unit"], "curvature exposure")
        if exposure_ratio is not None
        else None
    )
    alias_partner_micro = (
        quantize(alias_partner, q["epsilon_per_unit"], "alias partner")
        if alias_partner is not None
        else None
    )
    alias_separation_nano = (
        quantize(alias_separation, q["ratio_per_unit"], "alias separation")
        if alias_separation is not None
        else None
    )

    expected = scenario["expected"]
    passed = (
        first_disposition == expected["first_order_disposition"]
        and curvature_disposition == expected["curvature_disposition"]
        and epsilon_disposition == expected["epsilon_star_disposition"]
        and alias_pair == expected["quadratic_alias_pair"]
        and first_micro == expected["first_order_response_micro"]
        and sensitivity_nano == expected["sigma_point_sensitivity_nano"]
        and second_micro == expected["second_order_response_micro"]
        and epsilon_micro == expected["epsilon_star_micro"]
        and sp_matches
    )

    return {
        "scenario_id": scenario["scenario_id"],
        "first_order_disposition": first_disposition,
        "curvature_disposition": curvature_disposition,
        "epsilon_star_disposition": epsilon_disposition,
        "branch_disposition": branch_disposition,
        "first_order_response_micro": first_micro,
        "sigma_point_sensitivity_nano": sensitivity_nano,
        "second_order_response_micro": second_micro,
        "epsilon_star_micro": epsilon_micro,
        "covariance_extent_micro": quantize(
            math.sqrt(scenario["variance"]),
            q["epsilon_per_unit"],
            "covariance extent",
        ),
        "curvature_exposure_disposition": exposure_disposition,
        "curvature_exposure_ratio_nano": exposure_nano,
        "quadratic_alias_partner_micro": alias_partner_micro,
        "alias_measurement_separation_sigma_nano": alias_separation_nano,
        "quadratic_alias_pair": alias_pair,
        "sp_eog_matches_exact_first_derivative": sp_matches,
        "passed": passed,
    }


def evaluate(fixture: dict[str, Any]) -> dict[str, Any]:
    if fixture["schema_version"] != 1:
        raise ValueError("unsupported fixture schema_version")
    if not fixture["benchmark_id"].strip() or not fixture["scenarios"]:
        raise ValueError("benchmark_id and scenarios are required")
    for scenario in fixture["scenarios"]:
        if scenario["variance"] <= 0.0 or scenario["measurement_sigma"] <= 0.0:
            raise ValueError(f"{scenario['scenario_id']}: invalid variance/noise")
    weights = sigma_point_weights(fixture["sigma_point_parameters"])
    scenarios = [
        evaluate_scenario(fixture, scenario, weights)
        for scenario in fixture["scenarios"]
    ]
    return {
        "schema_version": 1,
        "benchmark_id": fixture["benchmark_id"],
        "measurement_model": fixture["measurement_model"],
        "sigma_point_parameters": {
            "alpha_milli": quantize(fixture["sigma_point_parameters"]["alpha"], 1000.0, "alpha"),
            "beta_milli": quantize(fixture["sigma_point_parameters"]["beta"], 1000.0, "beta"),
            "kappa_milli": quantize(fixture["sigma_point_parameters"]["kappa"], 1000.0, "kappa"),
            "lambda_milli": quantize(weights["lambda"], 1000.0, "lambda"),
        },
        "scenarios": scenarios,
        "passed": all(scenario["passed"] for scenario in scenarios),
        "claim_boundary": (
            "analytic scalar quadratic measurement-map contract only; not a spacecraft "
            "dynamics model, operational estimator, global identifiability proof, or navigation safety result"
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixture",
        default="research/spacecraft/nonlinear-observability-known-answer-v0.1.json",
    )
    parser.add_argument("--output")
    args = parser.parse_args()
    fixture = json.loads(Path(args.fixture).read_text(encoding="utf-8"))
    report = evaluate(fixture)
    output = json.dumps(report, indent=2) + "\n"
    if args.output:
        Path(args.output).write_text(output, encoding="utf-8")
    else:
        print(output, end="")
    return 0 if report["passed"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
