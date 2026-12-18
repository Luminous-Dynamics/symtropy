// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Cross-field semantic validation for GRO site evidence manifests.
//!
//! This module does not run JSON Schema Draft 2020-12 validation, authenticate
//! source publishers, verify source bytes, or establish scientific truth.
//! Call it after structural schema validation and before source/decision
//! qualification. A semantic pass is not a field-validation claim.

use super::sha256_hex;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const EXPECTED_SCHEMA_VERSION: &str = "GRO-SITE-EVIDENCE-MANIFEST-V0.1";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ManifestSemanticReceipt {
    pub schema_version: String,
    pub validator: String,
    pub validator_version: String,
    pub input_sha256: String,
    pub validation_layer: String,
    pub structural_schema_validation: String,
    pub source_authenticity_validation: String,
    pub disposition: String,
    pub manifest_id: Option<String>,
    pub status: Option<String>,
    pub claim_ceiling: Option<String>,
    pub error_codes: Vec<String>,
    pub claim_limitations: Vec<String>,
}

/// Parse and semantically validate a manifest. Structural schema validation
/// remains a separate prerequisite and is explicitly not performed here.
pub fn validate_manifest_json(input: &[u8]) -> Result<ManifestSemanticReceipt, String> {
    let manifest: Value = serde_json::from_slice(input)
        .map_err(|error| format!("GRO-SEM-JSON: {error}"))?;
    let error_codes = validate_manifest_value(&manifest);
    let disposition = if error_codes.is_empty() {
        "semantic_pass".to_string()
    } else {
        "semantic_reject".to_string()
    };

    Ok(ManifestSemanticReceipt {
        schema_version: "GRO-MANIFEST-SEMANTIC-RECEIPT-V0.1".to_string(),
        validator: "gro-decision-evaluator::manifest".to_string(),
        validator_version: env!("CARGO_PKG_VERSION").to_string(),
        input_sha256: sha256_hex(input),
        validation_layer: "cross_field_semantic_validation_only".to_string(),
        structural_schema_validation: "not_performed".to_string(),
        source_authenticity_validation: "not_performed".to_string(),
        disposition,
        manifest_id: string_field(&manifest, "manifest_id").map(str::to_string),
        status: string_field(&manifest, "status").map(str::to_string),
        claim_ceiling: string_field(&manifest, "claim_ceiling").map(str::to_string),
        error_codes,
        claim_limitations: vec![
            "A semantic pass does not establish JSON Schema conformance.".to_string(),
            "A semantic pass does not authenticate publisher identity, source URI, license, source bytes or checksums.".to_string(),
            "A semantic pass does not establish model adequacy, physical validity, decision admissibility or field outcomes.".to_string(),
        ],
    })
}

