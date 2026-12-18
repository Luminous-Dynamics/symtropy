// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

use gro_decision_evaluator::information_state::evaluate_information_state_viability_json;

const FIXTURE: &str = include_str!(
    "../../../../docs/research/global-resilience-observatory/GRO_THREE_SENSOR_FAULT_BUDGET_SYNTHETIC_V0_1.json"
);

#[test]
fn one_sensor_bit_fault_is_tolerated_but_two_faults_and_common_mode_are_not() {
    let receipt = evaluate_information_state_viability_json(FIXTURE.as_bytes())
        .expect("three-sensor fixture evaluates");
    assert!(!receipt.probabilities_used);
    assert!(!receipt.recommendation_authorized);

    let mode = |id: &str| {
        receipt
            .observation_mode_results
            .iter()
            .find(|item| item.observation_mode_id == id)
            .unwrap_or_else(|| panic!("missing observation mode {id}"))
    };

    let one_fault = mode("three_sensor_at_most_one_fault");
    assert_eq!(one_fault.initial_observation_belief_count, 8);
    assert_eq!(one_fault.viable_initial_observation_beliefs, 8);
    assert!(one_fault.all_initial_observation_beliefs_viable);
    assert_eq!(one_fault.reachable_belief_count_by_step, vec![2, 3, 4]);
    assert_eq!(one_fault.reachable_policy_rules.len(), 5);

    let two_faults = mode("three_sensor_at_most_two_faults");
    assert_eq!(two_faults.initial_observation_belief_count, 8);
    assert_eq!(two_faults.viable_initial_observation_beliefs, 0);
    assert!(!two_faults.all_initial_observation_beliefs_viable);
    assert!(two_faults.reachable_policy_rules.is_empty());

    let common_mode = mode("three_sensor_common_mode");
    assert_eq!(common_mode.initial_observation_belief_count, 2);
    assert_eq!(common_mode.viable_initial_observation_beliefs, 0);
    assert!(!common_mode.all_initial_observation_beliefs_viable);
    assert!(common_mode.reachable_policy_rules.is_empty());

    let five_sensor_two_faults = mode("five_sensor_at_most_two_faults");
    assert_eq!(five_sensor_two_faults.initial_observation_belief_count, 32);
    assert_eq!(five_sensor_two_faults.viable_initial_observation_beliefs, 32);
    assert!(five_sensor_two_faults.all_initial_observation_beliefs_viable);
    assert_eq!(five_sensor_two_faults.reachable_belief_count_by_step, vec![2, 3, 4]);
    assert_eq!(five_sensor_two_faults.reachable_policy_rules.len(), 5);
}
