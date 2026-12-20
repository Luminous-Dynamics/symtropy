// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{env, fs, process};

const N: f64 = 1.0;
const NUMERIC_TOLERANCE: f64 = 1.0e-11;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    schema_version: u32,
    benchmark_id: String,
    measurement_model: String,
    sigma_point_parameters: SigmaPointParameters,
    quantization: Quantization,
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct SigmaPointParameters {
    alpha: f64,
    beta: f64,
    kappa: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Quantization {
    response_per_unit: f64,
    sensitivity_per_unit: f64,
    epsilon_per_unit: f64,
    ratio_per_unit: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    scenario_id: String,
    mean: f64,
    variance: f64,
    linear_coefficient: f64,
    quadratic_coefficient: f64,
    measurement_sigma: f64,
    gamma: f64,
    alias_probe_x: f64,
    expected: Expected,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    first_order_disposition: String,
    curvature_disposition: String,
    epsilon_star_disposition: String,
    quadratic_alias_pair: bool,
    first_order_response_micro: i64,
    sigma_point_sensitivity_nano: i64,
    second_order_response_micro: i64,
    epsilon_star_micro: Option<i64>,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    measurement_model: String,
    sigma_point_parameters: SigmaPointParametersReceipt,
    scenarios: Vec<ScenarioReceipt>,
    passed: bool,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct SigmaPointParametersReceipt {
    alpha_milli: i64,
    beta_milli: i64,
    kappa_milli: i64,
    lambda_milli: i64,
}

#[derive(Debug, Serialize, PartialEq)]
struct ScenarioReceipt {
    scenario_id: String,
    first_order_disposition: String,
    curvature_disposition: String,
    epsilon_star_disposition: String,
    branch_disposition: String,
    first_order_response_micro: i64,
    sigma_point_sensitivity_nano: i64,
    second_order_response_micro: i64,
    epsilon_star_micro: Option<i64>,
    covariance_extent_micro: i64,
    curvature_exposure_disposition: String,
    curvature_exposure_ratio_nano: Option<i64>,
    quadratic_alias_partner_micro: Option<i64>,
    alias_measurement_separation_sigma_nano: Option<i64>,
    quadratic_alias_pair: bool,
    sp_eog_matches_exact_first_derivative: bool,
    passed: bool,
}

#[derive(Debug, Clone, Copy)]
struct SigmaPointWeights {
    lambda: f64,
    mean_center: f64,
    covariance_center: f64,
    side: f64,
    spread: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum EpsilonStar {
    Finite(f64),
    Zero,
    Unbounded,
    Undefined,
}

fn finite(value: f64, label: &str) -> Result<(), String> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{label} must be finite"))
    }
}

fn quantize(value: f64, scale: f64, label: &str) -> Result<i64, String> {
    finite(value, label)?;
    let scaled = (value * scale).round();
    if !scaled.is_finite() || scaled < i64::MIN as f64 || scaled > i64::MAX as f64 {
        return Err(format!("{label} exceeds the receipt integer range"));
    }
    Ok(scaled as i64)
}

fn measurement(scenario: &Scenario, x: f64) -> f64 {
    scenario.linear_coefficient * x + scenario.quadratic_coefficient * x * x
}

fn validate_fixture(fixture: &Fixture) -> Result<(), String> {
    if fixture.schema_version != 1 {
        return Err("unsupported fixture schema_version".into());
    }
    if fixture.benchmark_id.trim().is_empty() || fixture.scenarios.is_empty() {
        return Err("benchmark_id and at least one scenario are required".into());
    }
    finite(fixture.sigma_point_parameters.alpha, "sigma-point alpha")?;
    finite(fixture.sigma_point_parameters.beta, "sigma-point beta")?;
    finite(fixture.sigma_point_parameters.kappa, "sigma-point kappa")?;
    if fixture.sigma_point_parameters.alpha <= 0.0 {
        return Err("sigma-point alpha must be positive".into());
    }
    for value in [
        fixture.quantization.response_per_unit,
        fixture.quantization.sensitivity_per_unit,
        fixture.quantization.epsilon_per_unit,
        fixture.quantization.ratio_per_unit,
    ] {
        finite(value, "quantization scale")?;
        if value <= 0.0 {
            return Err("quantization scales must be positive".into());
        }
    }
    let weights = sigma_point_weights(&fixture.sigma_point_parameters)?;
    if weights.lambda + N <= 0.0 {
        return Err("sigma-point n + lambda must be positive".into());
    }

    for scenario in &fixture.scenarios {
        if scenario.scenario_id.trim().is_empty() {
            return Err("scenario_id must not be empty".into());
        }
        for (value, label) in [
            (scenario.mean, "mean"),
            (scenario.variance, "variance"),
            (scenario.linear_coefficient, "linear coefficient"),
            (scenario.quadratic_coefficient, "quadratic coefficient"),
            (scenario.measurement_sigma, "measurement sigma"),
            (scenario.gamma, "gamma"),
            (scenario.alias_probe_x, "alias probe"),
        ] {
            finite(value, label)?;
        }
        if scenario.variance <= 0.0 || scenario.measurement_sigma <= 0.0 || scenario.gamma <= 0.0 {
            return Err(format!(
                "{}: variance, measurement sigma and gamma must be positive",
                scenario.scenario_id
            ));
        }
    }
    Ok(())
}

fn sigma_point_weights(parameters: &SigmaPointParameters) -> Result<SigmaPointWeights, String> {
    let lambda = parameters.alpha.powi(2) * (N + parameters.kappa) - N;
    let denominator = N + lambda;
    if !denominator.is_finite() || denominator <= 0.0 {
        return Err("invalid sigma-point scaling: n + lambda must be positive".into());
    }
    let mean_center = lambda / denominator;
    let covariance_center = mean_center + 1.0 - parameters.alpha.powi(2) + parameters.beta;
    let side = 1.0 / (2.0 * denominator);
    Ok(SigmaPointWeights {
        lambda,
        mean_center,
        covariance_center,
        side,
        spread: denominator,
    })
}

fn sigma_point_regression_sensitivity(
    scenario: &Scenario,
    weights: SigmaPointWeights,
) -> Result<f64, String> {
    let spread = (weights.spread * scenario.variance).sqrt();
    let center_x = scenario.mean;
    let plus_x = center_x + spread;
    let minus_x = center_x - spread;
    let center_y = measurement(scenario, center_x);
    let plus_y = measurement(scenario, plus_x);
    let minus_y = measurement(scenario, minus_x);
    let predicted_mean =
        weights.mean_center * center_y + weights.side * plus_y + weights.side * minus_y;

    let cross_covariance = weights.covariance_center * 0.0 * (center_y - predicted_mean)
        + weights.side * spread * (plus_y - predicted_mean)
        + weights.side * -spread * (minus_y - predicted_mean);
    let effective_sensitivity = cross_covariance / scenario.variance;
    finite(effective_sensitivity, "SP-EOG effective sensitivity")?;
    Ok(effective_sensitivity)
}

fn epsilon_star(first_order: f64, second_order: f64) -> EpsilonStar {
    if second_order <= NUMERIC_TOLERANCE {
        if first_order <= NUMERIC_TOLERANCE {
            EpsilonStar::Undefined
        } else {
            EpsilonStar::Unbounded
        }
    } else if first_order <= NUMERIC_TOLERANCE {
        EpsilonStar::Zero
    } else {
        EpsilonStar::Finite(2.0 * first_order / second_order)
    }
}

fn disposition(value: EpsilonStar) -> &'static str {
    match value {
        EpsilonStar::Finite(_) => "FINITE",
        EpsilonStar::Zero => "ZERO",
        EpsilonStar::Unbounded => "UNBOUNDED",
        EpsilonStar::Undefined => "UNDEFINED",
    }
}

