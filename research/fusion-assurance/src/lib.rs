#![forbid(unsafe_code)]

//! Dependency-free screening models for fusion-plant engineering.
//! These are decision-support calculations, not plasma solvers or licensing tools.

pub mod circular_coil;
pub mod grad_shafranov;
pub mod rectangular_coil;
pub mod shot_conformal;
pub mod vacuum_basis;

use std::fmt;

pub const HOURS_PER_YEAR: f64 = 8_760.0;
pub const SECONDS_PER_HOUR: f64 = 3_600.0;
pub const MJ_PER_MWH: f64 = 3_600.0;

#[derive(Debug, Clone, PartialEq)]
pub enum ModelError {
    InvalidValue(&'static str),
    EmptyEnsemble,
    InvalidProbabilityDistribution(&'static str),
    DimensionMismatch(&'static str),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidValue(name) => write!(f, "invalid value: {name}"),
            Self::EmptyEnsemble => write!(f, "scenario ensemble is empty"),
            Self::InvalidProbabilityDistribution(name) => {
                write!(f, "invalid probability distribution: {name}")
            }
            Self::DimensionMismatch(name) => write!(f, "dimension mismatch: {name}"),
        }
    }
}

impl std::error::Error for ModelError {}

fn finite(name: &'static str, value: f64) -> Result<(), ModelError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ModelError::InvalidValue(name))
    }
}

fn nonnegative(name: &'static str, value: f64) -> Result<(), ModelError> {
    finite(name, value)?;
    if value >= 0.0 {
        Ok(())
    } else {
        Err(ModelError::InvalidValue(name))
    }
}

fn fraction(name: &'static str, value: f64) -> Result<(), ModelError> {
    finite(name, value)?;
    if (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(ModelError::InvalidValue(name))
    }
}

/// Annualized pulsed-plant assumptions.
///
/// Fusion yield is energy released for a successful attempt. Target energy,
/// driver electricity, target-factory electricity, and other per-attempt
/// process electricity are charged for every attempt, including failures.
/// Online auxiliaries are charged during operating hours and offline auxiliaries
/// during unavailable hours. Unmodelled loads must be entered explicitly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulsedPlantInputs {
    pub fusion_yield_mj_per_success: f64,
    pub target_energy_mj_per_attempt: f64,
    pub success_probability: f64,
    pub thermal_capture_fraction: f64,
    pub thermal_to_electric_efficiency: f64,
    pub grid_export_efficiency: f64,
    pub driver_wall_plug_efficiency: f64,
    pub target_factory_kwh_per_attempt: f64,
    pub other_process_kwh_per_attempt: f64,
    pub firing_rate_hz: f64,
    pub uptime_fraction: f64,
    pub online_auxiliary_mwe: f64,
    pub offline_auxiliary_mwe: f64,
}

