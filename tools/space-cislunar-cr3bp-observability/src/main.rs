// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, process};

const STATE_DIM: usize = 6;
const AUG_DIM: usize = 42;
const MAX_SVD_SWEEPS: usize = 4096;
const SVD_RELATIVE_TOLERANCE: f64 = 1.0e-14;
const JACOBI_INITIAL_TOLERANCE: f64 = 1.0e-9;
const JACOBI_DRIFT_TOLERANCE: f64 = 1.0e-9;
const PERIOD_CLOSURE_TOLERANCE: f64 = 1.0e-5;

type State = [f64; STATE_DIM];
type Matrix6 = [[f64; STATE_DIM]; STATE_DIM];
type Augmented = [f64; AUG_DIM];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    schema_version: u32,
    benchmark_id: String,
    source: Source,
    units: Units,
    numerical: Numerical,
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    title: String,
    url: String,
    reconstruction_kind: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Units {
    length_unit_km: f64,
    time_unit_s: f64,
    mass_parameter: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Numerical {
    measurement_intervals_per_orbit: usize,
    integration_substeps_per_measurement_interval: usize,
    measurement_sigma_rad: f64,
    window_stride_measurements: usize,
    window_lengths: Vec<usize>,
    rank_relative_tolerance_multiplier: f64,
    measurement_frame: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    scenario_id: String,
    observer_initial_state: State,
    relative_initial_state: State,
    period_tu: f64,
    expected_jacobi_constant: f64,
    expected_rank_deficient_windows: BTreeMap<String, usize>,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    source_title: String,
    source_url: String,
    reconstruction_kind: String,
    mass_parameter: f64,
    length_unit_km: f64,
    time_unit_s: f64,
    measurement_sigma_rad: f64,
    measurement_frame: String,
    measurement_intervals_per_orbit: usize,
    integration_substeps_per_measurement_interval: usize,
    window_stride_measurements: usize,
    window_lengths: Vec<usize>,
    rank_relative_tolerance_multiplier: f64,
    state_transition_method: String,
    spectrum_method: String,
    scenarios: Vec<ScenarioReceipt>,
    passed: bool,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct ScenarioReceipt {
    scenario_id: String,
    period_tu: f64,
    jacobi_observer_initial: f64,
    jacobi_target_initial: f64,
    jacobi_observer_final: f64,
    jacobi_target_final: f64,
    jacobi_observer_max_drift: f64,
    jacobi_target_max_drift: f64,
    observer_period_closure_norm: f64,
    target_period_closure_norm: f64,
    characteristic_relative_rate: f64,
    relative_range_min_lu: f64,
    relative_range_max_lu: f64,
    checkpoints: Vec<CheckpointReceipt>,
    window_summaries: Vec<WindowSummary>,
    passed: bool,
}

#[derive(Debug, Serialize, PartialEq)]
struct CheckpointReceipt {
    measurement_index: usize,
    target_state: State,
    observer_state: State,
    relative_state: State,
}

#[derive(Debug, Serialize, PartialEq)]
struct WindowSummary {
    window_length: usize,
    rank_deficient_windows: usize,
    window_count: usize,
    sigma_min_min: f64,
    sigma_min_max: f64,
    sigma_max_min: f64,
    sigma_max_max: f64,
    max_condition_number: f64,
    windows: Vec<WindowReceipt>,
}

#[derive(Debug, Serialize, PartialEq)]
struct WindowReceipt {
    reference_epoch_index: usize,
    first_measurement_index: usize,
    last_measurement_index: usize,
    rank: usize,
    singular_values: [f64; STATE_DIM],
    condition_number: f64,
}

fn finite(value: f64, label: &str) -> Result<(), String> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{label} must be finite"))
    }
}

