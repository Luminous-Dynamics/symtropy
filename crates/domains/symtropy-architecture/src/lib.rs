// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Typed architectural grammar records and fail-closed qualification.
//!
//! This crate deliberately does not generate solid geometry, perform structural
//! design, evaluate building codes, or run environmental simulations. It defines
//! the typed records and qualification semantics needed to connect those
//! specialist systems without confusing missing evidence with a passing result.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub mod material;
pub use material::{MaterialPassport, MaterialValidationIssue};
pub mod programme;
pub use programme::{ProgrammeValidationIssue, SpatialProgrammeGraph};
pub mod nesting;
pub use nesting::{NestingCandidate, NestingValidationIssue};
pub mod geometry;
pub use geometry::{GeometryAdapterResult, GeometryResultValidationIssue};
pub mod decision;
pub use decision::{
    DecisionValidationIssue, EvaluationQuery, EvaluationSelectionReceipt, select_next_evaluation,
};

/// Content-digest algorithm used to identify an immutable artifact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DigestAlgorithm {
    Sha256,
}

/// A content digest. The digest identifies bytes; it does not establish their truth.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactDigest {
    pub algorithm: DigestAlgorithm,
    pub value: String,
}

impl ArtifactDigest {
    pub fn validate(&self) -> Result<(), ValidationIssue> {
        let expected_len = match self.algorithm {
            DigestAlgorithm::Sha256 => 64,
        };

        if self.value.len() != expected_len
            || !self.value.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(ValidationIssue::new(
                "invalid_digest",
                "digest.value",
                "digest must be 64 hexadecimal characters for SHA-256",
            ));
        }

        Ok(())
    }
}

/// Typed architectural and spatial artifacts accepted by the first grammar slice.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryKind {
    CivicGatheringField,
    BuildableEnvelope,
    ApproachPath,
    SpatialProgram,
    VerticalCirculationDemand,
    WaterNetwork,
    StructuralGrid,
    CivicEnclosure,
    TerracedPlates,
    ThresholdSequence,
    Courtyard,
    SpiralRoute,
    WaterAndCirculationSpace,
    StructuralBayComposition,
    Canopy,
}

/// A stable reference to an immutable design artifact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRef {
    pub id: String,
    pub kind: GeometryKind,
    pub digest: ArtifactDigest,
}

impl ArtifactRef {
    pub fn validate(&self) -> Result<(), ValidationIssue> {
        if self.id.trim().is_empty() {
            return Err(ValidationIssue::new(
                "empty_artifact_id",
                "artifact.id",
                "artifact ID must not be empty",
            ));
        }
        self.digest.validate()
    }
}

/// Named input supplied to a grammar operator.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleInput {
    pub port: String,
    pub artifact: ArtifactRef,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InputPortSpec {
    pub name: &'static str,
    pub kind: GeometryKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterKind {
    LengthMeters,
    Dimensionless,
    AngleRadians,
    Count,
}

/// Unit-bearing grammar parameter values.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum ParameterValue {
    LengthMeters(f64),
    Dimensionless(f64),
    AngleRadians(f64),
    Count(u32),
}

impl ParameterValue {
    pub fn kind(self) -> ParameterKind {
        match self {
            Self::LengthMeters(_) => ParameterKind::LengthMeters,
            Self::Dimensionless(_) => ParameterKind::Dimensionless,
            Self::AngleRadians(_) => ParameterKind::AngleRadians,
            Self::Count(_) => ParameterKind::Count,
        }
    }

    fn validate(self, path: &str) -> Result<(), ValidationIssue> {
        match self {
            Self::LengthMeters(value) if !value.is_finite() || value <= 0.0 => {
                Err(ValidationIssue::new(
                    "invalid_length",
                    path,
                    "length must be finite and greater than zero",
                ))
            }
            Self::Dimensionless(value) if !value.is_finite() => Err(ValidationIssue::new(
                "invalid_dimensionless_value",
                path,
                "dimensionless value must be finite",
            )),
            Self::AngleRadians(value) if !value.is_finite() => Err(ValidationIssue::new(
                "invalid_angle",
                path,
                "angle must be finite",
            )),
            Self::Count(0) => Err(ValidationIssue::new(
                "invalid_count",
                path,
                "count must be greater than zero",
            )),
            _ => Ok(()),
        }
    }

