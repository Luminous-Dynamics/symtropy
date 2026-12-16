use mobile_lifecycle_assurance::{
    ExpectedStratum, RepairStratum, energy_per_accepted_task_wh, energy_per_attempted_task_wh,
    restoration_disposition, validate_repair_ledger, validate_support_graph,
};
use serde_json::{Value, json};

fn valid_outcome() -> Value {
    json!({
        "functional_state":"restored","data_integrity_state":"verified",
        "boot_attestation_state":"verified","identity_continuity_state":"verified",
        "firmware_support_state":"supported","ingress_state":"requalified_for_declared_profile",
        "return_to_service_state":"approved_by_authorized_role","induced_damage":false
    })
}
fn component(id: &str, end: &str) -> Value {
    json!({
        "component_id":id,"role":"power_management","hardware_revision":"rev-a",
        "criticality":"security_critical","firmware_presence":"present",
        "firmware_identity":"fw-1.0","firmware_digest":format!("sha256:{}", "a".repeat(64)),
        "support_state":"contracted",
        "support_start":"2026-01-01","support_end":end,"supplier":"synthetic supplier",
        "upstream_party":"synthetic upstream","update_channel":"signed update channel",
        "vulnerability_contact":"security@example.invalid","evidence_refs":["synthetic:contract"]
    })
}
fn graph() -> Value {
    json!({
        "schema_version":"0.1","device_sku":"SYNTHETIC-01",
        "configuration_digest":format!("sha256:{}", "b".repeat(64)),"as_of":"2026-12-16",
        "expected_critical_component_ids":["ap","bms"],
        "inventory_freeze":{"source_ref":"synthetic:approved-bom",
            "manifest_digest":format!("sha256:{}", "c".repeat(64)),"frozen_at":"2026-12-15T12:00:00Z"},
        "critical_component_inventory":[component("ap","2038-01-01"),component("bms","2034-06-30")],
        "dependencies":[{"from_component_id":"ap","depends_on_component_id":"bms","dependency_kind":"power"}]
    })
}
fn attempt(id: &str, outcome: Value) -> Value {
    json!({"attempt_id":id,
        "obligation_matrix_ref":"synthetic:repair-matrix-v1",
        "obligation_matrix_digest":format!("sha256:{}", "e".repeat(64)),
        "required_checks":["data_integrity","boot_attestation","identity_continuity","firmware_support","ingress","return_to_service"],
        "stratum":{"failure_class":"battery","repair_actor_class":"owner","region":"ZA-GP","currency":"ZAR"},
        "outcome":outcome})
}
fn expected_three() -> Vec<ExpectedStratum> {
    vec![ExpectedStratum {
        stratum: RepairStratum {
            failure_class: "battery".into(),
            repair_actor_class: "owner".into(),
            region: "ZA-GP".into(),
            currency: "ZAR".into(),
        },
        expected_attempts: 3,
    }]
}

#[test]
fn support_horizon_is_earliest_critical_dependency() {
    let report = validate_support_graph(&graph());
    assert!(report.valid, "{:?}", report.errors);
    assert_eq!(report.support_horizon.as_deref(), Some("2034-06-30"));
}
#[test]
fn frozen_inventory_detects_hidden_omissions() {
    let mut input = graph();
    input["critical_component_inventory"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert!(!validate_support_graph(&input).valid);
}
#[test]
fn unknown_critical_support_fails_closed() {
    let mut input = graph();
    input["critical_component_inventory"][0]["support_state"] = json!("unknown");
    assert!(!validate_support_graph(&input).valid);
}
#[test]
fn dependency_cycle_is_rejected() {
    let mut input = graph();
    input["dependencies"] = json!([
        {"from_component_id":"ap","depends_on_component_id":"bms","dependency_kind":"power"},
        {"from_component_id":"bms","depends_on_component_id":"ap","dependency_kind":"firmware_update"}
    ]);
    assert!(!validate_support_graph(&input).valid);
}
#[test]
fn failed_and_aborted_attempts_remain_in_denominator() {
    let mut aborted = valid_outcome();
    aborted["functional_state"] = json!("not_restored");
    let mut integrity_failed = valid_outcome();
    integrity_failed["data_integrity_state"] = json!("failed");
    let rows = vec![
        attempt("r1", valid_outcome()),
        attempt("r2", aborted),
        attempt("r3", integrity_failed),
    ];
    let report = validate_repair_ledger(&expected_three(), &rows).unwrap();
    assert_eq!(report.expected_attempts, 3);
    assert_eq!(report.secure_restorations, 1);
    assert_eq!(report.not_securely_restored, 2);
}
#[test]
fn omitted_attempt_is_a_denominator_failure() {
    let rows = vec![
        attempt("r1", valid_outcome()),
        attempt("r2", valid_outcome()),
    ];
    assert!(validate_repair_ledger(&expected_three(), &rows).is_err());
}
#[test]
fn duplicate_attempt_id_is_rejected() {
    let rows = vec![
        attempt("same", valid_outcome()),
        attempt("same", valid_outcome()),
        attempt("r3", valid_outcome()),
    ];
    assert!(validate_repair_ledger(&expected_three(), &rows).is_err());
}
#[test]
fn service_unverified_ingress_is_indeterminate() {
    let mut out = valid_outcome();
    out["ingress_state"] = json!("service_unverified");
    assert_eq!(
        restoration_disposition(&attempt("r1", out)),
        "INDETERMINATE"
    );
}
#[test]
fn degraded_mitigation_remains_distinct() {
    let mut out = valid_outcome();
    out["firmware_support_state"] = json!("degraded_mitigated");
    assert_eq!(
        restoration_disposition(&attempt("r1", out)),
        "DEGRADED_MITIGATED"
    );
}
#[test]
fn failed_data_integrity_blocks_secure_restoration() {
    let mut out = valid_outcome();
    out["data_integrity_state"] = json!("failed");
    assert_eq!(
        restoration_disposition(&attempt("r1", out)),
        "NOT_SECURELY_RESTORED"
    );
}
#[test]
fn ai_energy_counts_failed_attempts() {
    assert!((energy_per_attempted_task_wh(1.0, 10).unwrap() - 0.1).abs() < 1e-12);
    assert!((energy_per_accepted_task_wh(1.0, 8).unwrap() - 0.125).abs() < 1e-12);
    assert_eq!(energy_per_attempted_task_wh(1.0, 0), None);
    assert_eq!(energy_per_attempted_task_wh(f64::NAN, 2), None);
}
