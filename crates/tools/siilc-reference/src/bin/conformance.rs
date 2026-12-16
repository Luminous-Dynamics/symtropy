use siilc_reference::{
    compare_counter_observations, ContractError, CounterObservation, DrawMapping, EventAddress,
    Operation, Purpose,
};

struct Case {
    id: &'static str,
    passed: bool,
}

fn fixture_address() -> EventAddress {
    EventAddress {
        tenant_id: "tenant-fixture".to_owned(),
        request_id: "request-fixture".to_owned(),
        generation_id: "generation-fixture".to_owned(),
        policy_digest: [7; 32],
        process_epoch: 1,
        logical_step: 0,
        operation: Operation::TargetSample,
        purpose: Purpose::TargetSelection,
        draw_slot: 0,
    }
}

fn run() -> Vec<Case> {
    let mut cases = Vec::new();

    cases.push(Case {
        id: "valid_event_address",
        passed: fixture_address().validate().is_ok(),
    });

    let mut invalid_pair = fixture_address();
    invalid_pair.purpose = Purpose::AcceptanceDecision;
    cases.push(Case {
        id: "invalid_operation_purpose_rejected",
        passed: invalid_pair.validate() == Err(ContractError::OperationPurposeMismatch),
    });

    let previous = CounterObservation {
        process_epoch: 4,
        generated_draws: 10,
        committed_draws: 8,
    };
    let current = CounterObservation {
        process_epoch: 4,
        generated_draws: 14,
        committed_draws: 9,
    };
    let unqualified = compare_counter_observations(
        previous,
        current,
        50,
        &DrawMapping::Unqualified,
    );

    cases.push(Case {
        id: "unqualified_draw_token_mapping_not_assumed",
        passed: unqualified
            .map(|delta| !delta.token_mapping_qualified && delta.committed_draws == 1)
            .unwrap_or(false),
    });

    let regressed = CounterObservation {
        process_epoch: 4,
        generated_draws: 9,
        committed_draws: 8,
    };
    cases.push(Case {
        id: "counter_regression_rejected",
        passed: compare_counter_observations(
            previous,
            regressed,
            0,
            &DrawMapping::Unqualified,
        ) == Err(ContractError::CounterRegression),
    });

    let changed_epoch = CounterObservation {
        process_epoch: 5,
        generated_draws: 0,
        committed_draws: 0,
    };
    cases.push(Case {
        id: "process_epoch_change_rejected",
        passed: compare_counter_observations(
            previous,
            changed_epoch,
            0,
            &DrawMapping::Unqualified,
        ) == Err(ContractError::CounterEpochMismatch),
    });

    cases
}

fn main() {
    let cases = run();
    let passed = cases.iter().filter(|case| case.passed).count();
    let failed = cases.len() - passed;

    println!("{{");
    println!("  \"schema\": \"siilc-conformance-v0.1\",");
    println!("  \"passed\": {passed},");
    println!("  \"failed\": {failed},");
    println!("  \"cases\": [");
    for (index, case) in cases.iter().enumerate() {
        let comma = if index + 1 == cases.len() { "" } else { "," };
        println!(
            "    {{\"id\": \"{}\", \"status\": \"{}\"}}{}",
            case.id,
            if case.passed { "PASS" } else { "FAIL" },
            comma
        );
    }
    println!("  ]");
    println!("}}");

    if failed != 0 {
        std::process::exit(1);
    }
}