    fn as_length(self) -> Option<f64> {
        match self {
            Self::LengthMeters(value) => Some(value),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParameterSpec {
    pub name: &'static str,
    pub kind: ParameterKind,
}

/// First eight typed operators from the LITHOS architectural grammar.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleOperator {
    EncloseRing,
    TerraceStrata,
    CarveThreshold,
    FormHearth,
    RiseSpiral,
    TraceFlow,
    WeaveBays,
    SpanCanopy,
}

pub const INITIAL_RULE_VERSION: &str = "0.1.0";

impl RuleOperator {
    pub fn required_inputs(self) -> &'static [InputPortSpec] {
        use GeometryKind::*;

        match self {
            Self::EncloseRing => &[InputPortSpec {
                name: "gathering_field",
                kind: CivicGatheringField,
            }],
            Self::TerraceStrata => &[InputPortSpec {
                name: "buildable_envelope",
                kind: BuildableEnvelope,
            }],
            Self::CarveThreshold => &[
                InputPortSpec {
                    name: "approach_path",
                    kind: ApproachPath,
                },
                InputPortSpec {
                    name: "spatial_program",
                    kind: SpatialProgram,
                },
            ],
            Self::FormHearth => &[InputPortSpec {
                name: "spatial_program",
                kind: SpatialProgram,
            }],
            Self::RiseSpiral => &[InputPortSpec {
                name: "vertical_demand",
                kind: VerticalCirculationDemand,
            }],
            Self::TraceFlow => &[InputPortSpec {
                name: "water_network",
                kind: WaterNetwork,
            }],
            Self::WeaveBays => &[InputPortSpec {
                name: "structural_grid",
                kind: StructuralGrid,
            }],
            Self::SpanCanopy => &[InputPortSpec {
                name: "gathering_field",
                kind: CivicGatheringField,
            }],
        }
    }

    pub fn required_parameters(self) -> &'static [ParameterSpec] {
        use ParameterKind::*;

        match self {
            Self::EncloseRing => &[
                ParameterSpec {
                    name: "inner_radius_m",
                    kind: LengthMeters,
                },
                ParameterSpec {
                    name: "outer_radius_m",
                    kind: LengthMeters,
                },
            ],
            Self::TerraceStrata => &[
                ParameterSpec {
                    name: "terrace_height_m",
                    kind: LengthMeters,
                },
                ParameterSpec {
                    name: "slope_ratio",
                    kind: Dimensionless,
                },
            ],
            Self::CarveThreshold => &[ParameterSpec {
                name: "clear_width_m",
                kind: LengthMeters,
            }],
            Self::FormHearth => &[ParameterSpec {
                name: "court_width_m",
                kind: LengthMeters,
            }],
            Self::RiseSpiral => &[
                ParameterSpec {
                    name: "rise_height_m",
                    kind: LengthMeters,
                },
                ParameterSpec {
                    name: "route_width_m",
                    kind: LengthMeters,
                },
            ],
            Self::TraceFlow => &[ParameterSpec {
                name: "channel_width_m",
                kind: LengthMeters,
            }],
            Self::WeaveBays => &[ParameterSpec {
                name: "bay_span_m",
                kind: LengthMeters,
            }],
            Self::SpanCanopy => &[
                ParameterSpec {
                    name: "clear_span_m",
                    kind: LengthMeters,
                },
                ParameterSpec {
                    name: "roof_pitch_rad",
                    kind: AngleRadians,
                },
            ],
        }
    }

    pub fn output_kind(self) -> GeometryKind {
        use GeometryKind::*;

        match self {
            Self::EncloseRing => CivicEnclosure,
            Self::TerraceStrata => TerracedPlates,
            Self::CarveThreshold => ThresholdSequence,
            Self::FormHearth => Courtyard,
            Self::RiseSpiral => SpiralRoute,
            Self::TraceFlow => WaterAndCirculationSpace,
            Self::WeaveBays => StructuralBayComposition,
            Self::SpanCanopy => Canopy,
        }
    }
}