fn curvature_exposure(
    gamma: f64,
    standard_deviation: f64,
    epsilon: EpsilonStar,
) -> (String, Option<f64>) {
    match epsilon {
        EpsilonStar::Finite(value) if value > NUMERIC_TOLERANCE => {
            ("FINITE".into(), Some(gamma * standard_deviation / value))
        }
        EpsilonStar::Finite(_) | EpsilonStar::Zero => ("UNBOUNDED".into(), None),
        EpsilonStar::Unbounded => ("ZERO".into(), Some(0.0)),
        EpsilonStar::Undefined => ("UNDEFINED".into(), None),
    }
}

fn evaluate_scenario(
    fixture: &Fixture,
    scenario: &Scenario,
    weights: SigmaPointWeights,
) -> Result<ScenarioReceipt, String> {
    let exact_sensitivity =
        scenario.linear_coefficient + 2.0 * scenario.quadratic_coefficient * scenario.mean;
    let second_derivative = 2.0 * scenario.quadratic_coefficient;
    let first_order = exact_sensitivity.abs() / scenario.measurement_sigma;
    let second_order = second_derivative.abs() / scenario.measurement_sigma;
    let sp_sensitivity = sigma_point_regression_sensitivity(scenario, weights)?;
    let sp_matches = (sp_sensitivity - exact_sensitivity).abs()
        <= NUMERIC_TOLERANCE * exact_sensitivity.abs().max(1.0);
    let epsilon = epsilon_star(first_order, second_order);
    let (exposure_disposition, exposure_ratio) =
        curvature_exposure(scenario.gamma, scenario.variance.sqrt(), epsilon);

    let (alias_partner, alias_separation_sigma, alias_pair) =
        if scenario.quadratic_coefficient.abs() > NUMERIC_TOLERANCE {
            let partner = -scenario.linear_coefficient / scenario.quadratic_coefficient
                - scenario.alias_probe_x;
            let probe_measurement = measurement(scenario, scenario.alias_probe_x);
            let partner_measurement = measurement(scenario, partner);
            let separation =
                (probe_measurement - partner_measurement).abs() / scenario.measurement_sigma;
            let distinct = (partner - scenario.alias_probe_x).abs() > NUMERIC_TOLERANCE;
            (
                Some(partner),
                Some(separation),
                distinct && separation <= 1.0e-9,
            )
        } else {
            (None, None, false)
        };

    let first_order_disposition = if first_order > NUMERIC_TOLERANCE {
        "LINEARLY_INFORMATIVE"
    } else {
        "FIRST_ORDER_NULL"
    };
    let curvature_disposition = if second_order > NUMERIC_TOLERANCE {
        "SECOND_ORDER_INFORMATIVE"
    } else {
        "NO_SECOND_ORDER_RESPONSE"
    };
    let branch_disposition = if alias_pair {
        "RETAIN_BOTH"
    } else {
        "NO_DISTINCT_QUADRATIC_ALIAS"
    };

    let expected = &scenario.expected;
    let first_order_micro = quantize(
        first_order,
        fixture.quantization.response_per_unit,
        "first-order response",
    )?;
    let sp_sensitivity_nano = quantize(
        sp_sensitivity,
        fixture.quantization.sensitivity_per_unit,
        "sigma-point sensitivity",
    )?;
    let second_order_micro = quantize(
        second_order,
        fixture.quantization.response_per_unit,
        "second-order response",
    )?;
    let epsilon_micro = match epsilon {
        EpsilonStar::Finite(value) => Some(quantize(
            value,
            fixture.quantization.epsilon_per_unit,
            "epsilon star",
        )?),
        EpsilonStar::Zero => Some(0),
        EpsilonStar::Unbounded | EpsilonStar::Undefined => None,
    };
    let exposure_ratio_nano = exposure_ratio
        .map(|value| {
            quantize(
                value,
                fixture.quantization.ratio_per_unit,
                "curvature exposure",
            )
        })
        .transpose()?;
    let alias_partner_micro = alias_partner
        .map(|value| {
            quantize(
                value,
                fixture.quantization.epsilon_per_unit,
                "alias partner",
            )
        })
        .transpose()?;
    let alias_separation_nano = alias_separation_sigma
        .map(|value| {
            quantize(
                value,
                fixture.quantization.ratio_per_unit,
                "alias separation",
            )
        })
        .transpose()?;
    let passed = first_order_disposition == expected.first_order_disposition
        && curvature_disposition == expected.curvature_disposition
        && disposition(epsilon) == expected.epsilon_star_disposition
        && alias_pair == expected.quadratic_alias_pair
        && first_order_micro == expected.first_order_response_micro
        && sp_sensitivity_nano == expected.sigma_point_sensitivity_nano
        && second_order_micro == expected.second_order_response_micro
        && epsilon_micro == expected.epsilon_star_micro
        && sp_matches;

    Ok(ScenarioReceipt {
        scenario_id: scenario.scenario_id.clone(),
        first_order_disposition: first_order_disposition.into(),
        curvature_disposition: curvature_disposition.into(),
        epsilon_star_disposition: disposition(epsilon).into(),
        branch_disposition: branch_disposition.into(),
        first_order_response_micro: first_order_micro,
        sigma_point_sensitivity_nano: sp_sensitivity_nano,
        second_order_response_micro: second_order_micro,
        epsilon_star_micro: epsilon_micro,
        covariance_extent_micro: quantize(
            scenario.variance.sqrt(),
            fixture.quantization.epsilon_per_unit,
            "covariance extent",
        )?,
        curvature_exposure_disposition: exposure_disposition,
        curvature_exposure_ratio_nano: exposure_ratio_nano,
        quadratic_alias_partner_micro: alias_partner_micro,
        alias_measurement_separation_sigma_nano: alias_separation_nano,
        quadratic_alias_pair: alias_pair,
        sp_eog_matches_exact_first_derivative: sp_matches,
        passed,
    })
}

