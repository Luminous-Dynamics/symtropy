// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{env, fs, process};

const N: usize = 2;
const AGENTS: usize = 4;
const INFO_DIM: usize = 5;
const COMMUNICATION_SCALARS: usize = 5;
const BYTES_PER_SCALAR: usize = 8;

type Vector2 = [f64; N];
type Matrix2 = [[f64; N]; N];
type Matrix4 = [[f64; AGENTS]; AGENTS];
type EvidenceVector = [f64; INFO_DIM];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    schema_version: u32,
    benchmark_id: String,
    state_dimension: usize,
    agent_count: usize,
    prior_identity: String,
    prior_mean: Vector2,
    prior_covariance: Matrix2,
    measurement_noise_model: String,
    measurement_noise_correlation_matrix: Matrix4,
    consensus_rounds: Vec<usize>,
    metropolis_rule: String,
    ci_weight_grid_step: f64,
    ci_objective: String,
    consensus_payload_scalars: usize,
    bytes_per_scalar: usize,
    agents: Vec<Agent>,
    graphs: Vec<Graph>,
    prior_mismatch_control: PriorMismatchControl,
    correlated_noise_control: CorrelatedNoiseControl,
    known_truth: Vector2,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Agent {
    agent_id: String,
    prior_identity: String,
    measurement_row: Vector2,
    measurement_variance: f64,
    measurement: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Graph {
    graph_id: String,
    adjacency: Matrix4,
    expected_connected: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PriorMismatchControl {
    agent_prior_identities: Vec<String>,
    expected_disposition: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CorrelatedNoiseControl {
    correlation_matrix: Matrix4,
    expected_disposition: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
struct Information {
    precision: Matrix2,
    information_vector: Vector2,
}

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    schema_version: u32,
    benchmark_id: String,
    state_dimension: usize,
    agent_count: usize,
    known_truth: Vector2,
    centralized_truth_error: f64,
    naive_truth_error: f64,
    prior_information: Information,
    centralized_oracle: PosteriorReceipt,
    local_posteriors: Vec<LocalPosteriorReceipt>,
    naive_posterior_sum: PosteriorReceipt,
    prior_corrected_information_sum: PosteriorReceipt,
    naive_covariance_trace_ratio: f64,
    covariance_intersection: CovarianceIntersectionReceipt,
    prior_mismatch_disposition: String,
    correlated_noise_disposition: String,
    graph_sweeps: Vec<GraphReceipt>,
    order_permutation_error: f64,
    passed: bool,
    claim_boundary: String,
}

#[derive(Debug, Serialize, PartialEq)]
struct PosteriorReceipt {
    information: Information,
    mean: Vector2,
    covariance: Matrix2,
    covariance_trace: f64,
    covariance_log_determinant: f64,
}

#[derive(Debug, Serialize, PartialEq)]
struct LocalPosteriorReceipt {
    agent_id: String,
    evidence_increment: EvidenceVector,
    posterior: PosteriorReceipt,
}

#[derive(Debug, Serialize, PartialEq)]
struct CovarianceIntersectionReceipt {
    weight_grid_step: f64,
    weights: [f64; AGENTS],
    posterior: PosteriorReceipt,
    minimum_eigenvalue_ci_minus_central: f64,
    covariance_dominates_central: bool,
    conservatism_trace_ratio: f64,
}

#[derive(Debug, Serialize, PartialEq)]
struct GraphReceipt {
    graph_id: String,
    connected: bool,
    edge_count: usize,
    consensus_rounds: Vec<ConsensusRoundReceipt>,
    passed: bool,
}

#[derive(Debug, Serialize, PartialEq)]
struct ConsensusRoundReceipt {
    rounds: usize,
    global_status: String,
    maximum_evidence_error: f64,
    maximum_estimate_error: f64,
    maximum_covariance_error: f64,
    directed_message_count: usize,
    payload_bytes: usize,
}

fn finite(value: f64, label: &str) -> Result<(), String> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{label} must be finite"))
    }
}

fn dot(left: &Vector2, right: &Vector2) -> f64 {
    left[0] * right[0] + left[1] * right[1]
}

fn trace(matrix: &Matrix2) -> f64 {
    matrix[0][0] + matrix[1][1]
}

fn determinant(matrix: &Matrix2) -> f64 {
    matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0]
}

