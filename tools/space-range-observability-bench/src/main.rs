// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{env, fs, process};

const DIM: usize = 6;
const MAX_SVD_SWEEPS: usize = 1024;
const SVD_RELATIVE_TOLERANCE: f64 = 1.0e-14;
const SCALE_GAUGE_MAX_RESIDUAL: f64 = 1.0e-8;

type Matrix6 = [[f64; DIM]; DIM];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    schema_version: u32,
    benchmark_id: String,
    state_scale: StateScale,
    measurement_model: String,
    dynamics_model: String,
    rank_relative_tolerance: f64,
    spectrum_quantization_per_unit: f64,
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateScale {
    reference_length_m: f64,
    reference_time_s: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    scenario_id: String,
    initial_relative_position_m: [f64; 3],
    relative_velocity_mps: [f64; 3],
    observation_times_s: Vec<f64>,
    observer_positions_m: Vec<[f64; 3]>,
    angular_sigma_rad: f64,
    expected_rank: usize,
    expected_nullity: usize,
    expect_scale_gauge: bool,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    measurement_model: String,
    dynamics_model: String,
    state_coordinates: String,
    spectrum_method: String,
    rank_relative_tolerance_ppb: u64,
    spectrum_quantization_per_unit: u64,
    scenarios: Vec<ScenarioReceipt>,
    passed: bool,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct ScenarioReceipt {
    scenario_id: String,
    observation_count: usize,
    observer_count: usize,
    observed_rank: usize,
    observed_nullity: usize,
    expected_rank: usize,
    expected_nullity: usize,
    singular_values_milli: Vec<i64>,
    fim_upper_triangle_milli: Vec<i64>,
    scale_gauge_residual_ppb: u64,
    expect_scale_gauge: bool,
    passed: bool,
}

fn finite(value: f64, label: &str) -> Result<(), String> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{label} must be finite"))
    }
}

fn vec_norm3(value: [f64; 3]) -> f64 {
    value.iter().map(|item| item * item).sum::<f64>().sqrt()
}

fn quantize(value: f64, scale: f64, label: &str) -> Result<i64, String> {
    finite(value, label)?;
    let scaled = (value * scale).round();
    if !scaled.is_finite() || scaled < i64::MIN as f64 || scaled > i64::MAX as f64 {
        return Err(format!("{label} exceeds the receipt integer range"));
    }
    Ok(scaled as i64)
}

fn validate_fixture(fixture: &Fixture) -> Result<(), String> {
    if fixture.schema_version != 1 {
        return Err("unsupported fixture schema_version".into());
    }
    if fixture.benchmark_id.trim().is_empty() {
        return Err("benchmark_id must not be empty".into());
    }
    finite(fixture.state_scale.reference_length_m, "reference_length_m")?;
    finite(fixture.state_scale.reference_time_s, "reference_time_s")?;
    finite(fixture.rank_relative_tolerance, "rank_relative_tolerance")?;
    finite(
        fixture.spectrum_quantization_per_unit,
        "spectrum_quantization_per_unit",
    )?;
    if fixture.state_scale.reference_length_m <= 0.0
        || fixture.state_scale.reference_time_s <= 0.0
        || fixture.rank_relative_tolerance <= 0.0
        || fixture.spectrum_quantization_per_unit <= 0.0
    {
        return Err("state scales and numeric tolerances must be positive".into());
    }
    if fixture.scenarios.is_empty() {
        return Err("fixture must contain at least one scenario".into());
    }

    for scenario in &fixture.scenarios {
        if scenario.scenario_id.trim().is_empty()
            || scenario.observation_times_s.is_empty()
            || scenario.observer_positions_m.is_empty()
        {
            return Err(format!(
                "{}: scenario identity, epochs and observers are required",
                scenario.scenario_id
            ));
        }
        if scenario.expected_rank > DIM || scenario.expected_nullity > DIM {
            return Err(format!(
                "{}: expected rank/nullity exceeds state dimension",
                scenario.scenario_id
            ));
        }
        if scenario.expected_rank + scenario.expected_nullity != DIM {
            return Err(format!(
                "{}: expected rank and nullity must sum to {DIM}",
                scenario.scenario_id
            ));
        }
        finite(scenario.angular_sigma_rad, "angular_sigma_rad")?;
        if scenario.angular_sigma_rad <= 0.0 {
            return Err(format!(
                "{}: angular_sigma_rad must be positive",
                scenario.scenario_id
            ));
        }
        for value in scenario.initial_relative_position_m {
            finite(value, "initial_relative_position_m")?;
        }
        for value in scenario.relative_velocity_mps {
            finite(value, "relative_velocity_mps")?;
        }
        for time in &scenario.observation_times_s {
            finite(*time, "observation_times_s")?;
        }
        for observer in &scenario.observer_positions_m {
            for value in observer {
                finite(*value, "observer_positions_m")?;
            }
        }
    }
    Ok(())
}

