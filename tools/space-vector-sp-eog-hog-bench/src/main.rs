// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{env, fs, process};

const N: usize = 6;
const M: usize = 6;
const SIGMA_POINTS: usize = 2 * N + 1;
const MAX_SVD_SWEEPS: usize = 1024;
const SVD_RELATIVE_TOLERANCE: f64 = 1.0e-14;
const NUMERIC_TOLERANCE: f64 = 1.0e-11;

type Vector = [f64; N];
type Measurement = [f64; M];
type Matrix = [[f64; N]; N];
type MeasurementMatrix = [[f64; N]; M];
type MeasurementTensor = [[[f64; N]; N]; M];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    schema_version: u32,
    benchmark_id: String,
    state_dimension: usize,
    measurement_dimension: usize,
    measurement_model: String,
    sigma_point_parameters: SigmaParameters,
    measurement_noise_covariance_rule: String,
    rank_relative_tolerance: f64,
    sphere_probe_directions: Vec<Vector>,
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct SigmaParameters {
    alpha: f64,
    beta: f64,
    kappa: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    scenario_id: String,
    mean: Vector,
    covariance: Matrix,
    measurement_covariance: [[f64; M]; M],
    linear_map: MeasurementMatrix,
    quadratic_tensors: MeasurementTensor,
    expected_rank: usize,
    alias_pair: bool,
    alias_probe_amplitude: f64,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    measurement_model: String,
    state_dimension: usize,
    measurement_dimension: usize,
    sigma_point_parameters: SigmaParametersReceipt,
    scenarios: Vec<ScenarioReceipt>,
    passed: bool,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct SigmaParametersReceipt {
    lambda_micro: i64,
    mean_weights_micro: Vec<i64>,
    covariance_weights_micro: Vec<i64>,
}

#[derive(Debug, Serialize, PartialEq)]
struct ScenarioReceipt {
    scenario_id: String,
    numerical_rank: usize,
    expected_rank: usize,
    covariance_condition_number: f64,
    measurement_covariance_condition_number: f64,
    covariance_cholesky_residual: f64,
    measurement_cholesky_residual: f64,
    sigma_point_covariance_residual: f64,
    effective_jacobian_relative_error: f64,
    covariance: Matrix,
    covariance_cholesky: Matrix,
    measurement_covariance: [[f64; M]; M],
    measurement_cholesky: [[f64; M]; M],
    sigma_points: Vec<Vector>,
    sigma_point_mean_weights: Vec<f64>,
    sigma_point_covariance_weights: Vec<f64>,
    measurement_cross_covariance: [[f64; M]; N],
    exact_jacobian: MeasurementMatrix,
    sp_eog_effective_jacobian: MeasurementMatrix,
    whitened_sensitivity: MeasurementMatrix,
    singular_values: Vector,
    right_singular_vectors: Matrix,
    hog_directions: Vec<DirectionReceipt>,
    alias_measurement_separation_sigma: Option<f64>,
    branch_disposition: String,
    passed: bool,
}

#[derive(Debug, Serialize, PartialEq)]
struct DirectionReceipt {
    direction_id: String,
    direction: Vector,
    first_order_response: f64,
    second_order_response: f64,
    epsilon_star: Option<f64>,
    epsilon_star_disposition: String,
    covariance_extent: f64,
    curvature_exposure: Option<f64>,
    curvature_exposure_disposition: String,
}

#[derive(Debug, Clone, Copy)]
struct SigmaWeights {
    lambda: f64,
    mean: [f64; SIGMA_POINTS],
    covariance: [f64; SIGMA_POINTS],
    spread: f64,
}

#[derive(Debug, Clone, Copy)]
enum EpsilonDisposition {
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

fn dot(left: &Vector, right: &Vector) -> f64 {
    left.iter().zip(right.iter()).map(|(a, b)| a * b).sum()
}

fn norm(value: &Vector) -> f64 {
    dot(value, value).sqrt()
}

fn measurement_norm(value: &Measurement) -> f64 {
    value.iter().map(|item| item * item).sum::<f64>().sqrt()
}

fn validate_symmetric<const D: usize>(matrix: &[[f64; D]; D], label: &str) -> Result<(), String> {
    for (row_index, row) in matrix.iter().enumerate() {
        for (column_index, value) in row.iter().enumerate() {
            finite(*value, label)?;
            if (*value - matrix[column_index][row_index]).abs() > 1.0e-12 {
                return Err(format!("{label} must be symmetric"));
            }
        }
    }
    Ok(())
}

fn cholesky<const D: usize>(matrix: &[[f64; D]; D], label: &str) -> Result<[[f64; D]; D], String> {
    validate_symmetric(matrix, label)?;
    let mut lower = [[0.0_f64; D]; D];
    for row in 0..D {
        for column in 0..=row {
            let mut value = matrix[row][column];
            for inner in 0..column {
                value -= lower[row][inner] * lower[column][inner];
            }
            if row == column {
                if !value.is_finite() || value <= 0.0 {
                    return Err(format!("{label} must be positive definite"));
                }
                lower[row][column] = value.sqrt();
            } else {
                lower[row][column] = value / lower[column][column];
            }
        }
    }
    Ok(lower)
}

fn cholesky_residual<const D: usize>(
    matrix: &[[f64; D]; D],
    lower: &[[f64; D]; D],
) -> f64 {
    let mut residual_squared = 0.0;
    let mut matrix_squared = 0.0;
    for row in 0..D {
        for column in 0..D {
            let reconstructed = (0..D)
                .map(|inner| lower[row][inner] * lower[column][inner])
                .sum::<f64>();
            residual_squared += (reconstructed - matrix[row][column]).powi(2);
            matrix_squared += matrix[row][column].powi(2);
        }
    }
    residual_squared.sqrt() / matrix_squared.sqrt().max(f64::MIN_POSITIVE)
}

fn solve_lower<const D: usize>(
    lower: &[[f64; D]; D],
    right: &[f64; D],
) -> Result<[f64; D], String> {
    let mut result = [0.0_f64; D];
    for row in 0..D {
        let mut value = right[row];
        for column in 0..row {
            value -= lower[row][column] * result[column];
        }
        result[row] = value / lower[row][row];
        finite(result[row], "forward triangular solve")?;
    }
    Ok(result)
}

fn solve_lower_transpose<const D: usize>(
    lower: &[[f64; D]; D],
    right: &[f64; D],
) -> Result<[f64; D], String> {
    let mut result = [0.0_f64; D];
    for row in (0..D).rev() {
        let mut value = right[row];
        for column in (row + 1)..D {
            value -= lower[column][row] * result[column];
        }
        result[row] = value / lower[row][row];
        finite(result[row], "backward triangular solve")?;
    }
    Ok(result)
}

fn solve_spd<const D: usize, const C: usize>(
    lower: &[[f64; D]; D],
    right: &[[f64; C]; D],
) -> Result<[[f64; C]; D], String> {
    let mut result = [[0.0_f64; C]; D];
    for column in 0..C {
        let rhs = std::array::from_fn(|row| right[row][column]);
        let forward = solve_lower(lower, &rhs)?;
        let backward = solve_lower_transpose(lower, &forward)?;
        for row in 0..D {
            result[row][column] = backward[row];
        }
    }
    Ok(result)
}

fn sigma_weights(parameters: &SigmaParameters) -> Result<SigmaWeights, String> {
    for (value, label) in [
        (parameters.alpha, "sigma alpha"),
        (parameters.beta, "sigma beta"),
        (parameters.kappa, "sigma kappa"),
    ] {
        finite(value, label)?;
    }
    if parameters.alpha <= 0.0 {
        return Err("sigma alpha must be positive".into());
    }
    let lambda = parameters.alpha.powi(2) * (N as f64 + parameters.kappa) - N as f64;
    let denominator = N as f64 + lambda;
    if !denominator.is_finite() || denominator <= 0.0 {
        return Err("sigma n+lambda must be positive".into());
    }
    let mut mean = [0.0_f64; SIGMA_POINTS];
    let mut covariance = [0.0_f64; SIGMA_POINTS];
    mean[0] = lambda / denominator;
    covariance[0] = mean[0] + 1.0 - parameters.alpha.powi(2) + parameters.beta;
    for index in 1..SIGMA_POINTS {
        mean[index] = 1.0 / (2.0 * denominator);
        covariance[index] = mean[index];
    }
    Ok(SigmaWeights {
        lambda,
        mean,
        covariance,
        spread: denominator.sqrt(),
    })
}

fn validate_fixture(fixture: &Fixture) -> Result<(), String> {
    if fixture.schema_version != 1 || fixture.state_dimension != N || fixture.measurement_dimension != M {
        return Err("unsupported vector SP-EOG/HOG schema dimensions".into());
    }
    if fixture.benchmark_id.trim().is_empty() || fixture.scenarios.is_empty() {
        return Err("benchmark id and scenarios are required".into());
    }
    if fixture.measurement_noise_covariance_rule
        != "full symmetric positive-definite R; Cholesky whitening"
    {
        return Err("measurement noise must use full SPD covariance and Cholesky whitening".into());
    }
    if fixture.measurement_noise_covariance_rule
        != "full symmetric positive-definite R; Cholesky whitening"
    {
        return Err("measurement noise must use full SPD covariance and Cholesky whitening".into());
    }
    if fixture.rank_relative_tolerance <= 0.0 || !fixture.rank_relative_tolerance.is_finite() {
        return Err("rank-relative tolerance must be finite and positive".into());
    }
    let _ = sigma_weights(&fixture.sigma_point_parameters)?;
    if fixture.sphere_probe_directions.is_empty() {
        return Err("at least one deterministic sphere probe is required".into());
    }
    for direction in &fixture.sphere_probe_directions {
        let length = norm(direction);
        if !length.is_finite() || length <= f64::MIN_POSITIVE {
            return Err("sphere probe directions must be nonzero and finite".into());
        }
    }
    for scenario in &fixture.scenarios {
        finite(scenario.alias_probe_amplitude, "alias probe amplitude")?;
        if scenario.alias_probe_amplitude <= 0.0 || scenario.expected_rank > N {
            return Err(format!("{}: invalid alias amplitude or expected rank", scenario.scenario_id));
        }
        for value in scenario.mean {
            finite(value, "belief mean")?;
        }
        for row in &scenario.linear_map {
            for value in row {
                finite(*value, "linear map")?;
            }
        }
        for tensor in &scenario.quadratic_tensors {
            validate_symmetric(tensor, "quadratic measurement tensor")?;
        }
        validate_symmetric(&scenario.covariance, "state covariance")?;
        validate_symmetric(&scenario.measurement_covariance, "measurement covariance")?;
        let _ = cholesky(&scenario.covariance, "state covariance")?;
        let _ = cholesky(&scenario.measurement_covariance, "measurement covariance")?;
    }
    Ok(())
}

fn measurement(scenario: &Scenario, state: &Vector) -> Measurement {
    std::array::from_fn(|output| {
        let linear = (0..N)
            .map(|axis| scenario.linear_map[output][axis] * state[axis])
            .sum::<f64>();
        let quadratic = (0..N)
            .flat_map(|row| (0..N).map(move |column| (row, column)))
            .map(|(row, column)| {
                state[row] * scenario.quadratic_tensors[output][row][column] * state[column]
            })
            .sum::<f64>();
        linear + 0.5 * quadratic
    })
}

fn exact_jacobian(scenario: &Scenario) -> MeasurementMatrix {
    std::array::from_fn(|output| {
        std::array::from_fn(|column| {
            scenario.linear_map[output][column]
                + (0..N)
                    .map(|axis| {
                        scenario.quadratic_tensors[output][column][axis] * scenario.mean[axis]
                    })
                    .sum::<f64>()
        })
    })
}

fn sigma_points(
    mean: &Vector,
    lower: &Matrix,
    weights: &SigmaWeights,
) -> Vec<Vector> {
    let mut points = Vec::with_capacity(SIGMA_POINTS);
    points.push(*mean);
    for column in 0..N {
        let mut plus = *mean;
        let mut minus = *mean;
        for row in 0..N {
            let displacement = weights.spread * lower[row][column];
            plus[row] += displacement;
            minus[row] -= displacement;
        }
        points.push(plus);
        points.push(minus);
    }
    points
}

fn covariance_from_sigma_points(
    mean: &Vector,
    points: &[Vector],
    weights: &SigmaWeights,
) -> Matrix {
    let mut covariance = [[0.0_f64; N]; N];
    for (point_index, point) in points.iter().enumerate() {
        let delta: Vector = std::array::from_fn(|axis| point[axis] - mean[axis]);
        for row in 0..N {
            for column in 0..N {
                covariance[row][column] +=
                    weights.covariance[point_index] * delta[row] * delta[column];
            }
        }
    }
    covariance
}

fn sigma_point_regression(
    scenario: &Scenario,
    points: &[Vector],
    weights: &SigmaWeights,
    covariance_lower: &Matrix,
) -> Result<([[f64; M]; N], [[f64; M]; N]), String> {
    let measurements = points
        .iter()
        .map(|point| measurement(scenario, point))
        .collect::<Vec<_>>();
    if measurements.iter().flatten().any(|value| !value.is_finite()) {
        return Err("non-finite sigma point measurement".into());
    }
    let predicted_mean: Measurement = std::array::from_fn(|output| {
        measurements
            .iter()
            .zip(weights.mean.iter())
            .map(|(measurement, weight)| measurement[output] * weight)
            .sum()
    });
    let mut cross_covariance = [[0.0_f64; M]; N];
    for (point_index, (point, predicted)) in points.iter().zip(measurements.iter()).enumerate() {
        for state_axis in 0..N {
            let dx = point[state_axis] - scenario.mean[state_axis];
            for output in 0..M {
                let dz = predicted[output] - predicted_mean[output];
                cross_covariance[state_axis][output] +=
                    weights.covariance[point_index] * dx * dz;
            }
        }
    }
    let solved = solve_spd(covariance_lower, &cross_covariance)?;
    let effective_jacobian: MeasurementMatrix = std::array::from_fn(|output| {
        std::array::from_fn(|state_axis| solved[state_axis][output])
    });
    Ok((effective_jacobian, cross_covariance))
}

fn whiten_jacobian(
    jacobian: &MeasurementMatrix,
    measurement_lower: &[[f64; M]; M],
) -> Result<MeasurementMatrix, String> {
    let mut whitened = [[0.0_f64; N]; M];
    for column in 0..N {
        let rhs: Measurement = std::array::from_fn(|row| jacobian[row][column]);
        let solved = solve_lower(measurement_lower, &rhs)?;
        for row in 0..M {
            whitened[row][column] = solved[row];
        }
    }
    Ok(whitened)
}

fn jacobi_svd(matrix: &MeasurementMatrix) -> Result<(Vector, Matrix), String> {
    let mut work = *matrix;
    let mut right = [[0.0_f64; N]; N];
    for index in 0..N {
        right[index][index] = 1.0;
    }
    let indices = [0_usize, 1, 2, 3, 4, 5];
    let mut converged = false;
    for _ in 0..MAX_SVD_SWEEPS {
        let mut rotated = false;
        for (p_offset, p_index) in indices.iter().enumerate() {
            let p = *p_index;
            for q_index in indices.iter().skip(p_offset + 1) {
                let q = *q_index;
                let mut alpha = 0.0;
                let mut beta = 0.0;
                let mut gamma = 0.0;
                for row in &work {
                    alpha += row[p] * row[p];
                    beta += row[q] * row[q];
                    gamma += row[p] * row[q];
                }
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
                    let right_value = row[q];
                    row[p] = cosine * left - sine * right_value;
                    row[q] = sine * left + cosine * right_value;
                }
                for row in &mut right {
                    let left = row[p];
                    let right_value = row[q];
                    row[p] = cosine * left - sine * right_value;
                    row[q] = sine * left + cosine * right_value;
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
        return Err("one-sided Jacobi SVD did not converge".into());
    }
    let mut unsorted = Vec::with_capacity(N);
    for column in 0..N {
        let value = work.iter().map(|row| row[column] * row[column]).sum::<f64>().sqrt();
        finite(value, "singular value")?;
        unsorted.push((value, column));
    }
    unsorted.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut singular_values = [0.0_f64; N];
    let mut right_vectors = [[0.0_f64; N]; N];
    for (sorted_index, (value, source_column)) in unsorted.iter().enumerate() {
        singular_values[sorted_index] = *value;
        for row in 0..N {
            right_vectors[row][sorted_index] = right[row][*source_column];
        }
    }
    Ok((singular_values, right_vectors))
}

fn normalized(direction: &Vector) -> Result<Vector, String> {
    let length = norm(direction);
    if !length.is_finite() || length <= f64::MIN_POSITIVE {
        return Err("direction must be finite and nonzero".into());
    }
    Ok(std::array::from_fn(|index| direction[index] / length))
}

fn directional_curvature(
    scenario: &Scenario,
    direction: &Vector,
    whitened_jacobian: &MeasurementMatrix,
    measurement_lower: &[[f64; M]; M],
) -> Result<(f64, f64), String> {
    let mut first_order_vector = [0.0_f64; M];
    for output in 0..M {
        first_order_vector[output] = (0..N)
            .map(|axis| whitened_jacobian[output][axis] * direction[axis])
            .sum();
    }
    let first_order = measurement_norm(&first_order_vector);

    let curvature: Measurement = std::array::from_fn(|output| {
        (0..N)
            .flat_map(|row| (0..N).map(move |column| (row, column)))
            .map(|(row, column)| {
                direction[row]
                    * scenario.quadratic_tensors[output][row][column]
                    * direction[column]
            })
            .sum()
    });
    let whitened_curvature = solve_lower(measurement_lower, &curvature)?;
    let second_order = measurement_norm(&whitened_curvature);
    Ok((first_order, second_order))
}

fn epsilon_disposition(first_order: f64, second_order: f64) -> EpsilonDisposition {
    if second_order <= NUMERIC_TOLERANCE {
        if first_order <= NUMERIC_TOLERANCE {
            EpsilonDisposition::Undefined
        } else {
            EpsilonDisposition::Unbounded
        }
    } else if first_order <= NUMERIC_TOLERANCE {
        EpsilonDisposition::Zero
    } else {
        EpsilonDisposition::Finite(2.0 * first_order / second_order)
    }
}

fn epsilon_name(disposition: EpsilonDisposition) -> &'static str {
    match disposition {
        EpsilonDisposition::Finite(_) => "FINITE",
        EpsilonDisposition::Zero => "ZERO",
        EpsilonDisposition::Unbounded => "UNBOUNDED",
        EpsilonDisposition::Undefined => "UNDEFINED",
    }
}

fn curvature_exposure(
    gamma: f64,
    covariance_extent: f64,
    epsilon: EpsilonDisposition,
) -> (Option<f64>, &'static str) {
    match epsilon {
        EpsilonDisposition::Finite(value) if value > NUMERIC_TOLERANCE => {
            (Some(gamma * covariance_extent / value), "FINITE")
        }
        EpsilonDisposition::Finite(_) | EpsilonDisposition::Zero => (None, "UNBOUNDED"),
        EpsilonDisposition::Unbounded => (Some(0.0), "ZERO"),
        EpsilonDisposition::Undefined => (None, "UNDEFINED"),
    }
}

fn covariance_condition_number(lower: &Matrix) -> Result<f64, String> {
    let mut rows = [[0.0_f64; N]; M];
    for row in 0..N {
        for column in 0..N {
            rows[row][column] = lower[row][column];
        }
    }
    let (singular, _) = jacobi_svd(&rows)?;
    if singular[0] <= f64::MIN_POSITIVE {
        return Ok(f64::INFINITY);
    }
    Ok((singular[N - 1] / singular[0]).powi(2))
}

fn alias_check(
    scenario: &Scenario,
    measurement_lower: &[[f64; M]; M],
) -> Result<(Option<f64>, String), String> {
    if !scenario.alias_pair {
        return Ok((None, "NO_ALIAS_CONTROL".into()));
    }
    let mut plus = [0.0_f64; N];
    let mut minus = [0.0_f64; N];
    plus[5] = scenario.alias_probe_amplitude;
    minus[5] = -scenario.alias_probe_amplitude;
    let plus_measurement = measurement(scenario, &plus);
    let minus_measurement = measurement(scenario, &minus);
    let difference: Measurement = std::array::from_fn(|index| {
        plus_measurement[index] - minus_measurement[index]
    });
    let whitened = solve_lower(measurement_lower, &difference)?;
    let separation = measurement_norm(&whitened);
    if separation <= 1.0e-10 {
        Ok((Some(separation), "RETAIN_BOTH".into()))
    } else {
        Ok((Some(separation), "NOT_PROVEN_ALIAS".into()))
    }
}

fn evaluate_scenario(
    scenario: &Scenario,
    weights: &SigmaWeights,
) -> Result<ScenarioReceipt, String> {
    let covariance_lower = cholesky(&scenario.covariance, "state covariance")?;
    let measurement_lower = cholesky(&scenario.measurement_covariance, "measurement covariance")?;
    let points = sigma_points(&scenario.mean, &covariance_lower, weights);
    let reconstructed_covariance = covariance_from_sigma_points(&scenario.mean, &points, weights);
    let covariance_error = {
        let mut residual = 0.0;
        let mut magnitude = 0.0;
        for row in 0..N {
            for column in 0..N {
                residual += (reconstructed_covariance[row][column] - scenario.covariance[row][column]).powi(2);
                magnitude += scenario.covariance[row][column].powi(2);
            }
        }
        residual.sqrt() / magnitude.sqrt().max(f64::MIN_POSITIVE)
    };
    let (effective_jacobian, cross_covariance) =
        sigma_point_regression(scenario, &points, weights, &covariance_lower)?;
    let exact = exact_jacobian(scenario);
    let mut residual = 0.0;
    let mut exact_norm = 0.0;
    for output in 0..M {
        for axis in 0..N {
            residual += (effective_jacobian[output][axis] - exact[output][axis]).powi(2);
            exact_norm += exact[output][axis].powi(2);
        }
    }
    let effective_error = residual.sqrt() / exact_norm.sqrt().max(f64::MIN_POSITIVE);
    let whitened = whiten_jacobian(&exact, &measurement_lower)?;
    let (singular_values, right_vectors) = jacobi_svd(&whitened)?;
    let threshold = fixture.rank_relative_tolerance
        * M.max(N) as f64
        * f64::EPSILON
        * singular_values[N - 1];
    let rank = singular_values.iter().filter(|value| **value > threshold).count();

    let mut directions = Vec::with_capacity(N + fixture.sphere_probe_directions.len());
    for column in 0..N {
        let direction = std::array::from_fn(|row| right_vectors[row][column]);
        directions.push((format!("right-singular-vector-{column}"), direction));
    }
    for (index, probe) in fixture.sphere_probe_directions.iter().enumerate() {
        directions.push((format!("sphere-probe-{index}"), normalized(probe)?));
    }

    let mut hog_directions = Vec::with_capacity(directions.len());
    for (direction_id, direction) in directions {
        let (first_order, second_order) =
            directional_curvature(scenario, &direction, &whitened, &measurement_lower)?;
        let epsilon = epsilon_disposition(first_order, second_order);
        let (epsilon_star, curvature_disposition) = match epsilon {
            EpsilonDisposition::Finite(value) => (Some(value), "FINITE"),
            EpsilonDisposition::Zero => (Some(0.0), "ZERO"),
            EpsilonDisposition::Unbounded => (None, "UNBOUNDED"),
            EpsilonDisposition::Undefined => (None, "UNDEFINED"),
        };
        let covariance_extent = dot(&direction, &std::array::from_fn(|row| {
            (0..N)
                .map(|column| scenario.covariance[row][column] * direction[column])
                .sum()
        }))
        .max(0.0)
        .sqrt();
        let (exposure, exposure_disposition) =
            curvature_exposure(3.0, covariance_extent, epsilon);
        hog_directions.push(DirectionReceipt {
            direction_id,
            direction,
            first_order_response: first_order,
            second_order_response: second_order,
            epsilon_star,
            epsilon_star_disposition: curvature_disposition.into(),
            covariance_extent,
            curvature_exposure: exposure,
            curvature_exposure_disposition: exposure_disposition.into(),
        });
    }

    let (alias_separation, branch_disposition) =
        alias_check(scenario, &measurement_lower)?;
    let expected_branch = if scenario.alias_pair {
        branch_disposition == "RETAIN_BOTH"
    } else {
        branch_disposition == "NO_ALIAS_CONTROL"
    };
    let covariance_cholesky_error =
        cholesky_residual(&scenario.covariance, &covariance_lower);
    let measurement_cholesky_error =
        cholesky_residual(&scenario.measurement_covariance, &measurement_lower);
    let passed = rank == scenario.expected_rank
        && covariance_error <= 1.0e-12
        && covariance_cholesky_error <= 1.0e-12
        && measurement_cholesky_error <= 1.0e-12
        && effective_error <= 1.0e-10
        && expected_branch;

    Ok(ScenarioReceipt {
        scenario_id: scenario.scenario_id.clone(),
        numerical_rank: rank,
        expected_rank: scenario.expected_rank,
        covariance_condition_number: covariance_condition_number(&covariance_lower)?,
        measurement_covariance_condition_number: covariance_condition_number(&measurement_lower)?,
        covariance_cholesky_residual: cholesky_residual(&scenario.covariance, &covariance_lower),
        measurement_cholesky_residual: cholesky_residual(
            &scenario.measurement_covariance,
            &measurement_lower,
        ),
        sigma_point_covariance_residual: covariance_error,
        effective_jacobian_relative_error: effective_error,
        covariance: scenario.covariance,
        covariance_cholesky: covariance_lower,
        measurement_covariance: scenario.measurement_covariance,
        measurement_cholesky: measurement_lower,
        sigma_points: points,
        sigma_point_mean_weights: weights.mean.to_vec(),
        sigma_point_covariance_weights: weights.covariance.to_vec(),
        measurement_cross_covariance: std::array::from_fn(|row| {
            std::array::from_fn(|output| cross_covariance[row][output])
        }),
        exact_jacobian: exact,
        sp_eog_effective_jacobian: effective_jacobian,
        whitened_sensitivity: whitened,
        singular_values,
        right_singular_vectors: right_vectors,
        hog_directions,
        alias_measurement_separation_sigma: alias_separation,
        branch_disposition,
        passed,
    })
}

fn evaluate(fixture: &Fixture) -> Result<Report, String> {
    validate_fixture(fixture)?;
    let weights = sigma_weights(&fixture.sigma_point_parameters)?;
    let mut scenarios = Vec::with_capacity(fixture.scenarios.len());
    let mut passed = true;
    for scenario in &fixture.scenarios {
        let receipt = evaluate_scenario(scenario, &weights)?;
        passed &= receipt.passed;
        scenarios.push(receipt);
    }
    Ok(Report {
        schema_version: 1,
        benchmark_id: fixture.benchmark_id.clone(),
        measurement_model: fixture.measurement_model.clone(),
        state_dimension: N,
        measurement_dimension: M,
        sigma_point_parameters: SigmaParametersReceipt {
            lambda_micro: quantize(weights.lambda, 1.0e6, "sigma lambda")?,
            mean_weights_micro: weights
                .mean
                .iter()
                .map(|value| quantize(*value, 1.0e6, "sigma mean weight"))
                .collect::<Result<Vec<_>, _>>()?,
            covariance_weights_micro: weights
                .covariance
                .iter()
                .map(|value| quantize(*value, 1.0e6, "sigma covariance weight"))
                .collect::<Result<Vec<_>, _>>()?,
        },
        scenarios,
        passed,
        claim_boundary: "analytic six-state quadratic vector measurement contract only; not a CR3BP estimator, global identifiability proof, calibrated posterior, or navigation safety result".into(),
    })
}

fn main() {
    let fixture_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "research/spacecraft/vector-sp-eog-hog-known-answer-v0.1.json".into());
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
                Err("one or more vector SP-EOG/HOG known-answer controls failed".into())
            }
        });
    if let Err(error) = result {
        eprintln!("space-vector-sp-eog-hog-bench: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!(
            "../../../research/spacecraft/vector-sp-eog-hog-known-answer-v0.1.json"
        ))
        .expect("fixture must parse")
    }

    #[test]
    fn all_known_answer_rank_and_alias_controls_pass() {
        let input = fixture();
        let report = evaluate(&input).unwrap();
        assert!(report.passed);
        assert_eq!(report.scenarios.len(), 4);
        for scenario in &report.scenarios {
            assert!(scenario.covariance_cholesky_residual <= 1.0e-12);
            assert!(scenario.measurement_cholesky_residual <= 1.0e-12);
            assert!(scenario.sigma_point_covariance_residual <= 1.0e-12);
            assert!(scenario.effective_jacobian_relative_error <= 1.0e-10);
            assert_eq!(scenario.hog_directions.len(), N + input.sphere_probe_directions.len());
        }
    }

    #[test]
    fn even_alias_retains_both_sign_branches() {
        let input = fixture();
        let scenario = input
            .scenarios
            .iter()
            .find(|scenario| scenario.alias_pair)
            .unwrap();
        let receipt = evaluate_scenario(&input, scenario, &sigma_weights(&input.sigma_point_parameters).unwrap())
            .unwrap();
        assert_eq!(receipt.numerical_rank, 5);
        assert_eq!(receipt.branch_disposition, "RETAIN_BOTH");
        assert!(receipt.alias_measurement_separation_sigma.unwrap() <= 1.0e-10);
    }

    #[test]
    fn curvature_can_peak_away_from_the_least_observable_direction() {
        let input = fixture();
        let scenario = input
            .scenarios
            .iter()
            .find(|scenario| scenario.scenario_id == "curvature-off-least-observable-direction")
            .unwrap();
        let weights = sigma_weights(&input.sigma_point_parameters).unwrap();
        let receipt = evaluate_scenario(scenario, &weights).unwrap();
        let weak_direction = &receipt.hog_directions[0];
        let largest_curvature = receipt
            .hog_directions
            .iter()
            .take(N)
            .map(|direction| direction.second_order_response)
            .fold(0.0_f64, f64::max);
        assert!(
            weak_direction.second_order_response < largest_curvature * 1.0e-6,
            "weakest first-order direction should not be the maximum-curvature direction"
        );
        assert!(
            largest_curvature > 1.0,
            "the fixture must contain a meaningful second-order direction"
        );
    }

    #[test]
    fn rejects_asymmetric_state_and_measurement_covariances() {
        let mut state_covariance = [[0.0_f64; N]; N];
        for (index, row) in state_covariance.iter_mut().enumerate() {
            row[index] = 1.0;
        }
        state_covariance[0][1] = 0.1;
        assert!(cholesky(&state_covariance, "asymmetric state covariance").is_err());

        let mut measurement_covariance = [[0.0_f64; M]; M];
        for (index, row) in measurement_covariance.iter_mut().enumerate() {
            row[index] = 1.0;
        }
        measurement_covariance[0][1] = -0.2;
        assert!(
            cholesky(&measurement_covariance, "asymmetric measurement covariance").is_err()
        );
    }

    #[test]
    fn cholesky_rejects_non_spd_covariance_without_jitter() {
        let mut covariance = [[0.0; N]; N];
        for index in 0..N {
            covariance[index][index] = 1.0;
        }
        covariance[5][5] = -1.0;
        assert!(cholesky(&covariance, "negative covariance").is_err());
    }

    #[test]
    fn invalid_sigma_point_scaling_is_rejected() {
        let mut input = fixture();
        input.sigma_point_parameters.alpha = 0.0;
        assert!(validate_fixture(&input).is_err());
    }
}
