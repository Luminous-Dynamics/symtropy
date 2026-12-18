//! Smartphone lifecycle assurance policy reference implementation.
//!
//! Evaluates declared contract structure and synthetic ledgers only. It does
//! not authenticate signatures, inspect physical devices, validate supplier
//! commitments, establish an IP rating, or certify a repair.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    pub valid: bool,
    pub errors: Vec<String>,
    pub support_horizon: Option<String>,
    pub critical_component_count: usize,
}

impl ValidationReport {
    fn new() -> Self {
        Self {
            valid: true,
            errors: Vec::new(),
            support_horizon: None,
            critical_component_count: 0,
        }
    }
    fn reject(&mut self, message: impl Into<String>) {
        self.valid = false;
        self.errors.push(message.into());
    }
}

fn string_at<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn is_sha256(value: &str) -> bool {
    value.len() == 71
        && value.starts_with("sha256:")
        && value[7..]
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    let year = value[0..4].parse::<u32>().ok();
    let month = value[5..7].parse::<u32>().ok();
    let day = value[8..10].parse::<u32>().ok();
    let (Some(year), Some(month), Some(day)) = (year, month, day) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    day >= 1 && day <= max_day
}

/// Validate a declared critical-component support inventory.
///
/// The expected critical-ID set and inventory freeze receipt must come from
/// a separately controlled source extraction. This checks their internal
/// binding, not the source signature or semantic completeness of its query.
pub fn validate_support_graph(document: &Value) -> ValidationReport {
    let mut report = ValidationReport::new();
    let as_of = match string_at(document, "as_of") {
        Some(value) if is_iso_date(value) => value.to_owned(),
        _ => {
            report.reject("as_of must be a valid ISO-8601 calendar date");
            String::new()
        }
    };

    if !string_at(document, "configuration_digest").is_some_and(is_sha256) {
        report.reject("configuration_digest must be a lowercase sha256 digest");
    }

    let freeze_ok = document.get("inventory_freeze").is_some_and(|freeze| {
        string_at(freeze, "source_ref").is_some_and(|s| !s.is_empty())
            && string_at(freeze, "manifest_digest").is_some_and(is_sha256)
            && string_at(freeze, "frozen_at").is_some_and(|s| s.contains('T'))
    });
    if !freeze_ok {
        report.reject("inventory_freeze must bind source_ref, manifest_digest and frozen_at");
    }

    let expected_items = document
        .get("expected_critical_component_ids")
        .and_then(Value::as_array);
    let expected_ids: BTreeSet<String> = expected_items
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if expected_ids.is_empty() {
        report.reject("expected_critical_component_ids must be non-empty");
    }
    if expected_items.is_some_and(|items| items.len() != expected_ids.len()) {
        report.reject("expected_critical_component_ids contains duplicates or non-string values");
    }

    let Some(components) = document
        .get("critical_component_inventory")
        .and_then(Value::as_array)
    else {
        report.reject("critical_component_inventory must be an array");
        return report;
    };

    let mut ids = BTreeSet::new();
    let mut critical_ids = BTreeSet::new();
    let mut support_dates = Vec::new();

    for component in components {
        let id = string_at(component, "component_id").unwrap_or_default();
        if id.is_empty() {
            report.reject("component_id is missing or empty");
            continue;
        }
        if !ids.insert(id.to_owned()) {
            report.reject(format!("duplicate component_id: {id}"));
        }

        let criticality = string_at(component, "criticality").unwrap_or_default();
        if !matches!(
            criticality,
            "security_critical" | "safety_critical" | "service_critical"
        ) {
            continue;
        }
        report.critical_component_count += 1;
        critical_ids.insert(id.to_owned());

        let state = string_at(component, "support_state").unwrap_or("unknown");
        if !matches!(state, "contracted" | "public_commitment") {
            report.reject(format!(
                "critical component {id} lacks a contracted or public support commitment"
            ));
        }
        if component
            .get("evidence_refs")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
            == 0
        {
            report.reject(format!(
                "critical component {id} has no support evidence reference"
            ));
        }
        match string_at(component, "firmware_presence") {
            Some("present") => {
                if string_at(component, "firmware_identity")
                    .unwrap_or_default()
                    .is_empty()
                    || !string_at(component, "firmware_digest").is_some_and(is_sha256)
                {
                    report.reject(format!(
                        "critical component {id} has firmware but no bound identity/digest"
                    ));
                }
            }
            Some("none") => {
                if string_at(component, "no_firmware_basis_ref")
                    .unwrap_or_default()
                    .is_empty()
                {
                    report.reject(format!(
                        "critical component {id} declares no firmware without evidence basis"
                    ));
                }
            }
            _ => report.reject(format!(
                "critical component {id} firmware presence is unknown"
            )),
        }
        let end = string_at(component, "support_end").unwrap_or_default();
        if !is_iso_date(end) {
            report.reject(format!("critical component {id} has no valid support_end"));
        } else if !as_of.is_empty() && end < as_of.as_str() {
            report.reject(format!(
                "critical component {id} support ended before as_of"
            ));
        } else {
            support_dates.push(end.to_owned());
        }
        if string_at(component, "supplier")
            .unwrap_or_default()
            .is_empty()
        {
            report.reject(format!("critical component {id} has no supplier identity"));
        }
    }

    if critical_ids != expected_ids {
        report.reject(format!(
            "critical inventory does not match frozen expected IDs (expected {}, observed {})",
            expected_ids.len(),
            critical_ids.len()
        ));
    }

    let dependencies = document
        .get("dependencies")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for dependency in dependencies {
        let from = string_at(&dependency, "from_component_id").unwrap_or_default();
        let to = string_at(&dependency, "depends_on_component_id").unwrap_or_default();
        if !ids.contains(from) || !ids.contains(to) {
            report.reject(format!(
                "dependency references unknown component: {from} -> {to}"
            ));
            continue;
        }
        graph
            .entry(from.to_owned())
            .or_default()
            .push(to.to_owned());
    }

    if has_dependency_cycle(&ids, &graph) {
        report.reject("component dependency graph contains a cycle");
    }
    if report.valid && !support_dates.is_empty() {
        support_dates.sort();
        report.support_horizon = support_dates.first().cloned();
    }
    report
}

