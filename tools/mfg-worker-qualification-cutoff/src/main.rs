use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::process::ExitCode;

const CASE_JSON: &str =
    include_str!("../../../fixtures/manufacturing/mfg_worker_qualification_cutoff_case_v0_1.json");
const ANSWERS_JSON: &str = include_str!(
    "../../../fixtures/manufacturing/mfg_worker_qualification_cutoff_answers_v0_1.json"
);
const CASE_SCHEMA_JSON: &str = include_str!(
    "../../../schemas/manufacturing/mfg_worker_qualification_cutoff_case_v0_1.schema.json"
);
const ANSWERS_SCHEMA_JSON: &str = include_str!(
    "../../../schemas/manufacturing/mfg_worker_qualification_cutoff_answers_v0_1.schema.json"
);

fn fail(message: impl Into<String>) -> String {
    message.into()
}

fn validate_schema(instance: &serde_json::Value, schema_source: &str) -> Result<(), String> {
    let schema: serde_json::Value = serde_json::from_str(schema_source)
        .map_err(|error| fail(format!("schema_parse:{error}")))?;
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .map_err(|error| fail(format!("schema_compile:{error}")))?;
    validator
        .validate(instance)
        .map_err(|error| fail(format!("schema_validation:{error}")))
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Scope {
    worker_id: String,
    skill_id: String,
    capability_revision: String,
    product_family_id: String,
    product_revision: String,
    process_id: String,
    operation_scope_id: String,
    site_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct QualificationReceipt {
    receipt_id: String,
    source_owner_id: String,
    source_id: String,
    scope: Scope,
    effective_from_tick: u64,
    effective_until_tick: u64,
    observed_epoch: u64,
    disposition: ReceiptDisposition,
    supersedes_receipt_id: Option<String>,
    evidence_sha256: String,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum ReceiptDisposition {
    Admitted,
    Unknown,
    Conflicted,
    Revoked,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct EligibilityRequest {
    request_id: String,
    scope: Scope,
    operation_start_tick: u64,
    operation_end_tick: u64,
    decision_cut_epoch: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(rename = "$schema")]
    json_schema: String,
    schema_id: String,
    benchmark_id: String,
    evidence_class: String,
    receipt_count: usize,
    request_count: usize,
    receipts: Vec<QualificationReceipt>,
    requests: Vec<EligibilityRequest>,
    claim_ceiling: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct EligibilityResult {
    request_id: String,
    eligible: bool,
    reason_code: String,
    active_receipt_ids: Vec<String>,
    supporting_receipt_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct KnownAnswer {
    request_id: String,
    eligible: bool,
    reason_code: String,
    active_receipt_ids: Vec<String>,
    supporting_receipt_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct KnownAnswerFile {
    #[serde(rename = "$schema")]
    json_schema: String,
    schema_id: String,
    benchmark_id: String,
    evidence_class: String,
    answer_count: usize,
    answers: Vec<KnownAnswer>,
    claim_ceiling: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct Report {
    benchmark_id: String,
    evaluator_version: &'static str,
    evidence_class: String,
    request_count: usize,
    eligible_request_count: usize,
    ineligible_request_count: usize,
    results: Vec<EligibilityResult>,
    real_worker_credentials_verified: bool,
    production_release_authorized: bool,
    machine_commands_issued: bool,
    claim_ceiling: String,
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn validate_case(case: &Case) -> Result<(), String> {
    if case.json_schema != "https://json-schema.org/draft/2020-12/schema"
        || case.schema_id != "mfg-worker-qualification-cutoff-case-v0.1"
        || case.benchmark_id != "MFG-WORKER-QUALIFICATION-CUTOFF-001"
        || case.evidence_class != "synthetic_offline"
        || case.claim_ceiling.trim().is_empty()
        || case.receipt_count != case.receipts.len()
        || case.request_count != case.requests.len()
        || case.request_count == 0
    {
        return Err(fail("qualification_case_metadata_or_counts_invalid"));
    }

    let mut receipts_by_id: HashMap<&str, &QualificationReceipt> = HashMap::new();
    for receipt in &case.receipts {
        if receipt.receipt_id.trim().is_empty()
            || receipt.source_owner_id.trim().is_empty()
            || receipt.source_id.trim().is_empty()
            || receipt.effective_from_tick >= receipt.effective_until_tick
            || !is_sha256(&receipt.evidence_sha256)
            || receipts_by_id
                .insert(receipt.receipt_id.as_str(), receipt)
                .is_some()
        {
            return Err(fail(
                "qualification_receipt_identity_scope_or_validity_invalid",
            ));
        }
        let scope = &receipt.scope;
        if [
            scope.worker_id.as_str(),
            scope.skill_id.as_str(),
            scope.capability_revision.as_str(),
            scope.product_family_id.as_str(),
            scope.product_revision.as_str(),
            scope.process_id.as_str(),
            scope.operation_scope_id.as_str(),
            scope.site_id.as_str(),
        ]
        .iter()
        .any(|value| value.trim().is_empty())
        {
            return Err(fail("qualification_receipt_scope_incomplete"));
        }
        match (receipt.disposition, receipt.supersedes_receipt_id.as_ref()) {
            (ReceiptDisposition::Admitted | ReceiptDisposition::Revoked, Some(target))
                if target != &receipt.receipt_id => {}
            (ReceiptDisposition::Unknown | ReceiptDisposition::Conflicted, None) => {}
            (ReceiptDisposition::Admitted | ReceiptDisposition::Revoked, None) => {}
            _ => return Err(fail("qualification_supersession_disposition_invalid")),
        }
    }

    let mut superseded_targets = HashSet::new();
    for receipt in &case.receipts {
        if let Some(target_id) = receipt.supersedes_receipt_id.as_deref() {
            let target = receipts_by_id
                .get(target_id)
                .ok_or_else(|| fail("qualification_supersession_target_missing"))?;
            if target.scope != receipt.scope
                || target.source_owner_id != receipt.source_owner_id
                || target.observed_epoch > receipt.observed_epoch
                || !superseded_targets.insert(target_id)
            {
                return Err(fail(
                    "qualification_supersession_scope_order_or_fanout_invalid",
                ));
            }
        }
    }

    // Reject cycles in the single-parent supersession graph.
    for receipt in &case.receipts {
        let mut visited = HashSet::new();
        let mut current = receipt;
        while let Some(parent_id) = current.supersedes_receipt_id.as_deref() {
            if !visited.insert(current.receipt_id.as_str()) {
                return Err(fail("qualification_supersession_cycle"));
            }
            current = receipts_by_id
                .get(parent_id)
                .ok_or_else(|| fail("qualification_supersession_target_missing"))?;
        }
    }

    let mut request_ids = HashSet::new();
    for request in &case.requests {
        if request.request_id.trim().is_empty()
            || !request_ids.insert(request.request_id.as_str())
            || request.operation_start_tick >= request.operation_end_tick
        {
            return Err(fail("qualification_request_identity_or_interval_invalid"));
        }
        let scope = &request.scope;
        if [
            scope.worker_id.as_str(),
            scope.skill_id.as_str(),
            scope.capability_revision.as_str(),
            scope.product_family_id.as_str(),
            scope.product_revision.as_str(),
            scope.process_id.as_str(),
            scope.operation_scope_id.as_str(),
            scope.site_id.as_str(),
        ]
        .iter()
        .any(|value| value.trim().is_empty())
        {
            return Err(fail("qualification_request_scope_incomplete"));
        }
    }
    Ok(())
}

fn evaluate_request(
    request: &EligibilityRequest,
    receipts: &[QualificationReceipt],
) -> EligibilityResult {
    let visible: Vec<&QualificationReceipt> = receipts
        .iter()
        .filter(|receipt| {
            receipt.scope == request.scope
                && receipt.observed_epoch <= request.decision_cut_epoch
                && receipt.effective_from_tick < request.operation_end_tick
                && request.operation_start_tick < receipt.effective_until_tick
        })
        .collect();

    let mut superseded_ids: HashSet<&str> = HashSet::new();
    for receipt in &visible {
        if matches!(
            receipt.disposition,
            ReceiptDisposition::Admitted | ReceiptDisposition::Revoked
        ) && let Some(target_id) = receipt.supersedes_receipt_id.as_deref()
        {
            superseded_ids.insert(target_id);
        }
    }
    let mut active: Vec<&QualificationReceipt> = visible
        .into_iter()
        .filter(|receipt| !superseded_ids.contains(receipt.receipt_id.as_str()))
        .collect();
    active.sort_by(|left, right| left.receipt_id.cmp(&right.receipt_id));

    let active_receipt_ids: Vec<String> = active
        .iter()
        .map(|receipt| receipt.receipt_id.clone())
        .collect();

    let make_result = |eligible: bool, reason_code: &str, supporting_receipt_ids: Vec<String>| {
        EligibilityResult {
            request_id: request.request_id.clone(),
            eligible,
            reason_code: reason_code.to_owned(),
            active_receipt_ids: active_receipt_ids.clone(),
            supporting_receipt_ids,
        }
    };

    if active.is_empty() {
        return make_result(false, "NO_VISIBLE_OR_ACTIVE_RECEIPT", Vec::new());
    }
    if active
        .iter()
        .any(|receipt| receipt.disposition == ReceiptDisposition::Conflicted)
    {
        return make_result(false, "VISIBLE_CONFLICT", Vec::new());
    }
    if active
        .iter()
        .any(|receipt| receipt.disposition == ReceiptDisposition::Unknown)
    {
        return make_result(false, "VISIBLE_UNKNOWN", Vec::new());
    }
    if active
        .iter()
        .any(|receipt| receipt.disposition == ReceiptDisposition::Revoked)
    {
        return make_result(false, "VISIBLE_REVOKED", Vec::new());
    }

    let mut supporting_evidence_digests = HashSet::new();
    let supporting: Vec<String> = active
        .iter()
        .filter(|receipt| {
            receipt.disposition == ReceiptDisposition::Admitted
                && receipt.effective_from_tick <= request.operation_start_tick
                && request.operation_end_tick <= receipt.effective_until_tick
                && supporting_evidence_digests.insert(receipt.evidence_sha256.as_str())
        })
        .map(|receipt| receipt.receipt_id.clone())
        .collect();
    if !supporting.is_empty() {
        return make_result(true, "ADMITTED_SCOPE_AND_INTERVAL_MATCH", supporting);
    }

    if active.iter().any(|receipt| {
        receipt.disposition == ReceiptDisposition::Admitted
            && receipt.effective_from_tick > request.operation_start_tick
    }) {
        return make_result(false, "NOT_YET_EFFECTIVE_AT_OPERATION_START", Vec::new());
    }
    if active.iter().any(|receipt| {
        receipt.disposition == ReceiptDisposition::Admitted
            && receipt.effective_until_tick < request.operation_end_tick
    }) {
        return make_result(false, "EXPIRES_DURING_OPERATION", Vec::new());
    }
    make_result(
        false,
        "VALIDITY_WINDOW_DOES_NOT_COVER_OPERATION",
        Vec::new(),
    )
}

fn evaluate(case: &Case) -> Result<Report, String> {
    validate_case(case)?;
    let mut results: Vec<EligibilityResult> = case
        .requests
        .iter()
        .map(|request| evaluate_request(request, &case.receipts))
        .collect();
    results.sort_by(|left, right| left.request_id.cmp(&right.request_id));
    let eligible_request_count = results.iter().filter(|result| result.eligible).count();

    Ok(Report {
        benchmark_id: case.benchmark_id.clone(),
        evaluator_version: "0.1.0",
        evidence_class: case.evidence_class.clone(),
        request_count: results.len(),
        eligible_request_count,
        ineligible_request_count: results.len() - eligible_request_count,
        results,
        real_worker_credentials_verified: false,
        production_release_authorized: false,
        machine_commands_issued: false,
        claim_ceiling: case.claim_ceiling.clone(),
    })
}

fn as_known_answer(result: &EligibilityResult) -> KnownAnswer {
    KnownAnswer {
        request_id: result.request_id.clone(),
        eligible: result.eligible,
        reason_code: result.reason_code.clone(),
        active_receipt_ids: result.active_receipt_ids.clone(),
        supporting_receipt_ids: result.supporting_receipt_ids.clone(),
    }
}

fn build_report() -> Result<Report, String> {
    let case_value: serde_json::Value =
        serde_json::from_str(CASE_JSON).map_err(|error| fail(format!("case_parse:{error}")))?;
    validate_schema(&case_value, CASE_SCHEMA_JSON)?;
    let case: Case = serde_json::from_value(case_value)
        .map_err(|error| fail(format!("case_deserialize:{error}")))?;
    let report = evaluate(&case)?;

    let answer_value: serde_json::Value = serde_json::from_str(ANSWERS_JSON)
        .map_err(|error| fail(format!("answers_parse:{error}")))?;
    validate_schema(&answer_value, ANSWERS_SCHEMA_JSON)?;
    let answer_file: KnownAnswerFile = serde_json::from_value(answer_value)
        .map_err(|error| fail(format!("answers_deserialize:{error}")))?;
    if answer_file.json_schema != "https://json-schema.org/draft/2020-12/schema"
        || answer_file.schema_id != "mfg-worker-qualification-cutoff-answers-v0.1"
        || answer_file.benchmark_id != case.benchmark_id
        || answer_file.evidence_class != case.evidence_class
        || answer_file.claim_ceiling.trim().is_empty()
        || answer_file.answer_count != answer_file.answers.len()
        || answer_file.answer_count != report.results.len()
    {
        return Err(fail("qualification_known_answer_metadata_invalid"));
    }

    let mut expected = answer_file.answers;
    expected.sort();
    let mut actual: Vec<KnownAnswer> = report.results.iter().map(as_known_answer).collect();
    actual.sort();
    if actual != expected {
        return Err(fail("qualification_known_answer_mismatch"));
    }
    Ok(report)
}

fn main() -> ExitCode {
    match build_report().and_then(|report| {
        serde_json::to_string_pretty(&report)
            .map_err(|error| fail(format!("report_serialize:{error}")))
    }) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mfg_worker_qualification_cutoff_failed:{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Case {
        serde_json::from_str(CASE_JSON).expect("frozen qualification fixture")
    }

    #[test]
    fn strict_schemas_and_frozen_answers_pass() {
        let report = build_report().expect("frozen qualification results");
        assert_eq!(report.request_count, 10);
        assert_eq!(report.eligible_request_count, 4);
        assert_eq!(report.ineligible_request_count, 6);
        assert!(!report.real_worker_credentials_verified);
        assert!(!report.production_release_authorized);
        assert!(!report.machine_commands_issued);
    }

    #[test]
    fn late_correction_does_not_authorize_the_prior_cut() {
        let case = fixture();
        let before = case
            .requests
            .iter()
            .find(|request| request.request_id == "REQ-A-CUT-1")
            .unwrap();
        let after = case
            .requests
            .iter()
            .find(|request| request.request_id == "REQ-A-CUT-2")
            .unwrap();
        assert_eq!(
            evaluate_request(before, &case.receipts).reason_code,
            "VISIBLE_UNKNOWN"
        );
        assert_eq!(
            evaluate_request(after, &case.receipts).reason_code,
            "ADMITTED_SCOPE_AND_INTERVAL_MATCH"
        );
    }

    #[test]
    fn future_receipt_mutation_does_not_change_earlier_eligibility() {
        let mut case = fixture();
        let request = case
            .requests
            .iter()
            .find(|request| request.request_id == "REQ-A-CUT-1")
            .unwrap()
            .clone();
        let before = evaluate_request(&request, &case.receipts);
        let correction = case
            .receipts
            .iter_mut()
            .find(|receipt| receipt.receipt_id == "Q-A-CORRECTION")
            .unwrap();
        correction.disposition = ReceiptDisposition::Revoked;
        let after = evaluate_request(&request, &case.receipts);
        assert_eq!(before, after);
    }

    #[test]
    fn wrong_worker_and_wrong_revision_do_not_transfer_qualification() {
        let report = build_report().expect("known answers");
        for request_id in ["REQ-WRONG-WORKER", "REQ-WRONG-REVISION"] {
            let result = report
                .results
                .iter()
                .find(|result| result.request_id == request_id)
                .unwrap();
            assert!(!result.eligible);
            assert_eq!(result.reason_code, "NO_VISIBLE_OR_ACTIVE_RECEIPT");
        }
    }

    #[test]
    fn conflicted_receipt_blocks_an_otherwise_admitted_scope() {
        let report = build_report().expect("known answers");
        let result = report
            .results
            .iter()
            .find(|result| result.request_id == "REQ-CONFLICT")
            .unwrap();
        assert!(!result.eligible);
        assert_eq!(result.reason_code, "VISIBLE_CONFLICT");
    }

    #[test]
    fn operation_that_outlives_qualification_is_not_eligible() {
        let report = build_report().expect("known answers");
        let result = report
            .results
            .iter()
            .find(|result| result.request_id == "REQ-EXPIRES")
            .unwrap();
        assert!(!result.eligible);
        assert_eq!(result.reason_code, "EXPIRES_DURING_OPERATION");
    }

    #[test]
    fn revocation_respects_receipt_arrival_and_effective_time() {
        let report = build_report().expect("known answers");
        let before_arrival = report
            .results
            .iter()
            .find(|result| result.request_id == "REQ-REVOKE-BEFORE")
            .unwrap();
        let historical_after_arrival = report
            .results
            .iter()
            .find(|result| result.request_id == "REQ-REVOKE-HISTORICAL")
            .unwrap();
        let overlaps_revocation = report
            .results
            .iter()
            .find(|result| result.request_id == "REQ-REVOKE-DURING")
            .unwrap();
        let after_effective_time = report
            .results
            .iter()
            .find(|result| result.request_id == "REQ-REVOKE-AFTER")
            .unwrap();

        assert!(before_arrival.eligible);
        assert!(historical_after_arrival.eligible);
        assert!(!overlaps_revocation.eligible);
        assert_eq!(overlaps_revocation.reason_code, "VISIBLE_REVOKED");
        assert!(!after_effective_time.eligible);
        assert_eq!(after_effective_time.reason_code, "VISIBLE_REVOKED");
    }

    #[test]
    fn serialization_order_does_not_change_results() {
        let mut case = fixture();
        let expected = evaluate(&case).expect("original case");
        case.receipts.reverse();
        case.requests.reverse();
        let actual = evaluate(&case).expect("permuted case");
        assert_eq!(actual, expected);
    }

    #[test]
    fn duplicate_receipt_ids_fail_closed() {
        let mut case = fixture();
        case.receipts[1].receipt_id = case.receipts[0].receipt_id.clone();
        assert_eq!(
            validate_case(&case),
            Err("qualification_receipt_identity_scope_or_validity_invalid".to_owned())
        );
    }

    #[test]
    fn supersession_cannot_cross_source_owner_without_delegation() {
        let mut case = fixture();
        case.receipts[1].source_owner_id = "UNAUTHORIZED-OTHER-OWNER".to_owned();
        assert_eq!(
            validate_case(&case),
            Err("qualification_supersession_scope_order_or_fanout_invalid".to_owned())
        );
    }

    #[test]
    fn identical_evidence_digests_do_not_count_as_independent_support() {
        let case = fixture();
        let request = case
            .requests
            .iter()
            .find(|request| request.request_id == "REQ-VALID")
            .unwrap();
        let result = evaluate_request(request, &case.receipts);
        assert!(result.eligible);
        assert_eq!(result.supporting_receipt_ids, vec!["Q-C-VALID".to_owned()]);
        assert_eq!(result.active_receipt_ids.len(), 2);
    }

    #[test]
    fn supersession_cannot_cross_qualification_scope() {
        let mut case = fixture();
        let source_scope = case.receipts[1].scope.clone();
        case.receipts[1].scope.product_revision = "REV-WRONG".to_owned();
        assert_ne!(source_scope, case.receipts[1].scope);
        assert_eq!(
            validate_case(&case),
            Err("qualification_supersession_scope_order_or_fanout_invalid".to_owned())
        );
    }
}