fn evaluate(fixture: &Fixture) -> Result<Report, String> {
    validate_fixture(fixture)?;
    let weights = sigma_point_weights(&fixture.sigma_point_parameters)?;
    let mut scenarios = Vec::with_capacity(fixture.scenarios.len());
    let mut passed = true;
    for scenario in &fixture.scenarios {
        let receipt = evaluate_scenario(fixture, scenario, weights)?;
        passed &= receipt.passed;
        scenarios.push(receipt);
    }
    Ok(Report {
        schema_version: 1,
        benchmark_id: fixture.benchmark_id.clone(),
        measurement_model: fixture.measurement_model.clone(),
        sigma_point_parameters: SigmaPointParametersReceipt {
            alpha_milli: quantize(fixture.sigma_point_parameters.alpha, 1000.0, "alpha")?,
            beta_milli: quantize(fixture.sigma_point_parameters.beta, 1000.0, "beta")?,
            kappa_milli: quantize(fixture.sigma_point_parameters.kappa, 1000.0, "kappa")?,
            lambda_milli: quantize(weights.lambda, 1000.0, "lambda")?,
        },
        scenarios,
        passed,
        claim_boundary: "analytic scalar quadratic measurement-map contract only; not a spacecraft dynamics model, operational estimator, global identifiability proof, or navigation safety result".into(),
    })
}

