// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Cross-field semantic validation for governed GRO objective regimes.
//!
//! This module checks record consistency, version chronology, protected
//! invariant continuity and historical scoring semantics. It does not
//! authenticate signatures, establish a governing body's legal mandate,
//! validate democratic legitimacy, or perform JSON Schema validation.

use super::sha256_hex;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const EXPECTED_SCHEMA_VERSION: &str = "GRO-OBJECTIVE-REGIME-V0.1";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ObjectiveRegimeReceipt {
    pub schema_version: String,
    pub validator: String,
    pub validator_version: String,
    pub input_sha256: String,
    pub validation_layer: String,
    pub structural_schema_validation: String,
    pub signature_authentication: String,
    pub legal_authority_review: String,
    pub disposition: String,
    pub regime_id: Option<String>,
    pub regime_type: Option<String>,
    pub previous_regime_id: Option<String>,
    pub error_codes: Vec<String>,
    pub claim_limitations: Vec<String>,
}

/// Parse and semantically validate one objective-regime record.
///
/// Structural JSON Schema validation, signature authentication and legal
/// authority review are separate gates and are explicitly not performed.
pub fn validate_objective_regime_json(
    input: &[u8],
) -> Result<ObjectiveRegimeReceipt, String> {
    let regime: Value =
        serde_json::from_slice(input).map_err(|error| format!("GRO-OBJ-JSON: {error}"))?;
    let error_codes = validate_objective_regime_value(&regime);
    let disposition = if error_codes.is_empty() {
        "semantic_pass".to_string()
    } else {
        "semantic_reject".to_string()
    };

    Ok(ObjectiveRegimeReceipt {
        schema_version: "GRO-OBJECTIVE-REGIME-RECEIPT-V0.1".to_string(),
        validator: "gro-decision-evaluator::objective_regime".to_string(),
        validator_version: env!("CARGO_PKG_VERSION").to_string(),
        input_sha256: sha256_hex(input),
        validation_layer: "objective_regime_cross_field_semantics_only".to_string(),
        structural_schema_validation: "not_performed".to_string(),
        signature_authentication: "not_performed".to_string(),
        legal_authority_review: "not_performed".to_string(),
        disposition,
        regime_id: string_field(&regime, "regime_id").map(str::to_string),
        regime_type: string_field(&regime, "regime_type").map(str::to_string),
        previous_regime_id: string_field(&regime, "previous_regime_id").map(str::to_string),
        error_codes,
        claim_limitations: vec![
            "A semantic pass does not establish JSON Schema conformance.".to_string(),
            "A semantic pass does not authenticate signatures, credentials, quorum records or source references.".to_string(),
            "A semantic pass does not establish legal jurisdiction, democratic legitimacy, due process or ethical validity.".to_string(),
            "A semantic pass does not authorize an AI or optimizer to adopt or amend an objective regime.".to_string(),
            "Historical scores must remain bound to the regime actually in force at the event time.".to_string(),
        ],
    })
}