/// A fully recorded grammar application.
///
/// The output artifact is supplied by a geometry backend. This crate validates
/// the domain contract; it does not claim to create or verify the underlying mesh.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleApplication {
    pub id: String,
    pub operator: RuleOperator,
    pub rule_version: String,
    pub inputs: Vec<RuleInput>,
    pub parameters: BTreeMap<String, ParameterValue>,
    pub output: ArtifactRef,
    pub generator: String,
    pub generator_version: String,
    pub generator_build_digest: ArtifactDigest,
}

impl RuleApplication {
    pub fn validate(&self) -> Result<(), ValidationIssue> {
        if self.id.trim().is_empty() {
            return Err(ValidationIssue::new(
                "empty_rule_application_id",
                "rule_application.id",
                "rule application ID must not be empty",
            ));
        }
        if self.rule_version.trim().is_empty() {
            return Err(ValidationIssue::new(
                "missing_rule_version",
                "rule_application.rule_version",
                "rule version must be explicit",
            ));
        }
        if self.rule_version != INITIAL_RULE_VERSION {
            return Err(ValidationIssue::new(
                "unsupported_rule_version",
                "rule_application.rule_version",
                "the rule version is not present in this crate's supported catalogue",
            ));
        }
        if self.generator.trim().is_empty() || self.generator_version.trim().is_empty() {
            return Err(ValidationIssue::new(
                "missing_generator_identity",
                "rule_application.generator",
                "generator name and version must be explicit",
            ));
        }

        self.generator_build_digest.validate()?;
        self.output.validate()?;

        if self.output.kind != self.operator.output_kind() {
            return Err(ValidationIssue::new(
                "output_kind_mismatch",
                "rule_application.output.kind",
                "output artifact kind does not match the operator contract",
            ));
        }

        let mut seen_ports = BTreeSet::new();
        for input in &self.inputs {
            if input.port.trim().is_empty() || !seen_ports.insert(input.port.as_str()) {
                return Err(ValidationIssue::new(
                    "invalid_or_duplicate_input_port",
                    "rule_application.inputs",
                    "input port names must be non-empty and unique",
                ));
            }
            input.artifact.validate()?;
        }

        let required_inputs = self.operator.required_inputs();
        if self.inputs.len() != required_inputs.len() {
            return Err(ValidationIssue::new(
                "input_arity_mismatch",
                "rule_application.inputs",
                "the number of supplied inputs must exactly match the operator signature",
            ));
        }

        for required in required_inputs {
            let input = self
                .inputs
                .iter()
                .find(|input| input.port == required.name)
                .ok_or_else(|| {
                    ValidationIssue::new(
                        "missing_input_port",
                        "rule_application.inputs",
                        "a required named input port is missing",
                    )
                })?;

            if input.artifact.kind != required.kind {
                return Err(ValidationIssue::new(
                    "input_kind_mismatch",
                    "rule_application.inputs",
                    "input artifact kind does not match the named port contract",
                ));
            }
        }

        let required_parameters = self.operator.required_parameters();
        if self.parameters.len() != required_parameters.len() {
            return Err(ValidationIssue::new(
                "parameter_set_mismatch",
                "rule_application.parameters",
                "the supplied parameter set must exactly match the operator contract",
            ));
        }

        for required in required_parameters {
            let value = self.parameters.get(required.name).ok_or_else(|| {
                ValidationIssue::new(
                    "missing_parameter",
                    "rule_application.parameters",
                    "a required parameter is missing",
                )
            })?;

            if value.kind() != required.kind {
                return Err(ValidationIssue::new(
                    "parameter_kind_mismatch",
                    "rule_application.parameters",
                    "parameter value kind does not match the operator contract",
                ));
            }
            value.validate(&format!("rule_application.parameters.{}", required.name))?;
        }

        if self.operator == RuleOperator::EncloseRing {
            let inner = self.parameters["inner_radius_m"].as_length().unwrap_or(0.0);
            let outer = self.parameters["outer_radius_m"].as_length().unwrap_or(0.0);
            if inner >= outer {
                return Err(ValidationIssue::new(
                    "invalid_ring_radii",
                    "rule_application.parameters",
                    "outer radius must be greater than inner radius",
                ));
            }
        }
        if self.operator == RuleOperator::TerraceStrata
            && matches!(
                self.parameters.get("slope_ratio"),
                Some(ParameterValue::Dimensionless(value)) if *value < 0.0
            )
        {
            return Err(ValidationIssue::new(
                "negative_slope_ratio",
                "rule_application.parameters.slope_ratio",
                "slope ratio must not be negative",
            ));
        }
        if self.operator == RuleOperator::SpanCanopy {
            let pitch = match self.parameters.get("roof_pitch_rad") {
                Some(ParameterValue::AngleRadians(value)) => *value,
                _ => {
                    return Err(ValidationIssue::new(
                        "invalid_roof_pitch",
                        "rule_application.parameters.roof_pitch_rad",
                        "roof pitch must be expressed in radians",
                    ));
                }
            };
            if !(0.0..=std::f64::consts::FRAC_PI_2).contains(&pitch) {
                return Err(ValidationIssue::new(
                    "invalid_roof_pitch",
                    "rule_application.parameters.roof_pitch_rad",
                    "roof pitch must be between horizontal and vertical",
                ));
            }
        }

        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequirementLevel {
    Hard,
    Soft,
}

/// A qualification requirement is expressed as one or more evidence-backed claims.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstraintRequirement {
    pub id: String,
    pub level: RequirementLevel,
    pub required_claims: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceStatus {
    Pass,
    Fail,
    Unknown,
    NotRun,
}

/// Scoped evidence for one named claim. A PASS/FAIL must point to a result artifact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRecord {
    pub id: String,
    pub claim_id: String,
    /// Exact candidate artifact evaluated by this evidence record.
    pub subject: ArtifactRef,
    pub status: EvidenceStatus,
    pub method: String,
    pub tool: String,
    pub tool_version: String,
    pub input_digest: ArtifactDigest,
    pub result_digest: Option<ArtifactDigest>,
}

impl EvidenceRecord {
    fn validate(&self) -> Result<(), ValidationIssue> {
        if self.id.trim().is_empty() || self.claim_id.trim().is_empty() {
            return Err(ValidationIssue::new(
                "empty_evidence_identity",
                "evidence",
                "evidence and claim IDs must not be empty",
            ));
        }
        if self.method.trim().is_empty()
            || self.tool.trim().is_empty()
            || self.tool_version.trim().is_empty()
        {
            return Err(ValidationIssue::new(
                "incomplete_evidence_method",
                "evidence",
                "method, tool and tool version must be explicit",
            ));
        }

        self.subject.validate()?;
        self.input_digest.validate()?;
        if matches!(self.status, EvidenceStatus::Pass | EvidenceStatus::Fail) {
            self.result_digest
                .as_ref()
                .ok_or_else(|| {
                    ValidationIssue::new(
                        "missing_evidence_result",
                        "evidence.result_digest",
                        "PASS and FAIL evidence must identify a result artifact",
                    )
                })?
                .validate()?;
        } else if let Some(digest) = &self.result_digest {
            digest.validate()?;
        }

        Ok(())
    }
}

/// A candidate that can be reviewed and qualified. Records are immutable snapshots.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateRecord {
    pub id: String,
    pub artifact: ArtifactRef,
    /// External source artifacts from which this candidate is derived.
    pub source_artifacts: Vec<ArtifactRef>,
    pub constraints: Vec<ConstraintRequirement>,
    pub evidence: Vec<EvidenceRecord>,
    pub transformations: Vec<RuleApplication>,
}

