//! Composite claim evaluation over explicitly linked evidence receipts.
//!
//! This module deliberately does not perform data fusion. Each named claim
//! requirement links to exactly one evidence receipt, which is evaluated by
//! the evidence contract. A future aggregation layer may support multiple
//! receipts per requirement only after defining spatial/temporal coverage,
//! dependence, uncertainty propagation and conflict resolution semantics.

use crate::{
    qualify_evidence, EvidenceAssessment, EvidenceModelError, EvidenceReason, EvidenceReceipt,
    EvidenceRequirement, EvidenceSupportState,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub struct ClaimEvidenceRequirement {
    pub requirement_id: String,
    pub requirement: EvidenceRequirement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceClaim {
    pub claim_id: String,
    pub requirements: Vec<ClaimEvidenceRequirement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimEvidenceLink {
    pub requirement_id: String,
    pub evidence_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClaimReason {
    EvidenceLinkMissing,
    EvidenceReceiptMissing,
    Evidence(EvidenceReason),
    Lineage(crate::EvidenceLineageReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimRequirementAssessment {
    pub requirement_id: String,
    pub evidence_id: Option<String>,
    pub state: EvidenceSupportState,
    pub reasons: Vec<ClaimReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimAssessment {
    pub claim_id: String,
    pub state: EvidenceSupportState,
    pub requirements: Vec<ClaimRequirementAssessment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimModelError {
    EmptyClaimId,
    EmptyRequirements,
    EmptyRequirementId,
    DuplicateRequirementId(String),
    EmptyEvidenceId,
    DuplicateEvidenceReceiptId(String),
    UnknownRequirementLink(String),
    DuplicateRequirementLink(String),
    InvalidEvidenceRequirement(EvidenceModelError),
}

fn roll_up(states: impl Iterator<Item = EvidenceSupportState>) -> EvidenceSupportState {
    let mut has_unassessed = false;
    for state in states {
        match state {
            EvidenceSupportState::NotSupported => {
                return EvidenceSupportState::NotSupported;
            }
            EvidenceSupportState::Unassessed => has_unassessed = true,
            EvidenceSupportState::Supported => {}
        }
    }

    if has_unassessed {
        EvidenceSupportState::Unassessed
    } else {
        EvidenceSupportState::Supported
    }
}

/// Evaluate a composite claim from explicit requirement-to-receipt links.
///
/// Every named requirement must have exactly one link. A missing link or a
/// link to a receipt that is not present produces UNASSESSED. A known failed
/// requirement makes the entire claim NOT_SUPPORTED even if another
/// requirement is unknown. Duplicate/dangling links are malformed input and
/// return a model error rather than being ignored.
pub fn qualify_claim(
    claim: &EvidenceClaim,
    receipts: &[EvidenceReceipt],
    links: &[ClaimEvidenceLink],
) -> Result<ClaimAssessment, ClaimModelError> {
    if claim.claim_id.trim().is_empty() {
        return Err(ClaimModelError::EmptyClaimId);
    }
    if claim.requirements.is_empty() {
        return Err(ClaimModelError::EmptyRequirements);
    }

    let mut requirement_ids = HashSet::with_capacity(claim.requirements.len());
    for requirement in &claim.requirements {
        if requirement.requirement_id.trim().is_empty() {
            return Err(ClaimModelError::EmptyRequirementId);
        }
        if !requirement_ids.insert(requirement.requirement_id.as_str()) {
            return Err(ClaimModelError::DuplicateRequirementId(
                requirement.requirement_id.clone(),
            ));
        }
    }

    let mut receipt_by_id = HashMap::with_capacity(receipts.len());
    for receipt in receipts {
        if receipt.evidence_id.trim().is_empty() {
            return Err(ClaimModelError::EmptyEvidenceId);
        }
        if receipt_by_id
            .insert(receipt.evidence_id.as_str(), receipt)
            .is_some()
        {
            return Err(ClaimModelError::DuplicateEvidenceReceiptId(
                receipt.evidence_id.clone(),
            ));
        }
    }

    let mut link_by_requirement = HashMap::with_capacity(links.len());
    for link in links {
        if link.evidence_id.trim().is_empty() {
            return Err(ClaimModelError::EmptyEvidenceId);
        }
        if !requirement_ids.contains(link.requirement_id.as_str()) {
            return Err(ClaimModelError::UnknownRequirementLink(
                link.requirement_id.clone(),
            ));
        }
        if link_by_requirement
            .insert(link.requirement_id.as_str(), link.evidence_id.as_str())
            .is_some()
        {
            return Err(ClaimModelError::DuplicateRequirementLink(
                link.requirement_id.clone(),
            ));
        }
    }

    let mut assessments = Vec::with_capacity(claim.requirements.len());
    for requirement in &claim.requirements {
        let link = link_by_requirement.get(requirement.requirement_id.as_str());

        let assessment = match link {
            None => ClaimRequirementAssessment {
                requirement_id: requirement.requirement_id.clone(),
                evidence_id: None,
                state: EvidenceSupportState::Unassessed,
                reasons: vec![ClaimReason::EvidenceLinkMissing],
            },
            Some(evidence_id) => match receipt_by_id.get(evidence_id) {
                None => ClaimRequirementAssessment {
                    requirement_id: requirement.requirement_id.clone(),
                    evidence_id: Some((*evidence_id).to_owned()),
                    state: EvidenceSupportState::Unassessed,
                    reasons: vec![ClaimReason::EvidenceReceiptMissing],
                },
                Some(receipt) => {
                    let result: EvidenceAssessment =
                        qualify_evidence(receipt, &requirement.requirement)
                            .map_err(ClaimModelError::InvalidEvidenceRequirement)?;
                    ClaimRequirementAssessment {
                        requirement_id: requirement.requirement_id.clone(),
                        evidence_id: Some((*evidence_id).to_owned()),
                        state: result.state,
                        reasons: result
                            .reasons
                            .into_iter()
                            .map(ClaimReason::Evidence)
                            .collect(),
                    }
                }
            },
        };
        assessments.push(assessment);
    }

    let state = roll_up(assessments.iter().map(|item| item.state));
    Ok(ClaimAssessment {
        claim_id: claim.claim_id.clone(),
        state,
        requirements: assessments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CalibrationState, EvidenceOrigin, EvidenceSource, EvidenceUncertainty, SourceIntegrityState,
    };

    fn receipt(evidence_id: &str, metric: &str, unit: &str) -> EvidenceReceipt {
        EvidenceReceipt {
            evidence_id: evidence_id.to_owned(),
            metric: metric.to_owned(),
            unit: unit.to_owned(),
            origin: EvidenceOrigin::DirectMeasurement,
            source: EvidenceSource {
                source_id: format!("sensor-{evidence_id}"),
                source_uri: format!("urn:example:{evidence_id}"),
                sha256: "a".repeat(64),
                integrity: SourceIntegrityState::Verified,
            },
            coordinate_frame_id: Some("site-local-v1".to_owned()),
            spatial_coverage_m2: Some(100.0),
            spatial_resolution_m: Some(0.5),
            observed_start_unix_seconds: Some(1_000),
            observed_end_unix_seconds: Some(2_000),
            expected_samples: Some(100),
            observed_samples: Some(100),
            calibration: CalibrationState::Passed,
            uncertainty: Some(EvidenceUncertainty {
                value: 0.01,
                unit: unit.to_owned(),
                coverage_level: Some(0.95),
            }),
        }
    }

    fn requirement(metric: &str, unit: &str) -> EvidenceRequirement {
        EvidenceRequirement {
            metric: metric.to_owned(),
            unit: unit.to_owned(),
            allowed_origins: vec![EvidenceOrigin::DirectMeasurement],
            coordinate_frame_id: Some("site-local-v1".to_owned()),
            minimum_spatial_coverage_m2: Some(80.0),
            maximum_spatial_resolution_m: Some(1.0),
            required_start_unix_seconds: Some(1_100),
            required_end_unix_seconds: Some(1_900),
            minimum_observed_samples: Some(90),
            minimum_completeness_fraction: Some(0.95),
            require_verified_source: true,
            require_calibrated_instrument: true,
            require_uncertainty: true,
        }
    }

    fn composite_claim() -> EvidenceClaim {
        EvidenceClaim {
            claim_id: "water-efficient-garden".to_owned(),
            requirements: vec![
                ClaimEvidenceRequirement {
                    requirement_id: "harvest".to_owned(),
                    requirement: requirement("edible_harvest", "kg"),
                },
                ClaimEvidenceRequirement {
                    requirement_id: "irrigation".to_owned(),
                    requirement: requirement("irrigation_volume", "L"),
                },
            ],
        }
    }

    #[test]
    fn all_linked_requirements_supported_supports_composite_claim() {
        let receipts = vec![
            receipt("harvest-01", "edible_harvest", "kg"),
            receipt("water-01", "irrigation_volume", "L"),
        ];
        let links = vec![
            ClaimEvidenceLink {
                requirement_id: "harvest".to_owned(),
                evidence_id: "harvest-01".to_owned(),
            },
            ClaimEvidenceLink {
                requirement_id: "irrigation".to_owned(),
                evidence_id: "water-01".to_owned(),
            },
        ];

        let result = qualify_claim(&composite_claim(), &receipts, &links)
            .expect("well-formed composite claim");
        assert_eq!(result.state, EvidenceSupportState::Supported);
        assert!(result
            .requirements
            .iter()
            .all(|item| item.reasons.is_empty()));
    }

    #[test]
    fn missing_requirement_link_makes_claim_unassessed() {
        let receipts = vec![receipt("harvest-01", "edible_harvest", "kg")];
        let links = vec![ClaimEvidenceLink {
            requirement_id: "harvest".to_owned(),
            evidence_id: "harvest-01".to_owned(),
        }];

        let result = qualify_claim(&composite_claim(), &receipts, &links)
            .expect("well-formed but incomplete evidence graph");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result.requirements.iter().any(|item| {
            item.requirement_id == "irrigation"
                && item.reasons == vec![ClaimReason::EvidenceLinkMissing]
        }));
    }

    #[test]
    fn dangling_receipt_reference_is_unassessed_not_supported() {
        let links = vec![
            ClaimEvidenceLink {
                requirement_id: "harvest".to_owned(),
                evidence_id: "not-present".to_owned(),
            },
            ClaimEvidenceLink {
                requirement_id: "irrigation".to_owned(),
                evidence_id: "also-absent".to_owned(),
            },
        ];
        let result = qualify_claim(&composite_claim(), &[], &links)
            .expect("well-formed references with missing evidence");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result
            .requirements
            .iter()
            .all(|item| item.reasons == vec![ClaimReason::EvidenceReceiptMissing]));
    }

    #[test]
    fn failed_requirement_dominates_missing_requirement() {
        let mut harvest = receipt("harvest-01", "wrong_metric", "kg");
        harvest.metric = "wrong_metric".to_owned();
        let receipts = vec![harvest];
        let links = vec![
            ClaimEvidenceLink {
                requirement_id: "harvest".to_owned(),
                evidence_id: "harvest-01".to_owned(),
            },
            ClaimEvidenceLink {
                requirement_id: "irrigation".to_owned(),
                evidence_id: "missing-water".to_owned(),
            },
        ];
        let result = qualify_claim(&composite_claim(), &receipts, &links)
            .expect("well-formed mixed evidence");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
    }

    #[test]
    fn duplicate_requirement_links_are_rejected() {
        let links = vec![
            ClaimEvidenceLink {
                requirement_id: "harvest".to_owned(),
                evidence_id: "a".to_owned(),
            },
            ClaimEvidenceLink {
                requirement_id: "harvest".to_owned(),
                evidence_id: "b".to_owned(),
            },
        ];
        assert_eq!(
            qualify_claim(&composite_claim(), &[], &links),
            Err(ClaimModelError::DuplicateRequirementLink(
                "harvest".to_owned()
            ))
        );
    }

    #[test]
    fn link_to_unknown_requirement_is_rejected() {
        let links = vec![ClaimEvidenceLink {
            requirement_id: "unknown".to_owned(),
            evidence_id: "obs".to_owned(),
        }];
        assert_eq!(
            qualify_claim(&composite_claim(), &[], &links),
            Err(ClaimModelError::UnknownRequirementLink(
                "unknown".to_owned()
            ))
        );
    }

    #[test]
    fn duplicate_receipt_ids_are_rejected() {
        let receipts = vec![
            receipt("same", "edible_harvest", "kg"),
            receipt("same", "irrigation_volume", "L"),
        ];
        assert_eq!(
            qualify_claim(&composite_claim(), &receipts, &[]),
            Err(ClaimModelError::DuplicateEvidenceReceiptId(
                "same".to_owned()
            ))
        );
    }

    #[test]
    fn duplicate_requirement_ids_are_rejected() {
        let mut claim = composite_claim();
        claim.requirements[1].requirement_id = "harvest".to_owned();
        assert_eq!(
            qualify_claim(&claim, &[], &[]),
            Err(ClaimModelError::DuplicateRequirementId(
                "harvest".to_owned()
            ))
        );
    }
}
