use symtropy_fusion_assurance::{
    cost_per_net_mwh_usd, evaluate_annual_energy, evaluate_evsi,
    evaluate_weighted_ensemble, two_channel_mission_reliability_no_repair,
    DecisionProblem, Experiment, ExperimentOutcome, PulsedPlantInputs,
    WeightedScenario,
};

fn base_input() -> PulsedPlantInputs {
    PulsedPlantInputs {
        fusion_yield_mj_per_success: 100.0,
        target_energy_mj_per_attempt: 10.0,
        success_probability: 0.8,
        thermal_capture_fraction: 0.9,
        thermal_to_electric_efficiency: 0.4,
        grid_export_efficiency: 1.0,
        driver_wall_plug_efficiency: 0.5,
        target_factory_kwh_per_attempt: 5.0,
        other_process_kwh_per_attempt: 0.0,
        firing_rate_hz: 1.0,
        uptime_fraction: 0.5,
        online_auxiliary_mwe: 5.0,
        offline_auxiliary_mwe: 1.0,
    }
}

#[test]
fn energy_balance_charges_failed_attempts_and_offline_auxiliaries() {
    let result = evaluate_annual_energy(&base_input()).unwrap();
    assert!((result.annual_attempts - 15_768_000.0).abs() < 1.0e-6);
    assert!((result.conditional_target_gain - 10.0).abs() < 1.0e-12);
    assert!((result.expected_target_gain_per_attempt - 8.0).abs() < 1.0e-12);
    assert!((result.gross_electric_generation_mwh - 126_144.0).abs() < 1.0e-6);
    assert!((result.driver_electricity_mwh - 87_600.0).abs() < 1.0e-6);
    assert!((result.target_factory_electricity_mwh - 78_840.0).abs() < 1.0e-6);
    assert!((result.online_auxiliary_electricity_mwh - 21_900.0).abs() < 1.0e-6);
    assert!((result.offline_auxiliary_electricity_mwh - 4_380.0).abs() < 1.0e-6);
    assert!((result.net_grid_export_mwh + 66_576.0).abs() < 1.0e-6);
}

#[test]
fn higher_yield_case_can_become_net_export_positive() {
    let mut input = base_input();
    input.fusion_yield_mj_per_success = 500.0;
    let result = evaluate_annual_energy(&input).unwrap();
    assert!(result.net_grid_export_mwh > 0.0);
    assert!((result.net_grid_export_mwh - 438_000.0).abs() < 1.0e-6);
}

#[test]
fn lcoe_is_not_reported_for_zero_or_negative_net_export() {
    assert_eq!(cost_per_net_mwh_usd(1_000_000.0, 0.0).unwrap(), None);
    assert_eq!(cost_per_net_mwh_usd(1_000_000.0, -1.0).unwrap(), None);
    assert_eq!(cost_per_net_mwh_usd(1_000_000.0, 500_000.0).unwrap(), Some(2.0));
}

#[test]
fn weighted_ensemble_reports_lower_tail_and_positive_export_probability() {
    let mut low = base_input();
    low.fusion_yield_mj_per_success = 100.0;
    let mut high = base_input();
    high.fusion_yield_mj_per_success = 500.0;
    let result = evaluate_weighted_ensemble(&[
        WeightedScenario { weight: 0.25, input: low },
        WeightedScenario { weight: 0.75, input: high },
    ]).unwrap();

    assert!((result.positive_export_probability - 0.75).abs() < 1.0e-12);
    assert!(result.p05_net_export_mwh < 0.0);
    assert!(result.p95_net_export_mwh > 0.0);
    assert!(result.cvar05_net_export_mwh < 0.0);
}

#[test]
fn weighted_cvar_uses_fractional_mass_at_the_tail_boundary() {
    let mut low = base_input();
    low.fusion_yield_mj_per_success = 100.0;
    let mut high = base_input();
    high.fusion_yield_mj_per_success = 500.0;
    let result = evaluate_weighted_ensemble(&[
        WeightedScenario { weight: 0.02, input: low },
        WeightedScenario { weight: 0.98, input: high },
    ]).unwrap();

    let exact = (0.02 * -66_576.0 + 0.03 * 438_000.0) / 0.05;
    assert!((result.cvar05_net_export_mwh - exact).abs() < 1.0e-6);
}

#[test]
fn two_channel_reliability_has_correct_beta_boundaries() {
    let lambda = 2.0e-5;
    let hours = 1_000.0;
    let independent = two_channel_mission_reliability_no_repair(lambda, hours, 0.0).unwrap();
    let common = two_channel_mission_reliability_no_repair(lambda, hours, 1.0).unwrap();
    let q = (-lambda * hours).exp();
    assert!((independent - (2.0 * q - q * q)).abs() < 1.0e-12);
    assert!((common - q).abs() < 1.0e-12);
    assert!(independent > common);
}