/// Return sorted, deduplicated semantic error codes for a parsed JSON value.
pub fn validate_objective_regime_value(regime: &Value) -> Vec<String> {
    let mut errors = BTreeSet::new();
    let regime_id = string_field(regime, "regime_id").unwrap_or_default();
    let regime_type = string_field(regime, "regime_type").unwrap_or_default();

    if !nonempty(regime_id)
        || !matches!(
            regime_type,
            "initial" | "preference_revision" | "protected_invariant_amendment"
        )
        || string_field(regime, "status") != Some("approved")
        || string_field(regime, "schema_version") != Some(EXPECTED_SCHEMA_VERSION)
    {
        errors.insert("GRO-OBJ-REGIME-STATUS".to_string());
    }

    let approved_at = string_field(regime, "approved_at");
    let effective_from = string_field(regime, "effective_from");
    let review_at = string_field(regime, "review_at");

    if !is_canonical_utc_timestamp(approved_at)
        || !is_canonical_utc_timestamp(effective_from)
        || compare_canonical_timestamps(effective_from, approved_at)
            == Some(std::cmp::Ordering::Less)
        || compare_canonical_timestamps(effective_from, approved_at).is_none()
    {
        errors.insert("GRO-OBJ-RETROACTIVE-EFFECTIVE-DATE".to_string());
    }

    if !is_canonical_utc_timestamp(review_at)
        || compare_canonical_timestamps(review_at, effective_from)
            != Some(std::cmp::Ordering::Greater)
    {
        errors.insert("GRO-OBJ-REVIEW-DATE".to_string());
    }

    let adoption = regime.get("adoption").unwrap_or(&Value::Null);
    if string_field(adoption, "actor_type") != Some("authorized_governing_body") {
        errors.insert("GRO-OBJ-UNAUTHORIZED-ACTOR".to_string());
    }
    if [
        "authority_ref",
        "decision_receipt_ref",
        "signature_receipt_ref",
        "quorum_ref",
        "public_record_ref",
    ]
    .iter()
    .any(|field| !nonempty(string_field(adoption, field).unwrap_or_default()))
    {
        errors.insert("GRO-OBJ-AUTHORITY-RECEIPT".to_string());
    }

    let previous_regime_id = string_field(regime, "previous_regime_id");
    if (regime_type == "initial" && previous_regime_id.is_some())
        || (regime_type != "initial"
            && (!nonempty(previous_regime_id.unwrap_or_default())
                || previous_regime_id == Some(regime_id)))
    {
        errors.insert("GRO-OBJ-PREVIOUS-REGIME".to_string());
    }

    let previous_invariants = array_field(regime, "previous_protected_invariants");
    let current_invariants = array_field(regime, "protected_invariants");

    if (regime_type == "initial" && !previous_invariants.is_empty())
        || (regime_type != "initial" && previous_invariants.is_empty())
    {
        errors.insert("GRO-OBJ-PREVIOUS-INVARIANT-REGISTRY".to_string());
    }

    let current_invariant_ids: BTreeSet<&str> = current_invariants
        .iter()
        .filter_map(|item| string_field(item, "invariant_id"))
        .collect();
    let previous_invariant_ids: BTreeSet<&str> = previous_invariants
        .iter()
        .filter_map(|item| string_field(item, "invariant_id"))
        .collect();

    if current_invariants.is_empty()
        || current_invariant_ids.len() != current_invariants.len()
        || current_invariants
            .iter()
            .any(|item| !valid_protected_invariant(item))
        || (regime_type != "initial"
            && (previous_invariant_ids.len() != previous_invariants.len()
                || previous_invariants
                    .iter()
                    .any(|item| !valid_protected_invariant(item))))
    {
        errors.insert("GRO-OBJ-PROTECTED-INVARIANT-AMENDMENT".to_string());
    }

    // An initial regime establishes the protected baseline. For later
    // regimes, compare the declared previous snapshot to the proposed set.
    // Missing previous snapshots are reported separately above and do not
    // create a misleading second "amendment missing" diagnosis.
    let protected_invariants_changed = if regime_type == "initial"
        || previous_invariants.is_empty()
        || current_invariants.is_empty()
    {
        false
    } else {
        protected_invariants_changed(previous_invariants, current_invariants)
    };

    if protected_invariants_changed {
        let amendment = regime
            .get("protected_invariant_amendment")
            .unwrap_or(&Value::Null);
        if regime_type != "protected_invariant_amendment"
            || !valid_amendment_record(amendment, approved_at, effective_from)
        {
            errors.insert("GRO-OBJ-PROTECTED-INVARIANT-AMENDMENT".to_string());
        }
    } else if regime_type == "protected_invariant_amendment" {
        errors.insert("GRO-OBJ-PROTECTED-INVARIANT-AMENDMENT".to_string());
    }

    let objectives = array_field(regime, "revisable_objectives");
    let objective_ids: BTreeSet<&str> = objectives
        .iter()
        .filter_map(|item| string_field(item, "objective_id"))
        .collect();
    if objectives.is_empty()
        || objective_ids.len() != objectives.len()
        || objectives.iter().any(|item| !valid_revisable_objective(item))
    {
        errors.insert("GRO-OBJ-REVISABLE-OBJECTIVES".to_string());
    }

    let evaluation = regime.get("evaluation").unwrap_or(&Value::Null);
    let event_time = string_field(evaluation, "event_time");
    let evaluated_at = string_field(evaluation, "evaluated_at");
    let applied_regime_id = string_field(evaluation, "applied_regime_id");

    if !nonempty(string_field(evaluation, "outcome_id").unwrap_or_default())
        || !is_canonical_utc_timestamp(event_time)
        || !is_canonical_utc_timestamp(evaluated_at)
        || !nonempty(applied_regime_id.unwrap_or_default())
        || compare_canonical_timestamps(evaluated_at, event_time)
            == Some(std::cmp::Ordering::Less)
        || compare_canonical_timestamps(evaluated_at, event_time).is_none()
    {
        errors.insert("GRO-OBJ-EVALUATION-RECEIPT".to_string());
    } else if applied_regime_id == Some(regime_id)
        && compare_canonical_timestamps(event_time, effective_from)
            == Some(std::cmp::Ordering::Less)
    {
        errors.insert("GRO-OBJ-RETROSPECTIVE-SCORING".to_string());
    }

    errors.into_iter().collect()
}

fn valid_protected_invariant(invariant: &Value) -> bool {
    nonempty(string_field(invariant, "invariant_id").unwrap_or_default())
        && nonempty(string_field(invariant, "metric").unwrap_or_default())
        && matches!(
            string_field(invariant, "operator"),
            Some("minimum" | "maximum" | "exact")
        )
        && number_field(invariant, "threshold").is_some_and(|value| value.is_finite())
        && nonempty(string_field(invariant, "unit").unwrap_or_default())
}