fn build_sensitivity(
    fixture: &Fixture,
    scenario: &Scenario,
) -> Result<Vec<[f64; DIM]>, String> {
    let mut rows = Vec::with_capacity(
        scenario.observation_times_s.len() * scenario.observer_positions_m.len() * 3,
    );
    let length_scale = fixture.state_scale.reference_length_m;
    let time_scale = fixture.state_scale.reference_time_s;
    let inverse_sigma = 1.0 / scenario.angular_sigma_rad;

    for time in &scenario.observation_times_s {
        let normalized_time = *time / time_scale;
        let mut target_position = [0.0_f64; 3];
        for (axis, target_value) in target_position.iter_mut().enumerate() {
            *target_value = scenario.initial_relative_position_m[axis]
                + scenario.relative_velocity_mps[axis] * time;
        }

        for observer in &scenario.observer_positions_m {
            let mut relative = [0.0_f64; 3];
            for (axis, relative_value) in relative.iter_mut().enumerate() {
                *relative_value = target_position[axis] - observer[axis];
            }
            let range = vec_norm3(relative);
            if !range.is_finite() || range <= f64::MIN_POSITIVE {
                return Err(format!(
                    "{}: zero or invalid observer-target range",
                    scenario.scenario_id
                ));
            }
            let unit = relative.map(|value| value / range);
            let mut projector = [[0.0_f64; 3]; 3];
            for row in 0..3 {
                for column in 0..3 {
                    projector[row][column] =
                        if row == column { 1.0 } else { 0.0 } - unit[row] * unit[column];
                }
            }

            // Whiten the tangent-plane bearing Jacobian by sigma directly.
            // Keep A, not only A^T A, so weak directions are not lost by
            // squaring the condition number before spectral analysis.
            let coefficient = length_scale / range * inverse_sigma;
            for measurement_axis in 0..3 {
                let mut row = [0.0_f64; DIM];
                for axis in 0..3 {
                    row[axis] = coefficient * projector[measurement_axis][axis];
                    row[axis + 3] =
                        coefficient * normalized_time * projector[measurement_axis][axis];
                }
                if row.iter().any(|value| !value.is_finite()) {
                    return Err(format!(
                        "{}: non-finite whitened sensitivity row",
                        scenario.scenario_id
                    ));
                }
                rows.push(row);
            }
        }
    }

    if rows.is_empty() {
        return Err(format!("{}: sensitivity matrix is empty", scenario.scenario_id));
    }
    Ok(rows)
}

fn build_fim(sensitivity: &[[f64; DIM]]) -> Result<Matrix6, String> {
    let mut fim = [[0.0_f64; DIM]; DIM];
    for sensitivity_row in sensitivity {
        for (row, fim_row) in fim.iter_mut().enumerate() {
            for (column, fim_value) in fim_row.iter_mut().enumerate() {
                *fim_value += sensitivity_row[row] * sensitivity_row[column];
            }
        }
    }
    for fim_row in &fim {
        for value in fim_row {
            finite(*value, "FIM entry")?;
        }
    }
    Ok(fim)
}

// One-sided Jacobi SVD. Orthogonalizing columns of the whitened sensitivity
// matrix preserves small singular values without forming A^T A.
fn one_sided_jacobi_singular_values(
    sensitivity: &[[f64; DIM]],
) -> Result<[f64; DIM], String> {
    let mut work = sensitivity.to_vec();
    let mut converged = false;

    for _ in 0..MAX_SVD_SWEEPS {
        let mut rotated = false;
        for p in 0..DIM {
            for q in (p + 1)..DIM {
                let mut alpha = 0.0_f64;
                let mut beta = 0.0_f64;
                let mut gamma = 0.0_f64;
                for row in &work {
                    alpha += row[p] * row[p];
                    beta += row[q] * row[q];
                    gamma += row[p] * row[q];
                }
                finite(alpha, "SVD column norm")?;
                finite(beta, "SVD column norm")?;
                finite(gamma, "SVD cross product")?;
                if alpha <= f64::MIN_POSITIVE || beta <= f64::MIN_POSITIVE {
                    continue;
                }
                let scale = (alpha * beta).sqrt();
                if gamma.abs() <= SVD_RELATIVE_TOLERANCE * scale {
                    continue;
                }

                let tau = (beta - alpha) / (2.0 * gamma);
                let tangent = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                };
                let cosine = 1.0 / (1.0 + tangent * tangent).sqrt();
                let sine = tangent * cosine;
                for row in &mut work {
                    let left = row[p];
                    let right = row[q];
                    row[p] = cosine * left - sine * right;
                    row[q] = sine * left + cosine * right;
                }
                rotated = true;
            }
        }
        if !rotated {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err("one-sided Jacobi SVD did not converge within the sweep budget".into());
    }

    let mut singular_values = [0.0_f64; DIM];
    for (column, singular_value) in singular_values.iter_mut().enumerate() {
        let norm_squared = work.iter().map(|row| row[column] * row[column]).sum::<f64>();
        *singular_value = norm_squared.sqrt();
        finite(*singular_value, "singular value")?;
    }
    singular_values.sort_by(f64::total_cmp);
    Ok(singular_values)
}