fn inverse_spd(matrix: &Matrix2, label: &str) -> Result<Matrix2, String> {
    for value in matrix.iter().flatten() {
        finite(*value, label)?;
    }
    if (matrix[0][1] - matrix[1][0]).abs() > 1.0e-12 {
        return Err(format!("{label} must be symmetric"));
    }
    let det = determinant(matrix);
    if !det.is_finite() || matrix[0][0] <= 0.0 || matrix[1][1] <= 0.0 || det <= 0.0 {
        return Err(format!("{label} must be positive definite"));
    }
    Ok([
        [matrix[1][1] / det, -matrix[0][1] / det],
        [-matrix[1][0] / det, matrix[0][0] / det],
    ])
}

fn matrix_vector(matrix: &Matrix2, vector: &Vector2) -> Vector2 {
    [
        matrix[0][0] * vector[0] + matrix[0][1] * vector[1],
        matrix[1][0] * vector[0] + matrix[1][1] * vector[1],
    ]
}

fn information_add(left: Information, right: Information) -> Information {
    Information {
        precision: [
            [
                left.precision[0][0] + right.precision[0][0],
                left.precision[0][1] + right.precision[0][1],
            ],
            [
                left.precision[1][0] + right.precision[1][0],
                left.precision[1][1] + right.precision[1][1],
            ],
        ],
        information_vector: [
            left.information_vector[0] + right.information_vector[0],
            left.information_vector[1] + right.information_vector[1],
        ],
    }
}

fn information_subtract(left: Information, right: Information) -> Information {
    Information {
        precision: [
            [
                left.precision[0][0] - right.precision[0][0],
                left.precision[0][1] - right.precision[0][1],
            ],
            [
                left.precision[1][0] - right.precision[1][0],
                left.precision[1][1] - right.precision[1][1],
            ],
        ],
        information_vector: [
            left.information_vector[0] - right.information_vector[0],
            left.information_vector[1] - right.information_vector[1],
        ],
    }
}

fn information_scale(value: Information, scale: f64) -> Information {
    Information {
        precision: [
            [
                value.precision[0][0] * scale,
                value.precision[0][1] * scale,
            ],
            [
                value.precision[1][0] * scale,
                value.precision[1][1] * scale,
            ],
        ],
        information_vector: [
            value.information_vector[0] * scale,
            value.information_vector[1] * scale,
        ],
    }
}

fn information_to_vector(value: Information) -> EvidenceVector {
    [
        value.precision[0][0],
        0.5 * (value.precision[0][1] + value.precision[1][0]),
        value.precision[1][1],
        value.information_vector[0],
        value.information_vector[1],
    ]
}

fn vector_to_information(value: EvidenceVector) -> Information {
    Information {
        precision: [[value[0], value[1]], [value[1], value[2]]],
        information_vector: [value[3], value[4]],
    }
}

fn vector_add_scaled(
    target: &mut EvidenceVector,
    source: &EvidenceVector,
    scale: f64,
) {
    for (target_value, source_value) in target.iter_mut().zip(source.iter()) {
        *target_value += scale * *source_value;
    }
}

