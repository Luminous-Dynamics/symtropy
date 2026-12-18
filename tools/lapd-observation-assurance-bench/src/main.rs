use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};

const CORPUS_SCHEMA: &str = "LAPD-001-OBSERVATION-ASSURANCE";
const CORPUS_VERSION: &str = "0.1.0";
const CLAIM_CEILING: &str = "synthetic-conformance-only";
const DEFAULT_CORPUS: &str =
    "docs/research/space/LAPD_001_OBSERVATION_EVIDENCE_CORPUS_V0_1.json";
const EMBEDDED_CORPUS: &str =
    include_str!("../../../docs/research/space/LAPD_001_OBSERVATION_EVIDENCE_CORPUS_V0_1.json");
const EMBEDDED_INVALIDATION_CORPUS: &str =
    include_str!("../../orbital-assurance-bundle-bench/fixtures/v0.1/invalidation-cases.json");

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Admission {
    Accepted,
    Rejected,
    Indeterminate,
    Incomplete,
    Stale,
    Blocked,
    Unauthorized,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum CaseKind {
    PositiveControl,
    NegativeControl,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Corpus {
    #[serde(rename = "$schema")]
    schema_uri: String,
    corpus_id: String,
    version: String,
    evidence_class: String,
    claim_ceiling: String,
    hash_semantics: String,
    mutation_semantics: String,
    base_fixtures: BTreeMap<String, EvidenceRecord>,
    cases: Vec<CorpusCase>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CorpusCase {
    case_id: String,
    kind: CaseKind,
    base_fixture: String,
    mutations: Vec<Mutation>,
    expected: Expected,
    rationale: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    admission: Admission,
    allowed_claim: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Mutation {
    op: String,
    path: String,
    value: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct EvidenceRecord {
    schema: String,
    claim_id: String,
    requested_claim: String,
    article: Article,
    configuration: Configuration,
    measurand: Measurand,
    acquisition: Acquisition,
    calibration: Calibration,
    raw_dataset: RawDataset,
    uncertainty: Uncertainty,
    timing: TimingInput,
    model: ModelEvidence,
    test_execution: TestExecution,
    anomalies: Vec<Anomaly>,
    authority: Authority,
    replay: ReplayBinding,
    dependency_graph: orbital_assurance_bundle_bench::invalidation::DependencyGraph,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Article {
    article_id: String,
    serial: String,
    revision: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    configuration_id: String,
    bom_revision: String,
    pinned_bom_revision: String,
    firmware_revision: String,
    tested_firmware_revision: String,
    configuration_digest: String,
    pinned_configuration_digest: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Measurand {
    measurand_id: String,
    unit: String,
    required_unit: String,
    channel_id: String,
    reference_frame_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Acquisition {
    acquisition_id: String,
    start_tai_ns: i64,
    end_tai_ns: i64,
    acquisition_cycle_id: String,
    expected_packet_sequences: Vec<u64>,
    received_packet_sequences: Vec<u64>,
    samples: Vec<Sample>,
    quality_disposition_ledger: Vec<QualityDisposition>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Sample {
    sample_id: String,
    sequence: u64,
    sequence_authenticated: bool,
    value: Option<f64>,
    unit: String,
    quality: String,
    frame_id: String,
    statistical_semantics: String,
    censoring: Censoring,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Censoring {
    r#type: String,
    limit: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RawObservationDocument {
    schema: String,
    artifact_id: String,
    records: Vec<Sample>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProcessedObservationDocument {
    schema: String,
    artifact_id: String,
    raw_parent_artifact_id: String,
    preprocessing_pipeline_digest: String,
    records: Vec<ProcessedObservationRecord>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProcessedObservationRecord {
    sample_id: String,
    sequence: u64,
    derived_value: f64,
    unit: String,
    source_artifact: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct QualityDisposition {
    sample_id: String,
    disposition: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Calibration {
    calibration_id: String,
    channel_id: String,
    measurand_id: String,
    unit: String,
    valid_from_tai_ns: i64,
    valid_until_tai_ns: i64,
    range_lower: f64,
    range_upper: f64,
    issuer_id: String,
    issuer_status: String,
    certificate_digest: String,
    standard_uncertainty: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RawDataset {
    artifact_id: String,
    artifact_path: String,
    declared_digest: String,
    digest_algorithm: String,
    byte_count: u64,
    representation: String,
    preprocessing_pipeline_digest: Option<String>,
    raw_parent_artifact_id: Option<String>,
    raw_parent_path: Option<String>,
    raw_parent_digest: Option<String>,
    raw_parent_byte_count: Option<u64>,
    sample_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Uncertainty {
    method_id: String,
    standard_uncertainty: f64,
    covariance_sample_ids: Vec<String>,
    covariance: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TimingInput {
    owner: String,
    assessment_id: String,
    input_evidence_refs: Vec<String>,
    policy: TemporalPolicyInput,
    sensor_captures: Vec<SensorCaptureInput>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TemporalPolicyInput {
    evidence_class: String,
    policy_sha256: String,
    time_scale_id: Option<String>,
    shared_clock_domain_id: Option<String>,
    shared_clock_profile_sha256: Option<String>,
    independent_hardware_reference_sha256: Option<String>,
    maximum_pairwise_skew_ns: u64,
    maximum_drift_ppb: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SensorCaptureInput {
    sensor_id: String,
    modality: String,
    acquisition_cycle_id: String,
    file_sequence: u64,
    representation: String,
    preprocessing_sha256: Option<String>,
    calibration_profile_sha256: Option<String>,
    time_scale_id: Option<String>,
    clock_domain_id: Option<String>,
    clock_profile_sha256: Option<String>,
    hardware_time_reference_sha256: Option<String>,
    clock_drift_bound_ppb: Option<u64>,
    capture_window: Option<CaptureWindowInput>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CaptureWindowInput {
    start: TimeIntervalInput,
    end: TimeIntervalInput,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TimeIntervalInput {
    lower_ns: i128,
    upper_ns: i128,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ModelEvidence {
    model_id: String,
    prediction_digest: String,
    within_validity_domain: bool,
    preregistered_before_holdout: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TestExecution {
    test_id: String,
    article_serial: String,
    execution_state: String,
    reported_result: String,
    procedure_id: String,
    procedure_digest: String,
    environment_id: String,
    environment_digest: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Anomaly {
    anomaly_id: String,
    severity: String,
    status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Authority {
    issuer_id: String,
    status: String,
    evaluation_tai_ns: i64,
    revoked_at_tai_ns: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReplayBinding {
    source_article_serial: String,
    target_article_serial: String,
    source_article_revision: String,
    target_article_revision: String,
    source_configuration_id: String,
    target_configuration_id: String,
}

#[derive(Debug, Clone)]
struct Decision {
    admission: Admission,
    allowed_claim: &'static str,
}

#[derive(Debug, Clone, Serialize)]
struct CaseReceipt {
    case_id: String,
    kind: CaseKind,
    expected_admission: Admission,
    actual_admission: Admission,
    expected_allowed_claim: String,
    actual_allowed_claim: String,
    expected_result_matched: bool,
}

#[derive(Debug, Clone, Serialize)]
struct Receipt {
    result: String,
    evidence_class: String,
    claim_ceiling: String,
    authority_granted: bool,
    source_commit: String,
    corpus_id: String,
    corpus_version: String,
    corpus_sha256: String,
    case_count: usize,
    positive_controls: usize,
    negative_controls: usize,
    matched_cases: usize,
    mismatched_cases: usize,
    cases: Vec<CaseReceipt>,
}

fn valid_hex(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn valid_digest(value: &str) -> bool {
    valid_hex(value, 64) && !value.bytes().any(|b| b.is_ascii_uppercase())
}

fn resolve_artifact_path(root: &Path, relative_path: &str) -> Result<PathBuf, String> {
    if relative_path.trim().is_empty() {
        return Err("artifact path is empty".to_owned());
    }
    if relative_path.contains('\\')
        || relative_path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err("artifact path must use normalized portable separators".to_owned());
    }
    let relative = Path::new(relative_path);
    if relative.is_absolute()
        || relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!("artifact path must be a normalized relative path: {relative_path}"));
    }

    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("cannot canonicalize artifact root: {error}"))?;
    let canonical_path = canonical_root
        .join(relative)
        .canonicalize()
        .map_err(|error| format!("cannot resolve artifact {relative_path}: {error}"))?;
    if !canonical_path.starts_with(&canonical_root) {
        return Err(format!("artifact escapes the declared root: {relative_path}"));
    }
    if !canonical_path.is_file() {
        return Err(format!("artifact is not a regular file: {relative_path}"));
    }
    Ok(canonical_path)
}

fn read_verified_artifact(
    root: &Path,
    relative_path: &str,
    expected_byte_count: u64,
    expected_digest: &str,
) -> Result<Vec<u8>, String> {
    if expected_byte_count == 0 || !valid_digest(expected_digest) {
        return Err("artifact byte count or declared SHA-256 is invalid".to_owned());
    }
    let path = resolve_artifact_path(root, relative_path)?;
    let bytes = fs::read(&path)
        .map_err(|error| format!("cannot read artifact {}: {error}", path.display()))?;
    if bytes.len() as u64 != expected_byte_count {
        return Err(format!(
            concat!(
                "artifact byte count mismatch for {relative_path}: ",
                "expected {expected_byte_count}, found {}"
            ),
            bytes.len()
        ));
    }
    let observed_digest = format!("{:x}", Sha256::digest(&bytes));
    if observed_digest != expected_digest {
        return Err(format!("artifact SHA-256 mismatch for {relative_path}"));
    }
    Ok(bytes)
}

fn verify_raw_records(
    document: &RawObservationDocument,
    evidence: &EvidenceRecord,
) -> Result<(), Admission> {
    if document.schema != "luminous.lapd.raw-observation.v0.1"
        || document.records.is_empty()
    {
        return Err(Admission::Rejected);
    }
    let mut records = BTreeMap::new();
    for record in &document.records {
        if record.sample_id.trim().is_empty()
            || records.insert(record.sample_id.as_str(), record).is_some()
        {
            return Err(Admission::Rejected);
        }
    }
    if records.len() != evidence.acquisition.samples.len() {
        return Err(Admission::Incomplete);
    }
    for sample in &evidence.acquisition.samples {
        let Some(raw) = records.get(sample.sample_id.as_str()) else {
            return Err(Admission::Incomplete);
        };
        if raw.value != sample.value
            || raw.unit != sample.unit
            || raw.quality != sample.quality
            || raw.statistical_semantics != sample.statistical_semantics
            || raw.censoring != sample.censoring
        {
            return Err(Admission::Rejected);
        }
        if raw.frame_id != sample.frame_id {
            return Err(Admission::Indeterminate);
        }
        if sample.sequence_authenticated
            && (!raw.sequence_authenticated || raw.sequence != sample.sequence)
        {
            return Err(Admission::Rejected);
        }
    }
    Ok(())
}

fn verify_raw_artifacts(
    e: &EvidenceRecord,
    artifact_root: &Path,
) -> Result<(), Admission> {
    let primary_path = resolve_artifact_path(artifact_root, &e.raw_dataset.artifact_path)
        .map_err(|_| Admission::Rejected)?;
    let primary_bytes = read_verified_artifact(
        artifact_root,
        &e.raw_dataset.artifact_path,
        e.raw_dataset.byte_count,
        &e.raw_dataset.declared_digest,
    )
    .map_err(|_| Admission::Rejected)?;

    match e.raw_dataset.representation.as_str() {
        "RAW" => {
            if e.raw_dataset.preprocessing_pipeline_digest.is_some()
                || e.raw_dataset.raw_parent_artifact_id.is_some()
                || e.raw_dataset.raw_parent_path.is_some()
                || e.raw_dataset.raw_parent_digest.is_some()
                || e.raw_dataset.raw_parent_byte_count.is_some()
            {
                return Err(Admission::Rejected);
            }
            let document: RawObservationDocument =
                serde_json::from_slice(&primary_bytes).map_err(|_| Admission::Rejected)?;
            if document.artifact_id != e.raw_dataset.artifact_id {
                return Err(Admission::Rejected);
            }
            verify_raw_records(&document, e)
        }
        "PROCESSED" => {
            let pipeline_digest = e
                .raw_dataset
                .preprocessing_pipeline_digest
                .as_deref()
                .filter(|digest| valid_digest(digest))
                .ok_or(Admission::Rejected)?;
            let parent_id = e
                .raw_dataset
                .raw_parent_artifact_id
                .as_deref()
                .filter(|value| !value.trim().is_empty())
                .ok_or(Admission::Rejected)?;
            let parent_path = e
                .raw_dataset
                .raw_parent_path
                .as_deref()
                .ok_or(Admission::Rejected)?;
            let parent_digest = e
                .raw_dataset
                .raw_parent_digest
                .as_deref()
                .ok_or(Admission::Rejected)?;
            let parent_byte_count = e
                .raw_dataset
                .raw_parent_byte_count
                .ok_or(Admission::Rejected)?;
            if parent_id == e.raw_dataset.artifact_id.as_str() {
                return Err(Admission::Rejected);
            }
            let canonical_parent_path =
                resolve_artifact_path(artifact_root, parent_path).map_err(|_| Admission::Rejected)?;
            if canonical_parent_path == primary_path {
                return Err(Admission::Rejected);
            }
            let processed: ProcessedObservationDocument =
                serde_json::from_slice(&primary_bytes).map_err(|_| Admission::Rejected)?;
            if processed.schema != "luminous.lapd.processed-observation.v0.1"
                || processed.artifact_id != e.raw_dataset.artifact_id
                || processed.raw_parent_artifact_id != parent_id
                || processed.preprocessing_pipeline_digest != pipeline_digest
                || processed.records.len() != e.acquisition.samples.len()
            {
                return Err(Admission::Rejected);
            }
            let mut processed_records = BTreeMap::new();
            for record in &processed.records {
                if record.sample_id.trim().is_empty()
                    || processed_records.insert(record.sample_id.as_str(), record).is_some()
                {
                    return Err(Admission::Rejected);
                }
            }
            for sample in &e.acquisition.samples {
                let Some(record) = processed_records.get(sample.sample_id.as_str()) else {
                    return Err(Admission::Incomplete);
                };
                if sample.value.is_none()
                    || !record.derived_value.is_finite()
                    || sample.value != Some(record.derived_value)
                    || record.unit != sample.unit
                    || record.source_artifact != parent_id
                    || (sample.sequence_authenticated && record.sequence != sample.sequence)
                {
                    return Err(Admission::Rejected);
                }
            }

            let parent_bytes = read_verified_artifact(
                artifact_root,
                parent_path,
                parent_byte_count,
                parent_digest,
            )
            .map_err(|_| Admission::Rejected)?;
            let parent: RawObservationDocument =
                serde_json::from_slice(&parent_bytes).map_err(|_| Admission::Rejected)?;
            if parent.artifact_id != parent_id {
                return Err(Admission::Rejected);
            }
            verify_raw_records(&parent, e)
        }
        _ => Err(Admission::Rejected),
    }
}

fn evaluate_with_artifacts(e: &EvidenceRecord, artifact_root: &Path) -> Decision {
    if let Err(admission) = verify_raw_artifacts(e, artifact_root) {
        return decision(admission, "none");
    }
    evaluate(e)
}

fn decision(admission: Admission, allowed_claim: &'static str) -> Decision {
    Decision {
        admission,
        allowed_claim,
    }
}

fn is_covariance_psd_2x2(matrix: &[Vec<f64>]) -> bool {
    if matrix.len() != 2 || matrix.iter().any(|row| row.len() != 2) {
        return false;
    }
    let a = matrix[0][0];
    let b = matrix[0][1];
    let c = matrix[1][0];
    let d = matrix[1][1];
    let tolerance = 1.0e-12;
    a.is_finite()
        && b.is_finite()
        && c.is_finite()
        && d.is_finite()
        && (b - c).abs() <= tolerance
        && a >= -tolerance
        && d >= -tolerance
        && (a * d - b * c) >= -tolerance
}

fn serialized_sha256<T: Serialize>(value: &T) -> Result<String, Admission> {
    let bytes = serde_json::to_vec(value).map_err(|_| Admission::Indeterminate)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

#[derive(Serialize)]
struct ConfigurationDigestMaterial<'a> {
    configuration_id: &'a str,
    bom_revision: &'a str,
    pinned_bom_revision: &'a str,
    tested_firmware_revision: &'a str,
}

fn canonical_configuration_digest(configuration: &Configuration) -> Result<String, Admission> {
    let material = ConfigurationDigestMaterial {
        configuration_id: &configuration.configuration_id,
        bom_revision: &configuration.bom_revision,
        pinned_bom_revision: &configuration.pinned_bom_revision,
        tested_firmware_revision: &configuration.tested_firmware_revision,
    };
    serialized_sha256(&material)
}

fn evaluate_lapd_dependency_graph(e: &EvidenceRecord) -> Result<(), Admission> {
    use orbital_assurance_bundle_bench::invalidation::evaluate_graph;

    let graph = &e.dependency_graph;
    if graph.graph_id.trim().is_empty()
        || !graph
            .required_root_node_ids
            .iter()
            .any(|root| root == "observation_claim")
    {
        return Err(Admission::Indeterminate);
    }

    let find = |node_id: &str| graph.nodes.iter().find(|node| node.node_id == node_id);
    let Some(root) = find("observation_claim") else {
        return Err(Admission::Indeterminate);
    };
    let article_digest = serialized_sha256(&e.article)?;
    let configuration_digest = canonical_configuration_digest(&e.configuration)?;
    let calibration_digest = serialized_sha256(&e.calibration)?;
    let uncertainty_digest = serialized_sha256(&e.uncertainty)?;
    let test_execution_digest = serialized_sha256(&e.test_execution)?;
    if e.configuration.configuration_digest != configuration_digest
        || e.configuration.pinned_configuration_digest != configuration_digest
    {
        return Err(Admission::Rejected);
    }
    if !valid_digest(&e.test_execution.procedure_digest)
        || !valid_digest(&e.test_execution.environment_digest)
        || e.test_execution.procedure_id.trim().is_empty()
        || e.test_execution.environment_id.trim().is_empty()
    {
        return Err(Admission::Rejected);
    }
    let raw_manifest_digest = serialized_sha256(&e.raw_dataset)?;
    let temporal_inputs_digest = serialized_sha256(&e.timing)?;
    let required_bindings = [
        ("article", article_digest.as_str()),
        ("configuration", configuration_digest.as_str()),
        ("calibration", calibration_digest.as_str()),
        ("raw_observation", raw_manifest_digest.as_str()),
        ("temporal_policy", e.timing.policy.policy_sha256.as_str()),
        ("temporal_inputs", temporal_inputs_digest.as_str()),
        ("uncertainty", uncertainty_digest.as_str()),
        ("model", e.model.prediction_digest.as_str()),
        ("test_procedure", e.test_execution.procedure_digest.as_str()),
        ("test_environment", e.test_execution.environment_digest.as_str()),
        ("test_execution", test_execution_digest.as_str()),
    ];
    for (node_id, digest) in required_bindings {
        let Some(node) = find(node_id) else {
            return Err(Admission::Indeterminate);
        };
        if node.content_sha256 != digest
            || !root.dependencies.iter().any(|pin| {
                pin.node_id == node_id
                    && pin.expected_content_sha256 == node.content_sha256
                    && pin.expected_scope_sha256 == node.scope_sha256
            })
        {
            return Err(Admission::Rejected);
        }
    }

    let result = evaluate_graph(graph);
    if result.authority_granted {
        return Err(Admission::Unauthorized);
    }
    match result.disposition.as_str() {
        "CURRENT" if result.invalidated_required_root_node_ids.is_empty() => Ok(()),
        "REQUALIFICATION_REQUIRED" => Err(Admission::Stale),
        "INVALID_GRAPH" => Err(Admission::Indeterminate),
        _ => Err(Admission::Indeterminate),
    }
}

#[derive(Serialize)]
struct TemporalPolicyDigestMaterial<'a> {
    evidence_class: &'a str,
    time_scale_id: Option<&'a str>,
    shared_clock_domain_id: Option<&'a str>,
    shared_clock_profile_sha256: Option<&'a str>,
    independent_hardware_reference_sha256: Option<&'a str>,
    maximum_pairwise_skew_ns: u64,
    maximum_drift_ppb: u64,
}

fn temporal_policy_digest(policy: &TemporalPolicyInput) -> Result<String, Admission> {
    let material = TemporalPolicyDigestMaterial {
        evidence_class: &policy.evidence_class,
        time_scale_id: policy.time_scale_id.as_deref(),
        shared_clock_domain_id: policy.shared_clock_domain_id.as_deref(),
        shared_clock_profile_sha256: policy.shared_clock_profile_sha256.as_deref(),
        independent_hardware_reference_sha256: policy
            .independent_hardware_reference_sha256
            .as_deref(),
        maximum_pairwise_skew_ns: policy.maximum_pairwise_skew_ns,
        maximum_drift_ppb: policy.maximum_drift_ppb,
    };
    let bytes = serde_json::to_vec(&material).map_err(|_| Admission::Indeterminate)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn evaluate_temporal_assessment(
    timing: &TimingInput,
) -> Result<aeroweift_sensor_time_evidence::TemporalAssessment, Admission> {
    use aeroweift_sensor_time_evidence::{
        CaptureWindow, DataRepresentation, SensorCapture, SensorModality,
        TemporalAlignmentPolicy, TemporalEvidenceClass, TimeInterval,
    };

    if timing.owner != "tools/aeroweift-sensor-time-evidence"
        || timing.assessment_id.trim().is_empty()
        || temporal_policy_digest(&timing.policy).as_deref()
            != Ok(timing.policy.policy_sha256.as_str())
        || timing.input_evidence_refs.is_empty()
        || timing
            .input_evidence_refs
            .iter()
            .any(|reference| reference.trim().is_empty())
        || timing
            .input_evidence_refs
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != timing.input_evidence_refs.len()
    {
        return Err(Admission::Indeterminate);
    }

    let evidence_class = match timing.policy.evidence_class.as_str() {
        "INDEPENDENT_HARDWARE_BOUNDED" => TemporalEvidenceClass::IndependentHardwareBounded,
        "SHARED_CLOCK_BOUNDED" => TemporalEvidenceClass::SharedClockBounded,
        "SOFTWARE_CYCLE_ASSOCIATED" => TemporalEvidenceClass::SoftwareCycleAssociated,
        "ORDER_ONLY_OR_UNKNOWN" => TemporalEvidenceClass::OrderOnlyOrUnknown,
        _ => return Err(Admission::Indeterminate),
    };
    let policy = TemporalAlignmentPolicy {
        evidence_class,
        policy_sha256: timing.policy.policy_sha256.clone(),
        time_scale_id: timing.policy.time_scale_id.clone(),
        shared_clock_domain_id: timing.policy.shared_clock_domain_id.clone(),
        shared_clock_profile_sha256: timing.policy.shared_clock_profile_sha256.clone(),
        independent_hardware_reference_sha256: timing
            .policy
            .independent_hardware_reference_sha256
            .clone(),
        maximum_pairwise_skew_ns: timing.policy.maximum_pairwise_skew_ns,
        maximum_drift_ppb: timing.policy.maximum_drift_ppb,
    };

    let mut sensors = Vec::with_capacity(timing.sensor_captures.len());
    for source in &timing.sensor_captures {
        let modality = match source.modality.as_str() {
            "CONTINUOUS_WAVE_RADAR" => SensorModality::ContinuousWaveRadar,
            "FMCW_RADAR" => SensorModality::FmcwRadar,
            "RF_RECEIVER" => SensorModality::RfReceiver,
            "COOPERATIVE_RECEIVER" => SensorModality::CooperativeReceiver,
            "ELECTRO_OPTICAL_INFRARED" => SensorModality::ElectroOpticalInfrared,
            "OTHER" => SensorModality::Other,
            _ => return Err(Admission::Indeterminate),
        };
        let representation = match source.representation.as_str() {
            "RAW" => DataRepresentation::Raw,
            "PROCESSED" => DataRepresentation::Processed,
            _ => return Err(Admission::Indeterminate),
        };
        let capture_window = source.capture_window.as_ref().map(|window| CaptureWindow {
            start: TimeInterval {
                lower_ns: window.start.lower_ns,
                upper_ns: window.start.upper_ns,
            },
            end: TimeInterval {
                lower_ns: window.end.lower_ns,
                upper_ns: window.end.upper_ns,
            },
        });
        sensors.push(SensorCapture {
            sensor_id: source.sensor_id.clone(),
            modality,
            acquisition_cycle_id: source.acquisition_cycle_id.clone(),
            file_sequence: source.file_sequence,
            representation,
            preprocessing_sha256: source.preprocessing_sha256.clone(),
            calibration_profile_sha256: source.calibration_profile_sha256.clone(),
            time_scale_id: source.time_scale_id.clone(),
            clock_domain_id: source.clock_domain_id.clone(),
            clock_profile_sha256: source.clock_profile_sha256.clone(),
            hardware_time_reference_sha256: source.hardware_time_reference_sha256.clone(),
            clock_drift_bound_ppb: source.clock_drift_bound_ppb,
            capture_window,
        });
    }

    aeroweift_sensor_time_evidence::evaluate_cycle(&sensors, &policy)
        .map_err(|_| Admission::Indeterminate)
}

fn evaluate(e: &EvidenceRecord) -> Decision {
    if e.schema != "luminous.lapd.observation-evidence.v0.1" || e.claim_id.trim().is_empty() {
        return decision(Admission::Rejected, "none");
    }
    if let Err(admission) = evaluate_lapd_dependency_graph(e) {
        return decision(admission, "none");
    }
    // Missing identity fields are never interpreted as wildcards.
    let required_identities = [
        e.article.article_id.as_str(),
        e.article.serial.as_str(),
        e.article.revision.as_str(),
        e.configuration.configuration_id.as_str(),
        e.configuration.bom_revision.as_str(),
        e.configuration.pinned_bom_revision.as_str(),
        e.configuration.firmware_revision.as_str(),
        e.configuration.tested_firmware_revision.as_str(),
        e.measurand.measurand_id.as_str(),
        e.measurand.unit.as_str(),
        e.measurand.required_unit.as_str(),
        e.measurand.channel_id.as_str(),
        e.measurand.reference_frame_id.as_str(),
        e.acquisition.acquisition_id.as_str(),
        e.calibration.calibration_id.as_str(),
        e.calibration.issuer_id.as_str(),
        e.raw_dataset.artifact_id.as_str(),
        e.uncertainty.method_id.as_str(),
        e.model.model_id.as_str(),
        e.test_execution.test_id.as_str(),
        e.test_execution.procedure_id.as_str(),
        e.test_execution.environment_id.as_str(),
        e.test_execution.procedure_digest.as_str(),
        e.test_execution.environment_digest.as_str(),
        e.authority.issuer_id.as_str(),
        e.replay.source_article_serial.as_str(),
        e.replay.target_article_serial.as_str(),
        e.replay.source_article_revision.as_str(),
        e.replay.target_article_revision.as_str(),
        e.replay.source_configuration_id.as_str(),
        e.replay.target_configuration_id.as_str(),
        e.timing.assessment_id.as_str(),
        e.timing.owner.as_str(),
    ];
    if required_identities.iter().any(|value| value.trim().is_empty()) {
        return decision(Admission::Rejected, "none");
    }

    // Physical article and exact tested configuration are hard identity gates.
    if e.article.serial != e.test_execution.article_serial {
        return decision(Admission::Rejected, "none");
    }
    if e.configuration.bom_revision != e.configuration.pinned_bom_revision
        || e.configuration.configuration_digest != e.configuration.pinned_configuration_digest
    {
        return decision(Admission::Rejected, "none");
    }
    if e.configuration.firmware_revision != e.configuration.tested_firmware_revision {
        return decision(Admission::Stale, "none");
    }

    // Calibration applicability is evaluated over the complete acquisition interval.
    if e.calibration.valid_from_tai_ns > e.acquisition.start_tai_ns
        || e.calibration.valid_until_tai_ns < e.acquisition.end_tai_ns
        || e.acquisition.start_tai_ns > e.acquisition.end_tai_ns
    {
        return decision(Admission::Rejected, "none");
    }
    if e.calibration.channel_id != e.measurand.channel_id
        || e.calibration.measurand_id != e.measurand.measurand_id
        || e.calibration.unit != e.measurand.unit
        || e.measurand.unit != e.measurand.required_unit
    {
        return decision(Admission::Rejected, "none");
    }
    if e.calibration.issuer_status == "REVOKED" {
        return decision(Admission::Unauthorized, "none");
    }
    if e.calibration.issuer_status != "AUTHENTICATED" {
        return decision(Admission::Indeterminate, "none");
    }
    if !valid_digest(&e.calibration.certificate_digest)
        || e.calibration.range_lower > e.calibration.range_upper
        || !e.calibration.standard_uncertainty.is_finite()
        || e.calibration.standard_uncertainty < 0.0
    {
        return decision(Admission::Rejected, "none");
    }

    // Raw bytes and derived-data lineage are distinct from source authenticity.
    if e.raw_dataset.byte_count == 0
        || e.raw_dataset.artifact_path.trim().is_empty()
        || e.raw_dataset.digest_algorithm != "sha256"
        || !valid_digest(&e.raw_dataset.declared_digest)
    {
        return decision(Admission::Rejected, "none");
    }
    match e.raw_dataset.representation.as_str() {
        "RAW" => {
            if e.raw_dataset.preprocessing_pipeline_digest.is_some()
                || e.raw_dataset.raw_parent_artifact_id.is_some()
                || e.raw_dataset.raw_parent_path.is_some()
                || e.raw_dataset.raw_parent_digest.is_some()
                || e.raw_dataset.raw_parent_byte_count.is_some()
            {
                return decision(Admission::Rejected, "none");
            }
        }
        "PROCESSED" => {
            if !e
                .raw_dataset
                .preprocessing_pipeline_digest
                .as_deref()
                .is_some_and(valid_digest)
                || e.raw_dataset
                    .raw_parent_artifact_id
                    .as_deref()
                    .is_none_or(str::is_empty)
                || e.raw_dataset
                    .raw_parent_path
                    .as_deref()
                    .is_none_or(str::is_empty)
                || e.raw_dataset
                    .raw_parent_digest
                    .as_deref()
                    .is_none_or(|digest| !valid_digest(digest))
                || e.raw_dataset.raw_parent_byte_count.is_none_or(|count| count == 0)
            {
                return decision(Admission::Rejected, "none");
            }
        }
        _ => return decision(Admission::Rejected, "none"),
    }

    let sample_ids: Vec<&str> = e
        .acquisition
        .samples
        .iter()
        .map(|sample| sample.sample_id.as_str())
        .collect();
    let unique_sample_ids: BTreeSet<&str> = sample_ids.iter().copied().collect();
    if sample_ids.is_empty() || unique_sample_ids.len() != sample_ids.len() {
        return decision(Admission::Rejected, "none");
    }
    let raw_ids: BTreeSet<&str> = e
        .raw_dataset
        .sample_ids
        .iter()
        .map(String::as_str)
        .collect();
    if raw_ids.len() != e.raw_dataset.sample_ids.len() || raw_ids != unique_sample_ids {
        return decision(Admission::Rejected, "none");
    }

    let expected_packet_set: BTreeSet<u64> =
        e.acquisition.expected_packet_sequences.iter().copied().collect();
    let received_packet_set: BTreeSet<u64> =
        e.acquisition.received_packet_sequences.iter().copied().collect();
    if expected_packet_set.len() != e.acquisition.expected_packet_sequences.len()
        || received_packet_set.len() != e.acquisition.received_packet_sequences.len()
    {
        return decision(Admission::Rejected, "none");
    }
    if expected_packet_set != received_packet_set {
        return decision(Admission::Incomplete, "none");
    }
    let sample_sequences: BTreeSet<u64> = e
        .acquisition
        .samples
        .iter()
        .map(|sample| sample.sequence)
        .collect();
    if sample_sequences.len() != e.acquisition.samples.len() {
        return decision(Admission::Rejected, "none");
    }

    if e.acquisition
        .samples
        .windows(2)
        .any(|pair| pair[0].sequence >= pair[1].sequence)
        && e.acquisition
            .samples
            .iter()
            .any(|sample| !sample.sequence_authenticated)
    {
        return decision(Admission::Indeterminate, "none");
    }

    let mut ledger = BTreeMap::new();
    for item in &e.acquisition.quality_disposition_ledger {
        if ledger.insert(item.sample_id.as_str(), item.disposition.as_str()).is_some() {
            return decision(Admission::Rejected, "none");
        }
    }
    if ledger.keys().any(|sample_id| !unique_sample_ids.contains(sample_id)) {
        return decision(Admission::Rejected, "none");
    }
    for sample in &e.acquisition.samples {
        let Some(disposition) = ledger.get(sample.sample_id.as_str()) else {
            return decision(Admission::Incomplete, "none");
        };
        if sample.sample_id.trim().is_empty()
            || sample.unit.trim().is_empty()
            || sample.frame_id.trim().is_empty()
        {
            return decision(Admission::Rejected, "none");
        }
        if !matches!(
            sample.quality.as_str(),
            "VALID" | "SATURATED" | "INVALID" | "MISSING"
        ) {
            return decision(Admission::Rejected, "none");
        }
        if sample.unit != e.measurand.unit {
            return decision(Admission::Rejected, "none");
        }
        if sample.frame_id != e.measurand.reference_frame_id {
            return decision(Admission::Indeterminate, "none");
        }
        match sample.statistical_semantics.as_str() {
            "OBSERVED" => {
                if sample.value.is_none()
                    || sample.quality == "SATURATED"
                    || sample.censoring.r#type != "NONE"
                    || sample.censoring.limit.is_some()
                {
                    return decision(Admission::Rejected, "none");
                }
                let expected_disposition = match sample.quality.as_str() {
                    "VALID" => "ACCEPTED",
                    "INVALID" => "INVALID_EXCLUDED",
                    _ => return decision(Admission::Rejected, "none"),
                };
                if *disposition != expected_disposition {
                    return decision(Admission::Incomplete, "none");
                }
            }
            "MISSING" => {
                if sample.value.is_some()
                    || sample.quality != "MISSING"
                    || sample.censoring.r#type != "NONE"
                    || sample.censoring.limit.is_some()
                    || *disposition != "MISSING_DECLARED"
                {
                    return decision(Admission::Rejected, "none");
                }
            }
            "CENSORED" => {
                if !matches!(sample.quality.as_str(), "VALID" | "SATURATED")
                    || sample.value.is_some()
                    || !matches!(
                        sample.censoring.r#type.as_str(),
                        "LOWER_CENSORED" | "UPPER_CENSORED"
                    )
                    || sample.censoring.limit.is_none()
                    || sample.censoring.limit.is_some_and(|limit| !limit.is_finite())
                    || *disposition != "CENSORED_RETAINED"
                {
                    return decision(Admission::Rejected, "none");
                }
            }
            _ => return decision(Admission::Rejected, "none"),
        }
        if let Some(value) = sample.value {
            if value < e.calibration.range_lower || value > e.calibration.range_upper {
                return decision(Admission::Rejected, "none");
            }
        }
        if let Some(limit) = sample.censoring.limit {
            if limit < e.calibration.range_lower || limit > e.calibration.range_upper {
                return decision(Admission::Rejected, "none");
            }
        }
    }

    let covariance_sample_ids: Vec<&str> = e
        .uncertainty
        .covariance_sample_ids
        .iter()
        .map(String::as_str)
        .collect();
    let acquisition_sample_ids: Vec<&str> = e
        .acquisition
        .samples
        .iter()
        .map(|sample| sample.sample_id.as_str())
        .collect();
    if covariance_sample_ids != acquisition_sample_ids
        || !is_covariance_psd_2x2(&e.uncertainty.covariance)
        || !e.uncertainty.standard_uncertainty.is_finite()
        || e.uncertainty.standard_uncertainty < 0.0
    {
        return decision(Admission::Rejected, "none");
    }

    // Compose the actual AERO-WEFT evaluator. No timing result is trusted merely
    // because a caller serializes a "bounded" disposition into the evidence record.
    let temporal = match evaluate_temporal_assessment(&e.timing) {
        Ok(assessment) => assessment,
        Err(admission) => return decision(admission, "none"),
    };
    if temporal.acquisition_cycle_id != e.acquisition.acquisition_cycle_id
        || temporal.gaps.iter().any(|gap| {
            matches!(
                gap,
                aeroweift_sensor_time_evidence::TemporalGap::CalibrationProfileMissing
                    | aeroweift_sensor_time_evidence::TemporalGap::PreprocessingIdentityMissing
            )
        })
    {
        return decision(Admission::Indeterminate, "none");
    }

    match e.requested_claim.as_str() {
        "bounded_multisensor_fusion" => {
            if !matches!(
                e.timing.policy.evidence_class.as_str(),
                "INDEPENDENT_HARDWARE_BOUNDED" | "SHARED_CLOCK_BOUNDED"
            ) || temporal.disposition
                != aeroweift_sensor_time_evidence::TemporalDisposition::BoundedFusionTimeEligible
                || temporal.sensor_ids.len() < 2
                || temporal.modality_count < 2
                || temporal.maximum_pairwise_skew_ns.is_none_or(|skew| {
                    skew > u128::from(e.timing.policy.maximum_pairwise_skew_ns)
                })
            {
                return decision(Admission::Indeterminate, "none");
            }
        }
        "per_cycle_association" => {
            if e.timing.policy.evidence_class != "SOFTWARE_CYCLE_ASSOCIATED"
                || temporal.disposition
                    != aeroweift_sensor_time_evidence::TemporalDisposition::PerCycleAssociationOnly
            {
                return decision(Admission::Indeterminate, "none");
            }
        }
        "modality_specific_only" => {
            if e.timing.policy.evidence_class != "ORDER_ONLY_OR_UNKNOWN"
                || temporal.disposition
                    != aeroweift_sensor_time_evidence::TemporalDisposition::ModalitySpecificOnly
                || !temporal
                    .gaps
                    .contains(&aeroweift_sensor_time_evidence::TemporalGap::TimeRelationUnknown)
            {
                return decision(Admission::Indeterminate, "none");
            }
        }
        "partial_observation_with_exclusions" => {
            if !matches!(
                temporal.disposition,
                aeroweift_sensor_time_evidence::TemporalDisposition::BoundedFusionTimeEligible
            ) || temporal.sensor_ids.len() < 2
                || temporal.modality_count < 2
            {
                return decision(Admission::Indeterminate, "none");
            }
            if !e.acquisition.samples.iter().any(|sample| sample.quality == "SATURATED") {
                return decision(Admission::Rejected, "none");
            }
        }
        _ => return decision(Admission::Rejected, "none"),
    }

    if !e.model.within_validity_domain {
        return decision(Admission::Indeterminate, "none");
    }
    if !e.model.preregistered_before_holdout
        || !valid_digest(&e.model.prediction_digest)
    {
        return decision(Admission::Rejected, "none");
    }

    if e.test_execution.execution_state != "COMPLETED" {
        return decision(Admission::Rejected, "none");
    }
    match e.test_execution.reported_result.as_str() {
        "PASS" => {}
        "FAIL" => return decision(Admission::Rejected, "none"),
        _ => return decision(Admission::Indeterminate, "none"),
    }

    if e.anomalies.iter().any(|anomaly| {
        anomaly.anomaly_id.trim().is_empty()
            || !matches!(anomaly.severity.as_str(), "LOW" | "MEDIUM" | "HIGH" | "CRITICAL")
            || !matches!(anomaly.status.as_str(), "OPEN" | "CLOSED" | "ACCEPTED_DEVIATION")
    }) {
        return decision(Admission::Rejected, "none");
    }
    if e.anomalies
        .iter()
        .any(|anomaly| anomaly.severity == "CRITICAL" && anomaly.status == "OPEN")
    {
        return decision(Admission::Blocked, "none");
    }

    if e.authority.issuer_id != e.calibration.issuer_id {
        return decision(Admission::Unauthorized, "none");
    }
    if e.authority.status == "REVOKED"
        && e.authority
            .revoked_at_tai_ns
            .is_some_and(|revoked| revoked <= e.authority.evaluation_tai_ns)
    {
        return decision(Admission::Unauthorized, "none");
    }
    if e.authority.status != "ACTIVE" {
        return decision(Admission::Indeterminate, "none");
    }

    if e.replay.source_article_serial != e.article.serial
        || e.replay.target_article_serial != e.article.serial
        || e.replay.source_article_revision != e.article.revision
        || e.replay.target_article_revision != e.article.revision
        || e.replay.source_configuration_id != e.configuration.configuration_id
        || e.replay.target_configuration_id != e.configuration.configuration_id
    {
        return decision(Admission::Stale, "none");
    }

    decision(Admission::Accepted, match e.requested_claim.as_str() {
        "bounded_multisensor_fusion" => "bounded_multisensor_fusion",
        "per_cycle_association" => "per_cycle_association",
        "modality_specific_only" => "modality_specific_only",
        "partial_observation_with_exclusions" => "partial_observation_with_exclusions",
        _ => "none",
    })
}

fn pointer_tokens(pointer: &str) -> Result<Vec<String>, String> {
    if !pointer.starts_with('/') {
        return Err(format!("JSON pointer must start with '/': {pointer}"));
    }
    pointer
        .split('/')
        .skip(1)
        .map(|part| {
            let mut decoded = String::new();
            let mut chars = part.chars();
            while let Some(ch) = chars.next() {
                if ch == '~' {
                    match chars.next() {
                        Some('0') => decoded.push('~'),
                        Some('1') => decoded.push('/'),
                        _ => return Err(format!("invalid JSON pointer escape in {pointer}")),
                    }
                } else {
                    decoded.push(ch);
                }
            }
            Ok(decoded)
        })
        .collect()
}

fn descend_mut<'a>(value: &'a mut Value, token: &str) -> Result<&'a mut Value, String> {
    match value {
        Value::Object(map) => map
            .get_mut(token)
            .ok_or_else(|| format!("JSON pointer object member missing: {token}")),
        Value::Array(items) => {
            let index = token
                .parse::<usize>()
                .map_err(|_| format!("invalid JSON pointer array index: {token}"))?;
            items
                .get_mut(index)
                .ok_or_else(|| format!("JSON pointer array index out of range: {index}"))
        }
        _ => Err(format!("JSON pointer traverses a scalar at {token}")),
    }
}

fn apply_patch(root: &mut Value, patch: &Mutation) -> Result<(), String> {
    let tokens = pointer_tokens(&patch.path)?;
    let (leaf, parents) = tokens
        .split_last()
        .ok_or_else(|| "root replacement is not supported".to_owned())?;
    let mut parent = root;
    for token in parents {
        parent = descend_mut(parent, token)?;
    }
    match parent {
        Value::Object(map) => match patch.op.as_str() {
            "add" => {
                map.insert(leaf.clone(), patch.value.clone());
            }
            "replace" => {
                if !map.contains_key(leaf) {
                    return Err(format!("replace path does not exist: {}", patch.path));
                }
                map.insert(leaf.clone(), patch.value.clone());
            }
            "remove" => {
                if map.remove(leaf).is_none() {
                    return Err(format!("remove path does not exist: {}", patch.path));
                }
            }
            other => return Err(format!("unsupported JSON Patch operation: {other}")),
        },
        Value::Array(items) => match patch.op.as_str() {
            "add" if leaf == "-" => items.push(patch.value.clone()),
            "add" => {
                let index = leaf.parse::<usize>().map_err(|_| "invalid array index".to_owned())?;
                if index > items.len() {
                    return Err(format!("array insertion index out of range: {index}"));
                }
                items.insert(index, patch.value.clone());
            }
            "replace" => {
                let index = leaf.parse::<usize>().map_err(|_| "invalid array index".to_owned())?;
                let slot = items
                    .get_mut(index)
                    .ok_or_else(|| format!("array replacement index out of range: {index}"))?;
                *slot = patch.value.clone();
            }
            "remove" => {
                let index = leaf.parse::<usize>().map_err(|_| "invalid array index".to_owned())?;
                if index >= items.len() {
                    return Err(format!("array removal index out of range: {index}"));
                }
                items.remove(index);
            }
            other => return Err(format!("unsupported JSON Patch operation: {other}")),
        },
        _ => return Err(format!("JSON Patch parent is not a container: {}", patch.path)),
    }
    Ok(())
}

fn apply_mutations(
    base: &EvidenceRecord,
    mutations: &[Mutation],
) -> Result<EvidenceRecord, String> {
    let mut value = serde_json::to_value(base).map_err(|error| error.to_string())?;
    for mutation in mutations {
        apply_patch(&mut value, mutation)?;
    }
    serde_json::from_value(value).map_err(|error| format!("strict evidence decode failed: {error}"))
}

fn check_corpus(corpus: &Corpus) -> Result<(), String> {
    if corpus.corpus_id != CORPUS_SCHEMA
        || corpus.version != CORPUS_VERSION
        || corpus.evidence_class != "SYNTHETIC_ONLY"
        || corpus.claim_ceiling != CLAIM_CEILING
        || !corpus.hash_semantics.contains("sentinel")
        || !corpus.mutation_semantics.contains("RFC 6902")
        || corpus.schema_uri.is_empty()
    {
        return Err("corpus identity or synthetic-only claim ceiling mismatch".to_owned());
    }
    if corpus.cases.len() != 46 {
        return Err(format!("expected exactly 46 frozen cases, found {}", corpus.cases.len()));
    }
    let positive_count = corpus
        .cases
        .iter()
        .filter(|case| case.kind == CaseKind::PositiveControl)
        .count();
    let negative_count = corpus
        .cases
        .iter()
        .filter(|case| case.kind == CaseKind::NegativeControl)
        .count();
    if positive_count != 7 || negative_count != 39 {
        return Err(format!(
            concat!(
                "expected 7 positive and 39 negative controls, found ",
                "{positive_count} and {negative_count}"
            )
        ));
    }
    let mut ids = BTreeSet::new();
    for case in &corpus.cases {
        if !ids.insert(case.case_id.as_str()) {
            return Err(format!("duplicate case id: {}", case.case_id));
        }
        if case.rationale.trim().is_empty() {
            return Err(format!("case rationale missing: {}", case.case_id));
        }
        if !corpus.base_fixtures.contains_key(&case.base_fixture) {
            return Err(format!("base fixture missing for {}", case.case_id));
        }
        match case.kind {
            CaseKind::PositiveControl if case.expected.admission != Admission::Accepted => {
                return Err(format!("positive control is not expected ACCEPTED: {}", case.case_id));
            }
            CaseKind::NegativeControl if case.expected.admission == Admission::Accepted => {
                return Err(format!("negative control may not expect ACCEPTED: {}", case.case_id));
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_orbital_invalidation_owner() -> Result<(), String> {
    let corpus: orbital_assurance_bundle_bench::invalidation::Corpus =
        serde_json::from_str(EMBEDDED_INVALIDATION_CORPUS)
            .map_err(|error| format!("orbital invalidation corpus decode failed: {error}"))?;
    let evaluation = orbital_assurance_bundle_bench::invalidation::evaluate(&corpus)?;
    if evaluation.result != "pass"
        || evaluation.authority_granted
        || evaluation.summary.expected_result_mismatches != 0
        || evaluation.summary.authority_grants != 0
    {
        return Err("orbital assurance invalidation owner did not match its frozen oracle".to_owned());
    }
    Ok(())
}

fn run_corpus(
    corpus_bytes: &[u8],
    source_commit: String,
    artifact_root: &Path,
) -> Result<(Receipt, bool), String> {
    check_orbital_invalidation_owner()?;
    let corpus_sha256 = format!("{:x}", Sha256::digest(corpus_bytes));
    let corpus: Corpus = serde_json::from_slice(corpus_bytes)
        .map_err(|error| format!("corpus JSON decode failed: {error}"))?;
    check_corpus(&corpus)?;

    let mut results = Vec::with_capacity(corpus.cases.len());
    let mut positive_controls = 0usize;
    let mut negative_controls = 0usize;
    let mut matched_cases = 0usize;

    for case in &corpus.cases {
        match case.kind {
            CaseKind::PositiveControl => positive_controls += 1,
            CaseKind::NegativeControl => negative_controls += 1,
        }
        let base = corpus
            .base_fixtures
            .get(&case.base_fixture)
            .ok_or_else(|| format!("missing fixture {}", case.base_fixture))?;
        let fixture = apply_mutations(base, &case.mutations)
            .map_err(|error| format!("{} mutation error: {error}", case.case_id))?;
        let actual = evaluate_with_artifacts(&fixture, artifact_root);
        let matched = actual.admission == case.expected.admission
            && actual.allowed_claim == case.expected.allowed_claim;
        if matched {
            matched_cases += 1;
        }
        results.push(CaseReceipt {
            case_id: case.case_id.clone(),
            kind: case.kind,
            expected_admission: case.expected.admission,
            actual_admission: actual.admission,
            expected_allowed_claim: case.expected.allowed_claim.clone(),
            actual_allowed_claim: actual.allowed_claim.to_owned(),
            expected_result_matched: matched,
        });
    }

    let mismatched_cases = results.len() - matched_cases;
    let receipt = Receipt {
        result: if mismatched_cases == 0 { "PASS" } else { "FAIL" }.to_owned(),
        evidence_class: corpus.evidence_class,
        claim_ceiling: corpus.claim_ceiling,
        authority_granted: false,
        source_commit,
        corpus_id: corpus.corpus_id,
        corpus_version: corpus.version,
        corpus_sha256,
        case_count: results.len(),
        positive_controls,
        negative_controls,
        matched_cases,
        mismatched_cases,
        cases: results,
    };
    Ok((receipt, mismatched_cases == 0))
}

fn parse_args() -> Result<(String, PathBuf, PathBuf), String> {
    let mut args = env::args().skip(1);
    let mut source_commit = None;
    let mut corpus_path = PathBuf::from(DEFAULT_CORPUS);
    let mut artifact_root = PathBuf::from(".");
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--source-commit" => {
                source_commit = Some(
                    args.next()
                        .ok_or_else(|| "--source-commit needs a 40-hex SHA".to_owned())?,
                );
            }
            "--corpus" => {
                corpus_path = PathBuf::from(
                    args.next()
                        .ok_or_else(|| "--corpus needs a path".to_owned())?,
                );
            }
            "--artifact-root" => {
                artifact_root = PathBuf::from(
                    args.next()
                        .ok_or_else(|| "--artifact-root needs a path".to_owned())?,
                );
            }
            "--help" | "-h" => {
                return Err(
                    concat!(
                        "usage: lapd-observation-assurance-bench --source-commit <40-hex-sha>",
                        " [--corpus <path>] [--artifact-root <directory>]"
                    )
                        .to_owned(),
                );
            }
            unknown => return Err(format!("unknown argument: {unknown}")),
        }
    }
    let source_commit = source_commit
        .ok_or_else(|| "--source-commit is required".to_owned())?;
    if !valid_hex(&source_commit, 40) {
        return Err("--source-commit must be exactly 40 hexadecimal characters".to_owned());
    }
    Ok((source_commit.to_ascii_lowercase(), corpus_path, artifact_root))
}

fn main() {
    let (source_commit, corpus_path, artifact_root) = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let corpus_bytes = match fs::read(&corpus_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("cannot read corpus {}: {error}", corpus_path.display());
            std::process::exit(2);
        }
    };
    match run_corpus(&corpus_bytes, source_commit, &artifact_root) {
        Ok((receipt, passed)) => {
            match serde_json::to_string_pretty(&receipt) {
                Ok(serialized) => println!("{serialized}"),
                Err(error) => {
                    eprintln!("cannot serialize receipt: {error}");
                    std::process::exit(2);
                }
            }
            if !passed {
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("LAPD corpus rejected: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn embedded() -> Corpus {
        serde_json::from_str(EMBEDDED_CORPUS).expect("embedded LAPD corpus must decode")
    }

    fn test_artifact_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository artifact root must resolve")
    }

    #[test]
    fn existing_orbital_assurance_invalidation_owner_replays_without_authority() {
        check_orbital_invalidation_owner()
            .expect("existing invalidation owner must pass its independent frozen corpus");
    }

    #[test]
    fn frozen_corpus_matches_all_independent_expected_dispositions() {
        let corpus = embedded();
        check_corpus(&corpus).expect("corpus identity and controls must be valid");
        let mut matched = 0usize;
        for case in &corpus.cases {
            let base = corpus
                .base_fixtures
                .get(&case.base_fixture)
                .expect("fixture reference must resolve");
            let fixture = apply_mutations(base, &case.mutations)
                .expect("every mutation path must resolve");
            let actual = evaluate_with_artifacts(&fixture, &test_artifact_root());
            assert_eq!(
                actual.admission, case.expected.admission,
                "{}: {}",
                case.case_id, case.rationale
            );
            assert_eq!(
                actual.allowed_claim, case.expected.allowed_claim,
                "{}: claim ceiling mismatch",
                case.case_id
            );
            matched += 1;
        }
        assert_eq!(matched, 40);
    }

    #[test]
    fn positive_controls_never_exceed_their_declared_claim_ceiling() {
        let corpus = embedded();
        for case in corpus.cases.iter().filter(|case| case.kind == CaseKind::PositiveControl) {
            let base = &corpus.base_fixtures[&case.base_fixture];
            let fixture = apply_mutations(base, &case.mutations).expect("mutation must apply");
            let actual = evaluate_with_artifacts(&fixture, &test_artifact_root());
            assert_eq!(actual.admission, Admission::Accepted, "{}", case.case_id);
            assert_eq!(actual.allowed_claim, case.expected.allowed_claim, "{}", case.case_id);
        }
    }

    #[test]
    fn malformed_identity_quality_and_duplicate_sequences_fail_closed() {
        let corpus = embedded();
        let base = &corpus.base_fixtures["BASE-VALID-001"];

        let mut empty_identity = base.clone();
        empty_identity.article.article_id.clear();
        assert_eq!(
            evaluate_with_artifacts(&empty_identity, &test_artifact_root()).admission,
            Admission::Rejected,
            "empty identity"
        );

        let mut unknown_quality = base.clone();
        unknown_quality.acquisition.samples[0].quality = "UNRECOGNIZED".to_owned();
        assert_eq!(
            evaluate_with_artifacts(&unknown_quality, &test_artifact_root()).admission,
            Admission::Rejected,
            "unknown quality"
        );

        let mut duplicate_packet = base.clone();
        duplicate_packet.acquisition.expected_packet_sequences.push(2);
        duplicate_packet.acquisition.received_packet_sequences.push(2);
        assert_eq!(
            evaluate_with_artifacts(&duplicate_packet, &test_artifact_root()).admission,
            Admission::Rejected,
            "duplicate packet"
        );

        let mut duplicate_sample_sequence = base.clone();
        duplicate_sample_sequence.acquisition.samples[1].sequence = 1;
        assert_eq!(
            evaluate_with_artifacts(&duplicate_sample_sequence, &test_artifact_root()).admission,
            Admission::Rejected,
            "duplicate sample sequence"
        );
    }

    #[test]
    fn article_uncertainty_and_test_execution_digests_are_bound() {
        let corpus = embedded();
        for case_id in ["NEG-001", "NEG-017", "NEG-020", "NEG-021"] {
            let case = corpus
                .cases
                .iter()
                .find(|case| case.case_id == case_id)
                .expect("source-binding negative control exists");
            let base = &corpus.base_fixtures[&case.base_fixture];
            let fixture = apply_mutations(base, &case.mutations)
                .expect("source-binding mutation applies");
            assert_eq!(
                evaluate_with_artifacts(&fixture, &test_artifact_root()).admission,
                Admission::Rejected,
                "{case_id} must fail at the typed source-digest binding"
            );
        }

        let base = &corpus.base_fixtures["BASE-VALID-001"];
        let mut changed_environment = base.clone();
        changed_environment.test_execution.environment_digest = "f".repeat(64);
        assert_eq!(
            evaluate_with_artifacts(&changed_environment, &test_artifact_root()).admission,
            Admission::Rejected,
            "changed test environment must not reuse the prior execution evidence"
        );

        let mut changed_procedure_id = base.clone();
        changed_procedure_id.test_execution.procedure_id = "TEST-PROCEDURE-OTHER".to_owned();
        assert_eq!(
            evaluate_with_artifacts(&changed_procedure_id, &test_artifact_root()).admission,
            Admission::Rejected,
            "changed test procedure identity must invalidate the source binding"
        );
    }

    #[test]
    fn covariance_order_and_anomaly_metadata_are_bound() {
        let corpus = embedded();
        let base = &corpus.base_fixtures["BASE-VALID-001"];

        let mut wrong_covariance_order = base.clone();
        wrong_covariance_order.uncertainty.covariance_sample_ids.reverse();
        assert_eq!(
            evaluate_with_artifacts(&wrong_covariance_order, &test_artifact_root()).admission,
            Admission::Rejected,
            "covariance order"
        );

        let mut malformed_anomaly = base.clone();
        malformed_anomaly.anomalies.push(Anomaly {
            anomaly_id: String::new(),
            severity: "CRITICAL".to_owned(),
            status: "OPEN".to_owned(),
        });
        assert_eq!(
            evaluate_with_artifacts(&malformed_anomaly, &test_artifact_root()).admission,
            Admission::Rejected,
            "anomaly metadata"
        );
    }

    #[test]
    fn saturation_is_retained_as_censored_evidence() {
        let corpus = embedded();
        let case = corpus.cases.iter().find(|case| case.case_id == "POS-005")
            .expect("saturation positive control exists");
        let base = &corpus.base_fixtures[&case.base_fixture];
        let fixture = apply_mutations(base, &case.mutations).expect("saturation mutation applies");
        let sample = &fixture.acquisition.samples[1];
        assert_eq!(sample.quality, "SATURATED");
        assert_eq!(sample.statistical_semantics, "CENSORED");
        assert_eq!(sample.censoring.r#type, "UPPER_CENSORED");
        assert_eq!(
            evaluate_with_artifacts(&fixture, &test_artifact_root()).admission,
            Admission::Accepted
        );
    }

    #[test]
    fn partial_observation_claim_also_requires_two_distinct_modalities() {
        let corpus = embedded();
        let case = corpus
            .cases
            .iter()
            .find(|case| case.case_id == "POS-005")
            .expect("partial observation positive control exists");
        let base = &corpus.base_fixtures[&case.base_fixture];
        let mut fixture = apply_mutations(base, &case.mutations)
            .expect("partial observation mutations apply");
        fixture.timing.sensor_captures[1].modality =
            fixture.timing.sensor_captures[0].modality;
        assert_eq!(
            evaluate_with_artifacts(&fixture, &test_artifact_root()).admission,
            Admission::Indeterminate
        );
    }

    #[test]
    fn temporal_policy_digest_covers_all_policy_fields() {
        let corpus = embedded();
        let base = &corpus.base_fixtures["BASE-VALID-001"];
        let mut changed = base.clone();
        changed.timing.policy.maximum_pairwise_skew_ns += 1;
        assert_eq!(
            evaluate_with_artifacts(&changed, &test_artifact_root()).admission,
            Admission::Indeterminate
        );
    }

    #[test]
    fn bounded_fusion_requires_two_distinct_sensor_modalities() {
        let corpus = embedded();
        let base = &corpus.base_fixtures["BASE-VALID-001"];
        let mut same_modality = base.clone();
        same_modality.timing.sensor_captures[1].modality =
            same_modality.timing.sensor_captures[0].modality.clone();
        assert_eq!(
            evaluate_with_artifacts(&same_modality, &test_artifact_root()).admission,
            Admission::Indeterminate
        );
    }

    #[test]
    fn raw_artifact_bytes_parent_lineage_and_path_confinement_are_verified() {
        let corpus = embedded();
        let base = &corpus.base_fixtures["BASE-VALID-001"];
        let artifact_root = test_artifact_root();

        assert!(verify_raw_artifacts(base, &artifact_root).is_ok());
        assert_eq!(
            evaluate_with_artifacts(base, &artifact_root).admission,
            Admission::Accepted
        );

        let mut corrupted_digest = base.clone();
        corrupted_digest.raw_dataset.declared_digest = "7".repeat(64);
        assert_eq!(
            evaluate_with_artifacts(&corrupted_digest, &artifact_root).admission,
            Admission::Rejected
        );

        let processed_case = corpus
            .cases
            .iter()
            .find(|case| case.case_id == "POS-006")
            .expect("processed positive control exists");
        let processed = apply_mutations(
            base,
            &processed_case.mutations,
        )
        .expect("processed artifact mutations apply");
        assert!(verify_raw_artifacts(&processed, &artifact_root).is_ok());
        assert_eq!(
            evaluate_with_artifacts(&processed, &artifact_root).admission,
            Admission::Accepted
        );

        let mut mismatched_projection = base.clone();
        mismatched_projection.acquisition.samples[0].value = Some(99.0);
        assert_eq!(
            evaluate_with_artifacts(&mismatched_projection, &artifact_root).admission,
            Admission::Rejected
        );

        let mut bad_parent = processed.clone();
        bad_parent.raw_dataset.raw_parent_digest = Some("7".repeat(64));
        assert_eq!(
            evaluate_with_artifacts(&bad_parent, &artifact_root).admission,
            Admission::Rejected
        );

        let mut traversal = base.clone();
        traversal.raw_dataset.artifact_path = "../Cargo.toml".to_owned();
        assert!(
            verify_raw_artifacts(&traversal, &artifact_root).is_err(),
            "path traversal must not escape the artifact root"
        );
    }

    #[test]
    fn malformed_or_unknown_fields_fail_closed() {
        let corpus = embedded();
        let base = &corpus.base_fixtures["BASE-VALID-001"];
        let mut contaminated =
            serde_json::to_value(base).expect("serialize typed fixture");
        contaminated["unexpected_authority"] = Value::Bool(true);
        assert!(
            serde_json::from_value::<EvidenceRecord>(contaminated).is_err(),
            "unknown evidence fields must not be silently ignored"
        );
    }
}