impl CandidateRecord {
    pub fn validate(&self) -> Result<(), ValidationIssue> {
        if self.id.trim().is_empty() {
            return Err(ValidationIssue::new(
                "empty_candidate_id",
                "candidate.id",
                "candidate ID must not be empty",
            ));
        }
        self.artifact.validate()?;

        if self.constraints.is_empty()
            || !self
                .constraints
                .iter()
                .any(|constraint| constraint.level == RequirementLevel::Hard)
        {
            return Err(ValidationIssue::new(
                "missing_hard_constraints",
                "candidate.constraints",
                "a candidate must declare at least one hard constraint",
            ));
        }

        let mut constraint_ids = BTreeSet::new();
        for constraint in &self.constraints {
            if constraint.id.trim().is_empty() || !constraint_ids.insert(constraint.id.as_str()) {
                return Err(ValidationIssue::new(
                    "invalid_or_duplicate_constraint_id",
                    "candidate.constraints",
                    "constraint IDs must be non-empty and unique",
                ));
            }
            if constraint.required_claims.is_empty() {
                return Err(ValidationIssue::new(
                    "constraint_without_claims",
                    "candidate.constraints",
                    "each constraint must identify at least one required claim",
                ));
            }
            let mut claim_ids = BTreeSet::new();
            for claim in &constraint.required_claims {
                if claim.trim().is_empty() || !claim_ids.insert(claim.as_str()) {
                    return Err(ValidationIssue::new(
                        "invalid_or_duplicate_claim_id",
                        "candidate.constraints.required_claims",
                        "claim IDs must be non-empty and unique within a constraint",
                    ));
                }
            }
        }

        let mut source_artifacts = BTreeMap::new();
        for source in &self.source_artifacts {
            source.validate()?;
            if source_artifacts
                .insert(source.id.clone(), source.clone())
                .is_some()
            {
                return Err(ValidationIssue::new(
                    "duplicate_source_artifact_id",
                    "candidate.source_artifacts",
                    "source artifact IDs must be unique",
                ));
            }
        }

        let mut known_claims = BTreeSet::new();
        for constraint in &self.constraints {
            for claim in &constraint.required_claims {
                known_claims.insert(claim.as_str());
            }
        }

        let mut evidence_ids = BTreeSet::new();
        for evidence in &self.evidence {
            if !known_claims.contains(evidence.claim_id.as_str()) {
                return Err(ValidationIssue::new(
                    "orphan_evidence_claim",
                    "candidate.evidence.claim_id",
                    "evidence must refer to a claim required by this candidate",
                ));
            }
            if evidence.subject != self.artifact {
                return Err(ValidationIssue::new(
                    "evidence_subject_mismatch",
                    "candidate.evidence.subject",
                    "candidate-level evidence must reference the exact candidate artifact",
                ));
            }
            if !evidence_ids.insert(evidence.id.as_str()) {
                return Err(ValidationIssue::new(
                    "duplicate_evidence_id",
                    "candidate.evidence",
                    "evidence IDs must be unique",
                ));
            }
            evidence.validate()?;
        }

        let mut transformation_ids = BTreeSet::new();
        for transformation in &self.transformations {
            if !transformation_ids.insert(transformation.id.as_str()) {
                return Err(ValidationIssue::new(
                    "duplicate_transformation_id",
                    "candidate.transformations",
                    "transformation IDs must be unique within a candidate",
                ));
            }
            transformation.validate()?;

            for input in &transformation.inputs {
                match source_artifacts.get(&input.artifact.id) {
                    Some(known) if known == &input.artifact => {}
                    _ => {
                        return Err(ValidationIssue::new(
                            "untracked_transformation_input",
                            "candidate.transformations.inputs",
                            "every rule input must exactly match a source or preceding transformation output",
                        ));
                    }
                }
            }

            if source_artifacts.contains_key(&transformation.output.id) {
                return Err(ValidationIssue::new(
                    "duplicate_derived_artifact_id",
                    "candidate.transformations.output",
                    "derived artifact IDs must not collide with source or prior output IDs",
                ));
            }
            source_artifacts.insert(
                transformation.output.id.clone(),
                transformation.output.clone(),
            );
        }

        if let Some(last) = self.transformations.last() {
            if last.output != self.artifact {
                return Err(ValidationIssue::new(
                    "candidate_output_mismatch",
                    "candidate.artifact",
                    "candidate artifact must exactly match the final transformation output",
                ));
            }
        } else if !source_artifacts
            .values()
            .any(|artifact| artifact == &self.artifact)
        {
            return Err(ValidationIssue::new(
                "missing_candidate_origin",
                "candidate.source_artifacts",
                "an externally authored candidate must be recorded as a source artifact",
            ));
        }

        Ok(())
    }