fn dot3(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn norm3(value: [f64; 3]) -> f64 {
    dot3(value, value).sqrt()
}

fn target_initial_state(observer: &State, relative: &State) -> State {
    std::array::from_fn(|index| observer[index] + relative[index])
}

fn jacobi_constant(state: &State, mu: f64) -> f64 {
    let x = state[0];
    let y = state[1];
    let z = state[2];
    let r1 = ((x + mu).powi(2) + y * y + z * z).sqrt();
    let r2 = ((x - 1.0 + mu).powi(2) + y * y + z * z).sqrt();
    x * x + y * y + 2.0 * (1.0 - mu) / r1 + 2.0 * mu / r2
        - state[3] * state[3]
        - state[4] * state[4]
        - state[5] * state[5]
}

fn cr3bp_acceleration(state: &State, mu: f64) -> [f64; 3] {
    let x = state[0];
    let y = state[1];
    let z = state[2];
    let x1 = x + mu;
    let x2 = x - 1.0 + mu;
    let r1_squared = x1 * x1 + y * y + z * z;
    let r2_squared = x2 * x2 + y * y + z * z;
    let inv_r1_cubed = 1.0 / (r1_squared * r1_squared.sqrt());
    let inv_r2_cubed = 1.0 / (r2_squared * r2_squared.sqrt());
    [
        2.0 * state[4] + x
            - (1.0 - mu) * x1 * inv_r1_cubed
            - mu * x2 * inv_r2_cubed,
        -2.0 * state[3] + y
            - (1.0 - mu) * y * inv_r1_cubed
            - mu * y * inv_r2_cubed,
        -(1.0 - mu) * z * inv_r1_cubed - mu * z * inv_r2_cubed,
    ]
}

fn cr3bp_state_derivative(state: &State, mu: f64) -> State {
    let acceleration = cr3bp_acceleration(state, mu);
    [
        state[3],
        state[4],
        state[5],
        acceleration[0],
        acceleration[1],
        acceleration[2],
    ]
}

fn cr3bp_jacobian(state: &State, mu: f64) -> Matrix6 {
    let x1 = state[0] + mu;
    let x2 = state[0] - 1.0 + mu;
    let y = state[1];
    let z = state[2];
    let r1_squared = x1 * x1 + y * y + z * z;
    let r2_squared = x2 * x2 + y * y + z * z;
    let inv_r1_cubed = 1.0 / (r1_squared * r1_squared.sqrt());
    let inv_r2_cubed = 1.0 / (r2_squared * r2_squared.sqrt());
    let inv_r1_fifth = inv_r1_cubed / r1_squared;
    let inv_r2_fifth = inv_r2_cubed / r2_squared;
    let c1 = 1.0 - mu;
    let c2 = mu;

    let u_xx = 1.0 - c1 * inv_r1_cubed - c2 * inv_r2_cubed
        + 3.0 * c1 * x1 * x1 * inv_r1_fifth
        + 3.0 * c2 * x2 * x2 * inv_r2_fifth;
    let u_xy = 3.0 * c1 * x1 * y * inv_r1_fifth
        + 3.0 * c2 * x2 * y * inv_r2_fifth;
    let u_xz = 3.0 * c1 * x1 * z * inv_r1_fifth
        + 3.0 * c2 * x2 * z * inv_r2_fifth;
    let u_yy = 1.0 - c1 * inv_r1_cubed - c2 * inv_r2_cubed
        + 3.0 * c1 * y * y * inv_r1_fifth
        + 3.0 * c2 * y * y * inv_r2_fifth;
    let u_yz = 3.0 * c1 * y * z * inv_r1_fifth
        + 3.0 * c2 * y * z * inv_r2_fifth;
    let u_zz = -c1 * inv_r1_cubed - c2 * inv_r2_cubed
        + 3.0 * c1 * z * z * inv_r1_fifth
        + 3.0 * c2 * z * z * inv_r2_fifth;

    let mut matrix = [[0.0_f64; STATE_DIM]; STATE_DIM];
    for (index, row) in matrix.iter_mut().take(3).enumerate() {
        row[index + 3] = 1.0;
    }
    matrix[3][0] = u_xx;
    matrix[3][1] = u_xy;
    matrix[3][2] = u_xz;
    matrix[4][0] = u_xy;
    matrix[4][1] = u_yy;
    matrix[4][2] = u_yz;
    matrix[5][0] = u_xz;
    matrix[5][1] = u_yz;
    matrix[5][2] = u_zz;
    matrix[3][4] = 2.0;
    matrix[4][3] = -2.0;
    matrix
}

fn validate_fixture(fixture: &Fixture) -> Result<(), String> {
    if fixture.schema_version != 1 {
        return Err("unsupported fixture schema version".into());
    }
    if fixture.benchmark_id.trim().is_empty() || fixture.scenarios.len() != 2 {
        return Err("benchmark id and exactly two frozen orbit families are required".into());
    }
    finite(fixture.units.mass_parameter, "CR3BP mass parameter")?;
    finite(fixture.units.length_unit_km, "length unit")?;
    finite(fixture.units.time_unit_s, "time unit")?;
    if !(0.0..0.5).contains(&fixture.units.mass_parameter)
        || fixture.units.length_unit_km <= 0.0
        || fixture.units.time_unit_s <= 0.0
    {
        return Err("invalid canonical CR3BP units or mass parameter".into());
    }
    if fixture.numerical.measurement_intervals_per_orbit < 100
        || fixture.numerical.integration_substeps_per_measurement_interval == 0
        || fixture.numerical.window_stride_measurements == 0
        || fixture.numerical.window_lengths.is_empty()
        || fixture.numerical.window_lengths.iter().any(|w| *w < STATE_DIM / 2)
    {
        return Err("invalid integration, cadence, or window configuration".into());
    }
    finite(fixture.numerical.measurement_sigma_rad, "measurement noise")?;
    if fixture.numerical.measurement_sigma_rad <= 0.0 {
        return Err("measurement noise must be positive".into());
    }
    if fixture.numerical.measurement_frame != "instantaneous observer Moon-centred inertial RTN" {
        return Err("unsupported measurement frame; expected observer Moon-centred inertial RTN".into());
    }
    for scenario in &fixture.scenarios {
        finite(scenario.period_tu, "orbit period")?;
        finite(scenario.expected_jacobi_constant, "expected Jacobi constant")?;
        if scenario.period_tu <= 0.0 {
            return Err(format!("{}: orbit period must be positive", scenario.scenario_id));
        }
        for value in scenario.observer_initial_state.iter().chain(scenario.relative_initial_state.iter()) {
            finite(*value, "initial state")?;
        }
        for window in &fixture.numerical.window_lengths {
            if scenario
                .expected_rank_deficient_windows
                .get(&window.to_string())
                .is_none()
            {
                return Err(format!(
                    "{}: missing expected rank count for W={window}",
                    scenario.scenario_id
                ));
            }
        }
    }
    Ok(())
}

fn rk4_state_step(state: State, step: f64, mu: f64) -> State {
    let k1 = cr3bp_state_derivative(&state, mu);
    let state2 = std::array::from_fn(|i| state[i] + 0.5 * step * k1[i]);
    let k2 = cr3bp_state_derivative(&state2, mu);
    let state3 = std::array::from_fn(|i| state[i] + 0.5 * step * k2[i]);
    let k3 = cr3bp_state_derivative(&state3, mu);
    let state4 = std::array::from_fn(|i| state[i] + step * k3[i]);
    let k4 = cr3bp_state_derivative(&state4, mu);
    std::array::from_fn(|i| {
        state[i] + step / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])
    })
}