fn vector_error(left: &EvidenceVector, right: &EvidenceVector) -> f64 {
    left.iter()
        .zip(right.iter())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn prior_information(mean: Vector2, covariance: Matrix2) -> Result<Information, String> {
    let precision = inverse_spd(&covariance, "common prior covariance")?;
    let information_vector = matrix_vector(&precision, &mean);
    Ok(Information {
        precision,
        information_vector,
    })
}

fn evidence_increment(agent: &Agent) -> Result<Information, String> {
    finite(agent.measurement_variance, "measurement variance")?;
    finite(agent.measurement, "measurement")?;
    for value in agent.measurement_row {
        finite(value, "measurement row")?;
    }
    if agent.measurement_variance <= 0.0 {
        return Err(format!("{}: measurement variance must be positive", agent.agent_id));
    }
    let scale = 1.0 / agent.measurement_variance;
    let h = agent.measurement_row;
    Ok(Information {
        precision: [
            [scale * h[0] * h[0], scale * h[0] * h[1]],
            [scale * h[1] * h[0], scale * h[1] * h[1]],
        ],
        information_vector: [
            scale * h[0] * agent.measurement,
            scale * h[1] * agent.measurement,
        ],
    })
}

fn posterior(information: Information, label: &str) -> Result<PosteriorReceipt, String> {
    let covariance = inverse_spd(&information.precision, label)?;
    let mean = matrix_vector(&covariance, &information.information_vector);
    let det = determinant(&covariance);
    if !det.is_finite() || det <= 0.0 {
        return Err(format!("{label}: covariance determinant is invalid"));
    }
    Ok(PosteriorReceipt {
        information,
        mean,
        covariance,
        covariance_trace: trace(&covariance),
        covariance_log_determinant: det.ln(),
    })
}

fn prior_corrected_fusion(
    prior: Information,
    local: &[Information],
    prior_ids: &[String],
    required_prior_id: &str,
) -> Result<Information, String> {
    if local.len() != prior_ids.len() || local.is_empty() {
        return Err("local posterior and prior identity counts differ".into());
    }
    if prior_ids.iter().any(|identity| identity != required_prior_id) {
        return Err("PRIOR_MISMATCH: cannot subtract a prior that agents do not share".into());
    }
    let mut sum = Information {
        precision: [[0.0; N]; N],
        information_vector: [0.0; N],
    };
    for value in local {
        sum = information_add(sum, *value);
    }
    Ok(information_subtract(
        sum,
        information_scale(prior, (local.len() - 1) as f64),
    ))
}

fn validate_independent_noise(correlation: &Matrix4) -> Result<(), String> {
    for (row_index, row) in correlation.iter().enumerate() {
        for (column_index, value) in row.iter().enumerate() {
            finite(*value, "measurement noise correlation")?;
            let expected = if row_index == column_index { 1.0 } else { 0.0 };
            if (*value - expected).abs() > 1.0e-12 {
                return Err("INDEPENDENCE_ASSUMPTION_REJECTED: cross-sensor noise is correlated".into());
            }
        }
    }
    Ok(())
}

fn covariance_intersection(
    local: &[Information],
    step: f64,
) -> Result<([f64; AGENTS], Information), String> {
    if local.len() != AGENTS || !step.is_finite() || step <= 0.0 {
        return Err("invalid covariance-intersection input".into());
    }
    let grid = (1.0 / step).round() as usize;
    if grid == 0 || ((grid as f64) * step - 1.0).abs() > 1.0e-10 {
        return Err("CI weight step must divide the unit interval".into());
    }
    let mut best_score = f64::NEG_INFINITY;
    let mut best_weights = [0.0_f64; AGENTS];
    let mut best_information = local[0];

    for first in 0..=grid {
        for second in 0..=(grid - first) {
            for third in 0..=(grid - first - second) {
                let fourth = grid - first - second - third;
                let weights = [
                    first as f64 / grid as f64,
                    second as f64 / grid as f64,
                    third as f64 / grid as f64,
                    fourth as f64 / grid as f64,
                ];
                let mut fused = Information {
                    precision: [[0.0; N]; N],
                    information_vector: [0.0; N],
                };
                for (weight, local_information) in weights.iter().zip(local.iter()) {
                    fused = information_add(fused, information_scale(*local_information, *weight));
                }
                let det = determinant(&fused.precision);
                if det > 0.0 && det.is_finite() {
                    let score = det.ln();
                    if score > best_score + 1.0e-14 {
                        best_score = score;
                        best_weights = weights;
                        best_information = fused;
                    }
                }
            }
        }
    }
    if !best_score.is_finite() {
        return Err("CI did not find a positive-definite fused information matrix".into());
    }
    Ok((best_weights, best_information))
}

fn smallest_eigenvalue_symmetric(matrix: Matrix2) -> f64 {
    let center = 0.5 * (matrix[0][0] + matrix[1][1]);
    let radius = (0.25 * (matrix[0][0] - matrix[1][1]).powi(2)
        + matrix[0][1] * matrix[1][0])
        .max(0.0)
        .sqrt();
    center - radius
}

fn graph_connected(adjacency: &Matrix4) -> bool {
    let mut visited = [false; AGENTS];
    let mut stack = vec![0_usize];
    visited[0] = true;
    while let Some(node) = stack.pop() {
        for (neighbor, edge) in adjacency[node].iter().enumerate() {
            if *edge > 0.5 && !visited[neighbor] {
                visited[neighbor] = true;
                stack.push(neighbor);
            }
        }
    }
    visited.iter().all(|value| *value)
}

fn graph_edge_count(adjacency: &Matrix4) -> usize {
    let mut count = 0;
    for (row_index, row) in adjacency.iter().enumerate() {
        for value in row.iter().skip(row_index + 1) {
            if *value > 0.5 {
                count += 1;
            }
        }
    }
    count
}

fn metropolis_matrix(adjacency: &Matrix4) -> Result<Matrix4, String> {
    let mut degree = [0_usize; AGENTS];
    for (row_index, row) in adjacency.iter().enumerate() {
        for (column_index, value) in row.iter().enumerate() {
            if row_index == column_index && *value > 1.0e-12 {
                return Err("graph adjacency cannot contain self loops".into());
            }
            if (*value - adjacency[column_index][row_index]).abs() > 1.0e-12 {
                return Err("graph adjacency must be symmetric".into());
            }
            if *value > 0.5 {
                degree[row_index] += 1;
            }
        }
    }
    let mut weights = [[0.0_f64; AGENTS]; AGENTS];
    for (row, row_weights) in weights.iter_mut().enumerate() {
        for (column, weight) in row_weights.iter_mut().enumerate() {
            if adjacency[row][column] > 0.5 {
                *weight = 1.0 / (1.0 + degree[row].max(degree[column]) as f64);
            }
        }
        let off_diagonal_sum = row_weights.iter().sum::<f64>();
        row_weights[row] = 1.0 - off_diagonal_sum;
    }
    for row_weights in &weights {
        let row_sum = row_weights.iter().sum::<f64>();
        if (row_sum - 1.0).abs() > 1.0e-12 {
            return Err("Metropolis matrix is not row stochastic".into());
        }
    }
    let column_sums: Vector4 = std::array::from_fn(|column| {
        weights.iter().map(|row| row[column]).sum::<f64>()
    });
    for column_sum in column_sums {
        if (column_sum - 1.0).abs() > 1.0e-12 {
            return Err("Metropolis matrix is not column stochastic".into());
        }
    }
    Ok(weights)
}

fn consensus_states(
    adjacency: &Matrix4,
    increments: &[EvidenceVector; AGENTS],
    rounds: &[usize],
    global_sum: &EvidenceVector,
    centralized: &PosteriorReceipt,
    prior: Information,
    edge_count: usize,
    payload_scalars: usize,
    bytes_per_scalar: usize,
) -> Result<Vec<ConsensusRoundReceipt>, String> {
    let weights = metropolis_matrix(adjacency)?;
    let connected = graph_connected(adjacency);
    let maximum_round = rounds.iter().copied().max().unwrap_or(0);
    let mut states = *increments;
    let mut snapshots = Vec::with_capacity(rounds.len());

    for round in 0..=maximum_round {
        if rounds.contains(&round) {
            let mut maximum_evidence_error = 0.0_f64;
            let mut maximum_estimate_error = 0.0_f64;
            let mut maximum_covariance_error = 0.0_f64;
            for agent_state in &states {
                let total_increment = agent_state.map(|value| value * AGENTS as f64);
                maximum_evidence_error = maximum_evidence_error.max(
                    vector_error(&total_increment, global_sum),
                );
                let total_information = information_add(prior, vector_to_information(total_increment));
                let distributed_posterior = posterior(total_information, "consensus posterior")?;
                let estimate_error = dot(
                    &[
                        distributed_posterior.mean[0] - centralized.mean[0],
                        distributed_posterior.mean[1] - centralized.mean[1],
                    ],
                    &[
                        distributed_posterior.mean[0] - centralized.mean[0],
                        distributed_posterior.mean[1] - centralized.mean[1],
                    ],
                )
                .sqrt();
                maximum_estimate_error = maximum_estimate_error.max(estimate_error);
                let covariance_delta = [
                    [
                        distributed_posterior.covariance[0][0] - centralized.covariance[0][0],
                        distributed_posterior.covariance[0][1] - centralized.covariance[0][1],
                    ],
                    [
                        distributed_posterior.covariance[1][0] - centralized.covariance[1][0],
                        distributed_posterior.covariance[1][1] - centralized.covariance[1][1],
                    ],
                ];
                let covariance_error = covariance_delta
                    .iter()
                    .flatten()
                    .map(|value| value * value)
                    .sum::<f64>()
                    .sqrt();
                maximum_covariance_error = maximum_covariance_error.max(covariance_error);
            }
            snapshots.push(ConsensusRoundReceipt {
                rounds: round,
                global_status: if connected {
                    "CONNECTED_CONSENSUS".into()
                } else {
                    "NO_GLOBAL_CONSENSUS".into()
                },
                maximum_evidence_error,
                maximum_estimate_error,
                maximum_covariance_error,
                directed_message_count: 2 * edge_count * round,
                payload_bytes: 2 * edge_count * round * payload_scalars * bytes_per_scalar,
            });
        }
        if round < maximum_round {
            let mut next = [[0.0_f64; INFO_DIM]; AGENTS];
            for (row, next_row) in next.iter_mut().enumerate() {
                for (column, state) in states.iter().enumerate() {
                    vector_add_scaled(next_row, state, weights[row][column]);
                }
            }
            states = next;
        }
    }
    Ok(snapshots)
}

fn validate_fixture(fixture: &Fixture) -> Result<(), String> {
    if fixture.schema_version != 1
        || fixture.state_dimension != N
        || fixture.agent_count != AGENTS
        || fixture.agents.len() != AGENTS
    {
        return Err("unsupported distributed-consensus fixture dimensions".into());
    }
    if fixture.benchmark_id.trim().is_empty() || fixture.prior_identity.trim().is_empty() {
        return Err("benchmark and prior identities are required".into());
    }
    if fixture.measurement_noise_model
        != "independent scalar sensor noise; additive information increments valid only under this declared independence"
    {
        return Err("unsupported measurement-noise independence model".into());
    }
    if fixture.metropolis_rule
        != "w_ij=1/(1+max(degree_i,degree_j)) for edges, diagonal completes row sum to one"
    {
        return Err("unsupported consensus mixing rule".into());
    }
    if fixture.ci_objective != "maximize logdet information matrix on the four-agent simplex grid" {
        return Err("unsupported covariance-intersection objective".into());
    }
    if fixture.consensus_payload_scalars != COMMUNICATION_SCALARS
        || fixture.bytes_per_scalar != BYTES_PER_SCALAR
    {
        return Err("communication payload contract must be five float64 values".into());
    }
    if !fixture.ci_weight_grid_step.is_finite()
        || fixture.ci_weight_grid_step <= 0.0
        || ((1.0 / fixture.ci_weight_grid_step).round() * fixture.ci_weight_grid_step - 1.0).abs() > 1.0e-10
    {
        return Err("CI weight step must be positive and divide the unit interval".into());
    }
    if fixture.consensus_rounds.is_empty()
        || fixture.consensus_rounds.windows(2).any(|pair| pair[1] <= pair[0])
        || fixture.consensus_rounds[0] != 0
    {
        return Err("consensus rounds must be strictly increasing and start at zero".into());
    }
    for value in fixture.prior_mean {
        finite(value, "prior mean")?;
    }
    let _ = inverse_spd(&fixture.prior_covariance, "prior covariance")?;
    validate_independent_noise(&fixture.measurement_noise_correlation_matrix)?;
    for agent in &fixture.agents {
        if agent.agent_id.trim().is_empty() || agent.prior_identity.trim().is_empty() {
            return Err("agent and prior identities must not be empty".into());
        }
        let _ = evidence_increment(agent)?;
    }
    if fixture.graphs.is_empty() {
        return Err("at least one observer graph is required".into());
    }
    for graph in &fixture.graphs {
        if graph.graph_id.trim().is_empty() {
            return Err("graph identity must not be empty".into());
        }
        let _ = metropolis_matrix(&graph.adjacency)?;
        if graph_connected(&graph.adjacency) != graph.expected_connected {
            return Err(format!("{}: graph connectivity known answer differs", graph.graph_id));
        }
    }
    if fixture.prior_mismatch_control.agent_prior_identities.len() != AGENTS
        || fixture.prior_mismatch_control.expected_disposition != "PRIOR_MISMATCH_REJECTED"
        || !fixture
            .prior_mismatch_control
            .agent_prior_identities
            .iter()
            .any(|identity| identity != &fixture.prior_identity)
        || fixture.correlated_noise_control.expected_disposition
            != "INDEPENDENCE_ASSUMPTION_REJECTED"
    {
        return Err("invalid prior-mismatch or correlated-noise adversarial control".into());
    }
    Ok(())
}

fn evaluate(fixture: &Fixture) -> Result<Report, String> {
    validate_fixture(fixture)?;
    let prior = prior_information(fixture.prior_mean, fixture.prior_covariance)?;
    let mut evidence = Vec::with_capacity(AGENTS);
    let mut local_information = Vec::with_capacity(AGENTS);
    let mut local_posteriors = Vec::with_capacity(AGENTS);
    let mut central_information = prior;
    for agent in &fixture.agents {
        let increment = evidence_increment(agent)?;
        evidence.push(increment);
        let local = information_add(prior, increment);
        local_information.push(local);
        local_posteriors.push(LocalPosteriorReceipt {
            agent_id: agent.agent_id.clone(),
            evidence_increment: information_to_vector(increment),
            posterior: posterior(local, "local posterior")?,
        });
        central_information = information_add(central_information, increment);
    }
    let centralized = posterior(central_information, "centralized oracle")?;

    let mut naive_information = Information {
        precision: [[0.0; N]; N],
        information_vector: [0.0; N],
    };
    for local in &local_information {
        naive_information = information_add(naive_information, *local);
    }
    let naive = posterior(naive_information, "naive posterior sum")?;

    let prior_ids = fixture
        .agents
        .iter()
        .map(|agent| agent.prior_identity.clone())
        .collect::<Vec<_>>();
    let corrected_information =
        prior_corrected_fusion(prior, &local_information, &prior_ids, &fixture.prior_identity)?;
    let corrected = posterior(corrected_information, "prior-corrected fusion")?;

    let (ci_weights, ci_information) =
        covariance_intersection(&local_information, fixture.ci_weight_grid_step)?;
    let ci_posterior = posterior(ci_information, "covariance intersection")?;
    let ci_minus_central = [
        [
            ci_posterior.covariance[0][0] - centralized.covariance[0][0],
            ci_posterior.covariance[0][1] - centralized.covariance[0][1],
        ],
        [
            ci_posterior.covariance[1][0] - centralized.covariance[1][0],
            ci_posterior.covariance[1][1] - centralized.covariance[1][1],
        ],
    ];
    let ci_min_eigenvalue = smallest_eigenvalue_symmetric(ci_minus_central);
    let ci_dominates_central = ci_min_eigenvalue >= -1.0e-10;
    let ci_trace_ratio = ci_posterior.covariance_trace / centralized.covariance_trace;

    let mismatch_ids = &fixture.prior_mismatch_control.agent_prior_identities;
    let mismatch_rejected = prior_corrected_fusion(
        prior,
        &local_information,
        mismatch_ids,
        &fixture.prior_identity,
    )
    .is_err();
    let correlated_noise_rejected =
        validate_independent_noise(&fixture.correlated_noise_control.correlation_matrix).is_err();

    let global_sum = evidence
        .iter()
        .fold(Information {
            precision: [[0.0; N]; N],
            information_vector: [0.0; N],
        }, |sum, increment| information_add(sum, *increment));
    let global_evidence = information_to_vector(global_sum);
    let evidence_states: [EvidenceVector; AGENTS] =
        std::array::from_fn(|index| information_to_vector(evidence[index]));
    let mut graph_sweeps = Vec::with_capacity(fixture.graphs.len());
    let mut graphs_passed = true;
    for graph in &fixture.graphs {
        let connected = graph_connected(&graph.adjacency);
        let edge_count = graph_edge_count(&graph.adjacency);
        let sweep = consensus_states(
            &graph.adjacency,
            &evidence_states,
            &fixture.consensus_rounds,
            &global_evidence,
            &centralized,
            prior,
            edge_count,
            fixture.consensus_payload_scalars,
            fixture.bytes_per_scalar,
        )?;
        let final_receipt = sweep.last().expect("round zero always produces a receipt");
        let this_graph_passed = if connected {
            final_receipt.global_status == "CONNECTED_CONSENSUS"
                && final_receipt.maximum_evidence_error <= 1.0e-8
                && final_receipt.maximum_estimate_error <= 1.0e-8
                && final_receipt.maximum_covariance_error <= 1.0e-8
        } else {
            final_receipt.global_status == "NO_GLOBAL_CONSENSUS"
                && final_receipt.maximum_evidence_error > 1.0e-5
        };
        graphs_passed &= this_graph_passed;
        if graph.graph_id == "complete" {
            let one_round = sweep
                .iter()
                .find(|receipt| receipt.rounds == 1)
                .ok_or("complete graph requires a one-round receipt")?;
            graphs_passed &= one_round.maximum_evidence_error <= 1.0e-12;
        }
        graph_sweeps.push(GraphReceipt {
            graph_id: graph.graph_id.clone(),
            connected,
            edge_count,
            consensus_rounds: sweep,
            passed: this_graph_passed,
        });
    }

    let reversed = evidence.iter().rev().copied().fold(prior, information_add);
    let order_error = information_distance(reversed, central_information);

    let corrected_error = information_distance(corrected_information, central_information);
    let naive_trace_ratio = naive.covariance_trace / centralized.covariance_trace;
    let local_prior_identities_match =
        prior_ids.iter().all(|identity| identity == &fixture.prior_identity);
    let passed = corrected_error <= 1.0e-10
        && local_prior_identities_match
        && naive_trace_ratio < 1.0
        && ci_dominates_central
        && ci_min_eigenvalue >= -1.0e-10
        && mismatch_rejected
        && correlated_noise_rejected
        && order_error <= 1.0e-10
        && graphs_passed;

    Ok(Report {
        schema_version: 1,
        benchmark_id: fixture.benchmark_id.clone(),
        state_dimension: N,
        agent_count: AGENTS,
        known_truth: fixture.known_truth,
        centralized_truth_error: dot(
            &[
                centralized.mean[0] - fixture.known_truth[0],
                centralized.mean[1] - fixture.known_truth[1],
            ],
            &[
                centralized.mean[0] - fixture.known_truth[0],
                centralized.mean[1] - fixture.known_truth[1],
            ],
        )
        .sqrt(),
        naive_truth_error: dot(
            &[
                naive.mean[0] - fixture.known_truth[0],
                naive.mean[1] - fixture.known_truth[1],
            ],
            &[
                naive.mean[0] - fixture.known_truth[0],
                naive.mean[1] - fixture.known_truth[1],
            ],
        )
        .sqrt(),
        prior_information: prior,
        centralized_oracle: centralized,
        local_posteriors,
        naive_posterior_sum: naive,
        prior_corrected_information_sum: corrected,
        naive_covariance_trace_ratio: naive_trace_ratio,
        covariance_intersection: CovarianceIntersectionReceipt {
            weight_grid_step: fixture.ci_weight_grid_step,
            weights: ci_weights,
            posterior: ci_posterior,
            minimum_eigenvalue_ci_minus_central: ci_min_eigenvalue,
            covariance_dominates_central: ci_dominates_central,
            conservatism_trace_ratio: ci_trace_ratio,
        },
        prior_mismatch_disposition: if mismatch_rejected {
            "PRIOR_MISMATCH_REJECTED".into()
        } else {
            "UNSAFE_PRIOR_SUBTRACTION".into()
        },
        correlated_noise_disposition: if correlated_noise_rejected {
            "INDEPENDENCE_ASSUMPTION_REJECTED".into()
        } else {
            "UNSAFE_INDEPENDENT_FUSION".into()
        },
        graph_sweeps,
        order_permutation_error: order_error,
        passed,
        claim_boundary: "linear-Gaussian two-dimensional shared-prior information bookkeeping and finite-round average consensus only; not a nonlinear navigation filter, measured network latency, or flight-safety result".into(),
    })
}

fn information_distance(left: Information, right: Information) -> f64 {
    let precision_error = left
        .precision
        .iter()
        .flatten()
        .zip(right.precision.iter().flatten())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>();
    let vector_error = left
        .information_vector
        .iter()
        .zip(right.information_vector.iter())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>();
    (precision_error + vector_error).sqrt()
}

fn main() {
    let fixture_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "research/spacecraft/distributed-consensus-known-answer-v0.1.json".into());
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
                Err("one or more distributed consensus known-answer controls failed".into())
            }
        });
    if let Err(error) = result {
        eprintln!("space-distributed-consensus-bench: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!(
            "../../../research/spacecraft/distributed-consensus-known-answer-v0.1.json"
        ))
        .expect("fixture must parse")
    }

    #[test]
    fn prior_corrected_information_matches_centralized_oracle() {
        let input = fixture();
        let report = evaluate(&input).unwrap();
        assert!(report.passed);
        assert!(information_distance(
            report.centralized_oracle.information,
            report.prior_corrected_information_sum.information
        ) < 1.0e-10);
    }

    #[test]
    fn naive_local_posterior_sum_is_detected_as_overconfident() {
        let report = evaluate(&fixture()).unwrap();
        assert!(report.naive_covariance_trace_ratio < 1.0);
        assert!(report.naive_posterior_sum.covariance_trace
            < report.centralized_oracle.covariance_trace);
    }

    #[test]
    fn mismatched_prior_identity_rejects_prior_correction() {
        let input = fixture();
        let prior = prior_information(input.prior_mean, input.prior_covariance).unwrap();
        let local = input
            .agents
            .iter()
            .map(|agent| information_add(prior, evidence_increment(agent).unwrap()))
            .collect::<Vec<_>>();
        assert!(prior_corrected_fusion(
            prior,
            &local,
            &input.prior_mismatch_control.agent_prior_identities,
            &input.prior_identity,
        )
        .is_err());
    }

    #[test]
    fn correlated_measurement_noise_rejects_independent_increment_fusion() {
        let input = fixture();
        assert!(validate_independent_noise(
            &input.correlated_noise_control.correlation_matrix
        )
        .is_err());
    }

    #[test]
    fn complete_graph_reaches_exact_consensus_in_one_round() {
        let report = evaluate(&fixture()).unwrap();
        let complete = report
            .graph_sweeps
            .iter()
            .find(|graph| graph.graph_id == "complete")
            .unwrap();
        let one_round = complete
            .consensus_rounds
            .iter()
            .find(|round| round.rounds == 1)
            .unwrap();
        assert!(one_round.maximum_evidence_error <= 1.0e-12);
    }

    #[test]
    fn disconnected_graph_never_claims_global_consensus() {
        let report = evaluate(&fixture()).unwrap();
        let graph = report
            .graph_sweeps
            .iter()
            .find(|graph| graph.graph_id == "disconnected-two-pairs")
            .unwrap();
        assert!(!graph.connected);
        assert!(graph.consensus_rounds
            .iter()
            .all(|round| round.global_status == "NO_GLOBAL_CONSENSUS"));
    }

    #[test]
    fn covariance_intersection_is_conservative_for_the_fixture() {
        let report = evaluate(&fixture()).unwrap();
        assert!(report.covariance_intersection.covariance_dominates_central);
        assert!(report
            .covariance_intersection
            .minimum_eigenvalue_ci_minus_central
            >= -1.0e-10);
    }

    #[test]
    fn information_sum_is_invariant_to_agent_insertion_order() {
        let input = fixture();
        let prior = prior_information(input.prior_mean, input.prior_covariance).unwrap();
        let increments = input
            .agents
            .iter()
            .map(evidence_increment)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let forward = increments.iter().copied().fold(prior, information_add);
        let reverse = increments.iter().rev().copied().fold(prior, information_add);
        assert!(information_distance(forward, reverse) < 1.0e-10);
    }
}
