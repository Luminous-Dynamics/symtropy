// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Effects-disabled, claim-bounded maritime simulation run evidence.
//!
//! This crate validates what a named Symtropy model run reports. It does not
//! execute a simulator, authenticate source issuers, establish physical truth,
//! reserve provider capacity, or authorize an operation.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fmt;

pub const SCHEMA_ID: &str = "urn:luminous:symtropy:maritime-run-evidence:1";
pub const SCHEMA_VERSION: u16 = 1;
pub const CANONICALIZATION_PROFILE: &str = "rfc8785-jcs-safe-integer-subset-v1";
pub const CLAIM_CEILING: &str = "MODEL_RESULT_ONLY_NO_ACTION_AUTHORITY";
pub const RECEIPT_SCHEMA_ID: &str =
    "urn:luminous:symtropy:maritime-run-evidence-validation-receipt:1";
pub const RECEIPT_SCHEMA_VERSION: u16 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub field: &'static str,
    pub reason: &'static str,
}

impl ValidationError {
    fn new(field: &'static str, reason: &'static str) -> Self {
        Self { field, reason }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.reason)
    }
}

impl std::error::Error for ValidationError {}

fn nonempty(value: &str, field: &'static str) -> Result<(), ValidationError> {
    if value.trim().is_empty() || value.chars().any(char::is_whitespace) {
        return Err(ValidationError::new(
            field,
            "must be non-empty and contain no whitespace",
        ));
    }
    Ok(())
}

fn valid_identifier(value: &str) -> bool {
    let mut bytes = value.bytes();
    matches!(bytes.next(), Some(b'a'..=b'z' | b'0'..=b'9'))
        && value.len() <= 128
        && bytes.all(|byte| {
            matches!(
                byte,
                b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b':'
            )
        })
}

fn lower_hex(value: &str, expected_len: usize) -> bool {
    value.len() == expected_len
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRef {
    pub owner: String,
    pub repository: String,
    pub commit: String,
    pub path: String,
    pub sha256: String,
    pub schema_id: String,
    pub schema_version: String,
}

impl ArtifactRef {
    pub fn validate(&self) -> Result<(), ValidationError> {
        nonempty(&self.owner, "artifact.owner")?;
        nonempty(&self.repository, "artifact.repository")?;
        let safe_component = |value: &str| {
            value != "."
                && value != ".."
                && value.len() <= 128
                && value
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        };
        if !safe_component(&self.owner) || !safe_component(&self.repository) {
            return Err(ValidationError::new(
                "artifact.repository",
                "owner and repository must be safe ASCII path components",
            ));
        }
        if !lower_hex(&self.commit, 40) {
            return Err(ValidationError::new(
                "artifact.commit",
                "must be a 40-character lowercase Git object ID",
            ));
        }
        if self.path.len() > 1024
            || self.path.starts_with('/')
            || self.path.contains('\\')
            || !self.path.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'.' | b'_' | b'-')
            })
            || self
                .path
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err(ValidationError::new(
                "artifact.path",
                "must be a normalized repository-relative path",
            ));
        }
        if !lower_hex(&self.sha256, 64) {
            return Err(ValidationError::new(
                "artifact.sha256",
                "must be a 64-character lowercase SHA-256 digest",
            ));
        }
        if !valid_identifier(&self.schema_id) || !valid_identifier(&self.schema_version) {
            return Err(ValidationError::new(
                "artifact.schema_id",
                "schema identity and version must be normalized ASCII identifiers",
            ));
        }
        Ok(())
    }
}

fn validate_sorted_unique_refs(
    refs: &[ArtifactRef],
    field: &'static str,
    allow_empty: bool,
    max_items: usize,
) -> Result<(), ValidationError> {
    if refs.len() > max_items {
        return Err(ValidationError::new(field, "reference count exceeds the configured limit"));
    }
    if !allow_empty && refs.is_empty() {
        return Err(ValidationError::new(
            field,
            "must contain at least one reference",
        ));
    }
    for reference in refs {
        reference.validate()?;
    }
    if refs.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(ValidationError::new(
            field,
            "references must be strictly sorted and unique",
        ));
    }
    Ok(())
}