#[test]
fn evsi_selects_different_actions_after_diagnostic_outcomes() {
    let problem = DecisionProblem {
        state_probabilities: vec![0.5, 0.5],
        action_utilities: vec![vec![100.0, -80.0], vec![0.0, 0.0]],
    };
    let experiment = Experiment {
        name: "diagnostic".to_string(),
        cost: 5.0,
        facility_hours: 2.0,
        outcomes: vec![
            ExperimentOutcome { label: "positive".to_string(), likelihood_by_state: vec![0.9, 0.2] },
            ExperimentOutcome { label: "negative".to_string(), likelihood_by_state: vec![0.1, 0.8] },
        ],
    };
    let result = evaluate_evsi(&problem, &experiment).unwrap();
    assert_eq!(result.prior_best_action_index, 0);
    assert_eq!(result.outcome_decisions[0].recommended_action_index, 0);
    assert_eq!(result.outcome_decisions[1].recommended_action_index, 1);
    assert!((result.gross_evsi - 27.0).abs() < 1.0e-10);
    assert!((result.net_evsi - 22.0).abs() < 1.0e-10);
    assert!((result.net_evsi_per_facility_hour - 11.0).abs() < 1.0e-10);
}

#[test]
fn invalid_probabilities_and_non_finite_energy_are_rejected() {
    let mut invalid = base_input();
    invalid.success_probability = 1.1;
    assert!(evaluate_annual_energy(&invalid).is_err());
    let mut non_finite = base_input();
    non_finite.fusion_yield_mj_per_success = f64::NAN;
    assert!(evaluate_annual_energy(&non_finite).is_err());
}

#[test]
fn empty_and_zero_weight_ensembles_fail_closed() {
    assert!(evaluate_weighted_ensemble(&[]).is_err());
    assert!(evaluate_weighted_ensemble(&[
        WeightedScenario { weight: 0.0, input: base_input() },
    ]).is_err());
}

#[test]
fn reliability_is_monotonic_in_common_cause_fraction() {
    let independent = two_channel_mission_reliability_no_repair(1.0e-4, 500.0, 0.0).unwrap();
    let mixed = two_channel_mission_reliability_no_repair(1.0e-4, 500.0, 0.4).unwrap();
    let common = two_channel_mission_reliability_no_repair(1.0e-4, 500.0, 1.0).unwrap();
    assert!(independent > mixed);
    assert!(mixed > common);
}

#[test]
fn evsi_rejects_non_normalized_outcome_likelihoods() {
    let problem = DecisionProblem {
        state_probabilities: vec![0.5, 0.5],
        action_utilities: vec![vec![1.0, -1.0], vec![0.0, 0.0]],
    };
    let experiment = Experiment {
        name: "invalid".to_string(),
        cost: 0.0,
        facility_hours: 1.0,
        outcomes: vec![ExperimentOutcome {
            label: "only-outcome".to_string(),
            likelihood_by_state: vec![0.7, 0.7],
        }],
    };
    assert!(evaluate_evsi(&problem, &experiment).is_err());
}

#[test]
fn arithmetic_overflow_is_rejected_in_energy_and_cost_results() {
    let mut input = base_input();
    input.firing_rate_hz = f64::MAX;
    assert!(evaluate_annual_energy(&input).is_err());
    assert!(cost_per_net_mwh_usd(1.0e308, 1.0e-308).is_err());
}

#[test]
fn scenario_weight_accumulation_overflow_is_rejected() {
    let mut input = base_input();
    input.fusion_yield_mj_per_success = 500.0;
    assert!(evaluate_weighted_ensemble(&[
        WeightedScenario { weight: 1.0e308, input },
        WeightedScenario { weight: 1.0e308, input },
    ]).is_err());
}


#[test]
fn evsi_rate_overflow_is_rejected() {
    let problem = DecisionProblem {
        state_probabilities: vec![0.5, 0.5],
        action_utilities: vec![vec![100.0, -80.0], vec![0.0, 0.0]],
    };
    let experiment = Experiment {
        name: "tiny-duration".to_string(),
        cost: 0.0,
        facility_hours: 1.0e-308,
        outcomes: vec![
            ExperimentOutcome { label: "positive".to_string(), likelihood_by_state: vec![0.9, 0.2] },
            ExperimentOutcome { label: "negative".to_string(), likelihood_by_state: vec![0.1, 0.8] },
        ],
    };
    assert!(evaluate_evsi(&problem, &experiment).is_err());
}
