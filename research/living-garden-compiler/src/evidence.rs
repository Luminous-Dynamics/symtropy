//! Evidence receipts and claim-support qualification.
//!
//! The module keeps measured observations, derived observations, model outputs,
//! literature and assumptions distinct. It determines whether one evidence
//! receipt is sufficient for one scoped claim. It does not verify that a
//! source URI is authentic or that a SHA-256 digest matches the underlying
//! bytes; the ingestion layer must perform that verification and set the
//! integrity state accordingly.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceOrigin {
    DirectMeasurement,
    DerivedMeasurement,
    ModelEstimate,
    PublishedLiterature,
    ExpertReview,
    Assumption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceIntegrityState {
    Verified,
    Unverified,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalibrationState {
    NotRequired,
    Passed,
    Failed,
    Unassessed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceSource {
    pub source_id: String,
    pub source_uri: String,
    pub sha256: String,
    pub integrity: SourceIntegrityState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceUncertainty {
    /// Absolute uncertainty in the same unit as the claimed metric.
    pub value: f64,
    pub unit: String,
    /// Optional coverage level for interval-based uncertainty, e.g. 0.90.
    pub coverage_level: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceReceipt {
    pub evidence_id: String,
    pub metric: String,
    pub unit: String,
    pub origin: EvidenceOrigin,
    pub source: EvidenceSource,
    /// Site-local coordinate frame identifier for spatially supported claims.
    pub coordinate_frame_id: Option<String>,
    /// Area actually represented by the observation or approved sampling design.
    pub spatial_coverage_m2: Option<f64>,
    /// Smallest spatial cell/footprint scale represented by the observation.
    /// Smaller is finer. This is not positional accuracy.
    pub spatial_resolution_m: Option<f64>,
    pub observed_start_unix_seconds: Option<i64>,
    pub observed_end_unix_seconds: Option<i64>,
    pub expected_samples: Option<u32>,
    pub observed_samples: Option<u32>,
    pub calibration: CalibrationState,
    pub uncertainty: Option<EvidenceUncertainty>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceRequirement {
    pub metric: String,
    pub unit: String,
    pub allowed_origins: Vec<EvidenceOrigin>,
    pub coordinate_frame_id: Option<String>,
    pub minimum_spatial_coverage_m2: Option<f64>,
    pub maximum_spatial_resolution_m: Option<f64>,
    pub required_start_unix_seconds: Option<i64>,
    pub required_end_unix_seconds: Option<i64>,
    pub minimum_observed_samples: Option<u32>,
    pub minimum_completeness_fraction: Option<f64>,
    pub require_verified_source: bool,
    pub require_calibrated_instrument: bool,
    pub require_uncertainty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceSupportState {
    Supported,
    NotSupported,
    Unassessed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceReason {
    EvidenceIdMissing,
    MetricMismatch,
    UnitMismatch,
    OriginNotAllowed,
    SourceIdentityMissing,
    SourceIntegrityUnverified,
    SourceIntegrityFailed,
    SourceDigestMalformed,
    CoordinateFrameUnassessed,
    CoordinateFrameMismatch,
    SpatialCoverageUnassessed,
    SpatialCoverageInsufficient,
    SpatialResolutionUnassessed,
    SpatialResolutionTooCoarse,
    TemporalStartUnassessed,
    TemporalStartInsufficient,
    TemporalEndUnassessed,
    TemporalEndInsufficient,
    SampleCountUnassessed,
    SampleCountInsufficient,
    CompletenessUnassessed,
    CompletenessInsufficient,
    CalibrationUnassessed,
    CalibrationFailed,
    UncertaintyUnassessed,
    UncertaintyInvalid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceAssessment {
    pub state: EvidenceSupportState,
    pub reasons: Vec<EvidenceReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceModelError {
    EmptyMetric,
    EmptyUnit,
    NoAllowedOrigins,
    InvalidSpatialCoverageRequirement,
    InvalidSpatialResolutionRequirement,
    InvalidCompletenessRequirement,
    InvalidTemporalInterval,
    InvalidReceiptTemporalInterval,
    InvalidExpectedSampleCount,
    ObservedSamplesExceedExpected,
    NonFiniteSpatialCoverage,
    NegativeSpatialCoverage,
    NonFiniteSpatialResolution,
    NonPositiveSpatialResolution,
    NonFiniteUncertainty,
    NegativeUncertainty,
    InvalidUncertaintyCoverageLevel,
}

fn validate_requirement(requirement: &EvidenceRequirement) -> Result<(), EvidenceModelError> {
    if requirement.metric.trim().is_empty() {
        return Err(EvidenceModelError::EmptyMetric);
    }
    if requirement.unit.trim().is_empty() {
        return Err(EvidenceModelError::EmptyUnit);
    }
    if requirement.allowed_origins.is_empty() {
        return Err(EvidenceModelError::NoAllowedOrigins);
    }
    if let Some(value) = requirement.minimum_spatial_coverage_m2 {
        if !value.is_finite() || value < 0.0 {
            return Err(EvidenceModelError::InvalidSpatialCoverageRequirement);
        }
    }
    if let Some(value) = requirement.maximum_spatial_resolution_m {
        if !value.is_finite() || value <= 0.0 {
            return Err(EvidenceModelError::InvalidSpatialResolutionRequirement);
        }
    }
    if let Some(value) = requirement.minimum_completeness_fraction {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(EvidenceModelError::InvalidCompletenessRequirement);
        }
    }
    if let (Some(start), Some(end)) = (
        requirement.required_start_unix_seconds,
        requirement.required_end_unix_seconds,
    ) {
        if start >= end {
            return Err(EvidenceModelError::InvalidTemporalInterval);
        }
    }
    Ok(())
}

fn validate_receipt(receipt: &EvidenceReceipt) -> Result<(), EvidenceModelError> {
    if let (Some(start), Some(end)) = (
        receipt.observed_start_unix_seconds,
        receipt.observed_end_unix_seconds,
    ) {
        if start >= end {
            return Err(EvidenceModelError::InvalidReceiptTemporalInterval);
        }
    }
    if let Some(expected) = receipt.expected_samples {
        if expected == 0 {
            return Err(EvidenceModelError::InvalidExpectedSampleCount);
        }
        if let Some(observed) = receipt.observed_samples {
            if observed > expected {
                return Err(EvidenceModelError::ObservedSamplesExceedExpected);
            }
        }
    }
    if let Some(value) = receipt.spatial_coverage_m2 {
        if !value.is_finite() {
            return Err(EvidenceModelError::NonFiniteSpatialCoverage);
        }
        if value < 0.0 {
            return Err(EvidenceModelError::NegativeSpatialCoverage);
        }
    }
    if let Some(value) = receipt.spatial_resolution_m {
        if !value.is_finite() {
            return Err(EvidenceModelError::NonFiniteSpatialResolution);
        }
        if value <= 0.0 {
            return Err(EvidenceModelError::NonPositiveSpatialResolution);
        }
    }
    if let Some(uncertainty) = &receipt.uncertainty {
        if !uncertainty.value.is_finite() {
            return Err(EvidenceModelError::NonFiniteUncertainty);
        }
        if uncertainty.value < 0.0 {
            return Err(EvidenceModelError::NegativeUncertainty);
        }
        if let Some(level) = uncertainty.coverage_level {
            if !level.is_finite() || !(0.0..=1.0).contains(&level) || level == 0.0 {
                return Err(EvidenceModelError::InvalidUncertaintyCoverageLevel);
            }
        }
        if uncertainty.unit.trim().is_empty() {
            return Err(EvidenceModelError::EmptyUnit);
        }
    }
    Ok(())
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn mark_rejected(reasons: &mut Vec<EvidenceReason>, rejected: &mut bool, reason: EvidenceReason) {
    *rejected = true;
    reasons.push(reason);
}

fn mark_unassessed(
    reasons: &mut Vec<EvidenceReason>,
    unassessed: &mut bool,
    reason: EvidenceReason,
) {
    *unassessed = true;
    reasons.push(reason);
}

/// Qualify one evidence receipt against one explicitly scoped claim.
///
/// A mismatch or known insufficiency returns NOT_SUPPORTED. Missing required
/// provenance, calibration, temporal or spatial data returns UNASSESSED.
/// Only a fully supported receipt returns SUPPORTED. There is no default pass.
pub fn qualify_evidence(
    receipt: &EvidenceReceipt,
    requirement: &EvidenceRequirement,
) -> Result<EvidenceAssessment, EvidenceModelError> {
    validate_requirement(requirement)?;
    validate_receipt(receipt)?;

    let mut reasons = Vec::new();
    let mut rejected = false;
    let mut unassessed = false;

    if receipt.evidence_id.trim().is_empty() {
        mark_unassessed(
            &mut reasons,
            &mut unassessed,
            EvidenceReason::EvidenceIdMissing,
        );
    }
    if receipt.metric != requirement.metric {
        mark_rejected(&mut reasons, &mut rejected, EvidenceReason::MetricMismatch);
    }
    if let Some(uncertainty) = &receipt.uncertainty {
        if uncertainty.unit != receipt.unit {
            mark_rejected(&mut reasons, &mut rejected, EvidenceReason::UnitMismatch);
        }
    }
    if receipt.unit != requirement.unit {
        mark_rejected(&mut reasons, &mut rejected, EvidenceReason::UnitMismatch);
    }
    if !requirement.allowed_origins.contains(&receipt.origin) {
        mark_rejected(
            &mut reasons,
            &mut rejected,
            EvidenceReason::OriginNotAllowed,
        );
    }

    if receipt.source.source_id.trim().is_empty()
        || receipt.source.source_uri.trim().is_empty()
        || receipt.source.sha256.trim().is_empty()
    {
        mark_unassessed(
            &mut reasons,
            &mut unassessed,
            EvidenceReason::SourceIdentityMissing,
        );
    }
    if !receipt.source.sha256.trim().is_empty()
        && !is_sha256_hex(&receipt.source.sha256)
    {
        mark_rejected(
            &mut reasons,
            &mut rejected,
            EvidenceReason::SourceDigestMalformed,
        );
    }
    if requirement.require_verified_source {
        match receipt.source.integrity {
            SourceIntegrityState::Verified => {}
            SourceIntegrityState::Unverified => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::SourceIntegrityUnverified,
            ),
            SourceIntegrityState::Failed => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::SourceIntegrityFailed,
            ),
        }
    } else if receipt.source.integrity == SourceIntegrityState::Failed {
        mark_rejected(
            &mut reasons,
            &mut rejected,
            EvidenceReason::SourceIntegrityFailed,
        );
    }

    if let Some(required_frame) = &requirement.coordinate_frame_id {
        match &receipt.coordinate_frame_id {
            Some(actual) if actual == required_frame => {}
            Some(_) => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::CoordinateFrameMismatch,
            ),
            None => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::CoordinateFrameUnassessed,
            ),
        }
    }

    if let Some(minimum) = requirement.minimum_spatial_coverage_m2 {
        match receipt.spatial_coverage_m2 {
            Some(actual) if actual >= minimum => {}
            Some(_) => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::SpatialCoverageInsufficient,
            ),
            None => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::SpatialCoverageUnassessed,
            ),
        }
    }
    if let Some(maximum_resolution) = requirement.maximum_spatial_resolution_m {
        match receipt.spatial_resolution_m {
            Some(actual) if actual <= maximum_resolution => {}
            Some(_) => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::SpatialResolutionTooCoarse,
            ),
            None => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::SpatialResolutionUnassessed,
            ),
        }
    }

    if let Some(required_start) = requirement.required_start_unix_seconds {
        match receipt.observed_start_unix_seconds {
            Some(actual) if actual <= required_start => {}
            Some(_) => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::TemporalStartInsufficient,
            ),
            None => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::TemporalStartUnassessed,
            ),
        }
    }
    if let Some(required_end) = requirement.required_end_unix_seconds {
        match receipt.observed_end_unix_seconds {
            Some(actual) if actual >= required_end => {}
            Some(_) => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::TemporalEndInsufficient,
            ),
            None => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::TemporalEndUnassessed,
            ),
        }
    }

    if let Some(minimum_samples) = requirement.minimum_observed_samples {
        match receipt.observed_samples {
            Some(actual) if actual >= minimum_samples => {}
            Some(_) => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::SampleCountInsufficient,
            ),
            None => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::SampleCountUnassessed,
            ),
        }
    }
    if let Some(minimum_fraction) = requirement.minimum_completeness_fraction {
        match (receipt.expected_samples, receipt.observed_samples) {
            (Some(expected), Some(observed))
                if observed as f64 / expected as f64 >= minimum_fraction => {}
            (Some(_), Some(_)) => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::CompletenessInsufficient,
            ),
            _ => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::CompletenessUnassessed,
            ),
        }
    }

    if requirement.require_calibrated_instrument {
        match receipt.calibration {
            CalibrationState::Passed => {}
            CalibrationState::Failed => mark_rejected(
                &mut reasons,
                &mut rejected,
                EvidenceReason::CalibrationFailed,
            ),
            CalibrationState::NotRequired | CalibrationState::Unassessed => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::CalibrationUnassessed,
            ),
        }
    } else if receipt.calibration == CalibrationState::Failed {
        mark_rejected(
            &mut reasons,
            &mut rejected,
            EvidenceReason::CalibrationFailed,
        );
    }

    if requirement.require_uncertainty {
        match &receipt.uncertainty {
            Some(value) if value.unit == requirement.unit => {}
            Some(_) => mark_rejected(&mut reasons, &mut rejected, EvidenceReason::UnitMismatch),
            None => mark_unassessed(
                &mut reasons,
                &mut unassessed,
                EvidenceReason::UncertaintyUnassessed,
            ),
        }
    }

    reasons.sort();
    reasons.dedup();

    let state = if rejected {
        EvidenceSupportState::NotSupported
    } else if unassessed {
        EvidenceSupportState::Unassessed
    } else {
        EvidenceSupportState::Supported
    };

    Ok(EvidenceAssessment { state, reasons })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_receipt() -> EvidenceReceipt {
        EvidenceReceipt {
            evidence_id: "obs-001".to_owned(),
            metric: "soil_moisture".to_owned(),
            unit: "m3/m3".to_owned(),
            origin: EvidenceOrigin::DirectMeasurement,
            source: EvidenceSource {
                source_id: "logger-01".to_owned(),
                source_uri: "urn:example:logger:01:session:1".to_owned(),
                sha256: "a".repeat(64),
                integrity: SourceIntegrityState::Verified,
            },
            coordinate_frame_id: Some("site-local-v1".to_owned()),
            spatial_coverage_m2: Some(100.0),
            spatial_resolution_m: Some(0.5),
            observed_start_unix_seconds: Some(1_000),
            observed_end_unix_seconds: Some(2_000),
            expected_samples: Some(100),
            observed_samples: Some(98),
            calibration: CalibrationState::Passed,
            uncertainty: Some(EvidenceUncertainty {
                value: 0.01,
                unit: "m3/m3".to_owned(),
                coverage_level: Some(0.95),
            }),
        }
    }

    fn requirement() -> EvidenceRequirement {
        EvidenceRequirement {
            metric: "soil_moisture".to_owned(),
            unit: "m3/m3".to_owned(),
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

    #[test]
    fn fully_supported_measured_receipt_passes() {
        let result = qualify_evidence(&valid_receipt(), &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::Supported);
        assert!(result.reasons.is_empty());
    }

    #[test]
    fn model_estimate_cannot_support_a_measured_outcome_claim() {
        let mut receipt = valid_receipt();
        receipt.origin = EvidenceOrigin::ModelEstimate;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result.reasons.contains(&EvidenceReason::OriginNotAllowed));
    }

    #[test]
    fn insufficient_spatial_coverage_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.spatial_coverage_m2 = Some(20.0);
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::SpatialCoverageInsufficient));
    }

    #[test]
    fn missing_spatial_coverage_is_unassessed() {
        let mut receipt = valid_receipt();
        receipt.spatial_coverage_m2 = None;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result
            .reasons
            .contains(&EvidenceReason::SpatialCoverageUnassessed));
    }

    #[test]
    fn mismatched_coordinate_frame_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.coordinate_frame_id = Some("wrong-frame".to_owned());
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::CoordinateFrameMismatch));
    }

    #[test]
    fn missing_coordinate_frame_is_unassessed() {
        let mut receipt = valid_receipt();
        receipt.coordinate_frame_id = None;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result
            .reasons
            .contains(&EvidenceReason::CoordinateFrameUnassessed));
    }

    #[test]
    fn spatial_resolution_too_coarse_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.spatial_resolution_m = Some(5.0);
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::SpatialResolutionTooCoarse));
    }

    #[test]
    fn insufficient_time_window_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.observed_end_unix_seconds = Some(1_500);
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::TemporalEndInsufficient));
    }

    #[test]
    fn insufficient_sample_count_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.observed_samples = Some(20);
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::SampleCountInsufficient));
    }

    #[test]
    fn insufficient_sample_completeness_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.expected_samples = Some(100);
        receipt.observed_samples = Some(80);
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::CompletenessInsufficient));
    }

    #[test]
    fn failed_calibration_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.calibration = CalibrationState::Failed;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result.reasons.contains(&EvidenceReason::CalibrationFailed));
    }

    #[test]
    fn unassessed_calibration_is_unassessed() {
        let mut receipt = valid_receipt();
        receipt.calibration = CalibrationState::Unassessed;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result
            .reasons
            .contains(&EvidenceReason::CalibrationUnassessed));
    }

    #[test]
    fn source_digest_must_be_verified() {
        let mut receipt = valid_receipt();
        receipt.source.integrity = SourceIntegrityState::Unverified;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result
            .reasons
            .contains(&EvidenceReason::SourceIntegrityUnverified));
    }

    #[test]
    fn source_digest_failure_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.source.integrity = SourceIntegrityState::Failed;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::SourceIntegrityFailed));
    }

    #[test]
    fn uncertainty_is_required_when_policy_demands_it() {
        let mut receipt = valid_receipt();
        receipt.uncertainty = None;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::Unassessed);
        assert!(result
            .reasons
            .contains(&EvidenceReason::UncertaintyUnassessed));
    }

    #[test]
    fn metric_and_unit_mismatch_are_rejected() {
        let mut receipt = valid_receipt();
        receipt.metric = "air_temperature".to_owned();
        receipt.unit = "C".to_owned();
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result.reasons.contains(&EvidenceReason::MetricMismatch));
        assert!(result.reasons.contains(&EvidenceReason::UnitMismatch));
    }

    #[test]
    fn malformed_source_digest_is_rejected() {
        let mut receipt = valid_receipt();
        receipt.source.sha256 = "not-a-sha256".to_owned();
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result
            .reasons
            .contains(&EvidenceReason::SourceDigestMalformed));
    }

    #[test]
    fn known_failure_dominates_missing_evidence() {
        let mut receipt = valid_receipt();
        receipt.metric = "wrong_metric".to_owned();
        receipt.coordinate_frame_id = None;
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result.reasons.contains(&EvidenceReason::MetricMismatch));
        assert!(result
            .reasons
            .contains(&EvidenceReason::CoordinateFrameUnassessed));
    }

    #[test]
    fn uncertainty_unit_must_match_measurement_unit() {
        let mut receipt = valid_receipt();
        receipt.uncertainty.as_mut().expect("uncertainty").unit = "mm".to_owned();
        let result = qualify_evidence(&receipt, &requirement()).expect("valid values");
        assert_eq!(result.state, EvidenceSupportState::NotSupported);
        assert!(result.reasons.contains(&EvidenceReason::UnitMismatch));
    }

    #[test]
    fn invalid_completeness_requirement_is_rejected_as_model_error() {
        let mut policy = requirement();
        policy.minimum_completeness_fraction = Some(1.2);
        assert_eq!(
            qualify_evidence(&valid_receipt(), &policy),
            Err(EvidenceModelError::InvalidCompletenessRequirement)
        );
    }

    #[test]
    fn observed_samples_cannot_exceed_expected_samples() {
        let mut receipt = valid_receipt();
        receipt.observed_samples = Some(101);
        assert_eq!(
            qualify_evidence(&receipt, &requirement()),
            Err(EvidenceModelError::ObservedSamplesExceedExpected)
        );
    }
}