fn augmented_from_state(state: State) -> Augmented {
    let mut augmented = [0.0_f64; AUG_DIM];
    augmented[..STATE_DIM].copy_from_slice(&state);
    for (index, value) in augmented[STATE_DIM..].iter_mut().enumerate() {
        if index / STATE_DIM == index % STATE_DIM {
            *value = 1.0;
        }
    }
    augmented
}

fn augmented_derivative(augmented: &Augmented, mu: f64) -> Augmented {
    let state: State = std::array::from_fn(|index| augmented[index]);
    let state_dot = cr3bp_state_derivative(&state, mu);
    let jacobian = cr3bp_jacobian(&state, mu);
    let phi: Matrix6 = std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            augmented[STATE_DIM + row * STATE_DIM + column]
        })
    });
    let phi_dot: Matrix6 = std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            jacobian[row]
                .iter()
                .zip(phi.iter())
                .map(|(coefficient, phi_row)| coefficient * phi_row[column])
                .sum()
        })
    });
    let mut derivative = [0.0_f64; AUG_DIM];
    derivative[..STATE_DIM].copy_from_slice(&state_dot);
    for (row, phi_dot_row) in phi_dot.iter().enumerate() {
        let start = STATE_DIM + row * STATE_DIM;
        derivative[start..start + STATE_DIM].copy_from_slice(phi_dot_row);
    }
    derivative
}

fn rk4_augmented_step(augmented: Augmented, step: f64, mu: f64) -> Augmented {
    let k1 = augmented_derivative(&augmented, mu);
    let state2 = std::array::from_fn(|i| augmented[i] + 0.5 * step * k1[i]);
    let k2 = augmented_derivative(&state2, mu);
    let state3 = std::array::from_fn(|i| augmented[i] + 0.5 * step * k2[i]);
    let k3 = augmented_derivative(&state3, mu);
    let state4 = std::array::from_fn(|i| augmented[i] + step * k3[i]);
    let k4 = augmented_derivative(&state4, mu);
    std::array::from_fn(|i| {
        augmented[i] + step / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])
    })
}

fn propagate_reference(
    initial: State,
    period: f64,
    intervals: usize,
    substeps_per_interval: usize,
    mu: f64,
) -> Vec<State> {
    let mut states = Vec::with_capacity(intervals + 1);
    let mut state = initial;
    states.push(state);
    let interval_step = period / intervals as f64;
    let step = interval_step / substeps_per_interval as f64;
    for _ in 0..intervals {
        for _ in 0..substeps_per_interval {
            state = rk4_state_step(state, step, mu);
        }
        states.push(state);
    }
    states
}

fn propagate_local_window(
    initial_target: State,
    window_length: usize,
    interval_step: f64,
    substeps_per_interval: usize,
    mu: f64,
) -> Vec<Augmented> {
    let mut out = Vec::with_capacity(window_length);
    let mut augmented = augmented_from_state(initial_target);
    out.push(augmented);
    let step = interval_step / substeps_per_interval as f64;
    for _ in 1..window_length {
        for _ in 0..substeps_per_interval {
            augmented = rk4_augmented_step(augmented, step, mu);
        }
        out.push(augmented);
    }
    out
}