fn scale_gauge_residual(
    fixture: &Fixture,
    scenario: &Scenario,
    sensitivity: &[[f64; DIM]],
    maximum_singular_value: f64,
) -> Result<f64, String> {
    if scenario.observer_positions_m.len() != 1
        || vec_norm3(scenario.observer_positions_m[0]) > 1.0e-12
        || maximum_singular_value <= 0.0
    {
        return Ok(0.0);
    }
    let length_scale = fixture.state_scale.reference_length_m;
    let time_scale = fixture.state_scale.reference_time_s;
    let mut gauge = [0.0_f64; DIM];
    for axis in 0..3 {
        gauge[axis] = scenario.initial_relative_position_m[axis] / length_scale;
        gauge[axis + 3] = scenario.relative_velocity_mps[axis] * time_scale / length_scale;
    }
    let gauge_norm = gauge.iter().map(|value| value * value).sum::<f64>().sqrt();
    let residual_squared = sensitivity
        .iter()
        .map(|row| row.iter().zip(gauge.iter()).map(|(a, b)| a * b).sum::<f64>().powi(2))
        .sum::<f64>();
    let residual = residual_squared.sqrt();
    Ok(residual / (maximum_singular_value * gauge_norm.max(f64::MIN_POSITIVE)))
}

fn evaluate(fixture: &Fixture) -> Result<Report, String> {
    validate_fixture(fixture)?;
    let mut receipts = Vec::with_capacity(fixture.scenarios.len());
    let mut all_passed = true;

    for scenario in &fixture.scenarios {
        let sensitivity = build_sensitivity(fixture, scenario)?;
        let singular_values = one_sided_jacobi_singular_values(&sensitivity)?;
        let fim = build_fim(&sensitivity)?;
        let maximum = singular_values[DIM - 1];
        let rank_threshold = maximum * fixture.rank_relative_tolerance.sqrt();
        let observed_rank = singular_values
            .iter()
            .filter(|value| **value > rank_threshold)
            .count();
        let observed_nullity = DIM - observed_rank;
        let gauge_residual =
            scale_gauge_residual(fixture, scenario, &sensitivity, maximum)?;
        let gauge_passed = !scenario.expect_scale_gauge
            || gauge_residual <= SCALE_GAUGE_MAX_RESIDUAL;
        let rank_passed =
            observed_rank == scenario.expected_rank && observed_nullity == scenario.expected_nullity;
        let passed = rank_passed && gauge_passed;
        all_passed &= passed;

        let quantization = fixture.spectrum_quantization_per_unit;
        let mut singular_values_milli = Vec::with_capacity(DIM);
        for value in singular_values {
            singular_values_milli.push(quantize(value, quantization, "singular value")?);
        }
        let mut fim_upper_triangle_milli = Vec::with_capacity(DIM * (DIM + 1) / 2);
        for (row, fim_row) in fim.iter().enumerate() {
            for value in fim_row.iter().skip(row) {
                fim_upper_triangle_milli.push(quantize(*value, quantization, "FIM entry")?);
            }
        }

        receipts.push(ScenarioReceipt {
            scenario_id: scenario.scenario_id.clone(),
            observation_count: scenario.observation_times_s.len(),
            observer_count: scenario.observer_positions_m.len(),
            observed_rank,
            observed_nullity,
            expected_rank: scenario.expected_rank,
            expected_nullity: scenario.expected_nullity,
            singular_values_milli,
            fim_upper_triangle_milli,
            scale_gauge_residual_ppb: quantize(gauge_residual, 1.0e9, "scale gauge residual")?
                .max(0) as u64,
            expect_scale_gauge: scenario.expect_scale_gauge,
            passed,
        });
    }

    Ok(Report {
        schema_version: 1,
        benchmark_id: fixture.benchmark_id.clone(),
        measurement_model: fixture.measurement_model.clone(),
        dynamics_model: fixture.dynamics_model.clone(),
        state_coordinates: "z=[r0/L, v0*T/L], dimensionless".into(),
        spectrum_method: "direct one-sided Jacobi SVD of whitened sensitivity A; FIM A^T A retained only as a receipt".into(),
        rank_relative_tolerance_ppb: quantize(
            fixture.rank_relative_tolerance,
            1.0e9,
            "rank tolerance",
        )?
        .max(0) as u64,
        spectrum_quantization_per_unit: quantize(
            fixture.spectrum_quantization_per_unit,
            1.0,
            "spectrum quantization",
        )?
        .max(0) as u64,
        scenarios: receipts,
        passed: all_passed,
        claim_boundary: "synthetic local constant-velocity bearing sensitivity check only; not orbital dynamics, global identifiability, calibrated uncertainty, physical sensor validation, or maneuver safety".into(),
    })
}

