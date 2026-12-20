// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{env, fs, process};

const N: usize = 4;
const MAX_SVD_SWEEPS: usize = 1024;
const SVD_RELATIVE_TOLERANCE: f64 = 1.0e-14;

type Vector2 = [f64; 2];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    schema_version: u32,
    benchmark_id: String,
    state_dimension: usize,
    state_coordinates: String,
    reference_length: f64,
    reference_time: f64,
    measurement_noise_standard_deviation: Noise,
    measurement_model: String,
    rank_relative_tolerance_multiplier: f64,
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Noise {
    range: f64,
    range_rate: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    scenario_id: String,
    initial_relative_position: Vector2,
    initial_relative_velocity: Vector2,
    observer_positions: Vec<Vector2>,
    observation_times: Vec<f64>,
    measurement_types: Vec<String>,
    expected_rank_by_prefix: Vec<usize>,
    expected_time_to_full_rank: Option<f64>,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    state_dimension: usize,
    state_coordinates: String,
    reference_length: f64,
    reference_time: f64,
    measurement_model: String,
    spectrum_method: String,
    scenarios: Vec<ScenarioReceipt>,
    passed: bool,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct ScenarioReceipt {
    scenario_id: String,
    observer_count: usize,
    measurement_types: Vec<String>,
    observation_times: Vec<f64>,
    arc_sweep: Vec<ArcReceipt>,
    time_to_full_rank: Option<f64>,
    passed: bool,
}

#[derive(Debug, Serialize, PartialEq)]
struct ArcReceipt {
    arc_duration: f64,
    observation_count: usize,
    measurement_row_count: usize,
    numerical_rank: usize,
    singular_values: [f64; N],
    sigma_min: f64,
    sigma_max: f64,
    condition_number: Option<f64>,
}

fn finite(value: f64, label: &str) -> Result<(), String> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{label} must be finite"))
    }
}

fn validate_fixture(fixture: &Fixture) -> Result<(), String> {
    if fixture.schema_version != 1 || fixture.state_dimension != N {
        return Err("unsupported measurement-network fixture schema".into());
    }
    if fixture.benchmark_id.trim().is_empty() || fixture.scenarios.is_empty() {
        return Err("benchmark id and at least one scenario are required".into());
    }
    finite(fixture.reference_length, "reference length")?;
    finite(fixture.reference_time, "reference time")?;
    finite(fixture.rank_relative_tolerance_multiplier, "rank tolerance multiplier")?;
    finite(fixture.measurement_noise_standard_deviation.range, "range noise")?;
    finite(fixture.measurement_noise_standard_deviation.range_rate, "range-rate noise")?;
    if fixture.reference_length <= 0.0
        || fixture.reference_time <= 0.0
        || fixture.rank_relative_tolerance_multiplier <= 0.0
        || fixture.measurement_noise_standard_deviation.range <= 0.0
        || fixture.measurement_noise_standard_deviation.range_rate <= 0.0
    {
        return Err("reference scales, rank tolerance, and noise levels must be positive".into());
    }
    for scenario in &fixture.scenarios {
        if scenario.scenario_id.trim().is_empty()
            || scenario.observer_positions.is_empty()
            || scenario.observation_times.is_empty()
            || scenario.measurement_types.is_empty()
            || scenario.expected_rank_by_prefix.len() != scenario.observation_times.len()
        {
            return Err(format!("{}: incomplete scenario configuration", scenario.scenario_id));
        }
        for value in scenario.initial_relative_position.iter()
            .chain(scenario.initial_relative_velocity.iter())
            .chain(scenario.observer_positions.iter().flatten())
            .chain(scenario.observation_times.iter())
        {
            finite(*value, "scenario state/geometry/time")?;
        }
        if scenario.observation_times[0] < 0.0 {
            return Err(format!("{}: observation times must be nonnegative", scenario.scenario_id));
        }
        for pair in scenario.observation_times.windows(2) {
            if pair[1] <= pair[0] {
                return Err(format!("{}: observation times must be strictly increasing", scenario.scenario_id));
            }
        }
        let mut seen_range = false;
        let mut seen_rate = false;
        for measurement_type in &scenario.measurement_types {
            match measurement_type.as_str() {
                "range" => {
                    if seen_range {
                        return Err(format!("{}: duplicate range measurement type", scenario.scenario_id));
                    }
                    seen_range = true;
                }
                "range_rate" => {
                    if seen_rate {
                        return Err(format!("{}: duplicate range_rate measurement type", scenario.scenario_id));
                    }
                    seen_rate = true;
                }
                other => return Err(format!("{}: unsupported measurement type {other}", scenario.scenario_id)),
            }
        }
        if scenario.expected_rank_by_prefix.iter().any(|rank| *rank > N) {
            return Err(format!("{}: expected rank exceeds state dimension", scenario.scenario_id));
        }
        if let Some(time) = scenario.expected_time_to_full_rank {
            finite(time, "expected time to full rank")?;
        }
    }
    Ok(())
}