fn cross3(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

fn rtn_basis_from_observer(
    observer_state: &State,
    mu: f64,
) -> Result<[[f64; 3]; 3], String> {
    // The CR3BP state is in the Earth-Moon rotating barycentric frame.
    // Convert the Moon-to-observer velocity to the Moon-centred inertial
    // frame before constructing the instantaneous osculating RTN triad.
    let moon_to_observer = [
        observer_state[0] - (1.0 - mu),
        observer_state[1],
        observer_state[2],
    ];
    let omega_cross_r = [-moon_to_observer[1], moon_to_observer[0], 0.0];
    let inertial_velocity = [
        observer_state[3] + omega_cross_r[0],
        observer_state[4] + omega_cross_r[1],
        observer_state[5] + omega_cross_r[2],
    ];
    let radius = vec_norm3(moon_to_observer);
    if !radius.is_finite() || radius <= f64::MIN_POSITIVE {
        return Err("observer coincides with the Moon; RTN radial axis is undefined".into());
    }
    let radial = moon_to_observer.map(|value| value / radius);
    let angular_momentum = cross3(moon_to_observer, inertial_velocity);
    let angular_momentum_norm = vec_norm3(angular_momentum);
    if !angular_momentum_norm.is_finite() || angular_momentum_norm <= f64::MIN_POSITIVE {
        return Err("observer Moon-centred angular momentum is degenerate; RTN normal is undefined".into());
    }
    let normal = angular_momentum.map(|value| value / angular_momentum_norm);
    let transverse_raw = cross3(normal, radial);
    let transverse_norm = vec_norm3(transverse_raw);
    if !transverse_norm.is_finite() || transverse_norm <= f64::MIN_POSITIVE {
        return Err("observer RTN transverse axis is degenerate".into());
    }
    let transverse = transverse_raw.map(|value| value / transverse_norm);
    let basis = [radial, transverse, normal];
    for row in &basis {
        for value in row {
            finite(*value, "RTN basis entry")?;
        }
    }
    Ok(basis)
}

fn transform_to_rtn(basis: &[[f64; 3]; 3], vector: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| {
        basis[row][0] * vector[0]
            + basis[row][1] * vector[1]
            + basis[row][2] * vector[2]
    })
}

fn measurement_jacobian_rtn(relative_rtn: [f64; 3]) -> Result<[[f64; 3]; 2], String> {
    let radial = relative_rtn[0];
    let transverse = relative_rtn[1];
    let normal = relative_rtn[2];
    let horizontal_squared = radial * radial + transverse * transverse;
    let range_squared = horizontal_squared + normal * normal;
    let horizontal = horizontal_squared.sqrt();
    if horizontal <= f64::MIN_POSITIVE || range_squared <= f64::MIN_POSITIVE {
        return Err("RTN bearing Jacobian is undefined at the line-of-sight singularity".into());
    }
    // theta = atan2(rho_T, rho_R), phi = asin(rho_N / ||rho||).
    let mut h = [[0.0_f64; 3]; 2];
    h[0][0] = -transverse / horizontal_squared;
    h[0][1] = radial / horizontal_squared;
    h[1][0] = -radial * normal / (range_squared * horizontal);
    h[1][1] = -transverse * normal / (range_squared * horizontal);
    h[1][2] = horizontal / range_squared;
    Ok(h)
}

fn build_window_sensitivity(
    target_reference: &[State],
    observer_reference: &[State],
    start: usize,
    window_length: usize,
    interval_step: f64,
    substeps: usize,
    mu: f64,
    sigma: f64,
    characteristic_rate: f64,
) -> Result<Vec<[f64; STATE_DIM]>, String> {
    // Measurement steps are j=1..W: predict the next W observations
    // from the current reference epoch, rather than reusing a measurement
    // at the current epoch that has already informed the current state.
    let local = propagate_local_window(
        target_reference[start],
        window_length + 1,
        interval_step,
        substeps,
        mu,
    );
    let mut rows = Vec::with_capacity(2 * window_length);
    let scale = [
        1.0,
        1.0,
        1.0,
        characteristic_rate,
        characteristic_rate,
        characteristic_rate,
    ];
    let observer_window = &observer_reference[start + 1..start + window_length + 1];
    for (local_row, observer) in local.iter().skip(1).zip(observer_window.iter()) {
        let state: State = std::array::from_fn(|index| local_row[index]);
        let relative_rotating = [
            state[0] - observer[0],
            state[1] - observer[1],
            state[2] - observer[2],
        ];
        let rtn_basis = rtn_basis_from_observer(&observer, mu)?;
        let relative_rtn = transform_to_rtn(&rtn_basis, relative_rotating);
        let h_rtn = measurement_jacobian_rtn(relative_rtn)?;
        let h_rotating: [[f64; 3]; 2] = std::array::from_fn(|measurement_index| {
            std::array::from_fn(|axis| {
                (0..3)
                    .map(|rtn_axis| h_rtn[measurement_index][rtn_axis] * rtn_basis[rtn_axis][axis])
                    .sum()
            })
        });
        for measurement_row in h_rotating {
            let mut row = [0.0_f64; STATE_DIM];
            for (column, output) in row.iter_mut().enumerate() {
                let value = measurement_row
                    .iter()
                    .enumerate()
                    .map(|(inner, sensitivity)| {
                        sensitivity * local_row[STATE_DIM + inner * STATE_DIM + column]
                    })
                    .sum::<f64>();
                *output = value * scale[column] / sigma;
            }
            if row.iter().any(|value| !value.is_finite()) {
                return Err("non-finite whitened sensitivity row".into());
            }
            rows.push(row);
        }
    }
    Ok(rows)
}