fn valid_revisable_objective(objective: &Value) -> bool {
    nonempty(string_field(objective, "objective_id").unwrap_or_default())
        && nonempty(string_field(objective, "metric").unwrap_or_default())
        && matches!(
            string_field(objective, "direction"),
            Some("minimize" | "maximize")
        )
        && number_field(objective, "target").is_some_and(|value| value.is_finite())
        && nonempty(string_field(objective, "unit").unwrap_or_default())
        && number_field(objective, "priority_rank")
            .is_some_and(|rank| rank.is_finite() && rank >= 1.0 && rank.fract() == 0.0)
}

fn valid_amendment_record(
    amendment: &Value,
    approved_at: Option<&str>,
    effective_from: Option<&str>,
) -> bool {
    let required = [
        "amendment_authority_ref",
        "decision_receipt_ref",
        "signature_receipt_ref",
        "public_participation_ref",
        "independent_review_ref",
    ];
    required
        .iter()
        .all(|field| nonempty(string_field(amendment, field).unwrap_or_default()))
        && is_canonical_utc_timestamp(string_field(amendment, "effective_from"))
        && compare_canonical_timestamps(string_field(amendment, "effective_from"), approved_at)
            .is_some_and(|order| order != std::cmp::Ordering::Less)
        && string_field(amendment, "effective_from") == effective_from
}

fn protected_invariants_changed(previous: &[Value], current: &[Value]) -> bool {
    let previous_by_id: BTreeMap<&str, &Value> = previous
        .iter()
        .filter_map(|item| Some((string_field(item, "invariant_id")?, item)))
        .collect();
    let current_by_id: BTreeMap<&str, &Value> = current
        .iter()
        .filter_map(|item| Some((string_field(item, "invariant_id")?, item)))
        .collect();

    if previous_by_id.len() != previous.len() || current_by_id.len() != current.len() {
        return true;
    }
    if previous_by_id.len() != current_by_id.len() {
        return true;
    }

    previous_by_id.iter().any(|(id, previous_item)| {
        current_by_id.get(*id).is_none_or(|current_item| {
            invariant_signature(previous_item) != invariant_signature(current_item)
        })
    })
}

fn invariant_signature(value: &Value) -> (Option<&str>, Option<&str>, Option<f64>, Option<&str>) {
    (
        string_field(value, "metric"),
        string_field(value, "operator"),
        number_field(value, "threshold"),
        string_field(value, "unit"),
    )
}

fn is_canonical_utc_timestamp(value: Option<&str>) -> bool {
    let Some(value) = value else {
        return false;
    };
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return false;
    }

    let parse = |start: usize, end: usize| -> Option<u32> {
        value.get(start..end)?.parse::<u32>().ok()
    };
    let Some(year) = parse(0, 4) else { return false };
    let Some(month) = parse(5, 7) else { return false };
    let Some(day) = parse(8, 10) else { return false };
    let Some(hour) = parse(11, 13) else { return false };
    let Some(minute) = parse(14, 16) else { return false };
    let Some(second) = parse(17, 19) else { return false };

    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => return false,
    };

    year >= 1 && day >= 1 && day <= days_in_month && hour <= 23 && minute <= 59 && second <= 59
}

fn compare_canonical_timestamps(
    left: Option<&str>,
    right: Option<&str>,
) -> Option<std::cmp::Ordering> {
    if !is_canonical_utc_timestamp(left) || !is_canonical_utc_timestamp(right) {
        return None;
    }
    Some(left?.cmp(right?))
}

fn string_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn number_field(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

fn array_field<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const CASES_JSON: &str =
        include_str!("../../../../docs/research/global-resilience-observatory/GRO_OBJECTIVE_REGIME_VALIDATION_CASES_V0_1.json");

    fn test_cases() -> Value {
        serde_json::from_str(CASES_JSON).expect("checked-in objective regime cases must parse")
    }

    #[test]
    fn all_objective_regime_cases_match_expected_codes() {
        let fixture = test_cases();
        let cases = fixture["cases"].as_array().expect("cases array");
        assert_eq!(cases.len(), 14);
        for case in cases {
            let case_id = case["case_id"].as_str().expect("case ID");
            let expected: Vec<String> = case["expected_codes"]
                .as_array()
                .expect("expected code array")
                .iter()
                .map(|code| code.as_str().expect("error code").to_string())
                .collect();
            let actual = validate_objective_regime_value(&case["regime"]);
            assert_eq!(actual, expected, "objective regime case {case_id}");
        }
    }

    #[test]
    fn objective_regime_receipt_binds_bytes_and_disclaims_authority_verification() {
        let fixture = test_cases();
        let manifest = &fixture["cases"]
            .iter()
            .find(|case| case["case_id"] == "valid_initial_regime")
            .expect("valid initial regime")
            ["regime"];
        let bytes = serde_json::to_vec(manifest).expect("serialize regime");
        let receipt = validate_objective_regime_json(&bytes).expect("semantic receipt");
        assert_eq!(receipt.disposition, "semantic_pass");
        assert_eq!(receipt.signature_authentication, "not_performed");
        assert_eq!(receipt.legal_authority_review, "not_performed");
        assert_eq!(receipt.structural_schema_validation, "not_performed");
        assert_eq!(receipt.input_sha256, sha256_hex(&bytes));
    }
}