fn validate_sorted_unique_identifiers(
    values: &[String],
    field: &'static str,
    allow_empty: bool,
    max_items: usize,
) -> Result<(), ValidationError> {
    if values.len() > max_items {
        return Err(ValidationError::new(field, "identifier count exceeds the configured limit"));
    }
    if !allow_empty && values.is_empty() {
        return Err(ValidationError::new(
            field,
            "must contain at least one value",
        ));
    }
    if values.iter().any(|value| !valid_identifier(value)) {
        return Err(ValidationError::new(
            field,
            "values must be normalized identifiers",
        ));
    }
    if values.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(ValidationError::new(
            field,
            "values must be strictly sorted and unique",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunClass {
    SyntheticFixture,
    RecordedModelRun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelApplicability {
    WithinDeclaredEnvelope,
    OutsideDeclaredEnvelope,
    Unknown,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintOutcome {
    SatisfiedWithinModel,
    ViolatedWithinModel,
    Unknown,
    Unsupported,
    NotEvaluated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunDisposition {
    ModelFeasibleWithinDeclaredEnvelope,
    ModelInfeasibleWithinDeclaredEnvelope,
    Incomplete,
    OutsideDeclaredEnvelope,
    InvalidInput,
}

impl RunDisposition {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ModelFeasibleWithinDeclaredEnvelope => "model_feasible_within_declared_envelope",
            Self::ModelInfeasibleWithinDeclaredEnvelope => {
                "model_infeasible_within_declared_envelope"
            }
            Self::Incomplete => "incomplete",
            Self::OutsideDeclaredEnvelope => "outside_declared_envelope",
            Self::InvalidInput => "invalid_input",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationReceiptV1 {
    pub receipt_schema_id: String,
    pub receipt_schema_version: u16,
    pub run_evidence_schema_id: String,
    pub run_evidence_schema_version: u16,
    pub canonicalization_profile: String,
    pub run_id: String,
    pub disposition: RunDisposition,
    pub run_evidence_sha256: String,
    pub claim_ceiling: String,
}

impl ValidationReceiptV1 {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.receipt_schema_id != RECEIPT_SCHEMA_ID
            || self.receipt_schema_version != RECEIPT_SCHEMA_VERSION
        {
            return Err(ValidationError::new(
                "receipt.schema",
                "unsupported validation receipt schema ID or version",
            ));
        }
        if self.run_evidence_schema_id != SCHEMA_ID
            || self.run_evidence_schema_version != SCHEMA_VERSION
            || self.canonicalization_profile != CANONICALIZATION_PROFILE
        {
            return Err(ValidationError::new(
                "receipt.run_evidence_schema",
                "receipt refers to an unsupported run-evidence contract",
            ));
        }
        if !valid_identifier(&self.run_id) {
            return Err(ValidationError::new(
                "receipt.run_id",
                "must be a normalized identifier",
            ));
        }
        if !lower_hex(&self.run_evidence_sha256, 64) {
            return Err(ValidationError::new(
                "receipt.run_evidence_sha256",
                "must be a 64-character lowercase SHA-256 digest",
            ));
        }
        if self.claim_ceiling != CLAIM_CEILING {
            return Err(ValidationError::new(
                "receipt.claim_ceiling",
                "validation receipt cannot strengthen the run-evidence claim ceiling",
            ));
        }
        Ok(())
    }
}


#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngineIdentity {
    pub engine_id: String,
    pub engine_version: String,
    pub build_artifact_ref: ArtifactRef,
    pub capability_profile_ref: ArtifactRef,
}

impl EngineIdentity {
    fn validate(&self) -> Result<(), ValidationError> {
        if !valid_identifier(&self.engine_id) || !valid_identifier(&self.engine_version) {
            return Err(ValidationError::new(
                "engine",
                "engine ID and version must be normalized identifiers",
            ));
        }
        self.build_artifact_ref.validate()?;
        self.capability_profile_ref.validate()?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunParameters {
    pub seed: u64,
    pub step_count: u64,
    pub time_step_quantity_ref: ArtifactRef,
    pub parameter_profile_ref: ArtifactRef,
}

impl RunParameters {
    fn validate(&self) -> Result<(), ValidationError> {
        if self.step_count == 0 {
            return Err(ValidationError::new(
                "parameters.step_count",
                "must be greater than zero",
            ));
        }
        const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
        if self.seed > MAX_SAFE_INTEGER || self.step_count > MAX_SAFE_INTEGER {
            return Err(ValidationError::new(
                "parameters",
                "integer values must fit the exact RFC 8785 safe-integer subset",
            ));
        }
        self.time_step_quantity_ref.validate()?;
        self.parameter_profile_ref.validate()?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstraintResult {
    pub constraint_id: String,
    pub required: bool,
    pub outcome: ConstraintOutcome,
    pub constraint_profile_ref: ArtifactRef,
    pub result_artifact_ref: Option<ArtifactRef>,
    pub quantity_semantics_refs: Vec<ArtifactRef>,
    pub reason_code: Option<String>,
}

impl ConstraintResult {
    fn validate(&self) -> Result<(), ValidationError> {
        if !valid_identifier(&self.constraint_id) {
            return Err(ValidationError::new(
                "constraints.constraint_id",
                "must be a normalized identifier",
            ));
        }
        self.constraint_profile_ref.validate()?;
        validate_sorted_unique_refs(
            &self.quantity_semantics_refs,
            "constraints.quantity_semantics_refs",
            true,
            128,
        )?;
        if let Some(reference) = &self.result_artifact_ref {
            reference.validate()?;
        }
        match self.outcome {
            ConstraintOutcome::SatisfiedWithinModel | ConstraintOutcome::ViolatedWithinModel => {
                if self.result_artifact_ref.is_none() {
                    return Err(ValidationError::new(
                        "constraints.result_artifact_ref",
                        "a definitive model disposition requires a result artifact",
                    ));
                }
            }
            ConstraintOutcome::Unknown
            | ConstraintOutcome::Unsupported
            | ConstraintOutcome::NotEvaluated => {
                let reason = self.reason_code.as_deref().unwrap_or_default();
                if !valid_identifier(reason) {
                    return Err(ValidationError::new(
                        "constraints.reason_code",
                        "unknown, unsupported, and unassessed results require a reason code",
                    ));
                }
            }
        }
        if let Some(reason) = &self.reason_code {
            if !valid_identifier(reason) {
                return Err(ValidationError::new(
                    "constraints.reason_code",
                    "must be a normalized identifier",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnsupportedPhysics {
    pub phenomenon_id: String,
    pub reason_code: String,
    pub affected_constraints: Vec<String>,
}

impl UnsupportedPhysics {
    fn validate(&self) -> Result<(), ValidationError> {
        if !valid_identifier(&self.phenomenon_id) || !valid_identifier(&self.reason_code) {
            return Err(ValidationError::new(
                "unsupported_physics",
                "phenomenon and reason must be normalized identifiers",
            ));
        }
        validate_sorted_unique_identifiers(
            &self.affected_constraints,
            "unsupported_physics.affected_constraints",
            false,
            1024,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunEvidenceV1 {
    pub schema_id: String,
    pub schema_version: u16,
    pub canonicalization_profile: String,
    pub run_id: String,
    pub run_class: RunClass,
    pub scenario_ref: ArtifactRef,
    pub configuration_ref: ArtifactRef,
    pub execution_window_ref: ArtifactRef,
    pub parameters: RunParameters,
    pub engine: EngineIdentity,
    pub adapter_source_ref: ArtifactRef,
    pub source_artifacts: Vec<ArtifactRef>,
    pub constraints: Vec<ConstraintResult>,
    pub applicability: ModelApplicability,
    pub unsupported_physics: Vec<UnsupportedPhysics>,
    pub claim_ceiling: String,
}

fn append_jcs_value(
    value: &serde_json::Value,
    output: &mut Vec<u8>,
) -> Result<(), ValidationError> {
    match value {
        serde_json::Value::Null => output.extend_from_slice(b"null"),
        serde_json::Value::Bool(value) => {
            output.extend_from_slice(if *value { &b"true"[..] } else { &b"false"[..] });
        }
        serde_json::Value::Number(number) => {
            const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
            let integer = number.as_u64().ok_or(ValidationError::new(
                "serialization.number",
                "only non-negative integer values are permitted",
            ))?;
            if integer > MAX_SAFE_INTEGER {
                return Err(ValidationError::new(
                    "serialization.number",
                    "integer exceeds the RFC 8785 safe-integer range",
                ));
            }
            output.extend_from_slice(integer.to_string().as_bytes());
        }
        serde_json::Value::String(value) => {
            let encoded = serde_json::to_vec(value)
                .map_err(|_| ValidationError::new("serialization.string", "JSON encoding failed"))?;
            output.extend_from_slice(&encoded);
        }
        serde_json::Value::Array(values) => {
            output.push(b'[');
            for (index, item) in values.iter().enumerate() {
                if index > 0 {
                    output.push(b',');
                }
                append_jcs_value(item, output)?;
            }
            output.push(b']');
        }
        serde_json::Value::Object(values) => {
            let mut keys: Vec<&String> = values.keys().collect();
            keys.sort_unstable_by(|left, right| {
                left.encode_utf16().cmp(right.encode_utf16())
            });
            output.push(b'{');
            for (index, key) in keys.iter().enumerate() {
                if index > 0 {
                    output.push(b',');
                }
                let encoded_key = serde_json::to_vec(key.as_str()).map_err(|_| {
                    ValidationError::new("serialization.key", "JSON encoding failed")
                })?;
                output.extend_from_slice(&encoded_key);
                output.push(b':');
                let child = values.get(*key).ok_or(ValidationError::new(
                    "serialization.object",
                    "object key lookup failed",
                ))?;
                append_jcs_value(child, output)?;
            }
            output.push(b'}');
        }
    }
    Ok(())
}

impl RunEvidenceV1 {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.schema_id != SCHEMA_ID || self.schema_version != SCHEMA_VERSION {
            return Err(ValidationError::new(
                "schema",
                "unsupported schema ID or version",
            ));
        }
        if self.canonicalization_profile != CANONICALIZATION_PROFILE {
            return Err(ValidationError::new(
                "canonicalization_profile",
                "unsupported canonicalization profile",
            ));
        }
        if !valid_identifier(&self.run_id) {
            return Err(ValidationError::new(
                "run_id",
                "must be a normalized identifier",
            ));
        }
        if self.claim_ceiling != CLAIM_CEILING {
            return Err(ValidationError::new(
                "claim_ceiling",
                "run evidence cannot grant action, reservation, or physical-truth authority",
            ));
        }
        self.scenario_ref.validate()?;
        self.configuration_ref.validate()?;
        self.execution_window_ref.validate()?;
        self.parameters.validate()?;
        self.engine.validate()?;
        self.adapter_source_ref.validate()?;
        validate_sorted_unique_refs(&self.source_artifacts, "source_artifacts", false, 4096)?;

        if self.constraints.len() > 1024 {
            return Err(ValidationError::new(
                "constraints",
                "constraint count exceeds the configured limit",
            ));
        }
        if self.unsupported_physics.len() > 1024 {
            return Err(ValidationError::new(
                "unsupported_physics",
                "unsupported-physics count exceeds the configured limit",
            ));
        }
        if self.constraints.is_empty() {
            return Err(ValidationError::new(
                "constraints",
                "at least one constraint result is required",
            ));
        }
        if self
            .constraints
            .windows(2)
            .any(|pair| pair[0].constraint_id >= pair[1].constraint_id)
        {
            return Err(ValidationError::new(
                "constraints",
                "constraint results must be strictly sorted and unique by constraint ID",
            ));
        }
        if !self
            .constraints
            .iter()
            .any(|constraint| constraint.required)
        {
            return Err(ValidationError::new(
                "constraints",
                "at least one constraint must be required",
            ));
        }
        for constraint in &self.constraints {
            constraint.validate()?;
        }

        if self
            .unsupported_physics
            .windows(2)
            .any(|pair| pair[0].phenomenon_id >= pair[1].phenomenon_id)
        {
            return Err(ValidationError::new(
                "unsupported_physics",
                "phenomena must be strictly sorted and unique",
            ));
        }

        let known_constraints: BTreeSet<&str> = self
            .constraints
            .iter()
            .map(|constraint| constraint.constraint_id.as_str())
            .collect();

        for unsupported in &self.unsupported_physics {
            unsupported.validate()?;
            for affected in &unsupported.affected_constraints {
                if !known_constraints.contains(affected.as_str()) {
                    return Err(ValidationError::new(
                        "unsupported_physics.affected_constraints",
                        "references an unknown constraint ID",
                    ));
                }
                let constraint = self
                    .constraints
                    .iter()
                    .find(|constraint| constraint.constraint_id == *affected)
                    .ok_or(ValidationError::new(
                        "unsupported_physics.affected_constraints",
                        "constraint lookup failed",
                    ))?;
                if matches!(
                    constraint.outcome,
                    ConstraintOutcome::SatisfiedWithinModel
                        | ConstraintOutcome::ViolatedWithinModel
                ) {
                    return Err(ValidationError::new(
                        "unsupported_physics",
                        "an affected constraint cannot have a definitive result",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Derived model disposition, never an execution or physical-truth claim.
    pub fn disposition(&self) -> RunDisposition {
        if self.validate().is_err() {
            return RunDisposition::InvalidInput;
        }
        match self.applicability {
            ModelApplicability::OutsideDeclaredEnvelope => RunDisposition::OutsideDeclaredEnvelope,
            ModelApplicability::Unknown | ModelApplicability::Unsupported => {
                RunDisposition::Incomplete
            }
            ModelApplicability::WithinDeclaredEnvelope => {
                if self.constraints.iter().any(|constraint| {
                    constraint.required
                        && constraint.outcome == ConstraintOutcome::ViolatedWithinModel
                }) {
                    RunDisposition::ModelInfeasibleWithinDeclaredEnvelope
                } else if self.constraints.iter().any(|constraint| {
                    constraint.required
                        && constraint.outcome != ConstraintOutcome::SatisfiedWithinModel
                }) {
                    RunDisposition::Incomplete
                } else {
                    RunDisposition::ModelFeasibleWithinDeclaredEnvelope
                }
            }
        }
    }

    /// RFC 8785 JSON Canonicalization Scheme over this schema's safe subset:
    /// no floating-point fields, exact safe integers, fixed schema properties,
    /// and array order preserved after semantic sorting validation.
    pub fn canonical_json(&self) -> Result<Vec<u8>, ValidationError> {
        self.validate()?;
        let value = serde_json::to_value(self)
            .map_err(|_| ValidationError::new("serialization", "JSON value conversion failed"))?;
        let mut output = Vec::new();
        append_jcs_value(&value, &mut output)?;
        Ok(output)
    }

    pub fn digest_sha256(&self) -> Result<String, ValidationError> {
        let bytes = self.canonical_json()?;
        let digest = Sha256::digest(bytes);
        const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut encoded = String::with_capacity(64);
        for byte in digest.iter().copied() {
            encoded.push(HEX_DIGITS[(byte >> 4) as usize] as char);
            encoded.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
        }
        Ok(encoded)
    }

    pub fn validation_receipt(&self) -> Result<ValidationReceiptV1, ValidationError> {
        self.validate()?;
        let receipt = ValidationReceiptV1 {
            receipt_schema_id: RECEIPT_SCHEMA_ID.to_string(),
            receipt_schema_version: RECEIPT_SCHEMA_VERSION,
            run_evidence_schema_id: SCHEMA_ID.to_string(),
            run_evidence_schema_version: SCHEMA_VERSION,
            canonicalization_profile: CANONICALIZATION_PROFILE.to_string(),
            run_id: self.run_id.clone(),
            disposition: self.disposition(),
            run_evidence_sha256: self.digest_sha256()?,
            claim_ceiling: CLAIM_CEILING.to_string(),
        };
        receipt.validate()?;
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artifact(repository: &str, path: &str, fill: char, schema_id: &str) -> ArtifactRef {
        ArtifactRef {
            owner: "Luminous-Dynamics".to_string(),
            repository: repository.to_string(),
            commit: "a".repeat(40),
            path: path.to_string(),
            sha256: fill.to_string().repeat(64),
            schema_id: schema_id.to_string(),
            schema_version: "1".to_string(),
        }
    }

    fn sample() -> RunEvidenceV1 {
        let sym = |path: &str, fill: char, schema: &str| artifact("symtropy", path, fill, schema);
        let quantity_energy = artifact(
            "symthaea",
            "contracts/se-sem/energy-quantity.json",
            'd',
            "urn:symthaea:se-sem:quantity:v1",
        );
        let quantity_length = artifact(
            "symthaea",
            "contracts/se-sem/length-quantity.json",
            'c',
            "urn:symthaea:se-sem:quantity:v1",
        );
        let quantity_power = artifact(
            "symthaea",
            "contracts/se-sem/power-quantity.json",
            'e',
            "urn:symthaea:se-sem:quantity:v1",
        );

        RunEvidenceV1 {
            schema_id: SCHEMA_ID.to_string(),
            schema_version: SCHEMA_VERSION,
            canonicalization_profile: CANONICALIZATION_PROFILE.to_string(),
            run_id: "synthetic-port-call-001".to_string(),
            run_class: RunClass::SyntheticFixture,
            scenario_ref: sym(
                "fixtures/run-001/scenario.json",
                '4',
                "urn:symtropy:scenario:v1",
            ),
            configuration_ref: sym(
                "fixtures/run-001/configuration.json",
                '5',
                "urn:symtropy:configuration:v1",
            ),
            execution_window_ref: sym(
                "fixtures/run-001/execution-window.json",
                '6',
                "urn:symtropy:execution-window:v1",
            ),
            parameters: RunParameters {
                seed: 42,
                step_count: 120,
                time_step_quantity_ref: artifact(
                    "symthaea",
                    "contracts/se-sem/time-step-quantity.json",
                    '7',
                    "urn:symthaea:se-sem:quantity:v1",
                ),
                parameter_profile_ref: sym(
                    "fixtures/run-001/parameters.json",
                    '8',
                    "urn:symtropy:parameter-profile:v1",
                ),
            },
            engine: EngineIdentity {
                engine_id: "maritime-feasibility-oracle".to_string(),
                engine_version: "0.1.0".to_string(),
                build_artifact_ref: sym(
                    "fixtures/run-001/engine-build.json",
                    '9',
                    "urn:symtropy:engine-build:v1",
                ),
                capability_profile_ref: sym(
                    "fixtures/run-001/capability-profile.json",
                    'a',
                    "urn:symtropy:capability-profile:v1",
                ),
            },
            adapter_source_ref: sym(
                "crates/tools/maritime-run-evidence/src/lib.rs",
                'b',
                "urn:git:source-file:v1",
            ),
            source_artifacts: vec![
                artifact(
                    "mycelix",
                    "fixtures/provider-offer.json",
                    '2',
                    "urn:mycelix:resource-offer:0.1",
                ),
                artifact(
                    "sol-atlas-leptos",
                    "fixtures/maritime-context.json",
                    '3',
                    "urn:sol-atlas:maritime-context:0.1",
                ),
            ],
            constraints: vec![
                ConstraintResult {
                    constraint_id: "berth-clearance".to_string(),
                    required: true,
                    outcome: ConstraintOutcome::SatisfiedWithinModel,
                    constraint_profile_ref: sym(
                        "fixtures/run-001/constraints/berth-clearance.json",
                        'c',
                        "urn:symtropy:constraint-profile:v1",
                    ),
                    result_artifact_ref: Some(sym(
                        "fixtures/run-001/results/berth-clearance.json",
                        'f',
                        "urn:symtropy:constraint-result:v1",
                    )),
                    quantity_semantics_refs: vec![quantity_length],
                    reason_code: None,
                },
                ConstraintResult {
                    constraint_id: "shore-power-energy".to_string(),
                    required: true,
                    outcome: ConstraintOutcome::SatisfiedWithinModel,
                    constraint_profile_ref: sym(
                        "fixtures/run-001/constraints/shore-power-energy.json",
                        'd',
                        "urn:symtropy:constraint-profile:v1",
                    ),
                    result_artifact_ref: Some(sym(
                        "fixtures/run-001/results/shore-power-energy.json",
                        '1',
                        "urn:symtropy:constraint-result:v1",
                    )),
                    quantity_semantics_refs: vec![quantity_energy, quantity_power],
                    reason_code: None,
                },
            ],
            applicability: ModelApplicability::WithinDeclaredEnvelope,
            unsupported_physics: Vec::new(),
            claim_ceiling: CLAIM_CEILING.to_string(),
        }
    }

    #[test]
    fn positive_fixture_parses_and_validates() {
        let parsed: RunEvidenceV1 = serde_json::from_str(include_str!("../fixtures/positive.json"))
            .expect("fixture JSON must deserialize");
        assert!(parsed.validate().is_ok());
        assert_eq!(
            parsed.disposition(),
            RunDisposition::ModelFeasibleWithinDeclaredEnvelope
        );
    }

    #[test]
    fn complete_required_constraints_are_model_feasible_only() {
        assert_eq!(
            sample().disposition(),
            RunDisposition::ModelFeasibleWithinDeclaredEnvelope
        );
    }

    #[test]
    fn invalid_input_cannot_receive_a_positive_disposition() {
        let mut result = sample();
        result.claim_ceiling = "PHYSICALLY_SAFE_AND_AUTHORIZED".to_string();
        assert_eq!(result.disposition(), RunDisposition::InvalidInput);
    }

    #[test]
    fn one_required_violation_makes_model_infeasible() {
        let mut result = sample();
        result.constraints[1].outcome = ConstraintOutcome::ViolatedWithinModel;
        assert_eq!(
            result.disposition(),
            RunDisposition::ModelInfeasibleWithinDeclaredEnvelope
        );
    }

    #[test]
    fn required_unknown_stays_incomplete() {
        let mut result = sample();
        result.constraints[1].outcome = ConstraintOutcome::Unknown;
        result.constraints[1].reason_code = Some("missing-energy-evidence".to_string());
        assert_eq!(result.disposition(), RunDisposition::Incomplete);
    }

    #[test]
    fn outside_envelope_never_promotes_to_feasible() {
        let mut result = sample();
        result.applicability = ModelApplicability::OutsideDeclaredEnvelope;
        assert_eq!(
            result.disposition(),
            RunDisposition::OutsideDeclaredEnvelope
        );
    }

    #[test]
    fn unknown_applicability_never_promotes_to_feasible() {
        let mut result = sample();
        result.applicability = ModelApplicability::Unknown;
        assert_eq!(result.disposition(), RunDisposition::Incomplete);
    }

    #[test]
    fn unsupported_applicability_never_promotes_to_feasible() {
        let mut result = sample();
        result.applicability = ModelApplicability::Unsupported;
        assert_eq!(result.disposition(), RunDisposition::Incomplete);
    }

    #[test]
    fn unsupported_physics_cannot_be_reported_as_satisfied() {
        let mut result = sample();
        result.unsupported_physics.push(UnsupportedPhysics {
            phenomenon_id: "unmodelled-current-shear".to_string(),
            reason_code: "solver-envelope-excludes-effect".to_string(),
            affected_constraints: vec!["shore-power-energy".to_string()],
        });
        assert!(result.validate().is_err());
    }

    #[test]
    fn unsupported_physics_with_unknown_constraint_is_preserved() {
        let mut result = sample();
        result.constraints[1].outcome = ConstraintOutcome::Unsupported;
        result.constraints[1].reason_code = Some("solver-envelope-excludes-effect".to_string());
        result.unsupported_physics.push(UnsupportedPhysics {
            phenomenon_id: "unmodelled-current-shear".to_string(),
            reason_code: "solver-envelope-excludes-effect".to_string(),
            affected_constraints: vec!["shore-power-energy".to_string()],
        });
        assert!(result.validate().is_ok());
        assert_eq!(result.disposition(), RunDisposition::Incomplete);
    }

    #[test]
    fn definitive_constraint_requires_result_artifact() {
        let mut result = sample();
        result.constraints[0].result_artifact_ref = None;
        assert!(result.validate().is_err());
    }

    #[test]
    fn unknown_constraint_requires_reason_code() {
        let mut result = sample();
        result.constraints[0].outcome = ConstraintOutcome::Unknown;
        result.constraints[0].reason_code = None;
        assert!(result.validate().is_err());
    }

    #[test]
    fn claim_ceiling_cannot_be_strengthened() {
        let mut result = sample();
        result.claim_ceiling = "PHYSICALLY_SAFE_AND_AUTHORIZED".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn malformed_git_commit_is_rejected() {
        let mut result = sample();
        result.scenario_ref.commit = "not-a-commit".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn malformed_source_digest_is_rejected() {
        let mut result = sample();
        result.source_artifacts[0].sha256 = "abc".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn path_traversal_is_rejected() {
        let mut result = sample();
        result.source_artifacts[0].path = "fixtures/../private.json".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn source_artifacts_must_be_sorted() {
        let mut result = sample();
        result.source_artifacts.reverse();
        assert!(result.validate().is_err());
    }

    #[test]
    fn duplicate_constraint_ids_are_rejected() {
        let mut result = sample();
        result.constraints[1].constraint_id = result.constraints[0].constraint_id.clone();
        assert!(result.validate().is_err());
    }

    #[test]
    fn a_required_constraint_must_exist() {
        let mut result = sample();
        for constraint in &mut result.constraints {
            constraint.required = false;
        }
        assert!(result.validate().is_err());
    }

    #[test]
    fn quantity_semantics_references_must_be_sorted() {
        let mut result = sample();
        result.constraints[1].quantity_semantics_refs.reverse();
        assert!(result.validate().is_err());
    }

    #[test]
    fn unknown_json_fields_are_rejected() {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../fixtures/positive.json"))
                .expect("fixture must be valid JSON");
        value["physical_truth"] = serde_json::Value::Bool(true);
        let encoded = serde_json::to_string(&value).expect("value must serialize");
        assert!(serde_json::from_str::<RunEvidenceV1>(&encoded).is_err());
    }

    #[test]
    fn validation_receipt_is_separately_versioned_and_bound() {
        let receipt = sample()
            .validation_receipt()
            .expect("valid run creates validation receipt");
        assert_eq!(receipt.receipt_schema_id, RECEIPT_SCHEMA_ID);
        assert_eq!(receipt.receipt_schema_version, RECEIPT_SCHEMA_VERSION);
        assert_eq!(receipt.run_evidence_schema_id, SCHEMA_ID);
        assert_eq!(receipt.run_evidence_schema_version, SCHEMA_VERSION);
        assert_eq!(receipt.canonicalization_profile, CANONICALIZATION_PROFILE);
        assert_eq!(receipt.disposition, RunDisposition::ModelFeasibleWithinDeclaredEnvelope);
        assert_eq!(receipt.claim_ceiling, CLAIM_CEILING);
        assert!(receipt.validate().is_ok());
    }

    #[test]
    fn validation_receipt_rejects_strengthened_claims_and_bad_digests() {
        let mut receipt = sample().validation_receipt().expect("valid receipt");
        receipt.claim_ceiling = "PHYSICALLY_SAFE".to_string();
        assert!(receipt.validate().is_err());

        let mut receipt = sample().validation_receipt().expect("valid receipt");
        receipt.run_evidence_sha256 = "not-a-digest".to_string();
        assert!(receipt.validate().is_err());
    }

    #[test]
    fn validation_receipt_rejects_unknown_json_fields() {
        let receipt = sample().validation_receipt().expect("valid receipt");
        let mut value = serde_json::to_value(receipt).expect("receipt serializes");
        value["issuer_authenticated"] = serde_json::Value::Bool(true);
        let encoded = serde_json::to_string(&value).expect("receipt encodes");
        assert!(serde_json::from_str::<ValidationReceiptV1>(&encoded).is_err());
    }

    #[test]
    fn canonical_digest_is_deterministic() {
        let result = sample();
        let first = result.digest_sha256().expect("valid result hashes");
        let second = result.digest_sha256().expect("valid result hashes");
        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
    }

    #[test]
    fn synthetic_fixture_class_is_not_a_physical_claim() {
        let result = sample();
        assert_eq!(result.run_class, RunClass::SyntheticFixture);
        assert_eq!(result.claim_ceiling, CLAIM_CEILING);
    }

    #[test]
    fn jcs_output_sorts_object_properties() {
        let result = sample();
        let canonical = result.canonical_json().expect("valid result canonicalizes");
        assert!(canonical.starts_with(b"{\"adapter_source_ref\":"));
        assert!(canonical.windows(2).any(|window| window == b"\","));
    }

    #[test]
    fn jcs_recursively_sorts_objects_and_preserves_array_order() {
        let value: serde_json::Value = serde_json::from_str(
            r#"{"z":{"y":2,"a":1},"items":[{"b":2,"a":1},false],"a":true}"#,
        )
        .expect("valid JSON");
        let mut output = Vec::new();
        append_jcs_value(&value, &mut output).expect("canonicalization succeeds");
        assert_eq!(
            output,
            br#"{"a":true,"items":[{"a":1,"b":2},false],"z":{"a":1,"y":2}}"#
        );
    }

    #[test]
    fn integers_above_jcs_safe_range_are_rejected() {
        let mut result = sample();
        result.parameters.seed = 9_007_199_254_740_992;
        assert!(result.validate().is_err());

        let mut result = sample();
        result.parameters.step_count = 9_007_199_254_740_992;
        assert!(result.validate().is_err());
    }

    #[test]
    fn jcs_property_order_uses_utf16_code_units() {
        // U+1F600 sorts before U+E000 in UTF-16 because its high surrogate
        // (D83D) is less than E000, despite having a greater Unicode scalar.
        let value: serde_json::Value =
            serde_json::from_str(r#"{ "\uE000": 1, "\uD83D\uDE00": 2 }"#)
                .expect("valid Unicode JSON");
        let mut output = Vec::new();
        append_jcs_value(&value, &mut output).expect("canonicalization succeeds");
        assert_eq!(output, "{\"😀\":2,\"\":1}".as_bytes());
    }

    #[test]
    fn jcs_subset_rejects_negative_fractional_and_unsafe_numbers() {
        for source in ["-1", "1.5", "9007199254740992"] {
            let value: serde_json::Value =
                serde_json::from_str(source).expect("valid JSON number");
            let mut output = Vec::new();
            assert!(append_jcs_value(&value, &mut output).is_err(), "{source}");
        }
    }

    #[test]
    fn artifact_owner_path_components_reject_slashes_and_whitespace() {
        let mut result = sample();
        result.scenario_ref.owner = "Luminous/Dynamics".to_string();
        assert!(result.validate().is_err());

        let mut result = sample();
        result.scenario_ref.repository = "sym tropy".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn artifact_owner_path_components_reject_dot_segments() {
        let mut result = sample();
        result.scenario_ref.owner = "..".to_string();
        assert!(result.validate().is_err());

        let mut result = sample();
        result.scenario_ref.repository = ".".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn artifact_path_rejects_whitespace_and_non_ascii() {
        let mut result = sample();
        result.scenario_ref.path = "fixtures/run 001/scenario.json".to_string();
        assert!(result.validate().is_err());

        let mut result = sample();
        result.scenario_ref.path = "fixtures/run-001/scénario.json".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn oversized_artifact_paths_are_rejected() {
        let mut result = sample();
        result.scenario_ref.path = format!("{}.json", "a".repeat(1024));
        assert!(result.validate().is_err());
    }

    #[test]
    fn oversized_source_reference_arrays_are_rejected() {
        let mut result = sample();
        let reference = artifact(
            "mycelix",
            "fixtures/provider-offer.json",
            '2',
            "urn:mycelix:resource-offer:0.1",
        );
        result.source_artifacts = vec![reference; 4097];
        assert!(result.validate().is_err());
    }

    #[test]
    fn oversized_constraint_arrays_are_rejected() {
        let mut result = sample();
        result.constraints = vec![result.constraints[0].clone(); 1025];
        assert!(result.validate().is_err());
    }

    #[test]
    fn identifiers_must_begin_with_an_ascii_letter_or_digit() {
        let mut result = sample();
        result.run_id = "-synthetic-port-call-001".to_string();
        assert!(result.validate().is_err());
    }

    #[test]
    fn optional_constraint_violation_does_not_override_required_results() {
        let mut result = sample();
        result.constraints[1].required = false;
        result.constraints[1].outcome = ConstraintOutcome::ViolatedWithinModel;
        assert_eq!(
            result.disposition(),
            RunDisposition::ModelFeasibleWithinDeclaredEnvelope
        );
    }

    #[test]
    fn unsupported_physics_cannot_reference_unknown_constraints() {
        let mut result = sample();
        result.unsupported_physics.push(UnsupportedPhysics {
            phenomenon_id: "unmodelled-current-shear".to_string(),
            reason_code: "solver-envelope-excludes-effect".to_string(),
            affected_constraints: vec!["unknown-constraint".to_string()],
        });
        assert!(result.validate().is_err());
    }

    #[test]
    fn trailing_json_value_is_rejected() {
        let input = format!("{} {}", include_str!("../fixtures/positive.json"), "{}");
        assert!(serde_json::from_str::<RunEvidenceV1>(&input).is_err());
    }

    #[test]
    fn unknown_nested_json_fields_are_rejected() {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../fixtures/positive.json"))
                .expect("fixture must be valid JSON");
        value["scenario_ref"]["is_verified"] = serde_json::Value::Bool(true);
        let encoded = serde_json::to_string(&value).expect("value must serialize");
        assert!(serde_json::from_str::<RunEvidenceV1>(&encoded).is_err());
    }
}