impl PulsedPlantInputs {
    pub fn validate(&self) -> Result<(), ModelError> {
        nonnegative("fusion_yield_mj_per_success", self.fusion_yield_mj_per_success)?;
        nonnegative("target_energy_mj_per_attempt", self.target_energy_mj_per_attempt)?;
        fraction("success_probability", self.success_probability)?;
        fraction("thermal_capture_fraction", self.thermal_capture_fraction)?;
        fraction("thermal_to_electric_efficiency", self.thermal_to_electric_efficiency)?;
        fraction("grid_export_efficiency", self.grid_export_efficiency)?;
        fraction("driver_wall_plug_efficiency", self.driver_wall_plug_efficiency)?;
        nonnegative("target_factory_kwh_per_attempt", self.target_factory_kwh_per_attempt)?;
        nonnegative("other_process_kwh_per_attempt", self.other_process_kwh_per_attempt)?;
        nonnegative("firing_rate_hz", self.firing_rate_hz)?;
        fraction("uptime_fraction", self.uptime_fraction)?;
        nonnegative("online_auxiliary_mwe", self.online_auxiliary_mwe)?;
        nonnegative("offline_auxiliary_mwe", self.offline_auxiliary_mwe)?;

        if self.target_energy_mj_per_attempt <= 0.0 {
            return Err(ModelError::InvalidValue("target_energy_mj_per_attempt must be > 0"));
        }
        if self.driver_wall_plug_efficiency <= 0.0 {
            return Err(ModelError::InvalidValue("driver_wall_plug_efficiency must be > 0"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlantEnergyResult {
    pub annual_attempts: f64,
    pub expected_successful_attempts: f64,
    pub conditional_target_gain: f64,
    pub expected_target_gain_per_attempt: f64,
    pub gross_fusion_energy_mwh: f64,
    pub gross_electric_generation_mwh: f64,
    pub grid_delivered_generation_mwh: f64,
    pub driver_electricity_mwh: f64,
    pub target_factory_electricity_mwh: f64,
    pub other_process_electricity_mwh: f64,
    pub online_auxiliary_electricity_mwh: f64,
    pub offline_auxiliary_electricity_mwh: f64,
    pub total_electricity_consumed_mwh: f64,
    pub net_grid_export_mwh: f64,
}

/// Calculates a representative operating year. Negative net export is valid
/// output; it means these declared assumptions do not produce a net-exporting plant.
pub fn evaluate_annual_energy(
    input: &PulsedPlantInputs,
) -> Result<PlantEnergyResult, ModelError> {
    input.validate()?;

    let operating_hours = HOURS_PER_YEAR * input.uptime_fraction;
    let offline_hours = HOURS_PER_YEAR - operating_hours;
    let annual_attempts = input.firing_rate_hz * SECONDS_PER_HOUR * operating_hours;
    let expected_successful_attempts = annual_attempts * input.success_probability;

    let conditional_target_gain =
        input.fusion_yield_mj_per_success / input.target_energy_mj_per_attempt;
    let expected_target_gain_per_attempt =
        input.success_probability * conditional_target_gain;

    let gross_fusion_energy_mwh =
        expected_successful_attempts * input.fusion_yield_mj_per_success / MJ_PER_MWH;
    let gross_electric_generation_mwh = gross_fusion_energy_mwh
        * input.thermal_capture_fraction
        * input.thermal_to_electric_efficiency;
    let grid_delivered_generation_mwh =
        gross_electric_generation_mwh * input.grid_export_efficiency;

    // Driver and target manufacturing energy are charged on failed attempts too.
    let driver_electricity_mwh = annual_attempts
        * (input.target_energy_mj_per_attempt / input.driver_wall_plug_efficiency)
        / MJ_PER_MWH;
    let target_factory_electricity_mwh =
        annual_attempts * input.target_factory_kwh_per_attempt / 1_000.0;
    let other_process_electricity_mwh =
        annual_attempts * input.other_process_kwh_per_attempt / 1_000.0;
    let online_auxiliary_electricity_mwh = input.online_auxiliary_mwe * operating_hours;
    let offline_auxiliary_electricity_mwh = input.offline_auxiliary_mwe * offline_hours;

    let total_electricity_consumed_mwh = driver_electricity_mwh
        + target_factory_electricity_mwh
        + other_process_electricity_mwh
        + online_auxiliary_electricity_mwh
        + offline_auxiliary_electricity_mwh;
    let net_grid_export_mwh =
        grid_delivered_generation_mwh - total_electricity_consumed_mwh;

    let result = PlantEnergyResult {
        annual_attempts,
        expected_successful_attempts,
        conditional_target_gain,
        expected_target_gain_per_attempt,
        gross_fusion_energy_mwh,
        gross_electric_generation_mwh,
        grid_delivered_generation_mwh,
        driver_electricity_mwh,
        target_factory_electricity_mwh,
        other_process_electricity_mwh,
        online_auxiliary_electricity_mwh,
        offline_auxiliary_electricity_mwh,
        total_electricity_consumed_mwh,
        net_grid_export_mwh,
    };
    let computed = [
        result.annual_attempts,
        result.expected_successful_attempts,
        result.conditional_target_gain,
        result.expected_target_gain_per_attempt,
        result.gross_fusion_energy_mwh,
        result.gross_electric_generation_mwh,
        result.grid_delivered_generation_mwh,
        result.driver_electricity_mwh,
        result.target_factory_electricity_mwh,
        result.other_process_electricity_mwh,
        result.online_auxiliary_electricity_mwh,
        result.offline_auxiliary_electricity_mwh,
        result.total_electricity_consumed_mwh,
        result.net_grid_export_mwh,
    ];
    if computed.iter().any(|value| !value.is_finite()) {
        return Err(ModelError::InvalidValue("computed energy result overflowed"));
    }
    Ok(result)
}

/// Returns a cost-per-net-MWh quotient only for positive net export.
/// This is not a complete LCOE model; the caller supplies a properly annualized
/// whole-plant cost with explicitly declared lifecycle and financing boundaries.
pub fn cost_per_net_mwh_usd(
    annualized_total_cost_usd: f64,
    net_grid_export_mwh: f64,
) -> Result<Option<f64>, ModelError> {
    nonnegative("annualized_total_cost_usd", annualized_total_cost_usd)?;
    finite("net_grid_export_mwh", net_grid_export_mwh)?;
    if net_grid_export_mwh <= 0.0 {
        return Ok(None);
    }
    let quotient = annualized_total_cost_usd / net_grid_export_mwh;
    if !quotient.is_finite() {
        return Err(ModelError::InvalidValue("cost-per-net-MWh quotient overflowed"));
    }
    Ok(Some(quotient))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightedScenario {
    pub weight: f64,
    pub input: PulsedPlantInputs,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnergyEnsembleSummary {
    pub total_weight: f64,
    pub expected_net_export_mwh: f64,
    pub positive_export_probability: f64,
    pub p05_net_export_mwh: f64,
    pub p50_net_export_mwh: f64,
    pub p95_net_export_mwh: f64,
    pub cvar05_net_export_mwh: f64,
}

/// Evaluates explicit weighted joint scenarios. Callers must preserve known
/// dependencies by constructing coherent joint scenarios rather than
/// independently sampling correlated inputs.
pub fn evaluate_weighted_ensemble(
    scenarios: &[WeightedScenario],
) -> Result<EnergyEnsembleSummary, ModelError> {
    if scenarios.is_empty() {
        return Err(ModelError::EmptyEnsemble);
    }

    let mut values = Vec::with_capacity(scenarios.len());
    let mut total_weight = 0.0;
    let mut expected = 0.0;
    let mut positive_weight = 0.0;

    for scenario in scenarios {
        nonnegative("scenario weight", scenario.weight)?;
        if scenario.weight == 0.0 {
            continue;
        }
        let result = evaluate_annual_energy(&scenario.input)?;
        total_weight += scenario.weight;
        expected += scenario.weight * result.net_grid_export_mwh;
        if result.net_grid_export_mwh > 0.0 {
            positive_weight += scenario.weight;
        }
        if !total_weight.is_finite() || !expected.is_finite() || !positive_weight.is_finite() {
            return Err(ModelError::InvalidValue("weighted ensemble accumulation overflowed"));
        }
        values.push((result.net_grid_export_mwh, scenario.weight));
    }

    if total_weight <= 0.0 || !total_weight.is_finite() {
        return Err(ModelError::InvalidProbabilityDistribution("scenario weights"));
    }

    values.sort_by(|a, b| a.0.total_cmp(&b.0));
    let weighted_quantile = |q: f64| -> f64 {
        let threshold = q * total_weight;
        let mut cumulative = 0.0;
        for (value, weight) in &values {
            cumulative += weight;
            if cumulative + f64::EPSILON >= threshold {
                return *value;
            }
        }
        values.last().map(|v| v.0).unwrap_or(0.0)
    };

    // Lower-tail CVaR averages exactly the worst 5% probability mass,
    // fractionally consuming the boundary scenario when necessary.
    let tail_weight = 0.05 * total_weight;
    if tail_weight <= 0.0 || !tail_weight.is_finite() {
        return Err(ModelError::InvalidProbabilityDistribution("lower-tail probability mass"));
    }
    let mut remaining = tail_weight;
    let mut tail_sum = 0.0;
    for (value, weight) in &values {
        if remaining <= 0.0 {
            break;
        }
        let take = weight.min(remaining);
        tail_sum += value * take;
        remaining -= take;
    }

    Ok(EnergyEnsembleSummary {
        total_weight,
        expected_net_export_mwh: expected / total_weight,
        positive_export_probability: positive_weight / total_weight,
        p05_net_export_mwh: weighted_quantile(0.05),
        p50_net_export_mwh: weighted_quantile(0.50),
        p95_net_export_mwh: weighted_quantile(0.95),
        cvar05_net_export_mwh: tail_sum / tail_weight,
    })
}

/// Two identical, non-repairable, redundant channels with a beta-factor CCF.
///
/// Per-channel failure intensity is split into independent intensity
/// (1 - beta) * lambda and a shared shock intensity beta * lambda that disables
/// both channels. This screening model excludes repair, latent failures,
/// staggered testing, time-varying hazards and higher-order CCF.
pub fn two_channel_mission_reliability_no_repair(
    component_failure_rate_per_hour: f64,
    mission_hours: f64,
    beta: f64,
) -> Result<f64, ModelError> {
    nonnegative("component_failure_rate_per_hour", component_failure_rate_per_hour)?;
    nonnegative("mission_hours", mission_hours)?;
    fraction("beta", beta)?;

    let independent_rate = (1.0 - beta) * component_failure_rate_per_hour;
    let common_cause_rate = beta * component_failure_rate_per_hour;
    let channel_survival = (-independent_rate * mission_hours).exp();
    let at_least_one_independent_channel_survives =
        2.0 * channel_survival - channel_survival * channel_survival;
    let no_common_cause_event = (-common_cause_rate * mission_hours).exp();

    Ok((no_common_cause_event * at_least_one_independent_channel_survives)
        .clamp(0.0, 1.0))
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecisionProblem {
    pub state_probabilities: Vec<f64>,
    /// Utility by action, then by mutually exclusive state.
    pub action_utilities: Vec<Vec<f64>>,
}

impl DecisionProblem {
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.state_probabilities.is_empty() || self.action_utilities.is_empty() {
            return Err(ModelError::InvalidProbabilityDistribution("empty decision problem"));
        }
        let mut sum = 0.0;
        for probability in &self.state_probabilities {
            fraction("state probability", *probability)?;
            sum += probability;
        }
        if (sum - 1.0).abs() > 1.0e-9 {
            return Err(ModelError::InvalidProbabilityDistribution("prior state probabilities"));
        }
        for action in &self.action_utilities {
            if action.len() != self.state_probabilities.len() {
                return Err(ModelError::DimensionMismatch("action utility state count"));
            }
            for utility in action {
                finite("action utility", *utility)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExperimentOutcome {
    pub label: String,
    /// P(outcome | state), with one likelihood for every model state.
    pub likelihood_by_state: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Experiment {
    pub name: String,
    pub cost: f64,
    pub facility_hours: f64,
    pub outcomes: Vec<ExperimentOutcome>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutcomeDecision {
    pub label: String,
    pub outcome_probability: f64,
    pub posterior_state_probabilities: Vec<f64>,
    pub recommended_action_index: usize,
    pub recommended_expected_utility: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvsiResult {
    pub prior_best_action_index: usize,
    pub prior_best_expected_utility: f64,
    pub expected_post_experiment_utility: f64,
    pub gross_evsi: f64,
    pub experiment_cost: f64,
    pub net_evsi: f64,
    pub net_evsi_per_facility_hour: f64,
    pub outcome_decisions: Vec<OutcomeDecision>,
}

fn best_action(problem: &DecisionProblem, posterior: &[f64]) -> (usize, f64) {
    problem
        .action_utilities
        .iter()
        .enumerate()
        .map(|(index, utilities)| {
            let expected = utilities
                .iter()
                .zip(posterior.iter())
                .map(|(utility, probability)| utility * probability)
                .sum::<f64>();
            (index, expected)
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((0, f64::NEG_INFINITY))
}

/// Exact finite-state, one-experiment EVSI with posterior action recommendations.
/// This is not a continuous Bayesian engine or multi-stage scheduling optimizer.
pub fn evaluate_evsi(
    problem: &DecisionProblem,
    experiment: &Experiment,
) -> Result<EvsiResult, ModelError> {
    problem.validate()?;
    nonnegative("experiment cost", experiment.cost)?;
    nonnegative("experiment facility_hours", experiment.facility_hours)?;
    if experiment.facility_hours <= 0.0 || experiment.outcomes.is_empty() {
        return Err(ModelError::InvalidValue(
            "experiment must have outcomes and positive facility time",
        ));
    }

    let state_count = problem.state_probabilities.len();
    let mut likelihood_sums = vec![0.0; state_count];
    for outcome in &experiment.outcomes {
        if outcome.likelihood_by_state.len() != state_count {
            return Err(ModelError::DimensionMismatch("experiment likelihood state count"));
        }
        for (index, likelihood) in outcome.likelihood_by_state.iter().enumerate() {
            fraction("outcome likelihood", *likelihood)?;
            likelihood_sums[index] += likelihood;
        }
    }
    if likelihood_sums.iter().any(|sum| (*sum - 1.0).abs() > 1.0e-9) {
        return Err(ModelError::InvalidProbabilityDistribution(
            "outcomes must sum to one for each state",
        ));
    }

    let (prior_best_action_index, prior_best_expected_utility) =
        best_action(problem, &problem.state_probabilities);
    let mut outcome_decisions = Vec::with_capacity(experiment.outcomes.len());
    let mut expected_post_experiment_utility = 0.0;

    for outcome in &experiment.outcomes {
        let outcome_probability = problem
            .state_probabilities
            .iter()
            .zip(outcome.likelihood_by_state.iter())
            .map(|(prior, likelihood)| prior * likelihood)
            .sum::<f64>();

        if outcome_probability <= 0.0 {
            outcome_decisions.push(OutcomeDecision {
                label: outcome.label.clone(),
                outcome_probability: 0.0,
                posterior_state_probabilities: problem.state_probabilities.clone(),
                recommended_action_index: prior_best_action_index,
                recommended_expected_utility: prior_best_expected_utility,
            });
            continue;
        }

        let posterior: Vec<f64> = problem
            .state_probabilities
            .iter()
            .zip(outcome.likelihood_by_state.iter())
            .map(|(prior, likelihood)| prior * likelihood / outcome_probability)
            .collect();

        let (recommended_action_index, recommended_expected_utility) =
            best_action(problem, &posterior);
        expected_post_experiment_utility +=
            outcome_probability * recommended_expected_utility;
        if !expected_post_experiment_utility.is_finite() {
            return Err(ModelError::InvalidValue("EVSI utility accumulation overflowed"));
        }

        outcome_decisions.push(OutcomeDecision {
            label: outcome.label.clone(),
            outcome_probability,
            posterior_state_probabilities: posterior,
            recommended_action_index,
            recommended_expected_utility,
        });
    }

    let gross_evsi =
        (expected_post_experiment_utility - prior_best_expected_utility).max(0.0);
    let net_evsi = gross_evsi - experiment.cost;
    let net_evsi_per_facility_hour = net_evsi / experiment.facility_hours;
    if !gross_evsi.is_finite()
        || !net_evsi.is_finite()
        || !net_evsi_per_facility_hour.is_finite()
        || !prior_best_expected_utility.is_finite()
        || !expected_post_experiment_utility.is_finite()
    {
        return Err(ModelError::InvalidValue("EVSI result overflowed"));
    }

    Ok(EvsiResult {
        prior_best_action_index,
        prior_best_expected_utility,
        expected_post_experiment_utility,
        gross_evsi,
        experiment_cost: experiment.cost,
        net_evsi,
        net_evsi_per_facility_hour,
        outcome_decisions,
    })
}
