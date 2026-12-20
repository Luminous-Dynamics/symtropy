// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Geometry-kernel adapter result contracts.
//!
//! This module validates result envelopes and fail-closed status semantics. It
//! does not implement a B-rep kernel, geometry backend or physical metrology.

use crate::ArtifactDigest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryFixtureStatus {
    SchemaExampleOnly,
    MeasuredRun,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryTopologyValidity {
    Valid,
    Invalid,
    Unknown,
    NotApplicable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryAdapterStatus {
    Pass,
    Fail,
    Unknown,
    NotRun,
    Unsupported,
    Timeout,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryOperation {
    pub id: String,
    pub name: String,
    pub request_version: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryToolIdentity {
    pub name: String,
    pub version: String,
    pub build_digest: ArtifactDigest,
}

impl GeometryToolIdentity {
    fn validate(&self, path: &'static str) -> Result<(), GeometryResultValidationIssue> {
        if self.name.trim().is_empty() || self.version.trim().is_empty() {
            return Err(GeometryResultValidationIssue::new(
                "missing_geometry_tool_identity",
                path,
                "tool name and version must be non-empty",
            ));
        }
        self.build_digest.validate().map_err(|_| {
            GeometryResultValidationIssue::new(
                "invalid_geometry_tool_build_digest",
                path,
                "tool build digest must be a valid SHA-256 digest",
            )
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryArtifactRef {
    pub id: String,
    pub digest: ArtifactDigest,
}

impl GeometryArtifactRef {
    fn validate(&self, path: &'static str) -> Result<(), GeometryResultValidationIssue> {
        if self.id.trim().is_empty() {
            return Err(GeometryResultValidationIssue::new(
                "missing_geometry_artifact_id",
                path,
                "geometry artifact ID must be non-empty",
            ));
        }
        self.digest.validate().map_err(|_| {
            GeometryResultValidationIssue::new(
                "invalid_geometry_artifact_digest",
                path,
                "geometry artifact digest must be a valid SHA-256 digest",
            )
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryDiagnostic {
    pub code: String,
    pub message: String,
}

impl GeometryDiagnostic {
    fn validate(&self) -> Result<(), GeometryResultValidationIssue> {
        if self.code.trim().is_empty() || self.message.trim().is_empty() {
            return Err(GeometryResultValidationIssue::new(
                "incomplete_geometry_diagnostic",
                "diagnostics",
                "diagnostic code and message must be non-empty",
            ));
        }
        Ok(())
    }
}

/// A single backend or adapter result, preserving explicit non-success states.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryAdapterResult {
    pub schema_version: String,
    pub fixture_status: GeometryFixtureStatus,
    pub record_id: String,
    pub operation: GeometryOperation,
    pub backend: GeometryToolIdentity,
    pub adapter: GeometryToolIdentity,
    pub input_artifacts: Vec<GeometryArtifactRef>,
    pub output_artifact: Option<GeometryArtifactRef>,
    pub input_units: String,
    pub output_units: String,
    pub coordinate_frame: String,
    pub kernel_tolerance_mm: f64,
    pub requested_approximation_tolerance_mm: Option<f64>,
    pub topology_validity: GeometryTopologyValidity,
    pub unsupported_feature_ids: Vec<String>,
    pub diagnostics: Vec<GeometryDiagnostic>,
    pub elapsed_ms: f64,
    pub status: GeometryAdapterStatus,
}

impl GeometryAdapterResult {
    pub fn validate(&self) -> Result<(), GeometryResultValidationIssue> {
        for (value, path) in [
            (self.schema_version.as_str(), "schema_version"),
            (self.record_id.as_str(), "record_id"),
            (self.operation.id.as_str(), "operation.id"),
            (self.operation.name.as_str(), "operation.name"),
            (
                self.operation.request_version.as_str(),
                "operation.request_version",
            ),
            (self.input_units.as_str(), "input_units"),
            (self.output_units.as_str(), "output_units"),
            (self.coordinate_frame.as_str(), "coordinate_frame"),
        ] {
            if value.trim().is_empty() {
                return Err(GeometryResultValidationIssue::new(
                    "missing_geometry_result_identity",
                    path,
                    "result identity, operation and coordinate fields must be non-empty",
                ));
            }
        }

        self.backend.validate("backend")?;
        self.adapter.validate("adapter")?;

        if !self.kernel_tolerance_mm.is_finite() || self.kernel_tolerance_mm <= 0.0 {
            return Err(GeometryResultValidationIssue::new(
                "invalid_kernel_tolerance",
                "kernel_tolerance_mm",
                "kernel tolerance must be finite and greater than zero",
            ));
        }
        if self
            .requested_approximation_tolerance_mm
            .is_some_and(|value| !value.is_finite() || value <= 0.0)
        {
            return Err(GeometryResultValidationIssue::new(
                "invalid_approximation_tolerance",
                "requested_approximation_tolerance_mm",
                "requested approximation tolerance must be finite and greater than zero",
            ));
        }
        if !self.elapsed_ms.is_finite() || self.elapsed_ms < 0.0 {
            return Err(GeometryResultValidationIssue::new(
                "invalid_geometry_elapsed_time",
                "elapsed_ms",
                "elapsed time must be finite and non-negative",
            ));
        }

        let mut input_ids = BTreeSet::new();
        for artifact in &self.input_artifacts {
            artifact.validate("input_artifacts")?;
            if !input_ids.insert(artifact.id.as_str()) {
                return Err(GeometryResultValidationIssue::new(
                    "duplicate_geometry_input_id",
                    "input_artifacts",
                    "input artifact IDs must be unique",
                ));
            }
        }

        if let Some(output) = &self.output_artifact {
            output.validate("output_artifact")?;
        }

        let mut unsupported = BTreeSet::new();
        for feature in &self.unsupported_feature_ids {
            if feature.trim().is_empty() || !unsupported.insert(feature.as_str()) {
                return Err(GeometryResultValidationIssue::new(
                    "invalid_or_duplicate_unsupported_feature",
                    "unsupported_feature_ids",
                    "unsupported feature IDs must be non-empty and unique",
                ));
            }
        }

        for diagnostic in &self.diagnostics {
            diagnostic.validate()?;
        }

        match self.status {
            GeometryAdapterStatus::Pass => {
                if self.output_artifact.is_none()
                    || self.topology_validity != GeometryTopologyValidity::Valid
                    || !self.unsupported_feature_ids.is_empty()
                {
                    return Err(GeometryResultValidationIssue::new(
                        "invalid_geometry_pass",
                        "status",
                        "PASS requires an output artifact, valid topology and no unsupported features",
                    ));
                }
            }
            GeometryAdapterStatus::Fail => {
                if self.topology_validity != GeometryTopologyValidity::Invalid {
                    return Err(GeometryResultValidationIssue::new(
                        "invalid_geometry_fail",
                        "topology_validity",
                        "FAIL must report invalid topology",
                    ));
                }
            }
            GeometryAdapterStatus::Unsupported => {
                if self.output_artifact.is_some()
                    || !matches!(
                        self.topology_validity,
                        GeometryTopologyValidity::Unknown | GeometryTopologyValidity::NotApplicable
                    )
                    || self.unsupported_feature_ids.is_empty()
                {
                    return Err(GeometryResultValidationIssue::new(
                        "invalid_geometry_unsupported",
                        "status",
                        "UNSUPPORTED requires no output, unknown/not-applicable topology and at least one unsupported feature",
                    ));
                }
            }
            GeometryAdapterStatus::Timeout => {
                if self.output_artifact.is_some()
                    || self.topology_validity != GeometryTopologyValidity::Unknown
                    || self.diagnostics.is_empty()
                {
                    return Err(GeometryResultValidationIssue::new(
                        "invalid_geometry_timeout",
                        "status",
                        "TIMEOUT requires no output, unknown topology and a diagnostic",
                    ));
                }
            }
            GeometryAdapterStatus::NotRun => {
                if self.output_artifact.is_some() {
                    return Err(GeometryResultValidationIssue::new(
                        "invalid_geometry_not_run",
                        "output_artifact",
                        "NOT_RUN cannot contain an output artifact",
                    ));
                }
            }
            GeometryAdapterStatus::Unknown => {}
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeometryResultValidationIssue {
    pub code: &'static str,
    pub path: &'static str,
    pub message: &'static str,
}

impl GeometryResultValidationIssue {
    fn new(code: &'static str, path: &'static str, message: &'static str) -> Self {
        Self {
            code,
            path,
            message,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DigestAlgorithm;

    fn pass_fixture() -> GeometryAdapterResult {
        serde_json::from_str(include_str!(
            "../../../../docs/research/lithos-form-002/geometry_adapter_result_pass_fixture.json"
        ))
        .expect("geometry PASS schema example must match the Rust result model")
    }

    fn unsupported_fixture() -> GeometryAdapterResult {
        serde_json::from_str(include_str!(
            "../../../../docs/research/lithos-form-002/geometry_adapter_result_unsupported_fixture.json"
        ))
        .expect("geometry UNSUPPORTED schema example must match the Rust result model")
    }

    fn digest(value: char) -> ArtifactDigest {
        ArtifactDigest {
            algorithm: DigestAlgorithm::Sha256,
            value: value.to_string().repeat(64),
        }
    }

    fn timeout_result() -> GeometryAdapterResult {
        GeometryAdapterResult {
            schema_version: "0.1.0".to_owned(),
            fixture_status: GeometryFixtureStatus::SchemaExampleOnly,
            record_id: "timeout-example".to_owned(),
            operation: GeometryOperation {
                id: "op-timeout".to_owned(),
                name: "boolean_intersection".to_owned(),
                request_version: "0.1.0".to_owned(),
            },
            backend: GeometryToolIdentity {
                name: "example-backend".to_owned(),
                version: "0.0.0".to_owned(),
                build_digest: digest('a'),
            },
            adapter: GeometryToolIdentity {
                name: "example-adapter".to_owned(),
                version: "0.0.0".to_owned(),
                build_digest: digest('b'),
            },
            input_artifacts: vec![GeometryArtifactRef {
                id: "input-001".to_owned(),
                digest: digest('c'),
            }],
            output_artifact: None,
            input_units: "m".to_owned(),
            output_units: "m".to_owned(),
            coordinate_frame: "world".to_owned(),
            kernel_tolerance_mm: 1e-7,
            requested_approximation_tolerance_mm: None,
            topology_validity: GeometryTopologyValidity::Unknown,
            unsupported_feature_ids: Vec::new(),
            diagnostics: vec![GeometryDiagnostic {
                code: "timeout".to_owned(),
                message: "operation exceeded its declared budget".to_owned(),
            }],
            elapsed_ms: 10_000.0,
            status: GeometryAdapterStatus::Timeout,
        }
    }

    #[test]
    fn checked_in_pass_example_deserializes_and_validates_as_schema_only() {
        let result = pass_fixture();
        assert_eq!(
            result.fixture_status,
            GeometryFixtureStatus::SchemaExampleOnly
        );
        assert_eq!(result.status, GeometryAdapterStatus::Pass);
        assert!(result.validate().is_ok());
    }

    #[test]
    fn checked_in_unsupported_example_has_no_output_and_validates() {
        let result = unsupported_fixture();
        assert_eq!(result.status, GeometryAdapterStatus::Unsupported);
        assert!(result.output_artifact.is_none());
        assert!(!result.unsupported_feature_ids.is_empty());
        assert!(result.validate().is_ok());
    }

    #[test]
    fn pass_without_output_artifact_is_rejected() {
        let mut result = pass_fixture();
        result.output_artifact = None;

        let issue = result
            .validate()
            .expect_err("PASS cannot omit output artifact");
        assert_eq!(issue.code, "invalid_geometry_pass");
    }

    #[test]
    fn pass_with_unsupported_features_is_rejected() {
        let mut result = pass_fixture();
        result
            .unsupported_feature_ids
            .push("unsupported_surface_operation".to_owned());

        let issue = result
            .validate()
            .expect_err("PASS cannot include unsupported features");
        assert_eq!(issue.code, "invalid_geometry_pass");
    }

    #[test]
    fn unsupported_result_with_output_artifact_is_rejected() {
        let mut result = unsupported_fixture();
        result.output_artifact = Some(GeometryArtifactRef {
            id: "unexpected-output".to_owned(),
            digest: digest('f'),
        });

        let issue = result
            .validate()
            .expect_err("UNSUPPORTED cannot contain output");
        assert_eq!(issue.code, "invalid_geometry_unsupported");
    }

    #[test]
    fn timeout_requires_diagnostic_and_no_output() {
        let result = timeout_result();
        assert!(result.validate().is_ok());

        let mut invalid = timeout_result();
        invalid.diagnostics.clear();
        let issue = invalid
            .validate()
            .expect_err("TIMEOUT requires diagnostics");
        assert_eq!(issue.code, "invalid_geometry_timeout");
    }

    #[test]
    fn fail_requires_invalid_topology() {
        let mut result = pass_fixture();
        result.status = GeometryAdapterStatus::Fail;

        let issue = result
            .validate()
            .expect_err("FAIL must report invalid topology");
        assert_eq!(issue.code, "invalid_geometry_fail");
    }

    #[test]
    fn invalid_kernel_tolerance_is_rejected() {
        let mut result = pass_fixture();
        result.kernel_tolerance_mm = 0.0;

        let issue = result
            .validate()
            .expect_err("kernel tolerance must be positive");
        assert_eq!(issue.code, "invalid_kernel_tolerance");
    }

    #[test]
    fn duplicate_input_artifact_ids_are_rejected() {
        let mut result = pass_fixture();
        result
            .input_artifacts
            .push(result.input_artifacts[0].clone());

        let issue = result
            .validate()
            .expect_err("duplicate input IDs must fail");
        assert_eq!(issue.code, "duplicate_geometry_input_id");
    }
}
