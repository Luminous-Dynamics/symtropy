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


const DOMAIN_FIXTURE: &str = include_str!(
    "../../../../docs/research/global-resilience-observatory/GRO_PERSISTENT_SENSOR_DOMAIN_RECOVERY_SYNTHETIC_V0_1.json"
);

#[test]
fn conservative_recovery_preserves_viability_after_persistent_sensor_domain_loss() {
    let receipt = evaluate_information_state_viability_json(DOMAIN_FIXTURE.as_bytes())
        .expect("persistent sensor-domain fixture evaluates");
    assert!(!receipt.probabilities_used);
    assert!(!receipt.recommendation_authorized);
    assert_eq!(receipt.model_count, 1);
    assert_eq!(receipt.latent_model_state_pair_count, 12);
    assert_eq!(receipt.action_count, 4);

    let mode = receipt
        .observation_mode_results
        .iter()
        .find(|item| item.observation_mode_id == "persistent_domain_status")
        .expect("persistent-domain observation mode");
    assert_eq!(mode.initial_observation_belief_count, 2);
    assert_eq!(mode.viable_initial_observation_beliefs, 2);
    assert!(mode.all_initial_observation_beliefs_viable);
    assert_eq!(mode.reachable_belief_count_by_step, vec![2, 7, 8, 8]);
    assert_eq!(mode.reachable_policy_rules.len(), 17);
    assert!(mode.reachable_policy_rules.iter().any(|rule| {
        rule.step >= 1
            && rule.selected_action_id == "repair_A_conservative"
            && rule.observation_history_equivalence_class.iter().any(|pair| {
                pair.state_id == "healthy__none" || pair.state_id == "strained__none"
            })
    }));

    // Negative control: remove both repair actions and their transition rows.
    // The same initial observation groups must no longer admit a robust policy.
    let mut value: serde_json::Value =
        serde_json::from_str(DOMAIN_FIXTURE).expect("fixture JSON parses");
    value["actions"]
        .as_array_mut()
        .expect("actions array")
        .retain(|action| {
            action["action_id"] != "repair_A_conservative"
                && action["action_id"] != "repair_B_conservative"
        });
    for model in value["models"].as_array_mut().expect("models array") {
        model["transitions"]
            .as_array_mut()
            .expect("transition array")
            .retain(|transition| {
                transition["action_id"] != "repair_A_conservative"
                    && transition["action_id"] != "repair_B_conservative"
            });
    }
    let no_recovery_bytes = serde_json::to_vec(&value).expect("serialize no-recovery control");
    let no_recovery =
        evaluate_information_state_viability_json(&no_recovery_bytes).expect("negative control evaluates");
    let no_recovery_mode = &no_recovery.observation_mode_results[0];
    assert_eq!(no_recovery_mode.initial_observation_belief_count, 2);
    assert_eq!(no_recovery_mode.viable_initial_observation_beliefs, 0);
    assert!(!no_recovery_mode.all_initial_observation_beliefs_viable);
    assert_eq!(no_recovery_mode.reachable_policy_rules.len(), 0);
}
