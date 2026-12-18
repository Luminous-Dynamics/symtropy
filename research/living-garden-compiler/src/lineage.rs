//! Provenance lineage for derived measurements and model estimates.
//!
//! This module records the method, implementation, parameters and parent
//! evidence for every derived value. It checks the declared dependency graph
//! and the integrity state asserted by the ingest layer. It does not hash
//! artifact bytes, authenticate URIs or prove that a method is scientifically
//! valid; those remain responsibilities of trusted ingestion and validation.

use crate::{
    qualify_claim, qualify_evidence, ClaimAssessment, ClaimEvidenceLink, ClaimModelError,
    ClaimReason, EvidenceClaim, EvidenceModelError, EvidenceOrigin, EvidenceReceipt,
    EvidenceRequirement, EvidenceSupportState, SourceIntegrityState,
};
use std::collections::{HashMap, HashSet};

const MAX_DERIVATION_DEPTH: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceDerivationInput {
    pub evidence_id: String,
    /// Semantic and provenance policy that this parent receipt must satisfy.
    pub requirement: EvidenceRequirement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceDerivation {
    pub output_evidence_id: String,
    pub method_id: String,
    pub method_version: String,
    /// SHA-256 of the exact method specification or executable artifact.
    pub method_sha256: String,
    pub software_id: String,
    pub software_version: String,
    /// SHA-256 of the exact executable, build or container artifact.
    pub software_sha256: String,
    /// Responsible human, service or agent and its role in the derivation.
    pub agent_id: String,
    pub agent_role: String,
    /// SHA-256 of canonicalized parameters/configuration used for this run.
    pub parameters_sha256: String,
    /// Every input is bound to an explicit metric, unit, origin and quality policy.
    pub inputs: Vec<EvidenceDerivationInput>,
    /// Unix timestamp when this activity ran; absent timestamps are unassessed.
    pub executed_at_unix_seconds: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceLineageReason {
    DerivationRecordMissing,
    SourceIdentityMissing,
    SourceIntegrityUnverified,
    SourceIntegrityFailed,
    SourceDigestMalformed,
    MethodIdentityMissing,
    MethodDigestMissing,
    MethodDigestMalformed,
    SoftwareIdentityMissing,
    SoftwareDigestMissing,
    SoftwareDigestMalformed,
    ResponsibleAgentMissing,
    ParametersDigestMissing,
    ParametersDigestMalformed,
    InputEvidenceListEmpty,
    InputEvidenceMissing,
    InputEvidenceUnassessed,
    InputEvidenceNotSupported,
    ExecutionTimeUnassessed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceLineageAssessment {
    pub evidence_id: String,
    pub state: EvidenceSupportState,
    pub reasons: Vec<EvidenceLineageReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceLineageModelError {
    EmptyEvidenceId,
    DuplicateEvidenceId(String),
    EmptyOutputEvidenceId,
    UnknownOutputEvidenceId(String),
    DuplicateDerivationRecord(String),
    UnexpectedDerivationRecord(String),
    EmptyInputEvidenceId(String),
    DuplicateInputEvidenceId {
        output_evidence_id: String,
        input_evidence_id: String,
    },
    InvalidInputEvidenceRequirement(EvidenceModelError),
    MaximumDerivationDepthExceeded(String),
    CycleDetected(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimWithLineageModelError {
    Claim(ClaimModelError),
    Lineage(EvidenceLineageModelError),
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_derived(origin: EvidenceOrigin) -> bool {
    matches!(
        origin,
        EvidenceOrigin::DerivedMeasurement | EvidenceOrigin::ModelEstimate
    )
}

fn is_rejected_reason(reason: EvidenceLineageReason) -> bool {
    matches!(
        reason,
        EvidenceLineageReason::SourceIntegrityFailed
            | EvidenceLineageReason::SourceDigestMalformed
            | EvidenceLineageReason::MethodDigestMalformed
            | EvidenceLineageReason::SoftwareDigestMalformed
            | EvidenceLineageReason::ParametersDigestMalformed
            | EvidenceLineageReason::InputEvidenceNotSupported
    )
}

fn state_from_reasons(reasons: &[EvidenceLineageReason]) -> EvidenceSupportState {
    if reasons.iter().copied().any(is_rejected_reason) {
        EvidenceSupportState::NotSupported
    } else if reasons.is_empty() {
        EvidenceSupportState::Supported
    } else {
        EvidenceSupportState::Unassessed
    }
}

fn assess_one(
    evidence_id: &str,
    receipt_by_id: &HashMap<&str, &EvidenceReceipt>,
    derivation_by_output: &HashMap<&str, &EvidenceDerivation>,
    cache: &mut HashMap<String, EvidenceLineageAssessment>,
    visiting: &mut HashSet<String>,
    depth: usize,
) -> Result<EvidenceLineageAssessment, EvidenceLineageModelError> {
    if depth > MAX_DERIVATION_DEPTH {
        return Err(EvidenceLineageModelError::MaximumDerivationDepthExceeded(
            evidence_id.to_owned(),
        ));
    }
    if let Some(existing) = cache.get(evidence_id) {
        return Ok(existing.clone());
    }
    if !visiting.insert(evidence_id.to_owned()) {
        return Err(EvidenceLineageModelError::CycleDetected(
            evidence_id.to_owned(),
        ));
    }

    let receipt = *receipt_by_id
        .get(evidence_id)
        .expect("assess_one is only called for declared receipts");
    let mut reasons = Vec::new();

    if receipt.source.source_id.trim().is_empty()
        || receipt.source.source_uri.trim().is_empty()
        || receipt.source.sha256.trim().is_empty()
    {
        reasons.push(EvidenceLineageReason::SourceIdentityMissing);
    }
    if !receipt.source.sha256.trim().is_empty() && !is_sha256_hex(&receipt.source.sha256) {
        reasons.push(EvidenceLineageReason::SourceDigestMalformed);
    }
    match receipt.source.integrity {
        SourceIntegrityState::Verified => {}
        SourceIntegrityState::Unverified => {
            reasons.push(EvidenceLineageReason::SourceIntegrityUnverified);
        }
        SourceIntegrityState::Failed => {
            reasons.push(EvidenceLineageReason::SourceIntegrityFailed);
        }
    }

    if is_derived(receipt.origin) {
        match derivation_by_output.get(evidence_id).copied() {
            None => reasons.push(EvidenceLineageReason::DerivationRecordMissing),
            Some(derivation) => {
                if derivation.method_id.trim().is_empty()
                    || derivation.method_version.trim().is_empty()
                {
                    reasons.push(EvidenceLineageReason::MethodIdentityMissing);
                }
                if derivation.method_sha256.trim().is_empty() {
                    reasons.push(EvidenceLineageReason::MethodDigestMissing);
                } else if !is_sha256_hex(&derivation.method_sha256) {
                    reasons.push(EvidenceLineageReason::MethodDigestMalformed);
                }
                if derivation.software_id.trim().is_empty()
                    || derivation.software_version.trim().is_empty()
                {
                    reasons.push(EvidenceLineageReason::SoftwareIdentityMissing);
                }
                if derivation.software_sha256.trim().is_empty() {
                    reasons.push(EvidenceLineageReason::SoftwareDigestMissing);
                } else if !is_sha256_hex(&derivation.software_sha256) {
                    reasons.push(EvidenceLineageReason::SoftwareDigestMalformed);
                }
                if derivation.agent_id.trim().is_empty() || derivation.agent_role.trim().is_empty() {
                    reasons.push(EvidenceLineageReason::ResponsibleAgentMissing);
                }
                if derivation.parameters_sha256.trim().is_empty() {
                    reasons.push(EvidenceLineageReason::ParametersDigestMissing);
                } else if !is_sha256_hex(&derivation.parameters_sha256) {
                    reasons.push(EvidenceLineageReason::ParametersDigestMalformed);
                }
                if derivation.executed_at_unix_seconds.is_none() {
                    reasons.push(EvidenceLineageReason::ExecutionTimeUnassessed);
                }
                if derivation.inputs.is_empty() {
                    reasons.push(EvidenceLineageReason::InputEvidenceListEmpty);
                }

                for input in &derivation.inputs {
                    if !receipt_by_id.contains_key(input.evidence_id.as_str()) {
                        reasons.push(EvidenceLineageReason::InputEvidenceMissing);
                        continue;
                    }
                    let parent_receipt = *receipt_by_id
                        .get(input.evidence_id.as_str())
                        .expect("parent existence checked above");
                    let parent_lineage = assess_one(
                        &input.evidence_id,
                        receipt_by_id,
                        derivation_by_output,
                        cache,
                        visiting,
                        depth + 1,
                    )?;
                    let parent_evidence = qualify_evidence(parent_receipt, &input.requirement)
                        .map_err(EvidenceLineageModelError::InvalidInputEvidenceRequirement)?;
                    match combine_states(parent_lineage.state, parent_evidence.state) {
                        EvidenceSupportState::Supported => {}
                        EvidenceSupportState::Unassessed => {
                            reasons.push(EvidenceLineageReason::InputEvidenceUnassessed);
                        }
                        EvidenceSupportState::NotSupported => {
                            reasons.push(EvidenceLineageReason::InputEvidenceNotSupported);
                        }
                    }
                }
            }
        }
    }

    reasons.sort();
    reasons.dedup();
    let assessment = EvidenceLineageAssessment {
        evidence_id: evidence_id.to_owned(),
        state: state_from_reasons(&reasons),
        reasons,
    };
    visiting.remove(evidence_id);
    cache.insert(evidence_id.to_owned(), assessment.clone());
    Ok(assessment)
}

/// Qualify the provenance graph for all supplied evidence receipts.
///
/// Direct measurements, literature and expert/assumption records are graph
/// roots. Derived measurements and model estimates require exactly one
/// derivation record. Missing parent evidence is UNASSESSED; cycles and
/// malformed graph identities are model errors. All ancestors must have
/// verified source integrity for the lineage to be SUPPORTED.
pub fn qualify_evidence_lineage(
    receipts: &[EvidenceReceipt],
    derivations: &[EvidenceDerivation],
) -> Result<Vec<EvidenceLineageAssessment>, EvidenceLineageModelError> {
    let mut receipt_by_id = HashMap::with_capacity(receipts.len());
    for receipt in receipts {
        if receipt.evidence_id.trim().is_empty() {
            return Err(EvidenceLineageModelError::EmptyEvidenceId);
        }
        if receipt_by_id
            .insert(receipt.evidence_id.as_str(), receipt)
            .is_some()
        {
            return Err(EvidenceLineageModelError::DuplicateEvidenceId(
                receipt.evidence_id.clone(),
            ));
        }
    }

    let mut derivation_by_output = HashMap::with_capacity(derivations.len());
    for derivation in derivations {
        if derivation.output_evidence_id.trim().is_empty() {
            return Err(EvidenceLineageModelError::EmptyOutputEvidenceId);
        }
        let output = receipt_by_id
            .get(derivation.output_evidence_id.as_str())
            .ok_or_else(|| {
                EvidenceLineageModelError::UnknownOutputEvidenceId(
                    derivation.output_evidence_id.clone(),
                )
            })?;
        if !is_derived(output.origin) {
            return Err(EvidenceLineageModelError::UnexpectedDerivationRecord(
                derivation.output_evidence_id.clone(),
            ));
        }
        if derivation_by_output
            .insert(derivation.output_evidence_id.as_str(), derivation)
            .is_some()
        {
            return Err(EvidenceLineageModelError::DuplicateDerivationRecord(
                derivation.output_evidence_id.clone(),
            ));
        }

        let mut seen_inputs = HashSet::with_capacity(derivation.inputs.len());
        for input in &derivation.inputs {
            if input.evidence_id.trim().is_empty() {
                return Err(EvidenceLineageModelError::EmptyInputEvidenceId(
                    derivation.output_evidence_id.clone(),
                ));
            }
            if !seen_inputs.insert(input.evidence_id.as_str()) {
                return Err(EvidenceLineageModelError::DuplicateInputEvidenceId {
                    output_evidence_id: derivation.output_evidence_id.clone(),
                    input_evidence_id: input.evidence_id.clone(),
                });
            }
        }
    }

    let mut cache = HashMap::with_capacity(receipts.len());
    let mut visiting = HashSet::new();
    for receipt in receipts {
        let _ = assess_one(
            &receipt.evidence_id,
            &receipt_by_id,
            &derivation_by_output,
            &mut cache,
            &mut visiting,
            0,
        )?;
    }

    let mut assessments: Vec<_> = cache.into_values().collect();
    assessments.sort_by(|left, right| left.evidence_id.cmp(&right.evidence_id));
    Ok(assessments)
}

fn combine_states(
    left: EvidenceSupportState,
    right: EvidenceSupportState,
) -> EvidenceSupportState {
    match (left, right) {
        (EvidenceSupportState::NotSupported, _) | (_, EvidenceSupportState::NotSupported) => {
            EvidenceSupportState::NotSupported
        }
        (EvidenceSupportState::Unassessed, _) | (_, EvidenceSupportState::Unassessed) => {
            EvidenceSupportState::Unassessed
        }
        _ => EvidenceSupportState::Supported,
    }
}

/// Qualify a composite claim while requiring complete, supported lineage for
/// every linked derived measurement or model estimate.
///
/// This is the recommended claim entry point whenever a claim may depend on
/// derived or modelled evidence. The older qualify_claim API remains available
/// for claims explicitly scoped to their directly linked receipts.
pub fn qualify_claim_with_lineage(
    claim: &EvidenceClaim,
    receipts: &[EvidenceReceipt],
    links: &[ClaimEvidenceLink],
    derivations: &[EvidenceDerivation],
) -> Result<ClaimAssessment, ClaimWithLineageModelError> {
    let mut claim_assessment =
        qualify_claim(claim, receipts, links).map_err(ClaimWithLineageModelError::Claim)?;
    let lineage = qualify_evidence_lineage(receipts, derivations)
        .map_err(ClaimWithLineageModelError::Lineage)?;
    let lineage_by_id: HashMap<&str, &EvidenceLineageAssessment> = lineage
        .iter()
        .map(|assessment| (assessment.evidence_id.as_str(), assessment))
        .collect();
    let receipt_by_id: HashMap<&str, &EvidenceReceipt> = receipts
        .iter()
        .map(|receipt| (receipt.evidence_id.as_str(), receipt))
        .collect();

    for requirement in &mut claim_assessment.requirements {
        let Some(evidence_id) = requirement.evidence_id.as_deref() else {
            continue;
        };
        let Some(receipt) = receipt_by_id.get(evidence_id) else {
            continue;
        };
        if !is_derived(receipt.origin) {
            continue;
        }
        if let Some(lineage_assessment) = lineage_by_id.get(evidence_id) {
            requirement.state = combine_states(requirement.state, lineage_assessment.state);
            requirement.reasons.extend(
                lineage_assessment
                    .reasons
                    .iter()
                    .copied()
                    .map(ClaimReason::Lineage),
            );
            requirement.reasons.sort();
            requirement.reasons.dedup();
        }
    }

    claim_assessment.state = if claim_assessment
        .requirements
        .iter()
        .any(|item| item.state == EvidenceSupportState::NotSupported)
    {
        EvidenceSupportState::NotSupported
    } else if claim_assessment
        .requirements
        .iter()
        .any(|item| item.state == EvidenceSupportState::Unassessed)
    {
        EvidenceSupportState::Unassessed
    } else {
        EvidenceSupportState::Supported
    };
    Ok(claim_assessment)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CalibrationState, ClaimEvidenceRequirement, EvidenceRequirement, EvidenceSource,
        EvidenceUncertainty,
    };

    fn receipt(id: &str, origin: EvidenceOrigin) -> EvidenceReceipt {
        let (metric, unit) = match id {
            "harvest" => ("edible_harvest", "kg"),
            "irrigation" => ("irrigation_volume", "L"),
            _ => ("water_productivity", "kg/L"),
        };
        EvidenceReceipt {
            evidence_id: id.to_owned(),
            metric: metric.to_owned(),
            unit: unit.to_owned(),
            origin,
            source: EvidenceSource {
                source_id: format!("source-{id}"),
                source_uri: format!("urn:example:{id}"),
                sha256: "a".repeat(64),
                integrity: SourceIntegrityState::Verified,
            },
            coordinate_frame_id: None,
            spatial_coverage_m2: None,
            spatial_resolution_m: None,
            observed_start_unix_seconds: Some(1_000),
            observed_end_unix_seconds: Some(2_000),
            expected_samples: None,
            observed_samples: None,
            calibration: CalibrationState::NotRequired,
            uncertainty: Some(EvidenceUncertainty {
                value: 0.1,
                unit: unit.to_owned(),
                coverage_level: Some(0.95),
            }),
        }
    }

    fn input(id: &str, origin: EvidenceOrigin) -> EvidenceDerivationInput {
        let (metric, unit) = match id {
            "harvest" => ("edible_harvest", "kg"),
            "irrigation" => ("irrigation_volume", "L"),
            _ => ("water_productivity", "kg/L"),
        };
        EvidenceDerivationInput {
            evidence_id: id.to_owned(),
            requirement: EvidenceRequirement {
                metric: metric.to_owned(),
                unit: unit.to_owned(),
                allowed_origins: vec![origin],
                coordinate_frame_id: None,
                minimum_spatial_coverage_m2: None,
                maximum_spatial_resolution_m: None,
                required_start_unix_seconds: None,
                required_end_unix_seconds: None,
                minimum_observed_samples: None,
                minimum_completeness_fraction: None,
                require_verified_source: true,
                require_calibrated_instrument: false,
                require_uncertainty: false,
            },
        }
    }

    fn derivation(output: &str, inputs: &[&str]) -> EvidenceDerivation {
        EvidenceDerivation {
            output_evidence_id: output.to_owned(),
            method_id: "water-productivity-ratio".to_owned(),
            method_version: "1.0.0".to_owned(),
            method_sha256: "b".repeat(64),
            software_id: "living-garden-core".to_owned(),
            software_version: "0.1.0".to_owned(),
            software_sha256: "d".repeat(64),
            agent_id: "lgc-test-runner".to_owned(),
            agent_role: "measurement-analysis".to_owned(),
            parameters_sha256: "c".repeat(64),
            inputs: inputs.iter().map(|id| input(id, EvidenceOrigin::DirectMeasurement)).collect(),
            executed_at_unix_seconds: Some(2_100),
        }
    }

    fn simple_claim() -> EvidenceClaim {
        EvidenceClaim {
            claim_id: "water-productivity".to_owned(),
            requirements: vec![ClaimEvidenceRequirement {
                requirement_id: "ratio".to_owned(),
                requirement: EvidenceRequirement {
                    metric: "water_productivity".to_owned(),
                    unit: "kg/L".to_owned(),
                    allowed_origins: vec![EvidenceOrigin::DerivedMeasurement],
                    coordinate_frame_id: None,
                    minimum_spatial_coverage_m2: None,
                    maximum_spatial_resolution_m: None,
                    required_start_unix_seconds: None,
                    required_end_unix_seconds: None,
                    minimum_observed_samples: None,
                    minimum_completeness_fraction: None,
                    require_verified_source: true,
                    require_calibrated_instrument: false,
                    require_uncertainty: true,
                },
            }],
        }
    }

    #[test]
    fn direct_evidence_is_a_supported_lineage_root() {
        let result = qualify_evidence_lineage(
            &[receipt("harvest", EvidenceOrigin::DirectMeasurement)],
            &[],
        )
        .expect("valid root graph");
        assert_eq!(result[0].state, EvidenceSupportState::Supported);
        assert!(result[0].reasons.is_empty());
    }

    #[test]
    fn derived_evidence_with_complete_verified_parents_is_supported() {
        let receipts = vec![
            receipt("harvest", EvidenceOrigin::DirectMeasurement),
            receipt("irrigation", EvidenceOrigin::DirectMeasurement),
            receipt("ratio", EvidenceOrigin::DerivedMeasurement),
        ];
        let result = qualify_evidence_lineage(
            &receipts,
            &[derivation("ratio", &["harvest", "irrigation"])],
        )
        .expect("valid derivation graph");
        let ratio = result.iter().find(|item| item.evidence_id == "ratio").unwrap();
        assert_eq!(ratio.state, EvidenceSupportState::Supported);
    }

    #[test]
    fn derived_evidence_without_a_record_is_unassessed() {
        let result = qualify_evidence_lineage(
            &[receipt("ratio", EvidenceOrigin::DerivedMeasurement)],
            &[],
        )
        .expect("incomplete provenance is not malformed");
        assert_eq!(result[0].state, EvidenceSupportState::Unassessed);
        assert!(result[0]
            .reasons
            .contains(&EvidenceLineageReason::DerivationRecordMissing));
    }

    #[test]
    fn missing_parent_evidence_is_unassessed() {
        let result = qualify_evidence_lineage(
            &[receipt("ratio", EvidenceOrigin::DerivedMeasurement)],
            &[derivation("ratio", &["missing-input"])],
        )
        .expect("missing parent is incomplete evidence");
        assert_eq!(result[0].state, EvidenceSupportState::Unassessed);
        assert!(result[0]
            .reasons
            .contains(&EvidenceLineageReason::InputEvidenceMissing));
    }

    #[test]
    fn failed_parent_integrity_rejects_derived_lineage() {
        let mut parent = receipt("harvest", EvidenceOrigin::DirectMeasurement);
        parent.source.integrity = SourceIntegrityState::Failed;
        let result = qualify_evidence_lineage(
            &[parent, receipt("ratio", EvidenceOrigin::DerivedMeasurement)],
            &[derivation("ratio", &["harvest"])],
        )
        .expect("well-shaped graph with known bad parent");
        let ratio = result.iter().find(|item| item.evidence_id == "ratio").unwrap();
        assert_eq!(ratio.state, EvidenceSupportState::NotSupported);
        assert!(ratio
            .reasons
            .contains(&EvidenceLineageReason::InputEvidenceNotSupported));
    }

    #[test]
    fn unverified_ancestor_keeps_lineage_unassessed() {
        let mut parent = receipt("harvest", EvidenceOrigin::DirectMeasurement);
        parent.source.integrity = SourceIntegrityState::Unverified;
        let result = qualify_evidence_lineage(
            &[parent, receipt("ratio", EvidenceOrigin::DerivedMeasurement)],
            &[derivation("ratio", &["harvest"])],
        )
        .expect("well-shaped graph with unverified parent");
        let ratio = result.iter().find(|item| item.evidence_id == "ratio").unwrap();
        assert_eq!(ratio.state, EvidenceSupportState::Unassessed);
        assert!(ratio
            .reasons
            .contains(&EvidenceLineageReason::InputEvidenceUnassessed));
    }

    #[test]
    fn parent_receipt_must_satisfy_its_declared_metric_and_unit() {
        let mut item = derivation("ratio", &["harvest"]);
        item.inputs[0].requirement.metric = "incorrect_harvest_metric".to_owned();
        item.inputs[0].requirement.unit = "kg".to_owned();
        let result = qualify_evidence_lineage(
            &[
                receipt("harvest", EvidenceOrigin::DirectMeasurement),
                receipt("ratio", EvidenceOrigin::DerivedMeasurement),
            ],
            &[item],
        )
        .expect("a semantic mismatch is an evidence rejection");
        let ratio = result.iter().find(|item| item.evidence_id == "ratio").unwrap();
        assert_eq!(ratio.state, EvidenceSupportState::NotSupported);
        assert!(ratio
            .reasons
            .contains(&EvidenceLineageReason::InputEvidenceNotSupported));
    }

    #[test]
    fn excessive_derivation_depth_is_rejected_without_unbounded_recursion() {
        let depth = MAX_DERIVATION_DEPTH + 2;
        let mut receipts = Vec::with_capacity(depth + 1);
        let mut derivations = Vec::with_capacity(depth);
        for index in 0..depth {
            let id = format!("node-{index}");
            let parent_id = if index + 1 < depth {
                format!("node-{}", index + 1)
            } else {
                "root".to_owned()
            };
            receipts.push(receipt(&id, EvidenceOrigin::DerivedMeasurement));
            derivations.push(derivation(&id, &[parent_id.as_str()]));
        }
        receipts.push(receipt("root", EvidenceOrigin::DirectMeasurement));
        assert!(matches!(
            qualify_evidence_lineage(&receipts, &derivations),
            Err(EvidenceLineageModelError::MaximumDerivationDepthExceeded(_))
        ));
    }

    #[test]
    fn derivation_cycles_are_rejected() {
        let receipts = vec![
            receipt("first", EvidenceOrigin::DerivedMeasurement),
            receipt("second", EvidenceOrigin::ModelEstimate),
        ];
        let derivations = vec![
            derivation("first", &["second"]),
            derivation("second", &["first"]),
        ];
        assert!(matches!(
            qualify_evidence_lineage(&receipts, &derivations),
            Err(EvidenceLineageModelError::CycleDetected(_))
        ));
    }

    #[test]
    fn malformed_method_digest_is_not_supported() {
        let mut item = derivation("ratio", &["harvest"]);
        item.method_sha256 = "not-a-digest".to_owned();
        let result = qualify_evidence_lineage(
            &[
                receipt("harvest", EvidenceOrigin::DirectMeasurement),
                receipt("ratio", EvidenceOrigin::DerivedMeasurement),
            ],
            &[item],
        )
        .expect("digest defect is an evidence failure");
        let ratio = result.iter().find(|item| item.evidence_id == "ratio").unwrap();
        assert_eq!(ratio.state, EvidenceSupportState::NotSupported);
        assert!(ratio
            .reasons
            .contains(&EvidenceLineageReason::MethodDigestMalformed));
    }

    #[test]
    fn duplicate_parent_links_are_rejected() {
        assert!(matches!(
            qualify_evidence_lineage(
                &[
                    receipt("harvest", EvidenceOrigin::DirectMeasurement),
                    receipt("ratio", EvidenceOrigin::DerivedMeasurement)
                ],
                &[derivation("ratio", &["harvest", "harvest"])]
            ),
            Err(EvidenceLineageModelError::DuplicateInputEvidenceId { .. })
        ));
    }

    #[test]
    fn derivation_for_a_direct_observation_is_rejected() {
        assert_eq!(
            qualify_evidence_lineage(
                &[receipt("harvest", EvidenceOrigin::DirectMeasurement)],
                &[derivation("harvest", &[])]
            ),
            Err(EvidenceLineageModelError::UnexpectedDerivationRecord(
                "harvest".to_owned()
            ))
        );
    }

    #[test]
    fn claim_with_a_complete_derived_lineage_is_supported() {
        let receipts = vec![
            receipt("harvest", EvidenceOrigin::DirectMeasurement),
            receipt("irrigation", EvidenceOrigin::DirectMeasurement),
            receipt("ratio", EvidenceOrigin::DerivedMeasurement),
        ];
        let result = qualify_claim_with_lineage(
            &simple_claim(),
            &receipts,
            &[ClaimEvidenceLink {
                requirement_id: "ratio".to_owned(),
                evidence_id: "ratio".to_owned(),
            }],
            &[derivation("ratio", &["harvest", "irrigation"])],
        )
        .expect("valid claim with lineage");
        assert_eq!(result.state, EvidenceSupportState::Supported);
    }

    #[test]
    fn claim_with_missing_derived_lineage_cannot_pass() {
        let receipts = vec![
            receipt("harvest", EvidenceOrigin::DirectMeasurement),
            receipt("ratio", EvidenceOrigin::DerivedMeasurement),
        ];
        let result = qualify_claim_with_lineage(
            &simple_claim(),
            &receipts,
            &[ClaimEvidenceLink {
                requirement_id: "ratio".to_owned(),
                evidence_id: "ratio".to_owned(),
            }],
            &[],
        )
        .expect("missing lineage is an abstention");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result.requirements[0]
            .reasons
            .contains(&ClaimReason::Lineage(
                EvidenceLineageReason::DerivationRecordMissing
            )));
    }
}