    /// Evaluate hard and soft requirements using fail-closed semantics.
    pub fn qualification_report(&self) -> Result<QualificationReport, ValidationIssue> {
        self.validate()?;

        let findings: Vec<ConstraintFinding> = self
            .constraints
            .iter()
            .map(|constraint| {
                let claim_statuses: BTreeMap<String, EvidenceStatus> = constraint
                    .required_claims
                    .iter()
                    .map(|claim_id| {
                        let records: Vec<&EvidenceRecord> = self
                            .evidence
                            .iter()
                            .filter(|record| {
                                record.claim_id == *claim_id && record.subject == self.artifact
                            })
                            .collect();
                        (claim_id.clone(), aggregate_evidence(&records))
                    })
                    .collect();

                let status = aggregate_statuses(claim_statuses.values().copied());
                ConstraintFinding {
                    constraint_id: constraint.id.clone(),
                    level: constraint.level,
                    claim_statuses,
                    status,
                }
            })
            .collect();

        let hard_statuses: Vec<EvidenceStatus> = findings
            .iter()
            .filter(|finding| finding.level == RequirementLevel::Hard)
            .map(|finding| finding.status)
            .collect();

        let decision = if hard_statuses.contains(&EvidenceStatus::Fail) {
            QualificationDecision::Rejected
        } else if hard_statuses
            .iter()
            .any(|status| *status != EvidenceStatus::Pass)
        {
            QualificationDecision::NotQualified
        } else {
            QualificationDecision::Qualified
        };

        Ok(QualificationReport { decision, findings })
    }
}

