//! Fail-closed semantic preservation comparison for declared essential properties.
//!
//! This crate compares observations supplied by independent, separately qualified
//! reader paths against a frozen representation profile. It does not parse files,
//! render documents, authenticate evidence, verify bitstream fixity, or authorize
//! migration. Those claims remain owned by their respective external evaluators.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceStatus {
    Pass,
    Fail,
    Incomplete,
    NotEvaluated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticDisposition {
    Pass,
    Fail,
    Incomplete,
    NotEvaluated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparator {
    ExactText,
    ExactInteger,
    ExactBoolean,
    Sha256,
    IntegerAbsoluteTolerance { max_delta: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemanticValue {
    Text(String),
    Integer(u64),
    Boolean(bool),
    Sha256(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EssentialProperty {
    pub property_id: String,
    /// Stable requirement in the Designated Community profile.
    pub community_requirement_id: String,
    /// Why this property matters to the stated purpose/use.
    pub significance_rationale: String,
    /// Versioned, named measurement/validation procedure.
    pub verification_method_id: String,
    /// Consequence if this property is not preserved.
    pub risk_if_lost: String,
    pub unit: String,
    pub comparator: Comparator,
    pub expected: SemanticValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndependenceAssessment {
    pub status: EvidenceStatus,
    pub assessment_id: String,
    pub assessment_sha256: String,
    /// The externally assessed union of dependencies shared by any reader pair.
    pub assessed_shared_dependency_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepresentationProfile {
    pub profile_id: String,
    pub profile_sha256: String,
    pub format_identifier: String,
    pub format_version: String,
    pub designated_community_profile_id: String,
    pub essential_properties: Vec<EssentialProperty>,
    pub independence_assessment: IndependenceAssessment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyObservation {
    pub observation_id: String,
    pub evidence_sha256: String,
    pub property_id: String,
    pub status: EvidenceStatus,
    pub value: Option<SemanticValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderEvidence {
    pub reader_id: String,
    pub reader_receipt_id: String,
    pub reader_receipt_sha256: String,
    pub implementation_id: String,
    pub build_sha256: String,
    pub dependency_ids: Vec<String>,
    pub evidence_status: EvidenceStatus,
    pub observations: Vec<PropertyObservation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticTrial {
    pub object_id: String,
    pub object_sha256: String,
    pub readers: Vec<ReaderEvidence>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractError {
    InvalidProfileId,
    InvalidProfileDigest,
    MissingFormatIdentity,
    MissingDesignatedCommunityProfile,
    EmptyEssentialProperties,
    InvalidPropertyId,
    DuplicatePropertyId,
    EmptyPropertyUnit,
    InvalidCommunityRequirementId,
    EmptySignificanceRationale,
    InvalidVerificationMethodId,
    EmptyRiskIfLost,
    ExpectedValueTypeMismatch,
    InvalidExpectedDigest,
    InvalidIndependenceAssessmentId,
    InvalidIndependenceAssessmentDigest,
    DuplicateAssessedDependency,
    InvalidObjectId,
    InvalidObjectDigest,
    EmptyReaderSet,
    InvalidReaderId,
    DuplicateReaderId,
    InvalidImplementationId,
    InvalidReaderBuildDigest,
    DuplicateReaderDependency,
    InvalidDependencyId,
    DuplicatePropertyObservation,
    UnknownPropertyObservation,
    InvalidObservationPropertyId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderPropertyResult {
    pub reader_id: String,
    pub observation_id: Option<String>,
    pub evidence_sha256: Option<String>,
    pub observed_value: Option<SemanticValue>,
    pub status: EvidenceStatus,
    /// None when the observation was missing, incomplete, or not evaluated.
    pub matches_expected: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EssentialPropertyResult {
    pub property_id: String,
    pub community_requirement_id: String,
    pub significance_rationale: String,
    pub verification_method_id: String,
    pub risk_if_lost: String,
    pub unit: String,
    pub comparator: Comparator,
    pub expected: SemanticValue,
    pub status: EvidenceStatus,
    pub reader_results: Vec<ReaderPropertyResult>,
    pub readers_agree: EvidenceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderReceiptRef {
    pub reader_id: String,
    pub reader_receipt_id: String,
    pub reader_receipt_sha256: String,
    pub implementation_id: String,
    pub build_sha256: String,
    pub dependency_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticReceipt {
    pub profile_id: String,
    pub profile_sha256: String,
    pub object_id: String,
    pub object_sha256: String,
    pub independence_assessment_id: String,
    pub independence_assessment_sha256: String,
    pub disposition: SemanticDisposition,
    pub reader_ids: Vec<String>,
    pub reader_evidence: Vec<ReaderReceiptRef>,
    pub observed_shared_dependency_ids: Vec<String>,
    pub independence_status: EvidenceStatus,
    pub essential_property_results: Vec<EssentialPropertyResult>,
    /// Semantic evaluation never grants migration or source-discard authority.
    pub migration_authorized: bool,
    pub source_retention_required: bool,
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 160
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(byte, b'.' | b'_' | b':' | b'-' | b'/')
        })
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn duplicate<T: PartialEq>(values: &[T]) -> bool {
    values
        .iter()
        .enumerate()
        .any(|(index, value)| values[..index].contains(value))
}

fn value_matches(property: &EssentialProperty, value: &SemanticValue) -> bool {
    match (property.comparator, &property.expected, value) {
        (Comparator::ExactText, SemanticValue::Text(expected), SemanticValue::Text(actual)) => {
            expected == actual
        }
        (
            Comparator::ExactInteger,
            SemanticValue::Integer(expected),
            SemanticValue::Integer(actual),
        ) => expected == actual,
        (
            Comparator::ExactBoolean,
            SemanticValue::Boolean(expected),
            SemanticValue::Boolean(actual),
        ) => expected == actual,
        (Comparator::Sha256, SemanticValue::Sha256(expected), SemanticValue::Sha256(actual)) => {
            expected.eq_ignore_ascii_case(actual)
        }
        (
            Comparator::IntegerAbsoluteTolerance { max_delta },
            SemanticValue::Integer(expected),
            SemanticValue::Integer(actual),
        ) => expected.abs_diff(*actual) <= max_delta,
        _ => false,
    }
}

fn values_agree(property: &EssentialProperty, left: &SemanticValue, right: &SemanticValue) -> bool {
    match (property.comparator, left, right) {
        (Comparator::ExactText, SemanticValue::Text(a), SemanticValue::Text(b)) => a == b,
        (Comparator::ExactInteger, SemanticValue::Integer(a), SemanticValue::Integer(b)) => a == b,
        (Comparator::ExactBoolean, SemanticValue::Boolean(a), SemanticValue::Boolean(b)) => a == b,
        (Comparator::Sha256, SemanticValue::Sha256(a), SemanticValue::Sha256(b)) => {
            a.eq_ignore_ascii_case(b)
        }
        (
            Comparator::IntegerAbsoluteTolerance { max_delta },
            SemanticValue::Integer(a),
            SemanticValue::Integer(b),
        ) => a.abs_diff(*b) <= max_delta,
        _ => false,
    }
}

fn property_status(results: &[ReaderPropertyResult], agreement: EvidenceStatus) -> EvidenceStatus {
    if agreement == EvidenceStatus::Fail
        || results.iter().any(|result| result.status == EvidenceStatus::Fail)
    {
        return EvidenceStatus::Fail;
    }
    if results.iter().all(|result| result.status == EvidenceStatus::NotEvaluated) {
        return EvidenceStatus::NotEvaluated;
    }
    if agreement != EvidenceStatus::Pass
        || results
            .iter()
            .any(|result| result.status != EvidenceStatus::Pass)
    {
        return EvidenceStatus::Incomplete;
    }
    EvidenceStatus::Pass
}

fn shared_dependencies(readers: &[ReaderEvidence]) -> Vec<String> {
    let mut shared = BTreeSet::new();
    for left_index in 0..readers.len() {
        for right_index in (left_index + 1)..readers.len() {
            for dependency in &readers[left_index].dependency_ids {
                if readers[right_index].dependency_ids.contains(dependency) {
                    shared.insert(dependency.clone());
                }
            }
        }
    }
    shared.into_iter().collect()
}

fn validate(
    profile: &RepresentationProfile,
    trial: &SemanticTrial,
) -> Result<(), ContractError> {
    if !valid_id(&profile.profile_id) {
        return Err(ContractError::InvalidProfileId);
    }
    if !valid_sha256(&profile.profile_sha256) {
        return Err(ContractError::InvalidProfileDigest);
    }
    if profile.format_identifier.trim().is_empty() || profile.format_version.trim().is_empty() {
        return Err(ContractError::MissingFormatIdentity);
    }
    if !valid_id(&profile.designated_community_profile_id) {
        return Err(ContractError::MissingDesignatedCommunityProfile);
    }
    if profile.essential_properties.is_empty() {
        return Err(ContractError::EmptyEssentialProperties);
    }
    for (index, property) in profile.essential_properties.iter().enumerate() {
        if !valid_id(&property.property_id) {
            return Err(ContractError::InvalidPropertyId);
        }
        if profile.essential_properties[..index]
            .iter()
            .any(|seen| seen.property_id == property.property_id)
        {
            return Err(ContractError::DuplicatePropertyId);
        }
        if !valid_id(&property.community_requirement_id) {
            return Err(ContractError::InvalidCommunityRequirementId);
        }
        if property.significance_rationale.trim().is_empty() {
            return Err(ContractError::EmptySignificanceRationale);
        }
        if !valid_id(&property.verification_method_id) {
            return Err(ContractError::InvalidVerificationMethodId);
        }
        if property.risk_if_lost.trim().is_empty() {
            return Err(ContractError::EmptyRiskIfLost);
        }
        if property.unit.trim().is_empty() {
            return Err(ContractError::EmptyPropertyUnit);
        }
        let expected_type_matches = matches!(
            (property.comparator, &property.expected),
            (Comparator::ExactText, SemanticValue::Text(_))
                | (Comparator::ExactInteger, SemanticValue::Integer(_))
                | (Comparator::ExactBoolean, SemanticValue::Boolean(_))
                | (Comparator::Sha256, SemanticValue::Sha256(_))
                | (
                    Comparator::IntegerAbsoluteTolerance { .. },
                    SemanticValue::Integer(_)
                )
        );
        if !expected_type_matches {
            return Err(ContractError::ExpectedValueTypeMismatch);
        }
        if let SemanticValue::Sha256(digest) = &property.expected {
            if !valid_sha256(digest) {
                return Err(ContractError::InvalidExpectedDigest);
            }
        }
    }

    let assessment = &profile.independence_assessment;
    if !valid_id(&assessment.assessment_id) {
        return Err(ContractError::InvalidIndependenceAssessmentId);
    }
    if !valid_sha256(&assessment.assessment_sha256) {
        return Err(ContractError::InvalidIndependenceAssessmentDigest);
    }
    if duplicate(&assessment.assessed_shared_dependency_ids) {
        return Err(ContractError::DuplicateAssessedDependency);
    }
    if assessment
        .assessed_shared_dependency_ids
        .iter()
        .any(|id| !valid_id(id))
    {
        return Err(ContractError::InvalidDependencyId);
    }

    if !valid_id(&trial.object_id) {
        return Err(ContractError::InvalidObjectId);
    }
    if !valid_sha256(&trial.object_sha256) {
        return Err(ContractError::InvalidObjectDigest);
    }
    if trial.readers.is_empty() {
        return Err(ContractError::EmptyReaderSet);
    }

    let mut reader_receipt_ids = BTreeSet::new();
    let mut observation_ids = BTreeSet::new();
    for (reader_index, reader) in trial.readers.iter().enumerate() {
        if !valid_id(&reader.reader_id) {
            return Err(ContractError::InvalidReaderId);
        }
        if trial.readers[..reader_index]
            .iter()
            .any(|seen| seen.reader_id == reader.reader_id)
        {
            return Err(ContractError::DuplicateReaderId);
        }
        if !valid_id(&reader.reader_receipt_id) {
            return Err(ContractError::InvalidReaderReceiptId);
        }
        if !valid_sha256(&reader.reader_receipt_sha256) {
            return Err(ContractError::InvalidReaderReceiptDigest);
        }
        if !reader_receipt_ids.insert(reader.reader_receipt_id.as_str()) {
            return Err(ContractError::DuplicateReaderReceiptId);
        }
        if !valid_id(&reader.implementation_id) {
            return Err(ContractError::InvalidImplementationId);
        }
        if !valid_sha256(&reader.build_sha256) {
            return Err(ContractError::InvalidReaderBuildDigest);
        }
        if reader.dependency_ids.iter().any(|id| !valid_id(id)) {
            return Err(ContractError::InvalidDependencyId);
        }
        if duplicate(&reader.dependency_ids) {
            return Err(ContractError::DuplicateReaderDependency);
        }
        for (observation_index, observation) in reader.observations.iter().enumerate() {
            if !valid_id(&observation.observation_id) {
                return Err(ContractError::InvalidObservationId);
            }
            if !valid_sha256(&observation.evidence_sha256) {
                return Err(ContractError::InvalidObservationDigest);
            }
            if !observation_ids.insert(observation.observation_id.as_str()) {
                return Err(ContractError::DuplicateObservationId);
            }
            if !valid_id(&observation.property_id) {
                return Err(ContractError::InvalidObservationPropertyId);
            }
            if reader.observations[..observation_index]
                .iter()
                .any(|seen| seen.property_id == observation.property_id)
            {
                return Err(ContractError::DuplicatePropertyObservation);
            }
            if !profile
                .essential_properties
                .iter()
                .any(|property| property.property_id == observation.property_id)
            {
                return Err(ContractError::UnknownPropertyObservation);
            }
        }
    }

    Ok(())
}

/// Evaluate declared essential properties across reader paths.
///
/// The independence assessment is supplied by an external common-cause authority.
/// This function compares the declared pairwise dependency overlap with that
/// assessment; it does not authenticate the assessment or prove reader independence.
pub fn evaluate_semantics(
    profile: &RepresentationProfile,
    trial: &SemanticTrial,
) -> Result<SemanticReceipt, ContractError> {
    validate(profile, trial)?;

    let mut ordered_readers: Vec<&ReaderEvidence> = trial.readers.iter().collect();
    ordered_readers.sort_by(|left, right| left.reader_id.cmp(&right.reader_id));

    let observed_shared = shared_dependencies(&trial.readers);
    let assessed_shared = {
        let mut values = profile
            .independence_assessment
            .assessed_shared_dependency_ids
            .clone();
        values.sort();
        values
    };

    let same_implementation_identity = trial.readers.iter().enumerate().any(|(index, reader)| {
        trial.readers[..index]
            .iter()
            .any(|seen| seen.implementation_id == reader.implementation_id)
    });
    let same_build_identity = trial.readers.iter().enumerate().any(|(index, reader)| {
        trial.readers[..index]
            .iter()
            .any(|seen| seen.build_sha256 == reader.build_sha256)
    });
    let mut independence_status = if same_implementation_identity || same_build_identity {
        EvidenceStatus::Fail
    } else {
        profile.independence_assessment.status
    };
    if trial.readers.len() < 2 || observed_shared != assessed_shared {
        if independence_status != EvidenceStatus::Fail {
            independence_status = EvidenceStatus::Incomplete;
        }
    }

    let all_readers_not_evaluated = trial
        .readers
        .iter()
        .all(|reader| reader.evidence_status == EvidenceStatus::NotEvaluated)
        && independence_status == EvidenceStatus::NotEvaluated;
    if all_readers_not_evaluated {
        return Ok(SemanticReceipt {
            profile_id: profile.profile_id.clone(),
            profile_sha256: profile.profile_sha256.clone(),
            object_id: trial.object_id.clone(),
            object_sha256: trial.object_sha256.clone(),
            independence_assessment_id: profile.independence_assessment.assessment_id.clone(),
            independence_assessment_sha256: profile.independence_assessment.assessment_sha256.clone(),
            disposition: SemanticDisposition::NotEvaluated,
            reader_ids: ordered_readers.iter().map(|reader| reader.reader_id.clone()).collect(),
            reader_evidence: ordered_readers.iter().map(|reader| ReaderReceiptRef {
                reader_id: reader.reader_id.clone(),
                reader_receipt_id: reader.reader_receipt_id.clone(),
                reader_receipt_sha256: reader.reader_receipt_sha256.clone(),
                implementation_id: reader.implementation_id.clone(),
                build_sha256: reader.build_sha256.clone(),
                dependency_ids: reader.dependency_ids.clone(),
            }).collect(),
            observed_shared_dependency_ids: observed_shared,
            independence_status,
            essential_property_results: Vec::new(),
            migration_authorized: false,
            source_retention_required: true,
        });
    }

    let mut property_results = Vec::with_capacity(profile.essential_properties.len());
    for property in &profile.essential_properties {
        let mut reader_results = Vec::with_capacity(ordered_readers.len());
        let mut passing_values: Vec<(String, SemanticValue)> = Vec::new();

        for reader in &ordered_readers {
            let observation = reader
                .observations
                .iter()
                .find(|observation| observation.property_id == property.property_id);
            let observation_id = observation.map(|item| item.observation_id.clone());
            let evidence_sha256 = observation.map(|item| item.evidence_sha256.clone());
            let observed_value = observation.and_then(|item| item.value.clone());

            let result = if reader.evidence_status == EvidenceStatus::Fail {
                ReaderPropertyResult {
                    reader_id: reader.reader_id.clone(),
                    observation_id,
                    evidence_sha256,
                    observed_value,
                    status: EvidenceStatus::Fail,
                    matches_expected: Some(false),
                }
            } else if reader.evidence_status == EvidenceStatus::Incomplete {
                ReaderPropertyResult {
                    reader_id: reader.reader_id.clone(),
                    observation_id,
                    evidence_sha256,
                    observed_value,
                    status: EvidenceStatus::Incomplete,
                    matches_expected: None,
                }
            } else if reader.evidence_status == EvidenceStatus::NotEvaluated {
                ReaderPropertyResult {
                    reader_id: reader.reader_id.clone(),
                    observation_id,
                    evidence_sha256,
                    observed_value,
                    status: EvidenceStatus::NotEvaluated,
                    matches_expected: None,
                }
            } else {
                match observation {
                    None => ReaderPropertyResult {
                        reader_id: reader.reader_id.clone(),
                        observation_id: None,
                        evidence_sha256: None,
                        observed_value: None,
                        status: EvidenceStatus::Incomplete,
                        matches_expected: None,
                    },
                    Some(item) if item.status != EvidenceStatus::Pass => ReaderPropertyResult {
                        reader_id: reader.reader_id.clone(),
                        observation_id,
                        evidence_sha256,
                        observed_value,
                        status: item.status,
                        matches_expected: None,
                    },
                    Some(item) => match &item.value {
                        None => ReaderPropertyResult {
                            reader_id: reader.reader_id.clone(),
                            observation_id,
                            evidence_sha256,
                            observed_value,
                            status: EvidenceStatus::Incomplete,
                            matches_expected: None,
                        },
                        Some(value) => {
                            let matches = value_matches(property, value);
                            if matches {
                                passing_values.push((reader.reader_id.clone(), value.clone()));
                            }
                            ReaderPropertyResult {
                                reader_id: reader.reader_id.clone(),
                                observation_id,
                                evidence_sha256,
                                observed_value,
                                status: if matches {
                                    EvidenceStatus::Pass
                                } else {
                                    EvidenceStatus::Fail
                                },
                                matches_expected: Some(matches),
                            }
                        }
                    },
                }
            };
            reader_results.push(result);
        }

        let readers_agree = if passing_values.len() < 2 {
            EvidenceStatus::Incomplete
        } else {
            let mut disagree = false;
            for left_index in 0..passing_values.len() {
                for right_index in (left_index + 1)..passing_values.len() {
                    if !values_agree(
                        property,
                        &passing_values[left_index].1,
                        &passing_values[right_index].1,
                    ) {
                        disagree = true;
                    }
                }
            }
            if disagree {
                EvidenceStatus::Fail
            } else {
                EvidenceStatus::Pass
            }
        };

        let status = property_status(&reader_results, readers_agree);
        property_results.push(EssentialPropertyResult {
            property_id: property.property_id.clone(),
            community_requirement_id: property.community_requirement_id.clone(),
            significance_rationale: property.significance_rationale.clone(),
            verification_method_id: property.verification_method_id.clone(),
            risk_if_lost: property.risk_if_lost.clone(),
            unit: property.unit.clone(),
            comparator: property.comparator,
            expected: property.expected.clone(),
            status,
            reader_results,
            readers_agree,
        });
    }

    let property_statuses: Vec<EvidenceStatus> = property_results
        .iter()
        .map(|result| result.status)
        .collect();
    let reader_statuses: Vec<EvidenceStatus> = ordered_readers
        .iter()
        .map(|reader| reader.evidence_status)
        .collect();

    let disposition = if independence_status == EvidenceStatus::Fail
        || property_statuses.contains(&EvidenceStatus::Fail)
        || reader_statuses.contains(&EvidenceStatus::Fail)
    {
        SemanticDisposition::Fail
    } else if independence_status != EvidenceStatus::Pass
        || property_statuses
            .iter()
            .any(|status| *status != EvidenceStatus::Pass)
        || reader_statuses
            .iter()
            .any(|status| *status != EvidenceStatus::Pass)
        || trial.readers.len() < 2
    {
        SemanticDisposition::Incomplete
    } else {
        SemanticDisposition::Pass
    };

    Ok(SemanticReceipt {
        profile_id: profile.profile_id.clone(),
        profile_sha256: profile.profile_sha256.clone(),
        object_id: trial.object_id.clone(),
        object_sha256: trial.object_sha256.clone(),
        independence_assessment_id: profile.independence_assessment.assessment_id.clone(),
        independence_assessment_sha256: profile.independence_assessment.assessment_sha256.clone(),
        disposition,
        reader_ids: ordered_readers.iter().map(|reader| reader.reader_id.clone()).collect(),
        reader_evidence: ordered_readers.iter().map(|reader| ReaderReceiptRef {
            reader_id: reader.reader_id.clone(),
            reader_receipt_id: reader.reader_receipt_id.clone(),
            reader_receipt_sha256: reader.reader_receipt_sha256.clone(),
            implementation_id: reader.implementation_id.clone(),
            build_sha256: reader.build_sha256.clone(),
            dependency_ids: reader.dependency_ids.clone(),
        }).collect(),
        observed_shared_dependency_ids: observed_shared,
        independence_status,
        essential_property_results: property_results,
        migration_authorized: false,
        source_retention_required: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(byte: char) -> String {
        std::iter::repeat_n(byte, 64).collect()
    }

    fn property(property_id: &str, expected: SemanticValue, comparator: Comparator, unit: &str) -> EssentialProperty {
        EssentialProperty {
            property_id: property_id.into(),
            community_requirement_id: format!("REQ-{property_id}"),
            significance_rationale: format!("The designated community requires preservation of {property_id}."),
            verification_method_id: format!("METHOD-{property_id}-V1"),
            risk_if_lost: format!("Loss of {property_id} can impair continued use or interpretation."),
            unit: unit.into(),
            comparator,
            expected,
        }
    }

    fn observation(
        reader_id: &str,
        property_id: &str,
        value: SemanticValue,
    ) -> PropertyObservation {
        PropertyObservation {
            observation_id: format!("{reader_id}-observation-{property_id}"),
            evidence_sha256: digest('e'),
            property_id: property_id.into(),
            status: EvidenceStatus::Pass,
            value: Some(value),
        }
    }

    fn reader(
        reader_id: &str,
        implementation_id: &str,
        build: char,
        dependencies: &[&str],
    ) -> ReaderEvidence {
        ReaderEvidence {
            reader_id: reader_id.into(),
            reader_receipt_id: format!("{reader_id}-receipt"),
            reader_receipt_sha256: digest('f'),
            implementation_id: implementation_id.into(),
            build_sha256: digest(build),
            dependency_ids: dependencies.iter().map(|value| (*value).into()).collect(),
            evidence_status: EvidenceStatus::Pass,
            observations: vec![
                observation(reader_id, "page_count", SemanticValue::Integer(12)),
                observation(reader_id, "normalized_text", SemanticValue::Sha256(digest('a'))),
                observation(reader_id, "layout_delta_mpt", SemanticValue::Integer(3)),
            ],
        }
    }

    fn profile() -> RepresentationProfile {
        RepresentationProfile {
            profile_id: "pdf-doc-profile-v0.1".into(),
            profile_sha256: digest('1'),
            format_identifier: "fmt/18".into(),
            format_version: "PDF 2.0".into(),
            designated_community_profile_id: "records-office-v1".into(),
            essential_properties: vec![
                property("page_count", SemanticValue::Integer(12), Comparator::ExactInteger, "pages"),
                property("normalized_text", SemanticValue::Sha256(digest('a')), Comparator::Sha256, "sha256"),
                property(
                    "layout_delta_mpt",
                    SemanticValue::Integer(0),
                    Comparator::IntegerAbsoluteTolerance { max_delta: 5 },
                    "millipoints",
                ),
            ],
            independence_assessment: IndependenceAssessment {
                status: EvidenceStatus::Pass,
                assessment_id: "common-cause-review-001".into(),
                assessment_sha256: digest('2'),
                assessed_shared_dependency_ids: vec!["shared-font-parser".into()],
            },
        }
    }

    fn trial() -> SemanticTrial {
        SemanticTrial {
            object_id: "object-0001".into(),
            object_sha256: digest('3'),
            readers: vec![
                reader("reader-a", "implementation-a", '4', &["shared-font-parser", "renderer-a"]),
                reader("reader-b", "implementation-b", '5', &["shared-font-parser", "renderer-b"]),
            ],
        }
    }

    #[test]
    fn independent_readers_preserving_all_declared_properties_pass() {
        let receipt = evaluate_semantics(&profile(), &trial()).unwrap();
        assert_eq!(receipt.disposition, SemanticDisposition::Pass);
        assert_eq!(receipt.observed_shared_dependency_ids, vec!["shared-font-parser"]);
        assert_eq!(receipt.profile_sha256, digest('1'));
        assert_eq!(receipt.object_sha256, digest('3'));
        assert_eq!(receipt.independence_assessment_id, "common-cause-review-001");
        assert_eq!(receipt.reader_evidence.len(), 2);
        let first_property = &receipt.essential_property_results[0];
        assert_eq!(first_property.reader_results[0].observation_id.as_deref(),
            Some("reader-a-observation-page_count"));
        assert_eq!(first_property.reader_results[0].evidence_sha256.as_deref(), Some(digest('e').as_str()));
        assert_eq!(first_property.reader_results[0].observed_value, Some(SemanticValue::Integer(12)));
        assert!(!receipt.migration_authorized);
        assert!(receipt.source_retention_required);
    }

    #[test]
    fn a_known_essential_property_mismatch_fails() {
        let mut run = trial();
        for reader in &mut run.readers {
            reader.observations[0].value = Some(SemanticValue::Integer(11));
        }
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Fail
        );
    }

    #[test]
    fn missing_essential_property_is_incomplete_not_pass() {
        let mut run = trial();
        run.readers[0].observations.pop();
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Incomplete
        );
    }

    #[test]
    fn numeric_tolerance_is_applied_to_reference_and_reader_agreement() {
        let receipt = evaluate_semantics(&profile(), &trial()).unwrap();
        let layout = receipt
            .essential_property_results
            .iter()
            .find(|result| result.property_id == "layout_delta_mpt")
            .unwrap();
        assert_eq!(layout.status, EvidenceStatus::Pass);
        assert_eq!(layout.readers_agree, EvidenceStatus::Pass);

        let mut divergent = trial();
        divergent.readers[1].observations[2].value = Some(SemanticValue::Integer(9));
        assert_eq!(
            evaluate_semantics(&profile(), &divergent).unwrap().disposition,
            SemanticDisposition::Fail
        );
    }

    #[test]
    fn dependency_overlap_must_match_the_external_assessment() {
        let mut run = trial();
        run.readers[0].dependency_ids.push("hidden-shared-font-library".into());
        run.readers[1].dependency_ids.push("hidden-shared-font-library".into());
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Incomplete
        );
    }

    #[test]
    fn one_reader_never_qualifies_independent_interpretation() {
        let mut run = trial();
        run.readers.pop();
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Incomplete
        );
    }

    #[test]
    fn shared_implementation_identity_is_rejected() {
        let mut run = trial();
        run.readers[1].implementation_id = run.readers[0].implementation_id.clone();
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Fail
        );
    }

    #[test]
    fn duplicate_reader_identity_is_rejected() {
        let mut run = trial();
        run.readers[1].reader_id = run.readers[0].reader_id.clone();
        assert_eq!(
            evaluate_semantics(&profile(), &run),
            Err(ContractError::DuplicateReaderId)
        );
    }

    #[test]
    fn identical_reader_builds_cannot_claim_independence() {
        let mut run = trial();
        run.readers[1].build_sha256 = run.readers[0].build_sha256.clone();
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Fail
        );
    }

    #[test]
    fn duplicate_property_definitions_are_rejected() {
        let mut prof = profile();
        prof.essential_properties.push(prof.essential_properties[0].clone());
        assert_eq!(
            evaluate_semantics(&prof, &trial()),
            Err(ContractError::DuplicatePropertyId)
        );
    }

    #[test]
    fn duplicate_property_observations_are_rejected() {
        let mut run = trial();
        run.readers[0].observations.push(run.readers[0].observations[0].clone());
        assert_eq!(
            evaluate_semantics(&profile(), &run),
            Err(ContractError::DuplicatePropertyObservation)
        );
    }

    #[test]
    fn unknown_property_observations_are_rejected() {
        let mut run = trial();
        run.readers[0].observations.push(observation("reader-a", "unknown_property", SemanticValue::Integer(1)));
        assert_eq!(
            evaluate_semantics(&profile(), &run),
            Err(ContractError::UnknownPropertyObservation)
        );
    }

    #[test]
    fn invalid_reader_evidence_is_a_hard_failure() {
        let mut run = trial();
        run.readers[0].evidence_status = EvidenceStatus::Fail;
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Fail
        );
    }

    #[test]
    fn incomplete_reader_evidence_cannot_be_promoted_to_pass() {
        let mut run = trial();
        run.readers[0].evidence_status = EvidenceStatus::Incomplete;
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Incomplete
        );
    }

    #[test]
    fn failed_independence_assessment_blocks_semantic_acceptance() {
        let mut prof = profile();
        prof.independence_assessment.status = EvidenceStatus::Fail;
        assert_eq!(
            evaluate_semantics(&prof, &trial()).unwrap().disposition,
            SemanticDisposition::Fail
        );
    }

    #[test]
    fn no_run_is_not_evaluated() {
        let mut prof = profile();
        prof.independence_assessment.status = EvidenceStatus::NotEvaluated;
        let mut run = trial();
        for reader in &mut run.readers {
            reader.evidence_status = EvidenceStatus::NotEvaluated;
            for observation in &mut reader.observations {
                observation.status = EvidenceStatus::NotEvaluated;
                observation.value = None;
            }
        }
        assert_eq!(
            evaluate_semantics(&prof, &run).unwrap().disposition,
            SemanticDisposition::NotEvaluated
        );
    }

    #[test]
    fn empty_property_profiles_are_rejected() {
        let mut prof = profile();
        prof.essential_properties.clear();
        assert_eq!(
            evaluate_semantics(&prof, &trial()),
            Err(ContractError::EmptyEssentialProperties)
        );
    }

    #[test]
    fn essential_properties_require_auditable_significance_rationale() {
        let mut prof = profile();
        prof.essential_properties[0].significance_rationale.clear();
        assert_eq!(
            evaluate_semantics(&prof, &trial()),
            Err(ContractError::EmptySignificanceRationale)
        );
        let mut missing_method = profile();
        missing_method.essential_properties[0].verification_method_id.clear();
        assert_eq!(
            evaluate_semantics(&missing_method, &trial()),
            Err(ContractError::InvalidVerificationMethodId)
        );
    }

    #[test]
    fn comparator_value_type_mismatch_fails_closed() {
        let mut run = trial();
        run.readers[0].observations[0].value = Some(SemanticValue::Text("twelve".into()));
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().essential_property_results[0].status,
            EvidenceStatus::Fail
        );
    }

    #[test]
    fn unassessed_or_extra_shared_dependencies_do_not_pass() {
        let mut prof = profile();
        prof.independence_assessment.assessed_shared_dependency_ids.push("unobserved-dependency".into());
        assert_eq!(
            evaluate_semantics(&prof, &trial()).unwrap().disposition,
            SemanticDisposition::Incomplete
        );
    }

    #[test]
    fn missing_observation_value_is_incomplete() {
        let mut run = trial();
        run.readers[0].observations[0].value = None;
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Incomplete
        );
    }

    #[test]
    fn all_reader_pairs_must_agree_within_the_declared_tolerance() {
        let mut run = trial();
        run.readers[0].observations[2].value = Some(SemanticValue::Integer(0));
        run.readers[1].observations[2].value = Some(SemanticValue::Integer(4));
        let mut third = reader("reader-c", "implementation-c", '6', &["shared-font-parser", "renderer-c"]);
        third.observations[2].value = Some(SemanticValue::Integer(8));
        run.readers.push(third);
        assert_eq!(
            evaluate_semantics(&profile(), &run).unwrap().disposition,
            SemanticDisposition::Fail
        );
    }

    #[test]
    fn duplicate_reader_receipt_and_observation_ids_are_rejected() {
        let mut duplicate_receipt = trial();
        duplicate_receipt.readers[1].reader_receipt_id =
            duplicate_receipt.readers[0].reader_receipt_id.clone();
        assert_eq!(
            evaluate_semantics(&profile(), &duplicate_receipt),
            Err(ContractError::DuplicateReaderReceiptId)
        );

        let mut duplicate_observation = trial();
        duplicate_observation.readers[1].observations[0].observation_id =
            duplicate_observation.readers[0].observations[0].observation_id.clone();
        assert_eq!(
            evaluate_semantics(&profile(), &duplicate_observation),
            Err(ContractError::DuplicateObservationId)
        );
    }

    #[test]
    fn malformed_reader_receipt_and_observation_digests_are_rejected() {
        let mut invalid_receipt = trial();
        invalid_receipt.readers[0].reader_receipt_sha256 = "not-a-digest".into();
        assert_eq!(
            evaluate_semantics(&profile(), &invalid_receipt),
            Err(ContractError::InvalidReaderReceiptDigest)
        );

        let mut invalid_observation = trial();
        invalid_observation.readers[0].observations[0].evidence_sha256 = "bad".into();
        assert_eq!(
            evaluate_semantics(&profile(), &invalid_observation),
            Err(ContractError::InvalidObservationDigest)
        );
    }

    #[test]
    fn input_reader_order_does_not_change_the_receipt() {
        let forward = evaluate_semantics(&profile(), &trial()).unwrap();
        let mut reversed = trial();
        reversed.readers.reverse();
        let backward = evaluate_semantics(&profile(), &reversed).unwrap();
        assert_eq!(forward, backward);
    }
}