fn range_jacobian(position: Vector2, observer: Vector2) -> Result<[f64; N], String> {
    let relative = [position[0] - observer[0], position[1] - observer[1]];
    let range = relative[0].hypot(relative[1]);
    if !range.is_finite() || range <= f64::MIN_POSITIVE {
        return Err("range measurement is undefined at zero separation".into());
    }
    Ok([relative[0] / range, relative[1] / range, 0.0, 0.0])
}

fn range_rate_jacobian(
    position: Vector2,
    velocity: Vector2,
    observer: Vector2,
) -> Result<[f64; N], String> {
    let relative = [position[0] - observer[0], position[1] - observer[1]];
    let range = relative[0].hypot(relative[1]);
    if !range.is_finite() || range <= f64::MIN_POSITIVE {
        return Err("range-rate measurement is undefined at zero separation".into());
    }
    let line_of_sight = [relative[0] / range, relative[1] / range];
    let radial_speed =
        line_of_sight[0] * velocity[0] + line_of_sight[1] * velocity[1];
    let position_gradient = [
        (velocity[0] - line_of_sight[0] * radial_speed) / range,
        (velocity[1] - line_of_sight[1] * radial_speed) / range,
    ];
    Ok([
        position_gradient[0],
        position_gradient[1],
        line_of_sight[0],
        line_of_sight[1],
    ])
}

fn propagated_initial_row(
    instantaneous: [f64; N],
    time: f64,
    reference_length: f64,
    reference_time: f64,
    sigma: f64,
) -> [f64; N] {
    let position_scale = reference_length;
    let velocity_scale = reference_length / reference_time;
    [
        instantaneous[0] * position_scale / sigma,
        instantaneous[1] * position_scale / sigma,
        (time * instantaneous[0] + instantaneous[2]) * velocity_scale / sigma,
        (time * instantaneous[1] + instantaneous[3]) * velocity_scale / sigma,
    ]
}

fn build_sensitivity(
    fixture: &Fixture,
    scenario: &Scenario,
    observation_prefix: usize,
) -> Result<Vec<[f64; N]>, String> {
    let mut rows = Vec::new();
    for time in scenario.observation_times.iter().take(observation_prefix) {
        let position = [
            scenario.initial_relative_position[0] + scenario.initial_relative_velocity[0] * *time,
            scenario.initial_relative_position[1] + scenario.initial_relative_velocity[1] * *time,
        ];
        let velocity = scenario.initial_relative_velocity;
        for observer in &scenario.observer_positions {
            for measurement_type in &scenario.measurement_types {
                let (jacobian, sigma) = match measurement_type.as_str() {
                    "range" => (
                        range_jacobian(position, *observer)?,
                        fixture.measurement_noise_standard_deviation.range,
                    ),
                    "range_rate" => (
                        range_rate_jacobian(position, velocity, *observer)?,
                        fixture.measurement_noise_standard_deviation.range_rate,
                    ),
                    other => return Err(format!("unsupported measurement type {other}")),
                };
                let row = propagated_initial_row(
                    jacobian,
                    *time,
                    fixture.reference_length,
                    fixture.reference_time,
                    sigma,
                );
                if row.iter().any(|value| !value.is_finite()) {
                    return Err("non-finite whitened sensitivity row".into());
                }
                rows.push(row);
            }
        }
    }
    if rows.is_empty() {
        return Err("sensitivity matrix has no measurements".into());
    }
    Ok(rows)
}

