// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Bounded consistency checking for declared transformation-run manifests.
//!
//! This module verifies content commitments and reciprocal row-level lineage
//! within supplied manifests. It does not authenticate the producer, prove
//! source-cut completeness, validate business semantics, or authorize work.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "AeroTransformationClosureV0_1";
const CANON: &str = "rust-serde-json-struct-order-v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionStatus {
    Succeeded,
    Failed,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Disposition {
    ClosedForDeclaredRunManifests,
    Incomplete,
    Unverified,
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum InputDisposition {
    Consumed { output_refs: Vec<String> },
    Excluded { policy_rule_ref: String, reason_code: String },
    Superseded { survivor_input_ref: String, policy_rule_ref: String },
    OutOfScope { boundary_ref: String },
    Unknown { reason_code: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputRecord {
    pub input_ref: String,
    pub record_sha256: String,
    pub disposition: InputDisposition,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputRecord {
    pub output_ref: String,
    pub record_sha256: String,
    pub operation_ref: String,
    pub input_refs: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransformationRun {
    pub run_id: String,
    pub transform_id: String,
    pub owner_namespace: String,
    pub source_system_ref: String,
    pub transform_artifact_sha256: String,
    pub build_provenance_sha256: String,
    pub transform_contract_sha256: String,
    pub configuration_sha256: String,
    pub input_cut_sha256: String,
    pub output_partition_ref: String,
    pub empty_input_permitted_by_contract: bool,
    pub empty_output_permitted_by_contract: bool,
    pub runtime_ref: String,
    pub execution_identity_ref: String,
    pub access_policy_ref: String,
    pub invocation_sha256: String,
    pub execution_status: ExecutionStatus,
    pub started_at_unix_ms: u64,
    pub completed_at_unix_ms: u64,
    pub receiver_first_seen_at_unix_ms: u64,
    pub as_known_at_unix_ms: u64,
    pub input_manifest_sha256: String,
    pub output_manifest_sha256: String,
    pub receipt_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct InputManifestBody<'a> {
    pub schema: &'static str,
    pub canonicalization_profile: &'static str,
    pub run_id: &'a str,
    pub input_cut_sha256: &'a str,
    pub inputs: Vec<&'a InputRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OutputManifestBody<'a> {
    pub schema: &'static str,
    pub canonicalization_profile: &'static str,
    pub run_id: &'a str,
    pub output_partition_ref: &'a str,
    pub outputs: Vec<&'a OutputRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RunReceiptBody<'a> {
    pub schema: &'static str,
    pub canonicalization_profile: &'static str,
    pub run_id: &'a str,
    pub transform_id: &'a str,
    pub owner_namespace: &'a str,
    pub source_system_ref: &'a str,
    pub transform_artifact_sha256: &'a str,
    pub build_provenance_sha256: &'a str,
    pub transform_contract_sha256: &'a str,
    pub configuration_sha256: &'a str,
    pub input_cut_sha256: &'a str,
    pub output_partition_ref: &'a str,
    pub empty_input_permitted_by_contract: bool,
    pub empty_output_permitted_by_contract: bool,
    pub runtime_ref: &'a str,
    pub execution_identity_ref: &'a str,
    pub access_policy_ref: &'a str,
    pub invocation_sha256: &'a str,
    pub execution_status: ExecutionStatus,
    pub started_at_unix_ms: u64,
    pub completed_at_unix_ms: u64,
    pub receiver_first_seen_at_unix_ms: u64,
    pub as_known_at_unix_ms: u64,
    pub input_manifest_sha256: &'a str,
    pub output_manifest_sha256: &'a str,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub schema: String,
    pub run: TransformationRun,
    pub inputs: Vec<InputRecord>,
    pub outputs: Vec<OutputRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub disposition: Disposition,
    pub run_id: String,
    pub input_count: u64,
    pub output_count: u64,
    pub consumed_input_count: u64,
    pub excluded_input_count: u64,
    pub superseded_input_count: u64,
    pub out_of_scope_input_count: u64,
    pub unknown_input_count: u64,
    pub input_manifest_sha256: String,
    pub output_manifest_sha256: String,
    pub global_input_universe_proven: bool,
    pub transform_semantics_verified: bool,
    pub producer_authenticated: bool,
    pub authority_verified: bool,
    pub physical_truth_established: bool,
    pub physical_work_authorized: bool,
    pub reason_codes: Vec<String>,
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hash<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|bytes| sha256(&bytes))
        .map_err(|_| "AERO_TRANSFORMATION_SERIALIZATION_FAILED".into())
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn valid_id(value: &str) -> bool {
    !value.trim().is_empty()
        && value == value.trim()
        && value.bytes().all(|byte| byte.is_ascii_graphic())
}

pub fn input_manifest_sha256(input: &Input) -> Result<String, String> {
    let mut rows: Vec<&InputRecord> = input.inputs.iter().collect();
    rows.sort_by(|left, right| left.input_ref.cmp(&right.input_ref));
    hash(&InputManifestBody {
        schema: "AeroTransformationInputManifestV0_1",
        canonicalization_profile: CANON,
        run_id: &input.run.run_id,
        input_cut_sha256: &input.run.input_cut_sha256,
        inputs: rows,
    })
}

pub fn output_manifest_sha256(input: &Input) -> Result<String, String> {
    let mut rows: Vec<&OutputRecord> = input.outputs.iter().collect();
    rows.sort_by(|left, right| left.output_ref.cmp(&right.output_ref));
    hash(&OutputManifestBody {
        schema: "AeroTransformationOutputManifestV0_1",
        canonicalization_profile: CANON,
        run_id: &input.run.run_id,
        output_partition_ref: &input.run.output_partition_ref,
        outputs: rows,
    })
}

pub fn run_receipt_sha256(run: &TransformationRun) -> Result<String, String> {
    hash(&RunReceiptBody {
        schema: "AeroTransformationRunReceiptV0_1",
        canonicalization_profile: CANON,
        run_id: &run.run_id,
        transform_id: &run.transform_id,
        owner_namespace: &run.owner_namespace,
        source_system_ref: &run.source_system_ref,
        transform_artifact_sha256: &run.transform_artifact_sha256,
        build_provenance_sha256: &run.build_provenance_sha256,
        transform_contract_sha256: &run.transform_contract_sha256,
        configuration_sha256: &run.configuration_sha256,
        input_cut_sha256: &run.input_cut_sha256,
        output_partition_ref: &run.output_partition_ref,
        empty_input_permitted_by_contract: run.empty_input_permitted_by_contract,
        empty_output_permitted_by_contract: run.empty_output_permitted_by_contract,
        runtime_ref: &run.runtime_ref,
        execution_identity_ref: &run.execution_identity_ref,
        access_policy_ref: &run.access_policy_ref,
        invocation_sha256: &run.invocation_sha256,
        execution_status: run.execution_status,
        started_at_unix_ms: run.started_at_unix_ms,
        completed_at_unix_ms: run.completed_at_unix_ms,
        receiver_first_seen_at_unix_ms: run.receiver_first_seen_at_unix_ms,
        as_known_at_unix_ms: run.as_known_at_unix_ms,
        input_manifest_sha256: &run.input_manifest_sha256,
        output_manifest_sha256: &run.output_manifest_sha256,
    })
}

fn push(reasons: &mut BTreeSet<String>, reason: &str) {
    reasons.insert(reason.to_owned());
}

pub fn evaluate(input: &Input) -> Assessment {
    let run = &input.run;
    let mut rejected = false;
    let mut unverified = false;
    let mut incomplete = false;
    let mut reasons = BTreeSet::new();

    let mut report = Assessment {
        disposition: Disposition::Incomplete,
        run_id: run.run_id.clone(),
        input_count: input.inputs.len() as u64,
        output_count: input.outputs.len() as u64,
        consumed_input_count: 0,
        excluded_input_count: 0,
        superseded_input_count: 0,
        out_of_scope_input_count: 0,
        unknown_input_count: 0,
        input_manifest_sha256: String::new(),
        output_manifest_sha256: String::new(),
        global_input_universe_proven: false,
        transform_semantics_verified: false,
        producer_authenticated: false,
        authority_verified: false,
        physical_truth_established: false,
        physical_work_authorized: false,
        reason_codes: Vec::new(),
    };

    if input.schema != SCHEMA {
        rejected = true;
        push(&mut reasons, "SCHEMA_MISMATCH");
    }

    for id in [
        &run.run_id,
        &run.transform_id,
        &run.owner_namespace,
        &run.source_system_ref,
        &run.output_partition_ref,
        &run.runtime_ref,
        &run.execution_identity_ref,
        &run.access_policy_ref,
    ] {
        if !valid_id(id) {
            rejected = true;
            push(&mut reasons, "INVALID_RUN_IDENTIFIER");
        }
    }

    for digest in [
        &run.transform_artifact_sha256,
        &run.build_provenance_sha256,
        &run.transform_contract_sha256,
        &run.configuration_sha256,
        &run.input_cut_sha256,
        &run.invocation_sha256,
        &run.input_manifest_sha256,
        &run.output_manifest_sha256,
        &run.receipt_sha256,
    ] {
        if !is_sha256(digest) {
            rejected = true;
            push(&mut reasons, "INVALID_RUN_DIGEST");
        }
    }

    if input.inputs.is_empty() && !run.empty_input_permitted_by_contract {
        incomplete = true;
        push(&mut reasons, "EMPTY_INPUT_MANIFEST_NOT_PERMITTED");
    }
    if input.outputs.is_empty() && !run.empty_output_permitted_by_contract {
        incomplete = true;
        push(&mut reasons, "EMPTY_OUTPUT_MANIFEST_NOT_PERMITTED");
    }

    if run.started_at_unix_ms > run.completed_at_unix_ms {
        rejected = true;
        push(&mut reasons, "EXECUTION_TIME_ORDER_INVALID");
    }
    if run.receiver_first_seen_at_unix_ms < run.completed_at_unix_ms {
        rejected = true;
        push(&mut reasons, "RECEIPT_FIRST_SEEN_PRECEDES_COMPLETION");
    }
    if run.receiver_first_seen_at_unix_ms > run.as_known_at_unix_ms
        || run.completed_at_unix_ms > run.as_known_at_unix_ms
    {
        unverified = true;
        push(&mut reasons, "RUN_NOT_KNOWN_AT_CUTOFF");
    }
    match run.execution_status {
        ExecutionStatus::Succeeded => {}
        ExecutionStatus::Failed => {
            rejected = true;
            push(&mut reasons, "TRANSFORMATION_EXECUTION_FAILED");
        }
        ExecutionStatus::Unknown => {
            unverified = true;
            push(&mut reasons, "TRANSFORMATION_EXECUTION_UNKNOWN");
        }
    }

    let input_digest = input_manifest_sha256(input);
    let output_digest = output_manifest_sha256(input);
    match input_digest {
        Ok(expected) => {
            report.input_manifest_sha256 = expected.clone();
            if expected != run.input_manifest_sha256 {
                rejected = true;
                push(&mut reasons, "INPUT_MANIFEST_COMMITMENT_MISMATCH");
            }
        }
        Err(_) => {
            rejected = true;
            push(&mut reasons, "INPUT_MANIFEST_SERIALIZATION_FAILED");
        }
    }
    match output_digest {
        Ok(expected) => {
            report.output_manifest_sha256 = expected.clone();
            if expected != run.output_manifest_sha256 {
                rejected = true;
                push(&mut reasons, "OUTPUT_MANIFEST_COMMITMENT_MISMATCH");
            }
        }
        Err(_) => {
            rejected = true;
            push(&mut reasons, "OUTPUT_MANIFEST_SERIALIZATION_FAILED");
        }
    }
    if run_receipt_sha256(run).map_or(true, |expected| expected != run.receipt_sha256) {
        rejected = true;
        push(&mut reasons, "RUN_RECEIPT_COMMITMENT_MISMATCH");
    }

    let mut input_index = BTreeMap::new();
    for record in &input.inputs {
        if !valid_id(&record.input_ref) || !is_sha256(&record.record_sha256) {
            rejected = true;
            push(&mut reasons, "INVALID_INPUT_RECORD");
        }
        if input_index.insert(record.input_ref.clone(), record).is_some() {
            rejected = true;
            push(&mut reasons, "DUPLICATE_INPUT_IDENTITY");
        }
    }

    let mut output_index = BTreeMap::new();
    for record in &input.outputs {
        if !valid_id(&record.output_ref)
            || !valid_id(&record.operation_ref)
            || !is_sha256(&record.record_sha256)
        {
            rejected = true;
            push(&mut reasons, "INVALID_OUTPUT_RECORD");
        }
        if output_index.insert(record.output_ref.clone(), record).is_some() {
            rejected = true;
            push(&mut reasons, "DUPLICATE_OUTPUT_IDENTITY");
        }
    }

    for record in &input.inputs {
        match &record.disposition {
            InputDisposition::Consumed { output_refs } => {
                report.consumed_input_count += 1;
                if output_refs.is_empty() {
                    incomplete = true;
                    push(&mut reasons, "CONSUMED_INPUT_HAS_NO_OUTPUT_LINEAGE");
                }
                let mut seen = BTreeSet::new();
                for output_ref in output_refs {
                    if !seen.insert(output_ref) {
                        rejected = true;
                        push(&mut reasons, "DUPLICATE_INPUT_OUTPUT_EDGE");
                    }
                    match output_index.get(output_ref) {
                        None => {
                            rejected = true;
                            push(&mut reasons, "INPUT_REFERENCES_UNKNOWN_OUTPUT");
                        }
                        Some(output) if !output.input_refs.contains(&record.input_ref) => {
                            rejected = true;
                            push(&mut reasons, "INPUT_OUTPUT_LINEAGE_NOT_RECIPROCAL");
                        }
                        Some(_) => {}
                    }
                }
            }
            InputDisposition::Excluded {
                policy_rule_ref,
                reason_code,
            } => {
                report.excluded_input_count += 1;
                if !valid_id(policy_rule_ref) || !valid_id(reason_code) {
                    rejected = true;
                    push(&mut reasons, "INVALID_EXCLUSION_DISPOSITION");
                }
            }
            InputDisposition::Superseded {
                survivor_input_ref,
                policy_rule_ref,
            } => {
                report.superseded_input_count += 1;
                if !valid_id(policy_rule_ref)
                    || survivor_input_ref == &record.input_ref
                {
                    rejected = true;
                    push(&mut reasons, "INVALID_SUPERSESSION_DISPOSITION");
                }
                match input_index.get(survivor_input_ref) {
                    None => {
                        rejected = true;
                        push(&mut reasons, "SUPERSESSION_SURVIVOR_MISSING");
                    }
                    Some(survivor)
                        if !matches!(
                            &survivor.disposition,
                            InputDisposition::Consumed { .. }
                        ) =>
                    {
                        incomplete = true;
                        push(&mut reasons, "SUPERSESSION_SURVIVOR_NOT_CONSUMED");
                    }
                    Some(_) => {}
                }
            }
            InputDisposition::OutOfScope { boundary_ref } => {
                report.out_of_scope_input_count += 1;
                if !valid_id(boundary_ref) {
                    rejected = true;
                    push(&mut reasons, "INVALID_OUT_OF_SCOPE_BOUNDARY");
                }
            }
            InputDisposition::Unknown { reason_code } => {
                report.unknown_input_count += 1;
                incomplete = true;
                if !valid_id(reason_code) {
                    push(&mut reasons, "UNKNOWN_INPUT_REASON_MISSING");
                }
                push(&mut reasons, "INPUT_DISPOSITION_UNKNOWN");
            }
        }
    }

    for output in &input.outputs {
        if output.input_refs.is_empty() {
            incomplete = true;
            push(&mut reasons, "OUTPUT_HAS_NO_INPUT_LINEAGE");
        }
        let mut seen = BTreeSet::new();
        for input_ref in &output.input_refs {
            if !seen.insert(input_ref) {
                rejected = true;
                push(&mut reasons, "DUPLICATE_OUTPUT_INPUT_EDGE");
            }
            match input_index.get(input_ref) {
                None => {
                    incomplete = true;
                    push(&mut reasons, "OUTPUT_REFERENCES_UNAVAILABLE_INPUT");
                }
                Some(source) => match &source.disposition {
                    InputDisposition::Consumed { output_refs }
                        if output_refs.contains(&output.output_ref) => {}
                    InputDisposition::Consumed { .. } => {
                        rejected = true;
                        push(&mut reasons, "OUTPUT_INPUT_LINEAGE_NOT_RECIPROCAL");
                    }
                    _ => {
                        rejected = true;
                        push(&mut reasons, "OUTPUT_REFERENCES_NON_CONSUMED_INPUT");
                    }
                },
            }
        }
    }

    report.disposition = if rejected {
        Disposition::Rejected
    } else if unverified {
        Disposition::Unverified
    } else if incomplete {
        Disposition::Incomplete
    } else {
        Disposition::ClosedForDeclaredRunManifests
    };
    report.reason_codes = reasons.into_iter().collect();
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Input {
        let mut input = Input {
            schema: SCHEMA.into(),
            run: TransformationRun {
                run_id: "run-01".into(),
                transform_id: "transform-01".into(),
                owner_namespace: "owner-a".into(),
                source_system_ref: "source-a".into(),
                transform_artifact_sha256: "a".repeat(64),
                build_provenance_sha256: "b".repeat(64),
                transform_contract_sha256: "c".repeat(64),
                configuration_sha256: "d".repeat(64),
                input_cut_sha256: "e".repeat(64),
                output_partition_ref: "partition-01".into(),
                empty_input_permitted_by_contract: false,
                empty_output_permitted_by_contract: false,
                runtime_ref: "runtime-01".into(),
                execution_identity_ref: "principal-01".into(),
                access_policy_ref: "policy-01".into(),
                invocation_sha256: "f".repeat(64),
                execution_status: ExecutionStatus::Succeeded,
                started_at_unix_ms: 100,
                completed_at_unix_ms: 200,
                receiver_first_seen_at_unix_ms: 205,
                as_known_at_unix_ms: 250,
                input_manifest_sha256: String::new(),
                output_manifest_sha256: String::new(),
                receipt_sha256: String::new(),
            },
            inputs: vec![
                InputRecord {
                    input_ref: "in-a".into(),
                    record_sha256: "1".repeat(64),
                    disposition: InputDisposition::Consumed {
                        output_refs: vec!["out-a".into()],
                    },
                },
                InputRecord {
                    input_ref: "in-b".into(),
                    record_sha256: "2".repeat(64),
                    disposition: InputDisposition::Consumed {
                        output_refs: vec!["out-a".into(), "out-b".into()],
                    },
                },
                InputRecord {
                    input_ref: "in-c".into(),
                    record_sha256: "3".repeat(64),
                    disposition: InputDisposition::Excluded {
                        policy_rule_ref: "exclude-rule-01".into(),
                        reason_code: "not-applicable".into(),
                    },
                },
                InputRecord {
                    input_ref: "in-d".into(),
                    record_sha256: "4".repeat(64),
                    disposition: InputDisposition::Superseded {
                        survivor_input_ref: "in-b".into(),
                        policy_rule_ref: "dedupe-rule-01".into(),
                    },
                },
                InputRecord {
                    input_ref: "in-e".into(),
                    record_sha256: "7".repeat(64),
                    disposition: InputDisposition::OutOfScope {
                        boundary_ref: "boundary-01".into(),
                    },
                },
            ],
            outputs: vec![
                OutputRecord {
                    output_ref: "out-a".into(),
                    record_sha256: "5".repeat(64),
                    operation_ref: "aggregate-01".into(),
                    input_refs: vec!["in-a".into(), "in-b".into()],
                },
                OutputRecord {
                    output_ref: "out-b".into(),
                    record_sha256: "6".repeat(64),
                    operation_ref: "map-01".into(),
                    input_refs: vec!["in-b".into()],
                },
            ],
        };
        input.run.input_manifest_sha256 = input_manifest_sha256(&input).unwrap();
        input.run.output_manifest_sha256 = output_manifest_sha256(&input).unwrap();
        input.run.receipt_sha256 = run_receipt_sha256(&input.run).unwrap();
        input
    }

    #[test]
    fn rust_hashes_match_shared_python_known_answer_fixture() {
        let input: Input = serde_json::from_str(include_str!(
            "../../../../docs/research/aviation/examples/aero_transformation_closure_v0_1.json"
        ))
        .unwrap();
        assert_eq!(
            input_manifest_sha256(&input).unwrap(),
            "2c64e592d4e06e527bfd0a73ccdbd898a9214ddf12bb947876ecb191b69488bd"
        );
        assert_eq!(
            output_manifest_sha256(&input).unwrap(),
            "76c2a5355013315d610cec4e3d033e00dc87e02421f3a422fc9c4ada3fd34c17"
        );
        assert_eq!(
            run_receipt_sha256(&input.run).unwrap(),
            "7ca86d6ae027c10fe9ef34c9ffffece2a6c71d452bbbd5fc5d72cd55d20d46d8"
        );
        assert_eq!(
            evaluate(&input).disposition,
            Disposition::ClosedForDeclaredRunManifests
        );
    }

    #[test]
    fn invalid_out_of_scope_boundary_is_rejected() {
        let mut input = sample();
        input.inputs.push(InputRecord {
            input_ref: "in-e".into(),
            record_sha256: "7".repeat(64),
            disposition: InputDisposition::OutOfScope {
                boundary_ref: String::new(),
            },
        });
        refresh(&mut input);
        let report = evaluate(&input);
        assert_eq!(report.disposition, Disposition::Rejected);
        assert!(report
            .reason_codes
            .contains(&"INVALID_OUT_OF_SCOPE_BOUNDARY".into()));
    }

    #[test]
    fn every_run_receipt_body_field_is_bound_to_its_digest() {
        let mutations: [fn(&mut TransformationRun); 23] = [
            |run| run.run_id.push_str("-x"),
            |run| run.transform_id.push_str("-x"),
            |run| run.owner_namespace.push_str("-x"),
            |run| run.source_system_ref.push_str("-x"),
            |run| run.transform_artifact_sha256.replace_range(0..1, "0"),
            |run| run.build_provenance_sha256.replace_range(0..1, "0"),
            |run| run.transform_contract_sha256.replace_range(0..1, "0"),
            |run| run.configuration_sha256.replace_range(0..1, "0"),
            |run| run.input_cut_sha256.replace_range(0..1, "0"),
            |run| run.output_partition_ref.push_str("-x"),
            |run| run.empty_input_permitted_by_contract = true,
            |run| run.empty_output_permitted_by_contract = true,
            |run| run.runtime_ref.push_str("-x"),
            |run| run.execution_identity_ref.push_str("-x"),
            |run| run.access_policy_ref.push_str("-x"),
            |run| run.invocation_sha256.replace_range(0..1, "0"),
            |run| run.execution_status = ExecutionStatus::Unknown,
            |run| run.started_at_unix_ms += 1,
            |run| run.completed_at_unix_ms += 1,
            |run| run.receiver_first_seen_at_unix_ms += 1,
            |run| run.as_known_at_unix_ms += 1,
            |run| run.input_manifest_sha256.replace_range(0..1, "0"),
            |run| run.output_manifest_sha256.replace_range(0..1, "0"),
        ];
        for mutate in mutations {
            let mut input = sample();
            mutate(&mut input.run);
            let report = evaluate(&input);
            assert_eq!(report.disposition, Disposition::Rejected);
            assert!(
                report
                    .reason_codes
                    .contains(&"RUN_RECEIPT_COMMITMENT_MISMATCH".into())
            );
        }
    }

    #[test]
    fn serde_rejects_duplicate_json_keys_and_u64_overflow() {
        let input = sample();
        let encoded = serde_json::to_string(&input).unwrap();

        let duplicate_schema = encoded.replacen(
            "\"schema\":\"AeroTransformationClosureV0_1\",",
            "\"schema\":\"AeroTransformationClosureV0_1\",\"schema\":\"AeroTransformationClosureV0_1\",",
            1,
        );
        assert_ne!(duplicate_schema, encoded);
        assert!(serde_json::from_str::<Input>(&duplicate_schema).is_err());

        let overflow_time = encoded.replace(
            "\"completed_at_unix_ms\":200",
            "\"completed_at_unix_ms\":18446744073709551616",
        );
        assert_ne!(overflow_time, encoded);
        assert!(serde_json::from_str::<Input>(&overflow_time).is_err());
    }

    #[test]
    fn deserialization_rejects_unknown_top_level_run_and_row_fields() {
        let input = sample();
        let mut top = serde_json::to_value(&input).unwrap();
        top["unbound_extension"] = serde_json::json!("not-committed");
        assert!(serde_json::from_value::<Input>(top).is_err());

        let mut run = serde_json::to_value(&input).unwrap();
        run["run"]["unbound_extension"] = serde_json::json!("not-committed");
        assert!(serde_json::from_value::<Input>(run).is_err());

        let mut row = serde_json::to_value(&input).unwrap();
        row["inputs"][0]["unbound_extension"] = serde_json::json!("not-committed");
        assert!(serde_json::from_value::<Input>(row).is_err());

        let mut disposition = serde_json::to_value(&input).unwrap();
        disposition["inputs"][0]["disposition"]["unbound_extension"] =
            serde_json::json!("not-committed");
        assert!(serde_json::from_value::<Input>(disposition).is_err());
    }

    #[test]
    fn closes_many_to_many_and_non_consumed_input_dispositions() {
        let report = evaluate(&sample());
        assert_eq!(report.disposition, Disposition::ClosedForDeclaredRunManifests);
        assert_eq!(report.consumed_input_count, 2);
        assert_eq!(report.excluded_input_count, 1);
        assert_eq!(report.superseded_input_count, 1);
        assert_eq!(report.out_of_scope_input_count, 1);
        assert!(!report.global_input_universe_proven);
        assert!(!report.transform_semantics_verified);
        assert!(!report.producer_authenticated);
        assert!(!report.authority_verified);
        assert!(!report.physical_truth_established);
        assert!(!report.physical_work_authorized);
    }

    #[test]
    fn every_run_receipt_body_field_is_bound_to_the_receipt_digest() {
        let mutations: [fn(&mut TransformationRun); 23] = [
            |run| run.run_id.push_str("-x"),
            |run| run.transform_id.push_str("-x"),
            |run| run.owner_namespace.push_str("-x"),
            |run| run.source_system_ref.push_str("-x"),
            |run| run.transform_artifact_sha256.replace_range(0..1, "0"),
            |run| run.build_provenance_sha256.replace_range(0..1, "0"),
            |run| run.transform_contract_sha256.replace_range(0..1, "0"),
            |run| run.configuration_sha256.replace_range(0..1, "0"),
            |run| run.input_cut_sha256.replace_range(0..1, "0"),
            |run| run.output_partition_ref.push_str("-x"),
            |run| run.empty_input_permitted_by_contract = true,
            |run| run.empty_output_permitted_by_contract = true,
            |run| run.runtime_ref.push_str("-x"),
            |run| run.execution_identity_ref.push_str("-x"),
            |run| run.access_policy_ref.push_str("-x"),
            |run| run.invocation_sha256.replace_range(0..1, "0"),
            |run| run.execution_status = ExecutionStatus::Failed,
            |run| run.started_at_unix_ms += 1,
            |run| run.completed_at_unix_ms += 1,
            |run| run.receiver_first_seen_at_unix_ms += 1,
            |run| run.as_known_at_unix_ms += 1,
            |run| run.input_manifest_sha256.replace_range(0..1, "0"),
            |run| run.output_manifest_sha256.replace_range(0..1, "0"),
        ];
        for mutate in mutations {
            let mut input = sample();
            mutate(&mut input.run);
            let report = evaluate(&input);
            assert_eq!(report.disposition, Disposition::Rejected);
            assert!(report
                .reason_codes
                .contains(&"RUN_RECEIPT_COMMITMENT_MISMATCH".into()));
        }

        let mut input = sample();
        input.run.receipt_sha256 = "0".repeat(64);
        assert_eq!(evaluate(&input).disposition, Disposition::Rejected);
    }

    #[test]
    fn duplicate_input_and_output_identities_are_rejected() {
        let mut duplicate_input = sample();
        duplicate_input.inputs.push(duplicate_input.inputs[0].clone());
        refresh(&mut duplicate_input);
        assert_eq!(evaluate(&duplicate_input).disposition, Disposition::Rejected);

        let mut duplicate_output = sample();
        duplicate_output.outputs.push(duplicate_output.outputs[0].clone());
        refresh(&mut duplicate_output);
        assert_eq!(evaluate(&duplicate_output).disposition, Disposition::Rejected);
    }

    #[test]
    fn output_order_does_not_change_manifest_digest() {
        let mut input = sample();
        let original = output_manifest_sha256(&input).unwrap();
        input.outputs.reverse();
        assert_eq!(output_manifest_sha256(&input).unwrap(), original);
        assert_eq!(
            evaluate(&input).disposition,
            Disposition::ClosedForDeclaredRunManifests
        );
    }

    #[test]
    fn stale_run_or_manifest_commitment_is_rejected() {
        let mut run = sample();
        run.run.configuration_sha256 = "0".repeat(64);
        assert_eq!(evaluate(&run).disposition, Disposition::Rejected);

        let mut manifest = sample();
        manifest.outputs[0].record_sha256 = "0".repeat(64);
        assert_eq!(evaluate(&manifest).disposition, Disposition::Rejected);
    }

    #[test]
    fn missing_input_disposition_and_lineage_are_incomplete() {
        let mut input = sample();
        input.inputs[0].disposition = InputDisposition::Unknown {
            reason_code: "lineage-not-observable".into(),
        };
        input.outputs[0].input_refs.retain(|input_ref| input_ref != "in-a");
        refresh(&mut input);
        assert_eq!(evaluate(&input).disposition, Disposition::Incomplete);
    }

    #[test]
    fn non_reciprocal_or_dangling_edges_are_rejected() {
        let mut input = sample();
        input.outputs[0].input_refs.pop();
        refresh(&mut input);
        assert_eq!(evaluate(&input).disposition, Disposition::Rejected);

        let mut input = sample();
        input.inputs[0].disposition = InputDisposition::Consumed {
            output_refs: vec!["missing-output".into()],
        };
        refresh(&mut input);
        assert_eq!(evaluate(&input).disposition, Disposition::Rejected);
    }

    #[test]
    fn final_run_receipt_cannot_be_first_seen_before_completion() {
        let mut input = sample();
        input.run.receiver_first_seen_at_unix_ms = 199;
        refresh(&mut input);
        let report = evaluate(&input);
        assert_eq!(report.disposition, Disposition::Rejected);
        assert!(report
            .reason_codes
            .contains(&"RECEIPT_FIRST_SEEN_PRECEDES_COMPLETION".into()));
    }

    #[test]
    fn late_execution_remains_unverified_when_receipt_is_recomputed() {
        let mut input = sample();
        input.run.receiver_first_seen_at_unix_ms = 300;
        refresh(&mut input);
        assert_eq!(evaluate(&input).disposition, Disposition::Unverified);
    }

    #[test]
    fn empty_manifests_require_an_explicit_contract_permission() {
        let mut input = sample();
        input.inputs.clear();
        input.outputs.clear();
        refresh(&mut input);
        assert_eq!(evaluate(&input).disposition, Disposition::Incomplete);

        input.run.empty_input_permitted_by_contract = true;
        input.run.empty_output_permitted_by_contract = true;
        refresh(&mut input);
        assert_eq!(
            evaluate(&input).disposition,
            Disposition::ClosedForDeclaredRunManifests
        );
    }

    #[test]
    fn input_order_does_not_change_manifest_digest() {
        let mut input = sample();
        let original = input_manifest_sha256(&input).unwrap();
        input.inputs.reverse();
        assert_eq!(input_manifest_sha256(&input).unwrap(), original);
    }

    fn refresh(input: &mut Input) {
        input.run.input_manifest_sha256 = input_manifest_sha256(input).unwrap();
        input.run.output_manifest_sha256 = output_manifest_sha256(input).unwrap();
        input.run.receipt_sha256 = run_receipt_sha256(&input.run).unwrap();
    }
}