fn parse_args() -> Result<(String, Option<String>), String> {
    let mut args = env::args().skip(1);
    let mut fixture = "research/spacecraft/range-observability-known-answer-v0.1.json".to_string();
    let mut output = None;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--fixture" => {
                fixture = args.next().ok_or("--fixture requires a path")?;
            }
            "--output" => {
                output = Some(args.next().ok_or("--output requires a path")?);
            }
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
        return Err("one or more known-answer scenarios failed".into());
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("space-range-observability-bench: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!(
            "../../../research/spacecraft/range-observability-known-answer-v0.1.json"
        ))
        .expect("fixture must parse")
    }

    fn quantized_fim(fixture: &Fixture, scenario: &Scenario) -> Vec<i64> {
        let sensitivity = build_sensitivity(fixture, scenario).expect("sensitivity must build");
        let matrix = build_fim(&sensitivity).expect("FIM must build");
        let mut result = Vec::new();
        for (row, matrix_row) in matrix.iter().enumerate() {
            for value in matrix_row.iter().skip(row) {
                result.push(
                    quantize(*value, fixture.spectrum_quantization_per_unit, "FIM")
                        .expect("FIM entries must quantize"),
                );
            }
        }
        result
    }

    #[test]
    fn direct_svd_preserves_weak_singular_values_without_gramian_squaring() {
        let singular = [1.0e-12, 1.0e-8, 1.0e-6, 1.0e-4, 1.0e-2, 1.0];
        let mut matrix = Vec::new();
        for row in 0..DIM {
            let mut values = [0.0; DIM];
            values[row] = singular[row];
            matrix.push(values);
        }
        let observed = one_sided_jacobi_singular_values(&matrix).unwrap();
        for (actual, expected) in observed.iter().zip(singular.iter()) {
            let relative_error = (actual - expected).abs() / expected;
            assert!(relative_error < 1.0e-10, "actual={actual:e}, expected={expected:e}");
        }
    }

    #[test]
    fn known_answer_rank_and_nullity_match() {
        let input = fixture();
        let report = evaluate(&input).expect("fixture evaluates");
        assert!(report.passed);
        assert_eq!(report.scenarios.len(), 3);
        for row in report.scenarios {
            assert_eq!(row.observed_rank, row.expected_rank, "{}", row.scenario_id);
            assert_eq!(
                row.observed_nullity, row.expected_nullity,
                "{}",
                row.scenario_id
            );
            assert_eq!(row.singular_values_milli.len(), DIM);
            assert_eq!(row.fim_upper_triangle_milli.len(), DIM * (DIM + 1) / 2);
        }
    }

    #[test]
    fn single_observer_scale_gauge_is_a_weak_mode() {
        let input = fixture();
        let row = evaluate(&input).unwrap().scenarios.remove(0);
        assert!(row.expect_scale_gauge);
        assert!(row.scale_gauge_residual_ppb <= 10);
        assert_eq!(row.observed_nullity, 1);
    }

    #[test]
    fn observer_and_epoch_order_do_not_change_information() {
        let input = fixture();
        let original = &input.scenarios[2];
        let expected = quantized_fim(&input, original);
        let mut permuted = original.clone();
        permuted.observation_times_s.reverse();
        permuted.observer_positions_m.reverse();
        assert_eq!(expected, quantized_fim(&input, &permuted));
    }

    #[test]
    fn consistent_physical_unit_rescaling_preserves_dimensionless_fim() {
        let mut input = fixture();
        let original = input.scenarios[2].clone();
        let expected = quantized_fim(&input, &original);
        let scale = 1000.0;
        input.state_scale.reference_length_m *= scale;
        for scenario in &mut input.scenarios {
            for value in &mut scenario.initial_relative_position_m {
                *value *= scale;
            }
            for value in &mut scenario.relative_velocity_mps {
                *value *= scale;
            }
            for observer in &mut scenario.observer_positions_m {
                for value in observer {
                    *value *= scale;
                }
            }
        }
        assert_eq!(expected, quantized_fim(&input, &input.scenarios[2]));
    }

    #[test]
    fn rejects_non_positive_noise_and_inconsistent_rank_fixture() {
        let mut input = fixture();
        input.scenarios[0].angular_sigma_rad = 0.0;
        assert!(validate_fixture(&input).is_err());

        let mut input = fixture();
        input.scenarios[0].expected_rank = 6;
        assert!(validate_fixture(&input).is_err());
    }
}