/// Return sorted, deduplicated semantic error codes for a parsed JSON value.
pub fn validate_manifest_value(manifest: &Value) -> Vec<String> {
    let mut errors = BTreeSet::new();

    let status = string_field(manifest, "status").unwrap_or_default();
    let claim_ceiling = string_field(manifest, "claim_ceiling").unwrap_or_default();
    if claim_rank(claim_ceiling).is_none()
        || status_max_claim_rank(status).is_none()
        || claim_rank(claim_ceiling).unwrap_or(u8::MAX)
            > status_max_claim_rank(status).unwrap_or(0)
    {
        errors.insert("GRO-SEM-CLAIM-STATUS".to_string());
    }

    let site = manifest.get("site").unwrap_or(&Value::Null);
    if string_field(site, "geometry_status") == Some("verified")
        && (is_empty_string_field(site, "geometry_ref")
            || !is_sha256(string_field(site, "geometry_digest"))
            || is_empty_string_field(site, "crs")
            || !number_field(site, "coordinate_precision_m")
                .is_some_and(|value| value.is_finite() && value > 0.0)
            || is_empty_string_field(site, "site_boundary_method"))
    {
        errors.insert("GRO-SEM-GEOMETRY-PROVENANCE".to_string());
    }

    let evidence = array_field(manifest, "evidence");
    let mut evidence_ids = BTreeSet::new();
    let mut evidence_classes = BTreeMap::new();

    for record in evidence {
        let Some(evidence_id) = string_field(record, "evidence_id") else {
            continue;
        };
        if !evidence_ids.insert(evidence_id.to_string()) {
            errors.insert("GRO-SEM-DUPLICATE-EVIDENCE-ID".to_string());
        }
        if let Some(class) = string_field(record, "evidence_class") {
            evidence_classes
                .entry(evidence_id.to_string())
                .or_insert_with(|| class.to_string());
        }

        let algorithm = string_field(record, "checksum_algorithm");
        let checksum = string_field(record, "checksum");
        match algorithm {
            Some("sha256") if !is_sha256(checksum) => {
                errors.insert("GRO-SEM-CHECKSUM-LENGTH".to_string());
            }
            Some("sha512") if !is_sha512(checksum) => {
                errors.insert("GRO-SEM-CHECKSUM-LENGTH".to_string());
            }
            Some("none") if checksum.is_some() => {
                errors.insert("GRO-SEM-CHECKSUM-DECLARATION".to_string());
            }
            None if checksum.is_some() => {
                errors.insert("GRO-SEM-CHECKSUM-DECLARATION".to_string());
            }
            _ => {}
        }
    }

    let model_sets = array_field(manifest, "model_sets");
    if has_duplicate_ids(model_sets, "model_set_id")
        || has_duplicate_ids(array_field(manifest, "hazards"), "hazard_id")
        || has_duplicate_ids(array_field(manifest, "essential_services"), "service_id")
        || has_duplicate_ids(array_field(manifest, "decisions"), "decision_id")
        || model_sets
            .iter()
            .any(|model_set| has_duplicate_ids(array_field(model_set, "models"), "model_id"))
    {
        errors.insert("GRO-SEM-DUPLICATE-ENTITY-ID".to_string());
    }

    let mut model_set_ids = BTreeSet::new();

    for model_set in model_sets {
        if let Some(model_set_id) = string_field(model_set, "model_set_id") {
            model_set_ids.insert(model_set_id.to_string());
        }

        let weighting_policy = string_field(model_set, "weighting_policy").unwrap_or_default();
        let has_weights_ref = !is_empty_string_field(model_set, "weights_ref");
        match weighting_policy {
            "fixed_preregistered" | "interval_bounded" | "posterior" => {
                if !has_weights_ref {
                    errors.insert("GRO-SEM-WEIGHTS-REFERENCE".to_string());
                }
            }
            "unweighted" | "not_assessed" if has_weights_ref => {
                errors.insert("GRO-SEM-WEIGHTS-REFERENCE".to_string());
            }
            _ => {}
        }


        for model in array_field(model_set, "models") {
            if !references_resolve(model.get("source_evidence_refs"), &evidence_ids) {
                errors.insert("GRO-SEM-DANGLING-EVIDENCE-REF".to_string());
            }
        }
    }

    for hazard in array_field(manifest, "hazards") {
        if !references_resolve(hazard.get("evidence_refs"), &evidence_ids) {
            errors.insert("GRO-SEM-DANGLING-EVIDENCE-REF".to_string());
        }
        if let Some(model_set_ref) = string_field(hazard, "model_set_ref") {
            if !model_set_ref.is_empty() && !model_set_ids.contains(model_set_ref) {
                errors.insert("GRO-SEM-DANGLING-MODEL-SET-REF".to_string());
            }
        }
        if string_field(hazard, "assessment_status") == Some("assessed")
            && number_field(hazard, "value").is_some()
            && string_field(hazard, "model_set_ref").is_some()
            && model_set_ids.is_empty()
        {
            errors.insert("GRO-SEM-DANGLING-MODEL-SET-REF".to_string());
        }
    }

    for service in array_field(manifest, "essential_services") {
        let refs = service.get("evidence_refs");
        if refs.is_some() && !references_resolve(refs, &evidence_ids) {
            errors.insert("GRO-SEM-DANGLING-EVIDENCE-REF".to_string());
        }

        let classes: BTreeSet<&str> = reference_ids(refs)
            .iter()
            .filter_map(|id| evidence_classes.get(id.as_str()).map(String::as_str))
            .collect();
        match string_field(service, "evidence_status").unwrap_or_default() {
            "observed"
                if !classes.contains("observed_field")
                    && !classes.contains("observed_remote") =>
            {
                errors.insert("GRO-SEM-SERVICE-EVIDENCE-CLASS".to_string());
            }
            "modelled" if !classes.contains("modelled") => {
                errors.insert("GRO-SEM-SERVICE-EVIDENCE-CLASS".to_string());
            }
            "synthetic" if !classes.contains("synthetic") => {
                errors.insert("GRO-SEM-SERVICE-EVIDENCE-CLASS".to_string());
            }
            _ => {}
        }
    }

    for decision in array_field(manifest, "decisions") {
        if !references_resolve(decision.get("evidence_refs"), &evidence_ids) {
            errors.insert("GRO-SEM-DANGLING-EVIDENCE-REF".to_string());
        }
        // v0.1 has no decision-specific probability_basis_ref, probability
        // measure coverage or probability qualification record. Do not turn a
        // model-set weights_ref into permission to claim decision expected loss.
        if decision.get("expected_loss").is_some() {
            errors.insert("GRO-SEM-EXPECTED-LOSS-WEIGHTS".to_string());
        }
        // v0.1 has no per-model feasibility matrix, evaluator receipt binding,
        // or typed constraint-completeness record for decision dispositions.
        if matches!(
            string_field(decision, "admissibility"),
            Some("admissible_all_qualified_models" | "conditionally_admissible")
        ) {
            errors.insert("GRO-SEM-MODEL-FEASIBILITY".to_string());
        }
        // v0.1 has no typed within-model stochastic distribution, CVaR alpha,
        // sample-generation method or finite-sample uncertainty record.
        if decision.get("cvar").is_some() {
            errors.insert("GRO-SEM-CVAR-DISTRIBUTION".to_string());
        }
    }

    if claim_ceiling == "field_validated" {
        // v0.1 has no typed instrument/calibration/measurement-boundary,
        // independent-reviewer or field-protocol record. The current status
        // flags and evidence class alone cannot authorize this claim.
        errors.insert("GRO-SEM-FIELD-EVIDENCE".to_string());
    }
    if claim_ceiling == "outcome_demonstrated" {
        // v0.1 has no typed counterfactual design, baseline/follow-up window,
        // spillover assessment or adverse-event register.
        errors.insert("GRO-SEM-FIELD-EVIDENCE".to_string());
        errors.insert("GRO-SEM-OUTCOME-EVIDENCE".to_string());
    }

    errors.into_iter().collect()
}

