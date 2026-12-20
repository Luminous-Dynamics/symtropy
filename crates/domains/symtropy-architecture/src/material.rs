// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Geological and recovered-material passport records.
//!
//! A passport records identity, provenance, geometry, condition, tests and
//! lifecycle facts. It does not certify structural suitability, ethical sourcing,
//! environmental benefit or code compliance.

use crate::{ArtifactDigest, EvidenceStatus};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialRecordKind {
    MaterialFamily,
    SourceLot,
    Specimen,
    Component,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialLifecycleState {
    Proposed,
    Available,
    Reserved,
    Processed,
    Installed,
    InService,
    Removed,
    Recovered,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialSourceType {
    Quarry,
    Supplier,
    PreviousAsset,
    SalvageYard,
    ReclaimedStock,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldEvidenceState {
    Verified,
    Declared,
    Inferred,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialLengthUnit {
    Meter,
}

/// Reference to a scan, report, certificate, drawing or other immutable artifact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialArtifactRef {
    pub id: String,
    pub media_type: String,
    pub digest: ArtifactDigest,
}

impl MaterialArtifactRef {
    pub fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.id.trim().is_empty() || self.media_type.trim().is_empty() {
            return Err(MaterialValidationIssue::new(
                "invalid_material_artifact_ref",
                "artifact",
                "artifact ID and media type must be non-empty",
            ));
        }
        self.digest.validate().map_err(|_| {
            MaterialValidationIssue::new(
                "invalid_material_artifact_digest",
                "artifact.digest",
                "artifact digest must be a valid SHA-256 value",
            )
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialIdentity {
    pub material_name: String,
    pub geological_classification: Option<String>,
    pub petrographic_report_ref: Option<MaterialArtifactRef>,
    pub source_lot_id: Option<String>,
    pub classification_state: FieldEvidenceState,
}

impl MaterialIdentity {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.material_name.trim().is_empty() {
            return Err(MaterialValidationIssue::new(
                "missing_material_name",
                "identity.material_name",
                "material name must not be empty",
            ));
        }

        if let Some(source_lot_id) = &self.source_lot_id {
            if source_lot_id.trim().is_empty() {
                return Err(MaterialValidationIssue::new(
                    "empty_source_lot_id",
                    "identity.source_lot_id",
                    "source lot ID must not be empty when supplied",
                ));
            }
        }

        if let Some(report) = &self.petrographic_report_ref {
            report.validate()?;
        }

        if self.classification_state == FieldEvidenceState::Verified
            && (self
                .geological_classification
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
                || self.petrographic_report_ref.is_none())
        {
            return Err(MaterialValidationIssue::new(
                "unsubstantiated_verified_classification",
                "identity.classification_state",
                "verified geological classification requires a classification and petrographic report",
            ));
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialProvenance {
    pub source_type: MaterialSourceType,
    pub source_reference: Option<String>,
    pub chain_of_custody_ref: Option<MaterialArtifactRef>,
    pub location_reference: Option<String>,
    pub acquisition_date: Option<String>,
}

impl MaterialProvenance {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.source_type != MaterialSourceType::Unknown
            && self
                .source_reference
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
        {
            return Err(MaterialValidationIssue::new(
                "missing_material_source_reference",
                "provenance.source_reference",
                "a known source type requires an explicit source reference",
            ));
        }

        if let Some(reference) = &self.chain_of_custody_ref {
            reference.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryRepresentation {
    PointCloud,
    Mesh,
    Brep,
    SurfaceModel,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialGeometryDerivative {
    pub representation: GeometryRepresentation,
    pub artifact: MaterialArtifactRef,
    pub processing_method: String,
    pub tolerance_m: Option<f64>,
}

impl MaterialGeometryDerivative {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        self.artifact.validate()?;
        if self.processing_method.trim().is_empty() {
            return Err(MaterialValidationIssue::new(
                "missing_geometry_processing_method",
                "geometry.derived_geometry.processing_method",
                "derived geometry must identify its processing method",
            ));
        }
        if let Some(tolerance) = self.tolerance_m {
            if !tolerance.is_finite() || tolerance <= 0.0 {
                return Err(MaterialValidationIssue::new(
                    "invalid_geometry_tolerance",
                    "geometry.derived_geometry.tolerance_m",
                    "geometry tolerance must be finite and greater than zero",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialGeometry {
    pub units: MaterialLengthUnit,
    pub coordinate_frame: String,
    pub raw_scan: Option<MaterialArtifactRef>,
    pub derived_geometry: Vec<MaterialGeometryDerivative>,
    pub registration_error_m: Option<f64>,
}

impl MaterialGeometry {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.coordinate_frame.trim().is_empty() {
            return Err(MaterialValidationIssue::new(
                "missing_material_coordinate_frame",
                "geometry.coordinate_frame",
                "material geometry requires a named coordinate frame",
            ));
        }

        if let Some(scan) = &self.raw_scan {
            scan.validate()?;
        }
        if let Some(error) = self.registration_error_m {
            if !error.is_finite() || error < 0.0 {
                return Err(MaterialValidationIssue::new(
                    "invalid_scan_registration_error",
                    "geometry.registration_error_m",
                    "registration error must be finite and non-negative",
                ));
            }
        }
        for derivative in &self.derived_geometry {
            derivative.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialPropertyBasis {
    ComponentTest,
    RepresentativeSpecimenTest,
    LotTest,
    SupplierDeclaration,
    GenericDatabase,
    Inferred,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialProperty {
    pub name: String,
    pub value: Option<f64>,
    pub unit: Option<String>,
    pub basis: MaterialPropertyBasis,
    pub evidence_ref: Option<MaterialArtifactRef>,
}

impl MaterialProperty {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.name.trim().is_empty() {
            return Err(MaterialValidationIssue::new(
                "missing_material_property_name",
                "properties.name",
                "material property name must not be empty",
            ));
        }
        if self.value.is_some_and(|value| !value.is_finite()) {
            return Err(MaterialValidationIssue::new(
                "non_finite_material_property",
                "properties.value",
                "material property values must be finite",
            ));
        }
        if self.value.is_some() && self.unit.as_deref().is_none_or(str::is_empty) {
            return Err(MaterialValidationIssue::new(
                "missing_material_property_unit",
                "properties.unit",
                "numeric material property values require an explicit unit",
            ));
        }
        if self.basis == MaterialPropertyBasis::Unknown && self.value.is_some() {
            return Err(MaterialValidationIssue::new(
                "unknown_basis_with_value",
                "properties.basis",
                "unknown property basis cannot substantiate a numeric value",
            ));
        }
        if self.basis != MaterialPropertyBasis::Unknown
            && self.value.is_some()
            && self.evidence_ref.is_none()
        {
            return Err(MaterialValidationIssue::new(
                "missing_material_property_evidence",
                "properties.evidence_ref",
                "declared, inferred or tested values require a supporting artifact reference",
            ));
        }
        if let Some(reference) = &self.evidence_ref {
            reference.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialTestRecord {
    pub id: String,
    pub method: String,
    pub standard: Option<String>,
    pub specimen_or_component_id: String,
    /// Passport record to which this test result is asserted to apply.
    pub applies_to_record_id: String,
    pub laboratory: String,
    pub accreditation_ref: Option<MaterialArtifactRef>,
    pub result_artifact: Option<MaterialArtifactRef>,
    pub status: EvidenceStatus,
}

impl MaterialTestRecord {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.id.trim().is_empty()
            || self.method.trim().is_empty()
            || self.specimen_or_component_id.trim().is_empty()
            || self.applies_to_record_id.trim().is_empty()
            || self.laboratory.trim().is_empty()
        {
            return Err(MaterialValidationIssue::new(
                "incomplete_material_test_record",
                "tests",
                "test ID, method, specimen/component ID and laboratory are required",
            ));
        }

        if matches!(self.status, EvidenceStatus::Pass | EvidenceStatus::Fail)
            && self.result_artifact.is_none()
        {
            return Err(MaterialValidationIssue::new(
                "missing_material_test_result",
                "tests.result_artifact",
                "PASS and FAIL test records must include a result artifact",
            ));
        }
        if let Some(reference) = &self.accreditation_ref {
            reference.validate()?;
        }
        if let Some(reference) = &self.result_artifact {
            reference.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InspectionState {
    Inspected,
    PartiallyInspected,
    NotInspected,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefectSeverity {
    Informational,
    Monitor,
    RestrictedUse,
    RejectPendingReview,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialDefect {
    pub id: String,
    pub kind: String,
    pub severity: DefectSeverity,
    pub location_reference: Option<String>,
    pub evidence_ref: Option<MaterialArtifactRef>,
}

impl MaterialDefect {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.id.trim().is_empty() || self.kind.trim().is_empty() {
            return Err(MaterialValidationIssue::new(
                "incomplete_material_defect",
                "condition.defects",
                "defect ID and kind must be non-empty",
            ));
        }
        if matches!(
            self.severity,
            DefectSeverity::RestrictedUse | DefectSeverity::RejectPendingReview
        ) && self.evidence_ref.is_none()
        {
            return Err(MaterialValidationIssue::new(
                "missing_restricted_defect_evidence",
                "condition.defects.evidence_ref",
                "restricted-use and reject-pending-review defects require a supporting artifact",
            ));
        }
        if let Some(reference) = &self.evidence_ref {
            reference.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialCondition {
    pub inspection_state: InspectionState,
    pub defects: Vec<MaterialDefect>,
    pub no_cut_regions_ref: Option<MaterialArtifactRef>,
}

impl MaterialCondition {
    fn validate(&self) -> Result<(), MaterialValidationIssue> {
        let mut ids = BTreeSet::new();
        for defect in &self.defects {
            if !ids.insert(defect.id.as_str()) {
                return Err(MaterialValidationIssue::new(
                    "duplicate_material_defect_id",
                    "condition.defects",
                    "defect IDs must be unique within a component",
                ));
            }
            defect.validate()?;
        }
        if let Some(reference) = &self.no_cut_regions_ref {
            reference.validate()?;
        }
        Ok(())
    }
}

/// A material passport preserves data quality per field and never implies design approval.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialPassport {
    pub schema_version: String,
    pub record_id: String,
    pub record_kind: MaterialRecordKind,
    pub lifecycle_state: MaterialLifecycleState,
    pub identity: MaterialIdentity,
    pub provenance: Option<MaterialProvenance>,
    pub geometry: MaterialGeometry,
    pub condition: Option<MaterialCondition>,
    pub properties: Vec<MaterialProperty>,
    pub tests: Vec<MaterialTestRecord>,
    pub assembly_refs: Vec<MaterialArtifactRef>,
    pub environmental_evidence_refs: Vec<MaterialArtifactRef>,
    pub lifecycle_event_refs: Vec<MaterialArtifactRef>,
    pub evidence_state: FieldEvidenceState,
}

impl MaterialPassport {
    pub fn validate(&self) -> Result<(), MaterialValidationIssue> {
        if self.schema_version.trim().is_empty() || self.record_id.trim().is_empty() {
            return Err(MaterialValidationIssue::new(
                "missing_material_passport_identity",
                "passport",
                "schema version and record ID must be non-empty",
            ));
        }

        self.identity.validate()?;
        self.geometry.validate()?;

        if let Some(provenance) = &self.provenance {
            provenance.validate()?;
        }
        if let Some(condition) = &self.condition {
            condition.validate()?;
        }

        let mut property_names = BTreeSet::new();
        for property in &self.properties {
            if !property_names.insert(property.name.as_str()) {
                return Err(MaterialValidationIssue::new(
                    "duplicate_material_property",
                    "properties",
                    "material property names must be unique within a passport",
                ));
            }
            property.validate()?;
        }

        let mut test_ids = BTreeSet::new();
        for test in &self.tests {
            if !test_ids.insert(test.id.as_str()) {
                return Err(MaterialValidationIssue::new(
                    "duplicate_material_test_id",
                    "tests",
                    "material test IDs must be unique within a passport",
                ));
            }
            test.validate()?;
            if test.applies_to_record_id != self.record_id {
                return Err(MaterialValidationIssue::new(
                    "material_test_subject_mismatch",
                    "tests.applies_to_record_id",
                    "a test record embedded in this passport must explicitly apply to this passport record",
                ));
            }
        }

        for reference in self
            .assembly_refs
            .iter()
            .chain(self.environmental_evidence_refs.iter())
            .chain(self.lifecycle_event_refs.iter())
        {
            reference.validate()?;
        }

        if self.evidence_state == FieldEvidenceState::Verified {
            let verified_identity =
                self.identity.classification_state == FieldEvidenceState::Verified;
            let known_source = self.provenance.as_ref().is_some_and(|provenance| {
                provenance.source_type != MaterialSourceType::Unknown
                    && provenance
                        .source_reference
                        .as_deref()
                        .is_some_and(|source| !source.trim().is_empty())
                    && provenance.chain_of_custody_ref.is_some()
            });
            let has_scan =
                self.geometry.raw_scan.is_some() && self.geometry.registration_error_m.is_some();
            let inspected_component = self.condition.as_ref().is_some_and(|condition| {
                condition.inspection_state == InspectionState::Inspected
                    && condition
                        .defects
                        .iter()
                        .all(|defect| defect.severity != DefectSeverity::Unknown)
            });
            let characterized_specimen = self.tests.iter().any(|test| {
                matches!(test.status, EvidenceStatus::Pass | EvidenceStatus::Fail)
                    && test.result_artifact.is_some()
                    && test.applies_to_record_id == self.record_id
            });

            let complete_for_record_kind = match self.record_kind {
                MaterialRecordKind::MaterialFamily => verified_identity,
                MaterialRecordKind::SourceLot => verified_identity && known_source,
                MaterialRecordKind::Specimen => {
                    verified_identity && known_source && characterized_specimen
                }
                MaterialRecordKind::Component => {
                    verified_identity && known_source && has_scan && inspected_component
                }
            };

            if !complete_for_record_kind {
                return Err(MaterialValidationIssue::new(
                    "unsubstantiated_material_evidence_state",
                    "evidence_state",
                    "verified passport evidence must meet the record-kind-specific identity, provenance, scan, inspection or characterization requirements; this does not certify suitability for a use",
                ));
            }
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaterialValidationIssue {
    pub code: &'static str,
    pub path: &'static str,
    pub message: &'static str,
}

impl MaterialValidationIssue {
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

    fn material_artifact(id: &str, byte: char) -> MaterialArtifactRef {
        MaterialArtifactRef {
            id: id.to_owned(),
            media_type: "application/json".to_owned(),
            digest: ArtifactDigest {
                algorithm: crate::DigestAlgorithm::Sha256,
                value: byte.to_string().repeat(64),
            },
        }
    }

    fn verified_record_fixture(record_kind: MaterialRecordKind) -> MaterialPassport {
        let mut passport = unknown_fixture();
        passport.record_kind = record_kind;
        passport.evidence_state = FieldEvidenceState::Verified;
        passport.identity.classification_state = FieldEvidenceState::Verified;
        passport.identity.geological_classification = Some("granite".to_owned());
        passport.identity.petrographic_report_ref =
            Some(material_artifact("petrographic-report", 'a'));
        passport.provenance = Some(MaterialProvenance {
            source_type: MaterialSourceType::Quarry,
            source_reference: Some("quarry-lot-001".to_owned()),
            chain_of_custody_ref: Some(material_artifact("chain-of-custody", 'd')),
            location_reference: None,
            acquisition_date: None,
        });
        passport
    }

    fn verified_component_fixture() -> MaterialPassport {
        let mut passport = verified_record_fixture(MaterialRecordKind::Component);
        passport.geometry.raw_scan = Some(material_artifact("raw-scan", 'b'));
        passport.geometry.registration_error_m = Some(0.001);
        passport.condition = Some(MaterialCondition {
            inspection_state: InspectionState::Inspected,
            defects: Vec::new(),
            no_cut_regions_ref: None,
        });
        passport
    }

    fn unknown_fixture() -> MaterialPassport {
        MaterialPassport {
            schema_version: "0.1.0".to_owned(),
            record_id: "MAT-FIXTURE-001".to_owned(),
            record_kind: MaterialRecordKind::Component,
            lifecycle_state: MaterialLifecycleState::Unknown,
            identity: MaterialIdentity {
                material_name: "unidentified natural stone fixture".to_owned(),
                geological_classification: None,
                petrographic_report_ref: None,
                source_lot_id: None,
                classification_state: FieldEvidenceState::Unknown,
            },
            provenance: None,
            geometry: MaterialGeometry {
                units: MaterialLengthUnit::Meter,
                coordinate_frame: "component-local-unknown".to_owned(),
                raw_scan: None,
                derived_geometry: Vec::new(),
                registration_error_m: None,
            },
            condition: Some(MaterialCondition {
                inspection_state: InspectionState::NotInspected,
                defects: Vec::new(),
                no_cut_regions_ref: None,
            }),
            properties: Vec::new(),
            tests: Vec::new(),
            assembly_refs: Vec::new(),
            environmental_evidence_refs: Vec::new(),
            lifecycle_event_refs: Vec::new(),
            evidence_state: FieldEvidenceState::Unknown,
        }
    }

    #[test]
    fn checked_in_material_fixture_deserializes_without_invented_measurements() {
        let passport: MaterialPassport =
            serde_json::from_str(include_str!("../fixtures/material_passport_unknown.json"))
                .expect("material passport fixture must match the Rust data model");
        assert_eq!(passport.evidence_state, FieldEvidenceState::Unknown);
        assert!(passport.properties.is_empty());
        assert!(passport.tests.is_empty());
        assert!(passport.validate().is_ok());
    }

    #[test]
    fn unknown_material_record_is_valid_without_invented_measurements() {
        assert!(unknown_fixture().validate().is_ok());
    }

    #[test]
    fn verified_classification_rejects_empty_geological_name() {
        let mut passport = unknown_fixture();
        passport.identity.classification_state = FieldEvidenceState::Verified;
        passport.identity.geological_classification = Some("  ".to_owned());
        passport.identity.petrographic_report_ref =
            Some(material_artifact("petrographic-report", 'a'));

        let issue = passport
            .validate()
            .expect_err("empty classification must fail");
        assert_eq!(issue.code, "unsubstantiated_verified_classification");
    }

    #[test]
    fn restricted_use_defect_requires_evidence() {
        let mut passport = unknown_fixture();
        passport
            .condition
            .as_mut()
            .expect("condition exists")
            .defects
            .push(MaterialDefect {
                id: "defect-001".to_owned(),
                kind: "fracture".to_owned(),
                severity: DefectSeverity::RestrictedUse,
                location_reference: Some("local-coordinate-1".to_owned()),
                evidence_ref: None,
            });

        let issue = passport
            .validate()
            .expect_err("restricted defect needs evidence");
        assert_eq!(issue.code, "missing_restricted_defect_evidence");
    }

    #[test]
    fn verified_geology_requires_petrographic_evidence() {
        let mut passport = unknown_fixture();
        passport.identity.classification_state = FieldEvidenceState::Verified;
        passport.identity.geological_classification = Some("granite".to_owned());

        let issue = passport
            .validate()
            .expect_err("missing petrography must fail");
        assert_eq!(issue.code, "unsubstantiated_verified_classification");
    }

    #[test]
    fn numeric_property_requires_units_and_evidence() {
        let mut passport = unknown_fixture();
        passport.properties.push(MaterialProperty {
            name: "apparent_density".to_owned(),
            value: Some(2700.0),
            unit: Some("kg/m3".to_owned()),
            basis: MaterialPropertyBasis::ComponentTest,
            evidence_ref: None,
        });

        let issue = passport.validate().expect_err("missing evidence must fail");
        assert_eq!(issue.code, "missing_material_property_evidence");
    }

    #[test]
    fn passing_material_test_requires_result_artifact() {
        let mut passport = unknown_fixture();
        passport.tests.push(MaterialTestRecord {
            id: "test-001".to_owned(),
            method: "uniaxial_compression".to_owned(),
            standard: Some("project_selected_standard".to_owned()),
            specimen_or_component_id: "specimen-001".to_owned(),
            applies_to_record_id: "MAT-FIXTURE-001".to_owned(),
            laboratory: "laboratory-unknown".to_owned(),
            accreditation_ref: None,
            result_artifact: None,
            status: EvidenceStatus::Pass,
        });

        let issue = passport.validate().expect_err("missing report must fail");
        assert_eq!(issue.code, "missing_material_test_result");
    }

    #[test]
    fn failed_test_result_is_preserved_without_claiming_use_suitability() {
        let mut passport = verified_component_fixture();
        passport.tests.push(MaterialTestRecord {
            id: "test-failed-001".to_owned(),
            method: "uniaxial_compression".to_owned(),
            standard: Some("project_selected_standard".to_owned()),
            specimen_or_component_id: "MAT-FIXTURE-001".to_owned(),
            applies_to_record_id: "MAT-FIXTURE-001".to_owned(),
            laboratory: "laboratory-001".to_owned(),
            accreditation_ref: None,
            result_artifact: Some(material_artifact("failed-test-report", 'c')),
            status: EvidenceStatus::Fail,
        });

        assert!(passport.validate().is_ok());
    }

    #[test]
    fn test_for_another_record_cannot_be_embedded_in_this_passport() {
        let mut passport = verified_component_fixture();
        passport.tests.push(MaterialTestRecord {
            id: "test-pass-other-record".to_owned(),
            method: "uniaxial_compression".to_owned(),
            standard: Some("project_selected_standard".to_owned()),
            specimen_or_component_id: "other-component".to_owned(),
            applies_to_record_id: "other-component".to_owned(),
            laboratory: "laboratory-001".to_owned(),
            accreditation_ref: None,
            result_artifact: Some(material_artifact("passing-test-report", 'c')),
            status: EvidenceStatus::Pass,
        });

        let issue = passport
            .validate()
            .expect_err("foreign test subject must be rejected");
        assert_eq!(issue.code, "material_test_subject_mismatch");
    }

    #[test]
    fn verified_component_with_passing_documented_test_is_valid_as_a_passport() {
        let mut passport = verified_component_fixture();
        passport.tests.push(MaterialTestRecord {
            id: "test-pass-001".to_owned(),
            method: "uniaxial_compression".to_owned(),
            standard: Some("project_selected_standard".to_owned()),
            specimen_or_component_id: "MAT-FIXTURE-001".to_owned(),
            applies_to_record_id: "MAT-FIXTURE-001".to_owned(),
            laboratory: "laboratory-001".to_owned(),
            accreditation_ref: None,
            result_artifact: Some(material_artifact("passing-test-report", 'c')),
            status: EvidenceStatus::Pass,
        });

        assert!(passport.validate().is_ok());
    }

    #[test]
    fn verified_source_lot_requires_provenance_but_not_component_scan() {
        let passport = verified_record_fixture(MaterialRecordKind::SourceLot);
        assert!(passport.geometry.raw_scan.is_none());
        assert!(passport.validate().is_ok());
    }

    #[test]
    fn verified_specimen_requires_a_scoped_test_report() {
        let mut passport = verified_record_fixture(MaterialRecordKind::Specimen);
        let issue = passport
            .validate()
            .expect_err("specimen needs a documented test result");
        assert_eq!(issue.code, "unsubstantiated_material_evidence_state");

        passport.tests.push(MaterialTestRecord {
            id: "specimen-test-001".to_owned(),
            method: "uniaxial_compression".to_owned(),
            standard: Some("project_selected_standard".to_owned()),
            specimen_or_component_id: "MAT-FIXTURE-001".to_owned(),
            applies_to_record_id: "MAT-FIXTURE-001".to_owned(),
            laboratory: "laboratory-001".to_owned(),
            accreditation_ref: None,
            result_artifact: Some(material_artifact("specimen-test-report", 'e')),
            status: EvidenceStatus::Fail,
        });
        assert!(passport.validate().is_ok());
    }

    #[test]
    fn verified_material_family_does_not_require_component_scan_or_test() {
        let mut passport = unknown_fixture();
        passport.record_kind = MaterialRecordKind::MaterialFamily;
        passport.evidence_state = FieldEvidenceState::Verified;
        passport.identity.classification_state = FieldEvidenceState::Verified;
        passport.identity.geological_classification = Some("granite".to_owned());
        passport.identity.petrographic_report_ref =
            Some(material_artifact("petrographic-report", 'a'));
        passport.provenance = None;
        passport.geometry.raw_scan = None;
        passport.geometry.registration_error_m = None;
        passport.condition = None;
        assert!(passport.validate().is_ok());
    }

    #[test]
    fn verified_component_requires_completed_condition_inspection() {
        let mut passport = verified_component_fixture();
        passport
            .condition
            .as_mut()
            .expect("condition exists")
            .inspection_state = InspectionState::PartiallyInspected;

        let issue = passport
            .validate()
            .expect_err("partial inspection is not a verified component condition");
        assert_eq!(issue.code, "unsubstantiated_material_evidence_state");
    }

    #[test]
    fn verified_passport_summary_requires_core_evidence() {
        let mut passport = unknown_fixture();
        passport.evidence_state = FieldEvidenceState::Verified;

        let issue = passport
            .validate()
            .expect_err("unsupported verified summary must fail");
        assert_eq!(issue.code, "unsubstantiated_material_evidence_state");
    }

    #[test]
    fn negative_scan_registration_error_is_rejected() {
        let mut passport = unknown_fixture();
        passport.geometry.registration_error_m = Some(-0.001);

        let issue = passport.validate().expect_err("negative error must fail");
        assert_eq!(issue.code, "invalid_scan_registration_error");
    }
}