fn aggregate_evidence(records: &[&EvidenceRecord]) -> EvidenceStatus {
    if records.is_empty() {
        return EvidenceStatus::NotRun;
    }

    aggregate_statuses(records.iter().map(|record| record.status))
}

fn aggregate_statuses(statuses: impl Iterator<Item = EvidenceStatus>) -> EvidenceStatus {
    let collected: Vec<EvidenceStatus> = statuses.collect();

    if collected
        .iter()
        .any(|status| *status == EvidenceStatus::Fail)
    {
        EvidenceStatus::Fail
    } else if collected
        .iter()
        .any(|status| *status == EvidenceStatus::Unknown)
    {
        EvidenceStatus::Unknown
    } else if collected
        .iter()
        .any(|status| *status == EvidenceStatus::NotRun)
    {
        EvidenceStatus::NotRun
    } else if !collected.is_empty()
        && collected
            .iter()
            .all(|status| *status == EvidenceStatus::Pass)
    {
        EvidenceStatus::Pass
    } else {
        EvidenceStatus::NotRun
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualificationDecision {
    Qualified,
    Rejected,
    NotQualified,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstraintFinding {
    pub constraint_id: String,
    pub level: RequirementLevel,
    pub claim_statuses: BTreeMap<String, EvidenceStatus>,
    pub status: EvidenceStatus,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualificationReport {
    pub decision: QualificationDecision,
    pub findings: Vec<ConstraintFinding>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationIssue {
    pub code: &'static str,
    pub path: String,
    pub message: &'static str,
}

impl ValidationIssue {
    fn new(
        code: &'static str,
        path: impl Into<String>,
        message: &'static str,
    ) -> Self {
        Self {
            code,
            path: path.into(),
            message,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(byte: char) -> ArtifactDigest {
        ArtifactDigest {
            algorithm: DigestAlgorithm::Sha256,
            value: byte.to_string().repeat(64),
        }
    }

    fn artifact(id: &str, kind: GeometryKind, byte: char) -> ArtifactRef {
        ArtifactRef {
            id: id.to_owned(),
            kind,
            digest: digest(byte),
        }
    }

    fn ring_application() -> RuleApplication {
        RuleApplication {
            id: "rule-app-001".to_owned(),
            operator: RuleOperator::EncloseRing,
            rule_version: "0.1.0".to_owned(),
            inputs: vec![RuleInput {
                port: "gathering_field".to_owned(),
                artifact: artifact(
                    "gathering-field-001",
                    GeometryKind::CivicGatheringField,
                    'a',
                ),
            }],
            parameters: BTreeMap::from([
                (
                    "inner_radius_m".to_owned(),
                    ParameterValue::LengthMeters(8.0),
                ),
                (
                    "outer_radius_m".to_owned(),
                    ParameterValue::LengthMeters(16.0),
                ),
            ]),
            output: artifact("candidate-001", GeometryKind::CivicEnclosure, 'f'),
            generator: "lithos-grammar".to_owned(),
            generator_version: "0.1.0".to_owned(),
            generator_build_digest: digest('c'),
        }
    }

    fn evidence(status: EvidenceStatus, claim_id: &str, id: &str) -> EvidenceRecord {
        EvidenceRecord {
            id: id.to_owned(),
            claim_id: claim_id.to_owned(),
            subject: artifact("candidate-001", GeometryKind::CivicEnclosure, 'f'),
            status,
            method: "independent_fixture_check".to_owned(),
            tool: "symtropy-architecture-tests".to_owned(),
            tool_version: "0.1.0".to_owned(),
            input_digest: digest('d'),
            result_digest: matches!(status, EvidenceStatus::Pass | EvidenceStatus::Fail)
                .then(|| digest('e')),
        }
    }

    fn candidate(evidence: Vec<EvidenceRecord>) -> CandidateRecord {
        CandidateRecord {
            id: "great-archive-candidate-001".to_owned(),
            artifact: artifact("candidate-001", GeometryKind::CivicEnclosure, 'f'),
            source_artifacts: vec![artifact(
                "gathering-field-001",
                GeometryKind::CivicGatheringField,
                'a',
            )],
            constraints: vec![ConstraintRequirement {
                id: "life-safety-precheck".to_owned(),
                level: RequirementLevel::Hard,
                required_claims: vec!["egress-precheck".to_owned()],
            }],
            evidence,
            transformations: vec![ring_application()],
        }
    }

    #[test]
    fn valid_ring_application_satisfies_typed_contract() {
        assert!(ring_application().validate().is_ok());
    }

    #[test]
    fn candidate_requires_a_connected_provenance_chain() {
        let mut record = candidate(Vec::new());
        record.transformations[0].inputs[0].artifact.digest = digest('z');

        let issue = record.validate().expect_err("untracked input must fail");
        assert_eq!(issue.code, "untracked_transformation_input");
    }

    #[test]
    fn candidate_output_must_match_final_transformation() {
        let mut record = candidate(Vec::new());
        record.artifact.digest = digest('9');

        let issue = record.validate().expect_err("mismatched output must fail");
        assert_eq!(issue.code, "candidate_output_mismatch");
    }

    #[test]
    fn evidence_for_another_candidate_cannot_qualify_this_candidate() {
        let mut record = candidate(vec![evidence(
            EvidenceStatus::Pass,
            "egress-precheck",
            "evidence-001",
        )]);
        record.evidence[0].subject = artifact("other-candidate", GeometryKind::CivicEnclosure, '9');

        let issue = record.validate().expect_err("foreign evidence must fail");
        assert_eq!(issue.code, "evidence_subject_mismatch");
    }

    #[test]
    fn wrong_input_kind_is_rejected() {
        let mut application = ring_application();
        application.inputs[0].artifact.kind = GeometryKind::BuildableEnvelope;

        let issue = application.validate().expect_err("wrong input must fail");
        assert_eq!(issue.code, "input_kind_mismatch");
    }

    #[test]
    fn unsupported_rule_version_is_rejected() {
        let mut application = ring_application();
        application.rule_version = "9.9.9".to_owned();

        let issue = application
            .validate()
            .expect_err("unknown version must fail");
        assert_eq!(issue.code, "unsupported_rule_version");
    }

    #[test]
    fn canopy_pitch_outside_geometric_domain_is_rejected() {
        let mut application = ring_application();
        application.operator = RuleOperator::SpanCanopy;
        application.inputs[0].port = "gathering_field".to_owned();
        application.parameters = BTreeMap::from([
            (
                "clear_span_m".to_owned(),
                ParameterValue::LengthMeters(24.0),
            ),
            (
                "roof_pitch_rad".to_owned(),
                ParameterValue::AngleRadians(2.0),
            ),
        ]);
        application.output = artifact("canopy-001", GeometryKind::Canopy, 'b');

        let issue = application.validate().expect_err("invalid pitch must fail");
        assert_eq!(issue.code, "invalid_roof_pitch");
    }

    #[test]
    fn invalid_ring_radii_are_rejected() {
        let mut application = ring_application();
        application.parameters.insert(
            "inner_radius_m".to_owned(),
            ParameterValue::LengthMeters(20.0),
        );

        let issue = application.validate().expect_err("invalid radii must fail");
        assert_eq!(issue.code, "invalid_ring_radii");
    }

    #[test]
    fn unknown_hard_evidence_never_qualifies() {
        let report = candidate(vec![evidence(
            EvidenceStatus::Unknown,
            "egress-precheck",
            "evidence-001",
        )])
        .qualification_report()
        .expect("candidate is structurally valid");

        assert_eq!(report.decision, QualificationDecision::NotQualified);
        assert_eq!(report.findings[0].status, EvidenceStatus::Unknown);
    }

    #[test]
    fn missing_hard_evidence_never_qualifies() {
        let report = candidate(Vec::new())
            .qualification_report()
            .expect("candidate is structurally valid");

        assert_eq!(report.decision, QualificationDecision::NotQualified);
        assert_eq!(report.findings[0].status, EvidenceStatus::NotRun);
    }

    #[test]
    fn hard_failure_rejects_even_when_other_evidence_passes() {
        let mut record = candidate(vec![
            evidence(EvidenceStatus::Pass, "egress-precheck", "evidence-001"),
            evidence(EvidenceStatus::Fail, "egress-precheck", "evidence-002"),
        ]);
        record.constraints[0].required_claims = vec!["egress-precheck".to_owned()];

        let report = record
            .qualification_report()
            .expect("candidate is structurally valid");

        assert_eq!(report.decision, QualificationDecision::Rejected);
        assert_eq!(report.findings[0].status, EvidenceStatus::Fail);
    }

    #[test]
    fn all_hard_claims_passing_produces_qualified_state() {
        let report = candidate(vec![evidence(
            EvidenceStatus::Pass,
            "egress-precheck",
            "evidence-001",
        )])
        .qualification_report()
        .expect("candidate is structurally valid");

        assert_eq!(report.decision, QualificationDecision::Qualified);
    }

    #[test]
    fn sha256_digest_format_is_checked() {
        let invalid = ArtifactDigest {
            algorithm: DigestAlgorithm::Sha256,
            value: "not-a-digest".to_owned(),
        };

        assert_eq!(
            invalid.validate().expect_err("bad digest must fail").code,
            "invalid_digest"
        );
    }

    #[test]
    fn checked_in_great_archive_fixture_deserializes_and_fails_closed() {
        let record: CandidateRecord = serde_json::from_str(include_str!(
            "../fixtures/great_archive_candidate_unknown.json"
        ))
        .expect("checked-in fixture must match the candidate data model");

        let report = record
            .qualification_report()
            .expect("fixture provenance and evidence structure must validate");

        assert_eq!(report.decision, QualificationDecision::NotQualified);
        assert_eq!(report.findings[0].status, EvidenceStatus::Unknown);
    }

    #[test]
    fn externally_authored_candidate_must_name_its_origin() {
        let mut record = candidate(Vec::new());
        record.transformations.clear();
        record.source_artifacts.clear();

        let issue = record
            .validate()
            .expect_err("candidate without any source lineage must fail");
        assert_eq!(issue.code, "missing_candidate_origin");
    }

    #[test]
    fn serde_round_trip_preserves_qualification_state() {
        let report = candidate(vec![evidence(
            EvidenceStatus::Pass,
            "egress-precheck",
            "evidence-001",
        )])
        .qualification_report()
        .expect("candidate is structurally valid");

        let encoded = serde_json::to_string(&report).expect("serialize report");
        let decoded: QualificationReport =
            serde_json::from_str(&encoded).expect("deserialize report");

        assert_eq!(decoded, report);
    }
}