fn string_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn number_field(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

fn is_empty_string_field(value: &Value, key: &str) -> bool {
    string_field(value, key).is_none_or(|text| text.trim().is_empty())
}

fn array_field<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn has_duplicate_ids(items: &[Value], key: &str) -> bool {
    let mut seen = BTreeSet::new();
    items.iter().filter_map(|item| string_field(item, key)).any(|id| !seen.insert(id))
}

fn reference_ids(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn references_resolve(value: Option<&Value>, known_ids: &BTreeSet<String>) -> bool {
    value
        .and_then(Value::as_array)
        .is_some_and(|refs| {
            refs.iter().all(|reference| {
                reference
                    .as_str()
                    .is_some_and(|id| known_ids.contains(id))
            })
        })
}

fn is_sha256(value: Option<&str>) -> bool {
    value.is_some_and(|digest| {
        digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn is_sha512(value: Option<&str>) -> bool {
    value.is_some_and(|digest| {
        digest.len() == 128 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn claim_rank(claim: &str) -> Option<u8> {
    match claim {
        "schema_only" => Some(0),
        "synthetic_contract_consistency" => Some(1),
        "reproducible_analysis" => Some(2),
        "retrospective_evaluation" => Some(3),
        "prospective_evaluation" => Some(4),
        "field_validated" => Some(5),
        "outcome_demonstrated" => Some(6),
        _ => None,
    }
}

fn status_max_claim_rank(status: &str) -> Option<u8> {
    match status {
        "draft" => Some(0),
        "synthetic_fixture" => Some(1),
        "retrospective" => Some(3),
        "prospective" => Some(4),
        "field_validated" => Some(5),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const CASES_JSON: &str =
        include_str!("../../../../docs/research/global-resilience-observatory/GRO_MANIFEST_SEMANTIC_VALIDATION_CASES_V0_1.json");

    fn test_cases() -> Value {
        serde_json::from_str(CASES_JSON).expect("checked-in manifest semantic cases must parse")
    }

    #[test]
    fn all_checked_in_manifest_semantic_cases_match_expected_codes() {
        let cases = test_cases();
        let items = cases["cases"].as_array().expect("cases array");
        assert_eq!(items.len(), 21);
        for case in items {
            let case_id = case["case_id"].as_str().expect("case ID");
            let expected: Vec<String> = case["expected_codes"]
                .as_array()
                .expect("expected code array")
                .iter()
                .map(|value| value.as_str().expect("error code").to_string())
                .collect();
            let actual = validate_manifest_value(&case["manifest"]);
            assert_eq!(actual, expected, "semantic case {case_id}");
        }
    }

    #[test]
    fn semantic_receipt_binds_exact_input_and_disclaims_schema_validation() {
        let manifest = &test_cases()["cases"][0]["manifest"];
        let bytes = serde_json::to_vec(manifest).expect("serialize test manifest");
        let receipt = validate_manifest_json(&bytes).expect("semantic receipt");
        assert_eq!(receipt.disposition, "semantic_pass");
        assert_eq!(receipt.structural_schema_validation, "not_performed");
        assert_eq!(receipt.source_authenticity_validation, "not_performed");
        assert_eq!(receipt.input_sha256, sha256_hex(&bytes));
    }

    #[test]
    fn semantic_rejection_is_not_a_schema_error_disposition() {
        let mut manifest = test_cases()["cases"][0]["manifest"].clone();
        manifest["site"]["geometry_status"] = Value::String("verified".to_string());
        let errors = validate_manifest_value(&manifest);
        assert!(errors.contains(&"GRO-SEM-GEOMETRY-PROVENANCE".to_string()));
    }
}