fn one_sided_jacobi_singular_values(rows: &[[f64; STATE_DIM]]) -> Result<[f64; STATE_DIM], String> {
    let mut work = rows.to_vec();
    let mut converged = false;
    for _ in 0..MAX_SVD_SWEEPS {
        let mut rotated = false;
        let column_indices = [0_usize, 1, 2, 3, 4, 5];
        for (p_offset, p_value) in column_indices.iter().enumerate() {
            let p = *p_value;
            for q_value in column_indices.iter().skip(p_offset + 1) {
                let q = *q_value;
                let mut alpha = 0.0;
                let mut beta = 0.0;
                let mut gamma = 0.0;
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
        return Err("one-sided Jacobi SVD did not converge".into());
    }
    let mut singular = [0.0_f64; STATE_DIM];
    for (column, value) in singular.iter_mut().enumerate() {
        *value = work.iter().map(|row| row[column] * row[column]).sum::<f64>().sqrt();
        finite(*value, "singular value")?;
    }
    singular.sort_by(f64::total_cmp);
    Ok(singular)
}

fn summarize_windows(
    target_reference: &[State],
    observer_reference: &[State],
    numerical: &Numerical,
    mu: f64,
    characteristic_rate: f64,
    interval_step: f64,
    window_length: usize,
) -> Result<WindowSummary, String> {
    let mut windows = Vec::new();
    let mut rank_deficient_windows = 0;
    let mut sigma_min_min = f64::INFINITY;
    let mut sigma_min_max = 0.0_f64;
    let mut sigma_max_min = f64::INFINITY;
    let mut sigma_max_max = 0.0_f64;
    let mut max_condition_number = 0.0_f64;
    let intervals = numerical.measurement_intervals_per_orbit;
    let stride = numerical.window_stride_measurements;
    for start in (0..intervals).step_by(stride) {
        if start + window_length > intervals {
            continue;
        }
        let rows = build_window_sensitivity(
            target_reference,
            observer_reference,
            start,
            window_length,
            interval_step,
            numerical.integration_substeps_per_measurement_interval,
            mu,
            numerical.measurement_sigma_rad,
            characteristic_rate,
        )?;
        let singular = one_sided_jacobi_singular_values(&rows)?;
        let sigma_min = singular[0];
        let sigma_max = singular[STATE_DIM - 1];
        // Standard SVD numerical-rank threshold: max(m,n) * eps * sigma_max.
        // The fixture multiplier defaults to one and is explicit in the receipt.
        let tolerance = numerical.rank_relative_tolerance_multiplier
            * rows.len().max(STATE_DIM) as f64
            * f64::EPSILON
            * sigma_max;
        let rank = singular.iter().filter(|value| **value > tolerance).count();
        if rank < STATE_DIM {
            rank_deficient_windows += 1;
        }
        sigma_min_min = sigma_min_min.min(sigma_min);
        sigma_min_max = sigma_min_max.max(sigma_min);
        sigma_max_min = sigma_max_min.min(sigma_max);
        sigma_max_max = sigma_max_max.max(sigma_max);
        let condition = if sigma_min > 0.0 {
            sigma_max / sigma_min
        } else {
            f64::MAX
        };
        max_condition_number = max_condition_number.max(condition);
        windows.push(WindowReceipt {
            reference_epoch_index: start,
            first_measurement_index: start + 1,
            last_measurement_index: start + window_length,
            rank,
            singular_values: singular,
            condition_number: condition,
        });
    }
    Ok(WindowSummary {
        window_length,
        rank_deficient_windows,
        window_count: windows.len(),
        sigma_min_min,
        sigma_min_max,
        sigma_max_min,
        sigma_max_max,
        max_condition_number,
        windows,
    })
}

fn evaluate_scenario(
    scenario: &Scenario,
    fixture: &Fixture,
) -> Result<ScenarioReceipt, String> {
    let mu = fixture.units.mass_parameter;
    let intervals = fixture.numerical.measurement_intervals_per_orbit;
    let substeps = fixture.numerical.integration_substeps_per_measurement_interval;
    let period = scenario.period_tu;
    let interval_step = period / intervals as f64;
    let target_initial = target_initial_state(
        &scenario.observer_initial_state,
        &scenario.relative_initial_state,
    );
    let observer_reference = propagate_reference(
        scenario.observer_initial_state,
        period,
        intervals,
        substeps,
        mu,
    );
    let target_reference = propagate_reference(
        target_initial,
        period,
        intervals,
        substeps,
        mu,
    );
    let jacobi_observer_initial = jacobi_constant(&scenario.observer_initial_state, mu);
    let jacobi_target_initial = jacobi_constant(&target_initial, mu);
    let mut jacobi_observer_max_drift = 0.0_f64;
    let mut jacobi_target_max_drift = 0.0_f64;
    let mut rate_sum = 0.0_f64;
    let mut relative_range_min = f64::INFINITY;
    let mut relative_range_max = 0.0_f64;
    for (observer, target) in observer_reference.iter().zip(target_reference.iter()) {
        jacobi_observer_max_drift = jacobi_observer_max_drift.max(
            (jacobi_constant(&observer, mu) - jacobi_observer_initial).abs(),
        );
        jacobi_target_max_drift =
            jacobi_target_max_drift.max((jacobi_constant(&target, mu) - jacobi_target_initial).abs());
        let relative_position = [
            target[0] - observer[0],
            target[1] - observer[1],
            target[2] - observer[2],
        ];
        let relative_velocity = [
            target[3] - observer[3],
            target[4] - observer[4],
            target[5] - observer[5],
        ];
        let range = norm3(relative_position);
        if range <= f64::MIN_POSITIVE {
            return Err(format!("{}: zero relative range", scenario.scenario_id));
        }
        rate_sum += norm3(relative_velocity) / range;
        relative_range_min = relative_range_min.min(range);
        relative_range_max = relative_range_max.max(range);
    }
    let characteristic_rate = rate_sum / (intervals + 1) as f64;
    let checkpoints = [0, intervals / 4, intervals / 2, 3 * intervals / 4, intervals]
        .into_iter()
        .map(|index| {
            let observer = observer_reference[index];
            let target = target_reference[index];
            CheckpointReceipt {
                measurement_index: index,
                target_state: target,
                observer_state: observer,
                relative_state: std::array::from_fn(|i| target[i] - observer[i]),
            }
        })
        .collect::<Vec<_>>();

    let mut window_summaries = Vec::new();
    let mut expected_counts_pass = true;
    for window_length in &fixture.numerical.window_lengths {
        let summary = summarize_windows(
            &target_reference,
            &observer_reference,
            &fixture.numerical,
            mu,
            characteristic_rate,
            interval_step,
            *window_length,
        )?;
        let expected = scenario
            .expected_rank_deficient_windows
            .get(&window_length.to_string())
            .copied()
            .ok_or_else(|| format!("{}: missing expected rank count", scenario.scenario_id))?;
        expected_counts_pass &= summary.rank_deficient_windows == expected;
        window_summaries.push(summary);
    }

    let jacobi_observer_final = jacobi_constant(observer_reference.last().unwrap(), mu);
    let jacobi_target_final = jacobi_constant(target_reference.last().unwrap(), mu);
    let observer_period_closure_norm = observer_reference
        .last()
        .unwrap()
        .iter()
        .zip(scenario.observer_initial_state.iter())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt();
    let target_period_closure_norm = target_reference
        .last()
        .unwrap()
        .iter()
        .zip(target_initial.iter())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt();

    let passed = (jacobi_observer_initial - scenario.expected_jacobi_constant).abs()
            <= JACOBI_INITIAL_TOLERANCE
        && (jacobi_target_initial - scenario.expected_jacobi_constant).abs()
            <= JACOBI_INITIAL_TOLERANCE
        && jacobi_observer_max_drift <= JACOBI_DRIFT_TOLERANCE
        && jacobi_target_max_drift <= JACOBI_DRIFT_TOLERANCE
        && observer_period_closure_norm <= PERIOD_CLOSURE_TOLERANCE
        && target_period_closure_norm <= PERIOD_CLOSURE_TOLERANCE
        && expected_counts_pass;

    Ok(ScenarioReceipt {
        scenario_id: scenario.scenario_id.clone(),
        period_tu: period,
        jacobi_observer_initial,
        jacobi_target_initial,
        jacobi_observer_final,
        jacobi_target_final,
        jacobi_observer_max_drift,
        jacobi_target_max_drift,
        observer_period_closure_norm,
        target_period_closure_norm,
        characteristic_relative_rate: characteristic_rate,
        relative_range_min_lu: relative_range_min,
        relative_range_max_lu: relative_range_max,
        checkpoints,
        window_summaries,
        passed,
    })
}

fn evaluate(fixture: &Fixture) -> Result<Report, String> {
    validate_fixture(fixture)?;
    let mut scenarios = Vec::with_capacity(fixture.scenarios.len());
    let mut passed = true;
    for scenario in &fixture.scenarios {
        let receipt = evaluate_scenario(scenario, fixture)?;
        passed &= receipt.passed;
        scenarios.push(receipt);
    }
    Ok(Report {
        schema_version: 1,
        benchmark_id: fixture.benchmark_id.clone(),
        source_title: fixture.source.title.clone(),
        source_url: fixture.source.url.clone(),
        reconstruction_kind: fixture.source.reconstruction_kind.clone(),
        mass_parameter: fixture.units.mass_parameter,
        length_unit_km: fixture.units.length_unit_km,
        time_unit_s: fixture.units.time_unit_s,
        measurement_sigma_rad: fixture.numerical.measurement_sigma_rad,
        measurement_frame: fixture.numerical.measurement_frame.clone(),
        measurement_intervals_per_orbit: fixture.numerical.measurement_intervals_per_orbit,
        integration_substeps_per_measurement_interval: fixture
            .numerical
            .integration_substeps_per_measurement_interval,
        window_stride_measurements: fixture.numerical.window_stride_measurements,
        window_lengths: fixture.numerical.window_lengths.clone(),
        rank_relative_tolerance_multiplier: fixture.numerical.rank_relative_tolerance_multiplier,
        state_transition_method: "analytic CR3BP variational matrix integrated with fixed-step RK4; identity STM reset at each window reference epoch".into(),
        spectrum_method: "direct one-sided Jacobi SVD of window-stacked, noise-whitened bearing sensitivity; no Gramian eigendecomposition".into(),
        scenarios,
        passed,
        claim_boundary: "paper-parameter Earth-Moon CR3BP reconstruction from published initial conditions; not exact replay of source orbit database or author code, not a flight orbit, operational estimator, or safety proof".into(),
    })
}

fn parse_args() -> Result<(String, Option<String>), String> {
    let mut args = env::args().skip(1);
    let mut fixture = "research/spacecraft/cislunar-cr3bp-observability-known-answer-v0.1.json".to_string();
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
        return Err("one or more CR3BP observability known-answer controls failed".into());
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("space-cislunar-cr3bp-observability: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!(
            "../../../research/spacecraft/cislunar-cr3bp-observability-known-answer-v0.1.json"
        ))
        .expect("fixture must parse")
    }

    #[test]
    fn published_initial_jacobi_constants_match() {
        let input = fixture();
        for scenario in &input.scenarios {
            let target = target_initial_state(
                &scenario.observer_initial_state,
                &scenario.relative_initial_state,
            );
            assert!(
                (jacobi_constant(&scenario.observer_initial_state, input.units.mass_parameter)
                    - scenario.expected_jacobi_constant)
                    .abs()
                    < 1.0e-9,
                "{} observer",
                scenario.scenario_id
            );
            assert!(
                (jacobi_constant(&target, input.units.mass_parameter)
                    - scenario.expected_jacobi_constant)
                    .abs()
                    < 1.0e-9,
                "{} target",
                scenario.scenario_id
            );
        }
    }

    #[test]
    fn jacobi_gradient_is_orthogonal_to_cr3bp_flow() {
        let mu = fixture().units.mass_parameter;
        let state = [0.91, 0.02, 0.13, 0.01, -0.17, 0.025];
        let flow = cr3bp_state_derivative(&state, mu);
        let epsilon = 1.0e-6;
        let gradient: State = std::array::from_fn(|index| {
            let mut plus = state;
            let mut minus = state;
            plus[index] += epsilon;
            minus[index] -= epsilon;
            (jacobi_constant(&plus, mu) - jacobi_constant(&minus, mu))
                / (2.0 * epsilon)
        });
        let derivative = gradient
            .iter()
            .zip(flow.iter())
            .map(|(a, b)| a * b)
            .sum::<f64>();
        assert!(derivative.abs() < 1.0e-8, "dC/dt={derivative:e}");
    }

    #[test]
    fn every_window_starts_with_a_fresh_identity_transition_matrix() {
        let mu = fixture().units.mass_parameter;
        let initial = [0.9, 0.02, 0.15, 0.01, -0.18, 0.02];
        let local = propagate_local_window(initial, 4, 1.0e-3, 20, mu);
        assert_eq!(local[0][..STATE_DIM], initial);
        for (index, value) in local[0][STATE_DIM..].iter().enumerate() {
            let row = index / STATE_DIM;
            let column = index % STATE_DIM;
            let expected = if row == column { 1.0 } else { 0.0 };
            assert_eq!(*value, expected, "row={row}, column={column}");
        }
        assert_ne!(
            &local[1][STATE_DIM..],
            &local[0][STATE_DIM..],
            "the STM must evolve after the window reference epoch"
        );
    }

    #[test]
    fn analytic_variational_matrix_matches_finite_difference_acceleration() {
        let state = [
            0.9, 0.01, 0.15, 0.01, -0.18, 0.02,
        ];
        let mu = fixture().units.mass_parameter;
        let analytic = cr3bp_jacobian(&state, mu);
        let epsilon = 1.0e-6;
        for (column, _) in state.iter().enumerate() {
            let mut plus = state;
            let mut minus = state;
            plus[column] += epsilon;
            minus[column] -= epsilon;
            let f_plus = cr3bp_state_derivative(&plus, mu);
            let f_minus = cr3bp_state_derivative(&minus, mu);
            for (row, (plus_value, minus_value)) in f_plus.iter().zip(f_minus.iter()).enumerate() {
                let numerical = (plus_value - minus_value) / (2.0 * epsilon);
                assert!(
                    (numerical - analytic[row][column]).abs() < 2.0e-6,
                    "row={row} col={column} numerical={numerical:e} analytic={:e}",
                    analytic[row][column]
                );
            }
        }
    }

    #[test]
    fn observer_rtn_basis_is_orthonormal_and_right_handed() {
        let input = fixture();
        for scenario in &input.scenarios {
            let basis = rtn_basis_from_observer(
                &scenario.observer_initial_state,
                input.units.mass_parameter,
            )
            .unwrap();
            for (row, row_basis) in basis.iter().enumerate() {
                for (column, column_basis) in basis.iter().enumerate() {
                    let product = row_basis
                        .iter()
                        .zip(column_basis.iter())
                        .map(|(left, right)| left * right)
                        .sum::<f64>();
                    let expected = if row == column { 1.0 } else { 0.0 };
                    assert!((product - expected).abs() < 1.0e-12);
                }
            }
            let handedness = dot3(basis[0], cross3(basis[1], basis[2]));
            assert!((handedness - 1.0).abs() < 1.0e-12);
        }
    }

    #[test]
    fn rtn_measurement_jacobian_matches_rotating_frame_finite_differences() {
        let input = fixture();
        let observer = input.scenarios[0].observer_initial_state;
        let basis = rtn_basis_from_observer(&observer, input.units.mass_parameter).unwrap();
        let relative = [0.003, -0.004, 0.001];
        let relative_rtn = transform_to_rtn(&basis, relative);
        let h_rtn = measurement_jacobian_rtn(relative_rtn).unwrap();
        let h_rotating: [[f64; 3]; 2] = std::array::from_fn(|measurement_index| {
            std::array::from_fn(|axis| {
                (0..3)
                    .map(|rtn_axis| h_rtn[measurement_index][rtn_axis] * basis[rtn_axis][axis])
                    .sum()
            })
        });
        let angles = |vector: [f64; 3]| {
            let rtn = transform_to_rtn(&basis, vector);
            [
                rtn[1].atan2(rtn[0]),
                (rtn[2] / vec_norm3(rtn)).asin(),
            ]
        };
        let epsilon = 1.0e-7;
        for (axis, _) in relative.iter().enumerate() {
            let mut plus = relative;
            let mut minus = relative;
            plus[axis] += epsilon;
            minus[axis] -= epsilon;
            let y_plus = angles(plus);
            let y_minus = angles(minus);
            for (measurement_index, (plus_value, minus_value)) in
                y_plus.iter().zip(y_minus.iter()).enumerate()
            {
                let numerical = (plus_value - minus_value) / (2.0 * epsilon);
                assert!(
                    (numerical - h_rotating[measurement_index][axis]).abs() < 1.0e-5,
                    "measurement={measurement_index}, axis={axis}, numerical={numerical:e}, analytic={:e}",
                    h_rotating[measurement_index][axis]
                );
            }
        }
    }

    #[test]
    fn integrated_stm_matches_finite_difference_flow_map() {
        let input = fixture();
        let mu = input.units.mass_parameter;
        let state = [
            0.9, 0.01, 0.15, 0.01, -0.18, 0.02,
        ];
        let horizon = 0.01;
        let substeps = 40;
        let local = propagate_local_window(state, 2, horizon, substeps, mu);
        let phi = std::array::from_fn::<_, STATE_DIM, _>(|row| {
            std::array::from_fn::<_, STATE_DIM, _>(|column| {
                local[1][STATE_DIM + row * STATE_DIM + column]
            })
        });
        let epsilon = 1.0e-6;
        for (column, _) in state.iter().enumerate() {
            let mut plus = state;
            let mut minus = state;
            plus[column] += epsilon;
            minus[column] -= epsilon;
            let mut plus_final = plus;
            let mut minus_final = minus;
            let step = horizon / substeps as f64;
            for _ in 0..substeps {
                plus_final = rk4_state_step(plus_final, step, mu);
                minus_final = rk4_state_step(minus_final, step, mu);
            }
            for (row, (plus_value, minus_value)) in
                plus_final.iter().zip(minus_final.iter()).enumerate()
            {
                let numerical = (plus_value - minus_value) / (2.0 * epsilon);
                assert!(
                    (numerical - phi[row][column]).abs() < 2.0e-6,
                    "row={row} col={column} numerical={numerical:e} STM={:e}",
                    phi[row][column]
                );
            }
        }
    }

    #[test]
    fn direct_svd_resolves_ill_conditioned_diagonal_fixture() {
        let singular = [1.0e-12, 1.0e-8, 1.0e-6, 1.0e-4, 1.0e-2, 1.0];
        let mut rows = Vec::new();
        for (index, value) in singular.iter().enumerate() {
            let mut row = [0.0; STATE_DIM];
            row[index] = *value;
            rows.push(row);
        }
        let result = one_sided_jacobi_singular_values(&rows).unwrap();
        for (actual, expected) in result.iter().zip(singular.iter()) {
            assert!((actual - expected).abs() / expected < 1.0e-10);
        }
    }

    #[test]
    fn published_orbit_families_reproduce_rank_transition() {
        let input = fixture();
        for scenario in &input.scenarios {
            let receipt = evaluate_scenario(scenario, &input).unwrap();
            assert!(receipt.passed, "{}", scenario.scenario_id);
            assert!(receipt.jacobi_observer_max_drift < JACOBI_DRIFT_TOLERANCE);
            assert!(receipt.target_period_closure_norm < PERIOD_CLOSURE_TOLERANCE);
            assert_eq!(receipt.window_summaries.len(), 3);
        }
    }
}