fn parse_args() -> Result<(String, Option<String>), String> {
    let mut args = env::args().skip(1);
    let mut fixture =
        "research/spacecraft/nonlinear-observability-known-answer-v0.1.json".to_string();
    let mut output = None;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--fixture" => fixture = args.next().ok_or("--fixture requires a path")?,
            "--output" => output = Some(args.next().ok_or("--output requires a path")?),
            _ => return Err(format!("unknown argument {flag}")),
        }
    }
    Ok((fixture, output))
}

fn run() -> Result<(), String> {
    let (fixture_path, output_path) = parse_args()?;
    let contents = fs::read_to_string(&fixture_path)
        .map_err(|error| format!("cannot read fixture {fixture_path}: {error}"))?;
    let fixture: Fixture = serde_json::from_str(&contents)
        .map_err(|error| format!("invalid fixture {fixture_path}: {error}"))?;
    let report = evaluate(&fixture)?;
    let serialized = serde_json::to_string_pretty(&report)
        .map_err(|error| format!("cannot serialize report: {error}"))?;
    if let Some(path) = output_path {
        fs::write(&path, format!("{serialized}\n"))
            .map_err(|error| format!("cannot write report {path}: {error}"))?;
    } else {
        println!("{serialized}");
    }
    if !report.passed {
        return Err("one or more nonlinear observability known-answer controls failed".into());
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("space-nonlinear-observability-bench: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!(
            "../../../research/spacecraft/nonlinear-observability-known-answer-v0.1.json"
        ))
        .expect("fixture must parse")
    }

    #[test]
    fn known_answer_scenarios_match() {
        let input = fixture();
        let report = evaluate(&input).expect("known-answer fixture evaluates");
        assert!(report.passed);
        assert_eq!(report.scenarios.len(), 4);
        assert!(report.scenarios.iter().all(|scenario| scenario.passed));
    }

    #[test]
    fn symmetric_even_measurement_has_zero_sp_eog_but_nonzero_hog() {
        let input = fixture();
        let weights = sigma_point_weights(&input.sigma_point_parameters).unwrap();
        let row = evaluate_scenario(&input, &input.scenarios[0], weights).unwrap();
        assert_eq!(row.first_order_response_micro, 0);
        assert_eq!(row.sigma_point_sensitivity_nano, 0);
        assert_eq!(row.second_order_response_micro, 200_000_000);
        assert_eq!(row.epsilon_star_disposition, "ZERO");
        assert!(row.quadratic_alias_pair);
        assert_eq!(row.branch_disposition, "RETAIN_BOTH");
        assert_eq!(row.alias_measurement_separation_sigma_nano, Some(0));
    }

    #[test]
    fn sigma_point_regression_matches_exact_derivative_for_quadratics() {
        let input = fixture();
        let weights = sigma_point_weights(&input.sigma_point_parameters).unwrap();
        for scenario in &input.scenarios {
            let sensitivity = sigma_point_regression_sensitivity(scenario, weights).unwrap();
            let exact =
                scenario.linear_coefficient + 2.0 * scenario.quadratic_coefficient * scenario.mean;
            assert!((sensitivity - exact).abs() < 1.0e-10);
        }
    }

    #[test]
    fn zero_curvature_has_unbounded_epsilon_star_not_zero() {
        let input = fixture();
        let weights = sigma_point_weights(&input.sigma_point_parameters).unwrap();
        let row = evaluate_scenario(&input, &input.scenarios[2], weights).unwrap();
        assert_eq!(row.epsilon_star_disposition, "UNBOUNDED");
        assert_eq!(row.epsilon_star_micro, None);
        assert_eq!(row.curvature_exposure_disposition, "ZERO");
    }

    #[test]
    fn rejects_non_positive_variance_and_bad_sigma_point_scaling() {
        let mut input = fixture();
        input.scenarios[0].variance = 0.0;
        assert!(validate_fixture(&input).is_err());

        let mut input = fixture();
        input.sigma_point_parameters.alpha = 0.0;
        assert!(validate_fixture(&input).is_err());
    }
}