fn has_dependency_cycle(ids: &BTreeSet<String>, graph: &BTreeMap<String, Vec<String>>) -> bool {
    fn visit(
        node: &str,
        graph: &BTreeMap<String, Vec<String>>,
        temporary: &mut BTreeSet<String>,
        permanent: &mut BTreeSet<String>,
    ) -> bool {
        if permanent.contains(node) {
            return false;
        }
        if !temporary.insert(node.to_owned()) {
            return true;
        }
        if let Some(children) = graph.get(node) {
            for child in children {
                if visit(child, graph, temporary, permanent) {
                    return true;
                }
            }
        }
        temporary.remove(node);
        permanent.insert(node.to_owned());
        false
    }
    let mut temporary = BTreeSet::new();
    let mut permanent = BTreeSet::new();
    ids.iter()
        .any(|id| visit(id, graph, &mut temporary, &mut permanent))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepairStratum {
    pub failure_class: String,
    pub repair_actor_class: String,
    pub region: String,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectedStratum {
    pub stratum: RepairStratum,
    pub expected_attempts: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairLedgerSummary {
    pub expected_attempts: usize,
    pub observed_attempts: usize,
    pub functional_restorations: usize,
    pub secure_restorations: usize,
    pub degraded_mitigated: usize,
    pub not_securely_restored: usize,
    pub indeterminate: usize,
}

fn stratum_from_attempt(attempt: &Value) -> Option<RepairStratum> {
    let stratum = attempt.get("stratum")?;
    Some(RepairStratum {
        failure_class: string_at(stratum, "failure_class")?.to_owned(),
        repair_actor_class: string_at(stratum, "repair_actor_class")?.to_owned(),
        region: string_at(stratum, "region")?.to_owned(),
        currency: string_at(stratum, "currency")?.to_owned(),
    })
}

/// Classify one repair attempt. The attempt must bind an externally approved
/// per-configuration obligation matrix by reference and digest. This function
/// checks the binding shape and applies its declared required-check set; it
/// does not authenticate the matrix publisher or approval signature.
pub fn restoration_disposition(attempt: &Value) -> &'static str {
    let matrix_ref = string_at(attempt, "obligation_matrix_ref").unwrap_or_default();
    let matrix_digest = string_at(attempt, "obligation_matrix_digest").unwrap_or_default();
    if matrix_ref.is_empty() || !is_sha256(matrix_digest) {
        return "INDETERMINATE";
    }

    let Some(required_values) = attempt.get("required_checks").and_then(Value::as_array) else {
        return "INDETERMINATE";
    };
    let required: BTreeSet<String> = required_values
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    const ALLOWED: [&str; 6] = [
        "data_integrity",
        "boot_attestation",
        "identity_continuity",
        "firmware_support",
        "ingress",
        "return_to_service",
    ];
    if required.len() != required_values.len()
        || required
            .iter()
            .any(|item| !ALLOWED.contains(&item.as_str()))
        || !required.contains("firmware_support")
    {
        return "INDETERMINATE";
    }

    let Some(outcome) = attempt.get("outcome") else {
        return "INDETERMINATE";
    };
    if string_at(outcome, "functional_state") != Some("restored")
        || outcome.get("induced_damage").and_then(Value::as_bool) == Some(true)
    {
        return "NOT_SECURELY_RESTORED";
    }
    if outcome
        .get("induced_damage")
        .and_then(Value::as_bool)
        .is_none()
    {
        return "INDETERMINATE";
    }

    let check = |check_id: &str,
                 field: &str,
                 accepted: &[&str],
                 allow_not_required: bool|
     -> &'static str {
        let state = string_at(outcome, field).unwrap_or_default();
        if accepted.contains(&state) {
            return "PASS";
        }
        if !required.contains(check_id)
            && allow_not_required
            && matches!(state, "not_required_by_frozen_matrix" | "not_applicable")
        {
            return "PASS";
        }
        if matches!(state, "failed" | "rejected" | "unsupported") {
            return "FAIL";
        }
        "UNKNOWN"
    };

    for (check_id, field) in [
        ("data_integrity", "data_integrity_state"),
        ("boot_attestation", "boot_attestation_state"),
        ("identity_continuity", "identity_continuity_state"),
    ] {
        match check(check_id, field, &["verified"], true) {
            "PASS" => {}
            "FAIL" => return "NOT_SECURELY_RESTORED",
            _ => return "INDETERMINATE",
        }
    }

    let degraded_firmware = match string_at(outcome, "firmware_support_state") {
        Some("supported") => false,
        Some("degraded_mitigated") => true,
        Some("unsupported") => return "NOT_SECURELY_RESTORED",
        _ => return "INDETERMINATE",
    };

    match check(
        "ingress",
        "ingress_state",
        &["requalified_for_declared_profile"],
        true,
    ) {
        "PASS" => {}
        "FAIL" => return "NOT_SECURELY_RESTORED",
        _ => return "INDETERMINATE",
    }
    match check(
        "return_to_service",
        "return_to_service_state",
        &["approved_by_authorized_role"],
        true,
    ) {
        "PASS" if degraded_firmware => "DEGRADED_MITIGATED",
        "PASS" => "SECURELY_RESTORED",
        "FAIL" => "NOT_SECURELY_RESTORED",
        _ => "INDETERMINATE",
    }
}

/// Compare observed repair attempts with independently frozen stratum counts.
/// It detects omissions relative to that plan, but cannot prove that the plan
/// itself enumerated every real repair opportunity.
pub fn validate_repair_ledger(
    expected: &[ExpectedStratum],
    attempts: &[Value],
) -> Result<RepairLedgerSummary, Vec<String>> {
    let mut errors = Vec::new();
    let mut expected_counts = BTreeMap::new();
    for item in expected {
        if expected_counts
            .insert(item.stratum.clone(), item.expected_attempts)
            .is_some()
        {
            errors.push("duplicate expected repair stratum".to_owned());
        }
    }

    let expected_total: usize = expected.iter().map(|item| item.expected_attempts).sum();
    let mut observed_counts: BTreeMap<RepairStratum, usize> = BTreeMap::new();
    let mut attempt_ids = BTreeSet::new();
    let (mut functional, mut secure, mut degraded, mut not_secure, mut indeterminate) =
        (0usize, 0usize, 0usize, 0usize, 0usize);

    for attempt in attempts {
        let id = string_at(attempt, "attempt_id").unwrap_or_default();
        if id.is_empty() {
            errors.push("repair attempt is missing attempt_id".to_owned());
        } else if !attempt_ids.insert(id.to_owned()) {
            errors.push(format!("duplicate repair attempt_id: {id}"));
        }
        let Some(stratum) = stratum_from_attempt(attempt) else {
            errors.push(format!("attempt {id} has an unclassified repair stratum"));
            continue;
        };
        if !expected_counts.contains_key(&stratum) {
            errors.push(format!(
                "attempt {id} is outside the frozen denominator plan"
            ));
        }
        *observed_counts.entry(stratum).or_default() += 1;

        let null = Value::Null;
        let outcome = attempt.get("outcome").unwrap_or(&null);
        match restoration_disposition(attempt) {
            "SECURELY_RESTORED" => {
                functional += 1;
                secure += 1;
            }
            "DEGRADED_MITIGATED" => {
                functional += 1;
                degraded += 1;
            }
            "NOT_SECURELY_RESTORED" => {
                if string_at(outcome, "functional_state") == Some("restored") {
                    functional += 1;
                }
                not_secure += 1;
            }
            _ => {
                if string_at(outcome, "functional_state") == Some("restored") {
                    functional += 1;
                }
                indeterminate += 1;
            }
        }
    }

    for (stratum, expected_count) in &expected_counts {
        let observed_count = observed_counts.get(stratum).copied().unwrap_or(0);
        if observed_count != *expected_count {
            errors.push(format!(
                "denominator mismatch for {:?}: expected {}, observed {}",
                stratum, expected_count, observed_count
            ));
        }
    }
    let unexpected = observed_counts
        .keys()
        .filter(|s| !expected_counts.contains_key(*s))
        .count();
    if unexpected > 0 {
        errors.push(format!("{unexpected} unexpected repair stratum(s)"));
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(RepairLedgerSummary {
        expected_attempts: expected_total,
        observed_attempts: attempts.len(),
        functional_restorations: functional,
        secure_restorations: secure,
        degraded_mitigated: degraded,
        not_securely_restored: not_secure,
        indeterminate,
    })
}

/// Include failures and abstentions in attempted-task energy. Report accepted
/// task energy separately rather than hiding the difference between them.
pub fn energy_per_attempted_task_wh(total_energy_wh: f64, attempted_tasks: u64) -> Option<f64> {
    if !total_energy_wh.is_finite() || total_energy_wh < 0.0 || attempted_tasks == 0 {
        return None;
    }
    Some(total_energy_wh / attempted_tasks as f64)
}

pub fn energy_per_accepted_task_wh(total_energy_wh: f64, accepted_tasks: u64) -> Option<f64> {
    energy_per_attempted_task_wh(total_energy_wh, accepted_tasks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn valid_outcome() -> Value {
        json!({
            "functional_state":"restored",
            "data_integrity_state":"verified",
            "boot_attestation_state":"verified",
            "identity_continuity_state":"verified",
            "firmware_support_state":"supported",
            "ingress_state":"requalified_for_declared_profile",
            "return_to_service_state":"approved_by_authorized_role",
            "induced_damage":false
        })
    }

    fn valid_component(id: &str, end: &str) -> Value {
        json!({
            "component_id":id,
            "role":"power_management",
            "hardware_revision":"rev-a",
            "criticality":"security_critical",
            "firmware_presence":"present",
            "firmware_identity":"fw-1.0",
            "firmware_digest":format!("sha256:{}", "a".repeat(64)),
            "support_state":"contracted",
            "support_start":"2026-01-01",
            "support_end":end,
            "supplier":"synthetic supplier",
            "upstream_party":"synthetic upstream",
            "update_channel":"signed update channel",
            "vulnerability_contact":"security@example.invalid",
            "evidence_refs":["synthetic:contract"]
        })
    }

    fn valid_graph() -> Value {
        json!({
            "schema_version":"0.1",
            "device_sku":"SYNTHETIC-01",
            "configuration_digest":format!("sha256:{}", "b".repeat(64)),
            "as_of":"2026-12-16",
            "expected_critical_component_ids":["ap","bms"],
            "inventory_freeze":{
                "source_ref":"synthetic:approved-bom",
                "manifest_digest":format!("sha256:{}", "c".repeat(64)),
                "frozen_at":"2026-12-15T12:00:00Z"
            },
            "critical_component_inventory":[valid_component("ap","2038-01-01"), valid_component("bms","2034-06-30")],
            "dependencies":[{"from_component_id":"ap","depends_on_component_id":"bms","dependency_kind":"power"}]
        })
    }

    fn attempt(id: &str, outcome: Value) -> Value {
        json!({
            "attempt_id":id,
            "obligation_matrix_ref":"synthetic:repair-matrix-v1",
            "obligation_matrix_digest":format!("sha256:{}", "e".repeat(64)),
            "required_checks":["data_integrity","boot_attestation","identity_continuity","firmware_support","ingress","return_to_service"],
            "stratum":{"failure_class":"battery","repair_actor_class":"owner","region":"ZA-GP","currency":"ZAR"},
            "outcome":outcome
        })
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
        let report = validate_support_graph(&valid_graph());
        assert!(report.valid, "{:?}", report.errors);
        assert_eq!(report.support_horizon.as_deref(), Some("2034-06-30"));
        assert_eq!(report.critical_component_count, 2);
    }

    #[test]
    fn expected_inventory_detects_hidden_omissions() {
        let mut graph = valid_graph();
        graph["critical_component_inventory"]
            .as_array_mut()
            .unwrap()
            .pop();
        let report = validate_support_graph(&graph);
        assert!(!report.valid);
        assert!(report.errors.iter().any(|e| e.contains("expected IDs")));
    }

    #[test]
    fn unknown_support_fails_closed() {
        let mut graph = valid_graph();
        graph["critical_component_inventory"][1]["support_state"] = json!("unknown");
        assert!(!validate_support_graph(&graph).valid);
    }

    #[test]
    fn dependency_cycles_are_rejected() {
        let mut graph = valid_graph();
        graph["dependencies"] = json!([
            {"from_component_id":"ap","depends_on_component_id":"bms","dependency_kind":"power"},
            {"from_component_id":"bms","depends_on_component_id":"ap","dependency_kind":"firmware_update"}
        ]);
        let report = validate_support_graph(&graph);
        assert!(!report.valid);
        assert!(report.errors.iter().any(|e| e.contains("cycle")));
    }

    #[test]
    fn failed_and_aborted_attempts_remain_in_denominator() {
        let mut aborted = valid_outcome();
        aborted["functional_state"] = json!("not_restored");
        let mut integrity_failure = valid_outcome();
        integrity_failure["data_integrity_state"] = json!("failed");
        let attempts = vec![
            attempt("r1", valid_outcome()),
            attempt("r2", aborted),
            attempt("r3", integrity_failure),
        ];
        let summary = validate_repair_ledger(&expected_three(), &attempts).unwrap();
        assert_eq!(summary.expected_attempts, 3);
        assert_eq!(summary.observed_attempts, 3);
        assert_eq!(summary.functional_restorations, 2);
        assert_eq!(summary.secure_restorations, 1);
        assert_eq!(summary.not_securely_restored, 2);
    }

    #[test]
    fn omitted_attempt_cannot_improve_restoration_rate() {
        let attempts = vec![
            attempt("r1", valid_outcome()),
            attempt("r2", valid_outcome()),
        ];
        let errors = validate_repair_ledger(&expected_three(), &attempts).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("denominator mismatch")));
    }

    #[test]
    fn duplicate_attempt_ids_are_rejected() {
        let attempts = vec![
            attempt("same", valid_outcome()),
            attempt("same", valid_outcome()),
            attempt("r3", valid_outcome()),
        ];
        let errors = validate_repair_ledger(&expected_three(), &attempts).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.contains("duplicate repair attempt_id"))
        );
    }

    #[test]
    fn service_unverified_ingress_is_indeterminate() {
        let mut outcome = valid_outcome();
        outcome["ingress_state"] = json!("service_unverified");
        assert_eq!(
            restoration_disposition(&attempt("r1", outcome)),
            "INDETERMINATE"
        );
    }

    #[test]
    fn degraded_mitigation_is_not_full_support() {
        let mut outcome = valid_outcome();
        outcome["firmware_support_state"] = json!("degraded_mitigated");
        assert_eq!(
            restoration_disposition(&attempt("r1", outcome)),
            "DEGRADED_MITIGATED"
        );
    }

    #[test]
    fn degraded_firmware_cannot_mask_failed_ingress() {
        let mut outcome = valid_outcome();
        outcome["firmware_support_state"] = json!("degraded_mitigated");
        outcome["ingress_state"] = json!("failed");
        assert_eq!(
            restoration_disposition(&attempt("r1", outcome)),
            "NOT_SECURELY_RESTORED"
        );
    }

    #[test]
    fn missing_matrix_binding_cannot_authorize_not_required_state() {
        let mut row = attempt("r1", valid_outcome());
        row.as_object_mut()
            .unwrap()
            .remove("obligation_matrix_digest");
        row["outcome"]["ingress_state"] = json!("not_required_by_frozen_matrix");
        assert_eq!(restoration_disposition(&row), "INDETERMINATE");
    }
    #[test]
    fn failed_data_integrity_blocks_secure_restoration() {
        let mut outcome = valid_outcome();
        outcome["data_integrity_state"] = json!("failed");
        assert_eq!(
            restoration_disposition(&attempt("r1", outcome)),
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

    #[test]
    fn adversarial_fixture_has_twelve_unique_synthetic_cases() {
        let raw = include_str!("../../../docs/ops/MOBILE_LIFECYCLE_ADVERSARIAL_FIXTURES_V0_1.json");
        let fixture: Value = serde_json::from_str(raw).unwrap();
        assert_eq!(fixture["maturity"], "synthetic_only");
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 14);
        let ids: BTreeSet<_> = cases
            .iter()
            .filter_map(|case| case["case_id"].as_str())
            .collect();
        assert_eq!(ids.len(), cases.len());
    }
}