fn one_sided_jacobi_singular_values(rows: &[[f64; N]]) -> Result<[f64; N], String> {
    let mut work = rows.to_vec();
    let indices = [0_usize, 1, 2, 3];
    let mut converged = false;
    for _ in 0..MAX_SVD_SWEEPS {
        let mut rotated = false;
        for (p_offset, p_index) in indices.iter().enumerate() {
            let p = *p_index;
            for q_index in indices.iter().skip(p_offset + 1) {
                let q = *q_index;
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
                if gamma.abs() <= SVD_RELATIVE_TOLERANCE * (alpha * beta).sqrt() {
                    continue;
                }
                let tau = (beta - alpha) / (2.0 * gamma);
                let tangent = if tau >= 0.0 {
                    1.0 / (tau + tau.hypot(1.0))
                } else {
                    -1.0 / (-tau + tau.hypot(1.0))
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
        return Err("measurement SVD failed to converge".into());
    }
    let mut singular = [0.0_f64; N];
    for (column, value) in singular.iter_mut().enumerate() {
        *value = work.iter().map(|row| row[column] * row[column]).sum::<f64>().sqrt();
        finite(*value, "measurement singular value")?;
    }
    singular.sort_by(f64::total_cmp);
    Ok(singular)
}

fn arc_receipt(
    fixture: &Fixture,
    scenario: &Scenario,
    prefix: usize,
) -> Result<ArcReceipt, String> {
    let rows = build_sensitivity(fixture, scenario, prefix)?;
    let singular_values = one_sided_jacobi_singular_values(&rows)?;
    let sigma_max = singular_values[N - 1];
    let sigma_min = singular_values[0];
    let threshold = fixture.rank_relative_tolerance_multiplier
        * rows.len().max(N) as f64
        * f64::EPSILON
        * sigma_max;
    let numerical_rank = singular_values.iter().filter(|value| **value > threshold).count();
    let condition_number = if numerical_rank == N && sigma_min > 0.0 {
        Some(sigma_max / sigma_min)
    } else {
        None
    };
    Ok(ArcReceipt {
        arc_duration: scenario.observation_times[prefix - 1],
        observation_count: prefix,
        measurement_row_count: rows.len(),
        numerical_rank,
        singular_values,
        sigma_min,
        sigma_max,
        condition_number,
    })
}

fn evaluate_scenario(fixture: &Fixture, scenario: &Scenario) -> Result<ScenarioReceipt, String> {
    let mut arc_sweep = Vec::with_capacity(scenario.observation_times.len());
    let mut time_to_full_rank = None;
    let mut passed = true;
    for prefix in 1..=scenario.observation_times.len() {
        let receipt = arc_receipt(fixture, scenario, prefix)?;
        if receipt.numerical_rank == N && time_to_full_rank.is_none() {
            time_to_full_rank = Some(receipt.arc_duration);
        }
        passed &= receipt.numerical_rank == scenario.expected_rank_by_prefix[prefix - 1];
        arc_sweep.push(receipt);
    }
    match (time_to_full_rank, scenario.expected_time_to_full_rank) {
        (Some(actual), Some(expected)) => {
            passed &= (actual - expected).abs() <= 1.0e-12;
        }
        (None, None) => {}
        _ => passed = false,
    }
    Ok(ScenarioReceipt {
        scenario_id: scenario.scenario_id.clone(),
        observer_count: scenario.observer_positions.len(),
        measurement_types: scenario.measurement_types.clone(),
        observation_times: scenario.observation_times.clone(),
        arc_sweep,
        time_to_full_rank,
        passed,
    })
}

fn evaluate(fixture: &Fixture) -> Result<Report, String> {
    validate_fixture(fixture)?;
    let mut scenarios = Vec::with_capacity(fixture.scenarios.len());
    let mut passed = true;
    for scenario in &fixture.scenarios {
        let receipt = evaluate_scenario(fixture, scenario)?;
        passed &= receipt.passed;
        scenarios.push(receipt);
    }
    Ok(Report {
        schema_version: 1,
        benchmark_id: fixture.benchmark_id.clone(),
        state_dimension: N,
        state_coordinates: fixture.state_coordinates.clone(),
        reference_length: fixture.reference_length,
        reference_time: fixture.reference_time,
        measurement_model: fixture.measurement_model.clone(),
        spectrum_method: "direct one-sided Jacobi SVD of noise-whitened dynamic measurement sensitivity; no Gramian eigendecomposition".into(),
        scenarios,
        passed,
        claim_boundary: "planar known-observer constant-velocity measurement-type contract only; not CR3BP dynamics, an operational navigation filter, global identifiability, or flight safety".into(),
    })
}

fn main() {
    let fixture_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "research/spacecraft/measurement-network-observability-known-answer-v0.1.json".into());
    let result = fs::read_to_string(&fixture_path)
        .map_err(|error| format!("cannot read fixture {fixture_path}: {error}"))
        .and_then(|content| {
            serde_json::from_str::<Fixture>(&content)
                .map_err(|error| format!("cannot parse fixture: {error}"))
        })
        .and_then(|fixture| evaluate(&fixture))
        .and_then(|report| {
            let serialized = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("cannot serialize report: {error}"))?;
            println!("{serialized}");
            if report.passed {
                Ok(())
            } else {
                Err("one or more dynamic measurement observability controls failed".into())
            }
        });
    if let Err(error) = result {
        eprintln!("space-measurement-network-observability: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!(
            "../../../research/spacecraft/measurement-network-observability-known-answer-v0.1.json"
        ))
        .expect("fixture must parse")
    }

    #[test]
    fn measurement_type_and_arc_known_answers_pass() {
        let input = fixture();
        let report = evaluate(&input).unwrap();
        assert!(report.passed);
        assert_eq!(report.scenarios.len(), 5);
        assert_eq!(report.scenarios[0].arc_sweep[0].numerical_rank, 2);
        assert_eq!(report.scenarios[1].arc_sweep[0].numerical_rank, 4);
        assert_eq!(report.scenarios[2].time_to_full_rank, Some(1.0));
        assert_eq!(report.scenarios[3].time_to_full_rank, None);
        assert_eq!(report.scenarios[4].time_to_full_rank, None);
    }

    #[test]
    fn range_only_has_no_instantaneous_velocity_columns() {
        let input = fixture();
        let scenario = &input.scenarios[0];
        let rows = build_sensitivity(&input, scenario, 1).unwrap();
        assert!(rows.iter().all(|row| row[2].abs() < 1.0e-12 && row[3].abs() < 1.0e-12));
    }

    #[test]
    fn radial_rate_is_directly_sensitive_to_velocity() {
        let input = fixture();
        let scenario = &input.scenarios[1];
        let rows = build_sensitivity(&input, scenario, 1).unwrap();
        assert!(rows.iter().any(|row| row[2].abs() > 1.0 && row[3].abs() > 1.0));
    }

    #[test]
    fn range_rate_jacobian_matches_finite_differences_through_the_stm() {
        let input = fixture();
        let scenario = &input.scenarios[1];
        let observer = scenario.observer_positions[0];
        let time = 1.7;
        let position = [
            scenario.initial_relative_position[0] + scenario.initial_relative_velocity[0] * time,
            scenario.initial_relative_position[1] + scenario.initial_relative_velocity[1] * time,
        ];
        let velocity = scenario.initial_relative_velocity;
        let instantaneous = range_rate_jacobian(position, velocity, observer).unwrap();
        let initial_row = [
            instantaneous[0],
            instantaneous[1],
            time * instantaneous[0] + instantaneous[2],
            time * instantaneous[1] + instantaneous[3],
        ];
        let measurement = |initial: [f64; N]| {
            let current_position = [
                initial[0] + initial[2] * time,
                initial[1] + initial[3] * time,
            ];
            let rho = [
                current_position[0] - observer[0],
                current_position[1] - observer[1],
            ];
            let distance = rho[0].hypot(rho[1]);
            (rho[0] * initial[2] + rho[1] * initial[3]) / distance
        };
        let initial_state = [
            scenario.initial_relative_position[0],
            scenario.initial_relative_position[1],
            scenario.initial_relative_velocity[0],
            scenario.initial_relative_velocity[1],
        ];
        let epsilon = 1.0e-6;
        for (column, _) in initial_state.iter().enumerate() {
            let mut plus = initial_state;
            let mut minus = initial_state;
            plus[column] += epsilon;
            minus[column] -= epsilon;
            let numerical = (measurement(plus) - measurement(minus)) / (2.0 * epsilon);
            assert!(
                (numerical - initial_row[column]).abs() < 2.0e-7,
                "column={column}: numerical={numerical:e}, analytic={:e}",
                initial_row[column]
            );
        }
    }

    #[test]
    fn time_to_observability_is_not_snapshot_dop() {
        let input = fixture();
        let report = evaluate(&input).unwrap();
        let range_snapshot = &report.scenarios[0].arc_sweep[0];
        let mixed_snapshot = &report.scenarios[1].arc_sweep[0];
        assert_eq!(range_snapshot.numerical_rank, 2);
        assert_eq!(mixed_snapshot.numerical_rank, 4);
        assert!(mixed_snapshot.condition_number.is_some());
        assert!(range_snapshot.condition_number.is_none());
    }

    #[test]
    fn direct_svd_detects_exact_collinear_nullspace() {
        let input = fixture();
        let scenario = input
            .scenarios
            .iter()
            .find(|row| row.scenario_id == "collinear-two-observer-range-only-degenerate")
            .unwrap();
        let receipt = arc_receipt(&input, scenario, scenario.observation_times.len()).unwrap();
        assert_eq!(receipt.numerical_rank, 2);
        assert!(receipt.condition_number.is_none());
    }
}
