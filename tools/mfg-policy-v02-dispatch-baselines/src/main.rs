use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

const FRAME_SCHEMA_JSON: &str =
    include_str!("../../../schemas/manufacturing/mfg_policy_v02_decision_frame.schema.json");
const PROPOSAL_SCHEMA_JSON: &str =
    include_str!("../../../schemas/manufacturing/mfg_policy_v02_action_proposal.schema.json");
const SNAPSHOT_SCHEMA_JSON: &str = include_str!(
    "../../../schemas/manufacturing/mfg_policy_v02_operational_state_snapshot.schema.json"
);

const BENCHMARK_ID: &str = "MFG-POLICY-V02-CHALLENGE-001";
const PROPOSAL_SCHEMA_ID: &str =
    "https://luminousdynamics.io/schemas/mfg-policy-v0.2-action-proposal";
const OUTPUT_SCHEMA_ID: &str =
    "https://luminousdynamics.io/schemas/mfg-policy-v0.2-dispatch-ranking";
const CLAIM_CEILING: &str = "Synthetic dispatch-candidate ranking only; proposals remain untrusted and require independent action admission. No schedule feasibility, optimality, production authority, physical acceptance, industrial performance or SOTA superiority claim.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    Spt,
    Edd,
    LeastSlack,
    MostWorkRemaining,
    CriticalRatio,
    ScarcityFirst,
    SetupAware,
    ValueDensity,
}

impl Policy {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "spt" => Ok(Self::Spt),
            "edd" => Ok(Self::Edd),
            "least-slack" => Ok(Self::LeastSlack),
            "most-work-remaining" => Ok(Self::MostWorkRemaining),
            "critical-ratio" => Ok(Self::CriticalRatio),
            "scarcity-first" => Ok(Self::ScarcityFirst),
            "setup-aware" => Ok(Self::SetupAware),
            "value-density" => Ok(Self::ValueDensity),
            _ => Err(format!("unsupported_policy:{value}")),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Spt => "SPT",
            Self::Edd => "EDD",
            Self::LeastSlack => "LEAST_SLACK",
            Self::MostWorkRemaining => "MOST_WORK_REMAINING",
            Self::CriticalRatio => "CRITICAL_RATIO",
            Self::ScarcityFirst => "SCARCITY_FIRST",
            Self::SetupAware => "SETUP_AWARE",
            Self::ValueDensity => "VALUE_DENSITY",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct Proposal {
    schema_id: &'static str,
    benchmark_id: &'static str,
    case_id: String,
    decision_epoch: u64,
    decision_frame_digest: String,
    operation_id: String,
    resource_id: String,
    action_kind: String,
    inspection_method_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct RankedCandidate {
    rank: usize,
    primary_score: i64,
    secondary_score: i64,
    job_id: String,
    due_epoch: u64,
    job_value_units: u64,
    remaining_job_work_ticks: u64,
    estimated_processing_ticks: u64,
    setup_duration_ticks: u64,
    operation_id: String,
    resource_id: String,
    action_kind: String,
    proposal: Proposal,
}

#[derive(Debug, Clone, Serialize)]
struct RankingOutput {
    schema_id: &'static str,
    benchmark_id: &'static str,
    case_id: String,
    decision_epoch: u64,
    policy_id: &'static str,
    candidate_count: usize,
    candidates: Vec<RankedCandidate>,
    claim_ceiling: &'static str,
}

#[derive(Debug, Clone)]
struct LiveOperation {
    status: String,
    remaining_processing_ticks: u64,
    committed_resource_id: Option<String>,
}

#[derive(Debug, Clone)]
struct LiveResource {
    current_setup_family: String,
    active_operation_id: Option<String>,
    availability_status: String,
    capacity_units_total: u64,
    capacity_units_used: u64,
    capacity_units_remaining: u64,
}

#[derive(Debug, Clone)]
struct LiveState {
    operations: BTreeMap<String, LiveOperation>,
    resources: BTreeMap<String, LiveResource>,
    inspection_capacity_remaining: u64,
}

#[derive(Debug, Clone)]
struct VisibleEvidence {
    qualifications: BTreeMap<(String, String), String>,
    availability: BTreeMap<String, String>,
    inspection_capacity_override: Option<u64>,
    event_ids: BTreeSet<String>,
}

#[derive(Debug, Clone)]
struct CandidateDraft {
    job_id: String,
    due_epoch: u64,
    job_value_units: u64,
    tardiness_penalty_per_epoch: u64,
    unserved_penalty_units: u64,
    remaining_job_work_ticks: u64,
    processing_ticks: u64,
    setup_ticks: u64,
    operation_id: String,
    resource_id: String,
    action_kind: String,
    inspection_method_id: Option<String>,
    viable_resource_count: usize,
}

fn fail(message: impl Into<String>) -> String {
    message.into()
}

fn required_string<'a>(value: &'a Value, key: &str, context: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|item| !item.trim().is_empty())
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn required_u64(value: &Value, key: &str, context: &str) -> Result<u64, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn required_array<'a>(value: &'a Value, key: &str, context: &str) -> Result<&'a Vec<Value>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn digest_value(value: &Value) -> Result<String, String> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| fail(format!("canonical_json_serialize:{error}")))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn validate_schema(instance: &Value, schema_source: &str, label: &str) -> Result<(), String> {
    let schema: Value = serde_json::from_str(schema_source)
        .map_err(|error| fail(format!("{label}_schema_json:{error}")))?;
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .map_err(|error| fail(format!("{label}_schema_compile:{error}")))?;
    validator
        .validate(instance)
        .map_err(|error| fail(format!("{label}_schema_validation:{error}")))
}

fn static_case(frame: &Value) -> Result<&Value, String> {
    frame
        .get("static_case")
        .ok_or_else(|| fail("decision_frame_static_case_missing"))
}

fn index_operations(
    case: &Value,
) -> Result<BTreeMap<String, (String, Value)>, String> {
    let mut operations = BTreeMap::new();
    let mut job_ids = BTreeSet::new();
    for job in required_array(case, "jobs", "static_case")? {
        let job_id = required_string(job, "job_id", "job")?.to_string();
        if !job_ids.insert(job_id.clone()) {
            return Err(fail("job_id_duplicate"));
        }
        for operation in required_array(job, "operations", "job")? {
            let operation_id = required_string(operation, "operation_id", "operation")?;
            if operations
                .insert(operation_id.to_string(), (job_id.clone(), operation.clone()))
                .is_some()
            {
                return Err(fail("operation_id_duplicate"));
            }
        }
    }
    Ok(operations)
}

fn index_jobs(case: &Value) -> Result<BTreeMap<String, Value>, String> {
    let mut jobs = BTreeMap::new();
    for job in required_array(case, "jobs", "static_case")? {
        let job_id = required_string(job, "job_id", "job")?.to_string();
        if jobs.insert(job_id, job.clone()).is_some() {
            return Err(fail("job_id_duplicate"));
        }
    }
    Ok(jobs)
}

fn index_resources(case: &Value) -> Result<BTreeMap<String, Value>, String> {
    let mut resources = BTreeMap::new();
    for resource in required_array(case, "resources", "static_case")? {
        let resource_id = required_string(resource, "resource_id", "resource")?.to_string();
        if resources.insert(resource_id, resource.clone()).is_some() {
            return Err(fail("resource_id_duplicate"));
        }
    }
    Ok(resources)
}

fn visible_evidence(
    frame: &Value,
    resources: &BTreeMap<String, Value>,
) -> Result<VisibleEvidence, String> {
    let epoch = required_u64(frame, "decision_epoch", "decision_frame")?;
    let mut qualifications = BTreeMap::new();
    let mut availability = BTreeMap::new();
    let mut event_ids = BTreeSet::new();

    for (resource_id, resource) in resources {
        availability.insert(resource_id.clone(), "AVAILABLE".to_string());
        for qualification in required_array(resource, "initial_qualifications", "resource")? {
            let family = required_string(qualification, "process_family", "qualification")?;
            let disposition = required_string(qualification, "disposition", "qualification")?;
            let receipt = required_string(qualification, "evidence_receipt_id", "qualification")?;
            if !["ADMISSIBLE", "UNKNOWN", "BLOCKED"].contains(&disposition)
                || !event_ids.insert(receipt.to_string())
                || qualifications
                    .insert(
                        (resource_id.clone(), family.to_string()),
                        disposition.to_string(),
                    )
                    .is_some()
            {
                return Err(fail("initial_qualification_duplicate_or_invalid"));
            }
        }
    }

    let history = required_array(frame, "observable_history", "decision_frame")?;
    if history.len() as u64 != epoch + 1 {
        return Err(fail("observable_history_prefix_length_mismatch"));
    }
    let mut inspection_capacity_override = None;
    for (expected_epoch, observation) in history.iter().enumerate() {
        if required_u64(observation, "epoch", "observation")? != expected_epoch as u64 {
            return Err(fail("observable_history_epoch_order_invalid"));
        }
        for event in required_array(observation, "resource_events", "observation")? {
            let event_id = required_string(event, "source_event_id", "resource_event")?;
            let resource_id = required_string(event, "resource_id", "resource_event")?;
            let kind = required_string(event, "kind", "resource_event")?;
            let occurred = required_u64(event, "occurred_at_epoch", "resource_event")?;
            let observed = required_u64(event, "observed_at_epoch", "resource_event")?;
            if !event_ids.insert(event_id.to_string())
                || !resources.contains_key(resource_id)
                || observed != expected_epoch as u64
                || occurred > observed
            {
                return Err(fail("resource_event_identity_or_chronology_invalid"));
            }
            match kind {
                "FAILED" => {
                    availability.insert(resource_id.to_string(), "FAILED".to_string());
                }
                "RESTORED" => {
                    availability.insert(resource_id.to_string(), "AVAILABLE".to_string());
                }
                _ => return Err(fail("resource_event_kind_invalid")),
            }
        }
        for update in required_array(observation, "qualification_updates", "observation")? {
            let receipt = required_string(update, "evidence_receipt_id", "qualification_update")?;
            let resource_id = required_string(update, "resource_id", "qualification_update")?;
            let family = required_string(update, "process_family", "qualification_update")?;
            let previous = required_string(update, "previous_disposition", "qualification_update")?;
            let next = required_string(update, "new_disposition", "qualification_update")?;
            let occurred = required_u64(update, "occurred_at_epoch", "qualification_update")?;
            let observed = required_u64(update, "observed_at_epoch", "qualification_update")?;
            if !event_ids.insert(receipt.to_string())
                || observed != expected_epoch as u64
                || occurred > observed
                || !["ADMISSIBLE", "UNKNOWN", "BLOCKED"].contains(&previous)
                || !["ADMISSIBLE", "UNKNOWN", "BLOCKED"].contains(&next)
                || previous == next
            {
                return Err(fail("qualification_update_identity_or_chronology_invalid"));
            }
            let state = qualifications
                .get_mut(&(resource_id.to_string(), family.to_string()))
                .ok_or_else(|| fail("qualification_update_prior_state_missing"))?;
            if state != previous {
                return Err(fail("qualification_update_prior_state_mismatch"));
            }
            *state = next.to_string();
        }
        for event in required_array(
            observation,
            "inspection_capacity_events",
            "observation",
        )? {
            let event_id = required_string(event, "source_event_id", "inspection_event")?;
            let station_id = required_string(event, "station_id", "inspection_event")?;
            let occurred = required_u64(event, "occurred_at_epoch", "inspection_event")?;
            let observed = required_u64(event, "observed_at_epoch", "inspection_event")?;
            let capacity = required_u64(event, "available_capacity_units", "inspection_event")?;
            if !event_ids.insert(event_id.to_string())
                || observed != expected_epoch as u64
                || occurred > observed
                || frame
                    .get("static_case")
                    .and_then(|item| item.get("inspection_station"))
                    .and_then(|item| item.get("station_id"))
                    .and_then(Value::as_str)
                    != Some(station_id)
            {
                return Err(fail("inspection_event_identity_or_chronology_invalid"));
            }
            if expected_epoch as u64 == epoch {
                inspection_capacity_override = Some(capacity);
            }
        }
    }
    Ok(VisibleEvidence {
        qualifications,
        availability,
        inspection_capacity_override,
        event_ids,
    })
}

fn initial_live_state(
    frame: &Value,
    case: &Value,
    resources: &BTreeMap<String, Value>,
    operations: &BTreeMap<String, (String, Value)>,
    evidence: &VisibleEvidence,
) -> Result<LiveState, String> {
    let epoch = required_u64(frame, "decision_epoch", "decision_frame")?;
    let mut operation_states = BTreeMap::new();
    let mut active_by_resource = BTreeMap::new();
    for (operation_id, (_, operation)) in operations {
        let status = required_string(operation, "initial_status", "operation")?.to_string();
        let remaining =
            required_u64(operation, "remaining_processing_ticks", "operation")?;
        let committed = operation
            .get("committed_resource_id")
            .and_then(Value::as_str)
            .map(str::to_string);
        match status.as_str() {
            "WAITING" if remaining == 0 && committed.is_none() => {}
            "IN_PROCESS" if remaining > 0 && committed.is_some() => {
                let resource_id = committed.as_ref().expect("checked Some");
                if active_by_resource
                    .insert(resource_id.clone(), operation_id.clone())
                    .is_some()
                {
                    return Err(fail("resource_multiple_initial_operations"));
                }
            }
            "COMPLETED" if remaining == 0 && committed.is_none() => {}
            _ => return Err(fail("initial_operation_state_inconsistent")),
        }
        operation_states.insert(
            operation_id.clone(),
            LiveOperation {
                status,
                remaining_processing_ticks: remaining,
                committed_resource_id: committed,
            },
        );
    }

    let mut resource_states = BTreeMap::new();
    for (resource_id, resource) in resources {
        let calendar = required_array(resource, "capacity_units_by_epoch", "resource")?;
        let capacity_total = calendar
            .get(epoch as usize)
            .and_then(Value::as_u64)
            .ok_or_else(|| fail("resource_capacity_for_epoch_missing"))?;
        if capacity_total > 1 {
            return Err(fail("ranker_supports_single_lane_resources_only"));
        }
        let availability_status = evidence
            .availability
            .get(resource_id)
            .cloned()
            .unwrap_or_else(|| "AVAILABLE".to_string());
        let active_operation_id = active_by_resource.get(resource_id).cloned();
        let capacity_units_used = u64::from(
            active_operation_id.is_some()
                && capacity_total > 0
                && availability_status == "AVAILABLE",
        );
        resource_states.insert(
            resource_id.clone(),
            LiveResource {
                current_setup_family: required_string(
                    resource,
                    "initial_setup_family",
                    "resource",
                )?
                .to_string(),
                active_operation_id,
                availability_status,
                capacity_units_total: capacity_total,
                capacity_units_used,
                capacity_units_remaining: capacity_total.saturating_sub(capacity_units_used),
            },
        );
    }

    let station = case
        .get("inspection_station")
        .ok_or_else(|| fail("inspection_station_missing"))?;
    let station_calendar =
        required_array(station, "capacity_units_by_epoch", "inspection_station")?;
    let mut inspection_capacity = station_calendar
        .get(epoch as usize)
        .and_then(Value::as_u64)
        .ok_or_else(|| fail("inspection_capacity_for_epoch_missing"))?;
    if let Some(override_capacity) = evidence.inspection_capacity_override {
        inspection_capacity = override_capacity.min(inspection_capacity);
    }

    Ok(LiveState {
        operations: operation_states,
        resources: resource_states,
        inspection_capacity_remaining: inspection_capacity,
    })
}

fn snapshot_live_state(
    frame: &Value,
    snapshot: &Value,
    case: &Value,
    resources: &BTreeMap<String, Value>,
    operations: &BTreeMap<String, (String, Value)>,
    evidence: &VisibleEvidence,
) -> Result<LiveState, String> {
    validate_schema(snapshot, SNAPSHOT_SCHEMA_JSON, "operational_state_snapshot")?;
    let epoch = required_u64(frame, "decision_epoch", "decision_frame")?;
    let case_id = required_string(frame, "case_id", "decision_frame")?;
    let frame_digest = digest_value(frame)?;
    if required_string(snapshot, "benchmark_id", "snapshot")? != BENCHMARK_ID
        || required_string(snapshot, "case_id", "snapshot")? != case_id
        || required_u64(snapshot, "decision_epoch", "snapshot")? != epoch
        || required_string(snapshot, "decision_frame_digest", "snapshot")? != frame_digest
    {
        return Err(fail("snapshot_frame_identity_or_digest_mismatch"));
    }
    let history = required_array(frame, "observable_history", "decision_frame")?;
    if required_string(snapshot, "visible_history_digest", "snapshot")?
        != digest_value(&Value::Array(history.clone()))?
    {
        return Err(fail("snapshot_visible_history_digest_mismatch"));
    }
    let event_cut = snapshot
        .get("event_cut")
        .ok_or_else(|| fail("snapshot_event_cut_missing"))?;
    if required_u64(event_cut, "decision_epoch", "event_cut")? != epoch {
        return Err(fail("snapshot_event_cut_epoch_mismatch"));
    }
    let snapshot_event_ids = required_array(event_cut, "visible_source_event_ids", "event_cut")?
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or_else(|| fail("snapshot_event_cut_id_invalid"))
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    if snapshot_event_ids != evidence.event_ids {
        return Err(fail("snapshot_event_cut_mismatch"));
    }
    let mut body = snapshot.clone();
    body.as_object_mut()
        .ok_or_else(|| fail("snapshot_must_be_object"))?
        .remove("snapshot_digest");
    if required_string(snapshot, "snapshot_digest", "snapshot")? != digest_value(&body)? {
        return Err(fail("snapshot_digest_mismatch"));
    }
    if epoch > 0
        && required_array(snapshot, "applied_transition_ids", "snapshot")?.is_empty()
    {
        return Err(fail("snapshot_transition_lineage_missing"));
    }

    let mut operation_states = BTreeMap::new();
    for item in required_array(snapshot, "operations", "snapshot")? {
        let operation_id = required_string(item, "operation_id", "snapshot_operation")?;
        let status = required_string(item, "status", "snapshot_operation")?.to_string();
        let remaining = required_u64(item, "remaining_processing_ticks", "snapshot_operation")?;
        let committed = item
            .get("committed_resource_id")
            .and_then(Value::as_str)
            .map(str::to_string);
        let (_, static_operation) = operations
            .get(operation_id)
            .ok_or_else(|| fail("snapshot_unknown_operation"))?;
        let inspection_required = static_operation
            .get("inspection_required")
            .and_then(Value::as_bool)
            .ok_or_else(|| fail("snapshot_inspection_requirement_missing"))?;
        let quality = item.get("quality_disposition").and_then(Value::as_str);
        let consistent = match status.as_str() {
            "WAITING" => remaining == 0 && committed.is_none() && quality.is_none(),
            "IN_PROCESS" => remaining > 0 && committed.is_some() && quality.is_none(),
            "AWAITING_INSPECTION" => {
                inspection_required && remaining == 0 && committed.is_none() && quality.is_none()
            }
            "COMPLETED" => {
                remaining == 0 && committed.is_none() && (inspection_required == quality.is_some())
            }
            _ => false,
        };
        if !consistent
            || operation_states
                .insert(
                    operation_id.to_string(),
                    LiveOperation {
                        status,
                        remaining_processing_ticks: remaining,
                        committed_resource_id: committed,
                    },
                )
                .is_some()
        {
            return Err(fail("snapshot_operation_state_invalid_or_duplicate"));
        }
    }
    if operation_states.len() != operations.len()
        || operations.keys().any(|id| !operation_states.contains_key(id))
    {
        return Err(fail("snapshot_operation_set_mismatch"));
    }

    let mut active_by_resource = BTreeMap::new();
    for (operation_id, state) in &operation_states {
        if state.status == "IN_PROCESS" {
            let resource_id = state
                .committed_resource_id
                .as_ref()
                .ok_or_else(|| fail("snapshot_commitment_missing"))?;
            if active_by_resource
                .insert(resource_id.clone(), operation_id.clone())
                .is_some()
            {
                return Err(fail("snapshot_double_booked_resource"));
            }
        }
    }

    let mut resource_states = BTreeMap::new();
    for item in required_array(snapshot, "resources", "snapshot")? {
        let resource_id = required_string(item, "resource_id", "snapshot_resource")?;
        let static_resource = resources
            .get(resource_id)
            .ok_or_else(|| fail("snapshot_unknown_resource"))?;
        let total = required_u64(item, "capacity_units_total", "snapshot_resource")?;
        let used = required_u64(item, "capacity_units_used", "snapshot_resource")?;
        let remaining = required_u64(item, "capacity_units_remaining", "snapshot_resource")?;
        let calendar = required_array(static_resource, "capacity_units_by_epoch", "resource")?;
        let expected_total = calendar
            .get(epoch as usize)
            .and_then(Value::as_u64)
            .ok_or_else(|| fail("resource_capacity_for_epoch_missing"))?;
        let availability = required_string(item, "availability_status", "snapshot_resource")?;
        let expected_availability = evidence
            .availability
            .get(resource_id)
            .map(String::as_str)
            .unwrap_or("AVAILABLE");
        let active = item
            .get("active_operation_id")
            .and_then(Value::as_str)
            .map(str::to_string);
        let expected_active = active_by_resource.get(resource_id).cloned();
        let expected_used = u64::from(
            expected_active.is_some() && expected_total > 0 && availability == "AVAILABLE",
        );
        let setup = required_string(item, "current_setup_family", "snapshot_resource")?;
        if total != expected_total
            || total > 1
            || used > total
            || remaining != total - used
            || availability != expected_availability
            || active != expected_active
            || used != expected_used
            || setup.trim().is_empty()
            || resource_states.contains_key(resource_id)
        {
            return Err(fail("snapshot_resource_state_inconsistent"));
        }
        resource_states.insert(
            resource_id.to_string(),
            LiveResource {
                current_setup_family: setup.to_string(),
                active_operation_id: active,
                availability_status: availability.to_string(),
                capacity_units_total: total,
                capacity_units_used: used,
                capacity_units_remaining: remaining,
            },
        );
    }
    if resource_states.len() != resources.len()
        || resources.keys().any(|id| !resource_states.contains_key(id))
    {
        return Err(fail("snapshot_resource_set_mismatch"));
    }
    for (operation_id, state) in &operation_states {
        if state.status == "IN_PROCESS" {
            let resource_id = state
                .committed_resource_id
                .as_deref()
                .ok_or_else(|| fail("snapshot_commitment_missing"))?;
            if resource_states
                .get(resource_id)
                .and_then(|resource| resource.active_operation_id.as_deref())
                != Some(operation_id.as_str())
            {
                return Err(fail("snapshot_operation_resource_mismatch"));
            }
        }
    }

    let static_station = case
        .get("inspection_station")
        .ok_or_else(|| fail("inspection_station_missing"))?;
    let station_snapshot = snapshot
        .get("inspection_station")
        .ok_or_else(|| fail("snapshot_inspection_station_missing"))?;
    if required_string(station_snapshot, "station_id", "snapshot_station")?
        != required_string(static_station, "station_id", "inspection_station")?
    {
        return Err(fail("snapshot_station_identity_mismatch"));
    }
    let base = required_array(static_station, "capacity_units_by_epoch", "inspection_station")?
        .get(epoch as usize)
        .and_then(Value::as_u64)
        .ok_or_else(|| fail("inspection_capacity_for_epoch_missing"))?;
    let expected_total = evidence
        .inspection_capacity_override
        .unwrap_or(base)
        .min(base);
    let total = required_u64(station_snapshot, "capacity_units_total", "snapshot_station")?;
    let used = required_u64(station_snapshot, "capacity_units_used", "snapshot_station")?;
    let remaining =
        required_u64(station_snapshot, "capacity_units_remaining", "snapshot_station")?;
    if total != expected_total || used > total || remaining != total - used {
        return Err(fail("snapshot_inspection_capacity_inconsistent"));
    }

    Ok(LiveState {
        operations: operation_states,
        resources: resource_states,
        inspection_capacity_remaining: remaining,
    })
}

fn setup_duration(
    case: &Value,
    resource_id: &str,
    from: &str,
    to: &str,
) -> Result<Option<u64>, String> {
    if from == to {
        return Ok(Some(0));
    }
    let mut found = None;
    for transition in required_array(case, "setup_transitions", "static_case")? {
        if transition.get("resource_id").and_then(Value::as_str) == Some(resource_id)
            && transition.get("from_setup_family").and_then(Value::as_str) == Some(from)
            && transition.get("to_setup_family").and_then(Value::as_str) == Some(to)
        {
            if found.is_some() {
                return Err(fail("setup_transition_duplicate"));
            }
            found = Some(required_u64(transition, "duration_ticks", "setup_transition")?);
        }
    }
    Ok(found)
}

fn minimum_processing_time(operation: &Value) -> Result<u64, String> {
    let times = operation
        .get("processing_time_ticks_by_resource")
        .and_then(Value::as_object)
        .ok_or_else(|| fail("operation_processing_times_missing"))?;
    times
        .values()
        .filter_map(Value::as_u64)
        .min()
        .ok_or_else(|| fail("operation_processing_times_empty"))
}

fn remaining_job_work(
    job: &Value,
    operations: &BTreeMap<String, (String, Value)>,
    live: &LiveState,
) -> Result<u64, String> {
    let mut total = 0_u64;
    for operation in required_array(job, "operations", "job")? {
        let operation_id = required_string(operation, "operation_id", "operation")?;
        let state = operations
            .get(operation_id)
            .and_then(|_| live.operations.get(operation_id))
            .ok_or_else(|| fail("job_operation_live_state_missing"))?;
        if state.status != "COMPLETED" {
            let work = if state.status == "IN_PROCESS" {
                state.remaining_processing_ticks
            } else {
                minimum_processing_time(operation)?
            };
            total = total.saturating_add(work);
        }
    }
    Ok(total)
}

fn viable_resource_count(
    operation: &Value,
    resource_id: &str,
    resources: &BTreeMap<String, Value>,
    live: &LiveState,
    qualifications: &BTreeMap<(String, String), String>,
) -> usize {
    let process_family = operation
        .get("process_family")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let eligible = operation
        .get("eligible_resource_ids")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut count = 0;
    for item in eligible {
        let Some(candidate_id) = item.as_str() else {
            continue;
        };
        let Some(resource) = resources.get(candidate_id) else {
            continue;
        };
        let Some(state) = live.resources.get(candidate_id) else {
            continue;
        };
        let capable = resource
            .get("capability_families")
            .and_then(Value::as_array)
            .is_some_and(|families| families.iter().any(|f| f.as_str() == Some(process_family)));
        let qualified = qualifications
            .get(&(candidate_id.to_string(), process_family.to_string()))
            .is_some_and(|value| value == "ADMISSIBLE");
        let lane_available = state.availability_status == "AVAILABLE"
            && state.capacity_units_total > 0
            && (state.active_operation_id.is_none() || state.active_operation_id.as_deref() == Some(resource_id));
        if capable && qualified && lane_available {
            count += 1;
        }
    }
    count.max(1)
}

fn candidate_drafts(
    frame: &Value,
    case: &Value,
    operations: &BTreeMap<String, (String, Value)>,
    jobs: &BTreeMap<String, Value>,
    resources: &BTreeMap<String, Value>,
    evidence: &VisibleEvidence,
    live: &LiveState,
) -> Result<Vec<CandidateDraft>, String> {
    let epoch = required_u64(frame, "decision_epoch", "decision_frame")?;
    let mut drafts = Vec::new();
    for (operation_id, (job_id, operation)) in operations {
        let state = live
            .operations
            .get(operation_id)
            .ok_or_else(|| fail("operation_live_state_missing"))?;
        if state.status != "WAITING" && state.status != "IN_PROCESS" {
            continue;
        }
        let job = jobs.get(job_id).ok_or_else(|| fail("operation_job_missing"))?;
        let due_epoch = required_u64(job, "due_epoch", "job")?;
        let value_units = required_u64(job, "value_units", "job")?;
        let tardiness_penalty_per_epoch =
            required_u64(job, "tardiness_penalty_per_epoch", "job")?;
        let unserved_penalty_units = required_u64(job, "unserved_penalty_units", "job")?;
        let process_family = required_string(operation, "process_family", "operation")?;
        let inspection_required = operation
            .get("inspection_required")
            .and_then(Value::as_bool)
            .ok_or_else(|| fail("operation_inspection_requirement_missing"))?;
        let inspection_method_id = if inspection_required {
            Some(required_string(operation, "inspection_method_id", "operation")?.to_string())
        } else {
            None
        };
        if inspection_required && live.inspection_capacity_remaining == 0 {
            continue;
        }

        let predecessors = required_array(operation, "predecessor_operation_ids", "operation")?;
        if predecessors.iter().any(|item| {
            item.as_str()
                .and_then(|id| live.operations.get(id))
                .is_none_or(|state| state.status != "COMPLETED")
        }) {
            continue;
        }

        let action_kind = if state.status == "IN_PROCESS" {
            "CONTINUE"
        } else {
            "START"
        };
        let eligible_resources = required_array(operation, "eligible_resource_ids", "operation")?;
        let eligible_resource_ids: BTreeSet<&str> = eligible_resources
            .iter()
            .filter_map(Value::as_str)
            .collect();

        let candidate_resource_ids: Vec<String> = if action_kind == "CONTINUE" {
            state
                .committed_resource_id
                .as_ref()
                .map(|id| vec![id.clone()])
                .unwrap_or_default()
        } else {
            eligible_resource_ids.iter().map(|id| (*id).to_string()).collect()
        };
        if candidate_resource_ids.is_empty() {
            continue;
        }

        let processing_ticks = if action_kind == "CONTINUE" {
            state.remaining_processing_ticks
        } else {
            operation
                .get("processing_time_ticks_by_resource")
                .and_then(Value::as_object)
                .and_then(|times| times.values().next())
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        if processing_ticks == 0 && action_kind == "CONTINUE" {
            continue;
        }
        let remaining_job_work_ticks = remaining_job_work(job, operations, live)?;

        for resource_id in candidate_resource_ids {
            let Some(resource) = resources.get(&resource_id) else {
                continue;
            };
            let Some(resource_state) = live.resources.get(&resource_id) else {
                continue;
            };
            if resource_state.availability_status != "AVAILABLE"
                || resource_state.capacity_units_total == 0
            {
                continue;
            }
            if action_kind == "START"
                && (resource_state.active_operation_id.is_some()
                    || resource_state.capacity_units_remaining == 0)
            {
                continue;
            }
            if action_kind == "CONTINUE"
                && (resource_state.active_operation_id.as_deref() != Some(operation_id.as_str())
                    || resource_state.capacity_units_used == 0
                    || resource_state.capacity_units_remaining != 0)
            {
                continue;
            }
            if !resource
                .get("capability_families")
                .and_then(Value::as_array)
                .is_some_and(|families| {
                    families.iter().any(|family| family.as_str() == Some(process_family))
                })
            {
                continue;
            }
            if !eligible_resource_ids.contains(resource_id.as_str()) {
                continue;
            }
            if evidence
                .qualifications
                .get(&(resource_id.clone(), process_family.to_string()))
                .is_none_or(|disposition| disposition != "ADMISSIBLE")
            {
                continue;
            }
            let setup_ticks = if action_kind == "START" {
                let target_setup = required_string(operation, "setup_family", "operation")?;
                let Some(duration) = setup_duration(
                    case,
                    &resource_id,
                    &resource_state.current_setup_family,
                    target_setup,
                )? else {
                    continue;
                };
                duration
            } else {
                0
            };
            let processing_ticks = if action_kind == "CONTINUE" {
                state.remaining_processing_ticks
            } else {
                operation
                    .get("processing_time_ticks_by_resource")
                    .and_then(Value::as_object)
                    .and_then(|times| times.get(&resource_id))
                    .and_then(Value::as_u64)
                    .filter(|value| *value > 0)
                    .ok_or_else(|| fail("eligible_resource_processing_time_missing"))?
            };
            drafts.push(CandidateDraft {
                job_id: job_id.clone(),
                due_epoch,
                job_value_units: value_units,
                tardiness_penalty_per_epoch,
                unserved_penalty_units,
                remaining_job_work_ticks,
                processing_ticks,
                setup_ticks,
                operation_id: operation_id.clone(),
                resource_id: resource_id.clone(),
                action_kind: action_kind.to_string(),
                inspection_method_id: inspection_method_id.clone(),
                viable_resource_count: viable_resource_count(
                    operation,
                    &resource_id,
                    resources,
                    live,
                    &evidence.qualifications,
                ),
            });
        }
    }
    Ok(drafts)
}

fn score_candidate(
    policy: Policy,
    candidate: &CandidateDraft,
    epoch: u64,
) -> (i64, i64) {
    let work = candidate.remaining_job_work_ticks.max(1) as i64;
    let time_to_due = candidate.due_epoch as i64 - epoch as i64;
    let processing = candidate.processing_ticks as i64;
    let setup = candidate.setup_ticks as i64;
    match policy {
        Policy::Spt => (processing, candidate.due_epoch as i64),
        Policy::Edd => (candidate.due_epoch as i64, processing),
        Policy::LeastSlack => (time_to_due - work, processing + setup),
        Policy::MostWorkRemaining => (-(work), candidate.due_epoch as i64),
        Policy::CriticalRatio => (
            time_to_due.saturating_mul(1_000_000) / work,
            processing + setup,
        ),
        Policy::ScarcityFirst => (
            -(1_000_000 / candidate.viable_resource_count.max(1) as i64),
            time_to_due - work,
        ),
        Policy::SetupAware => (processing + setup, candidate.due_epoch as i64),
        Policy::ValueDensity => (
            -(candidate.job_value_units as i64 * 1_000_000 / work),
            candidate.due_epoch as i64,
        ),
    }
}

fn rank(
    policy: Policy,
    frame: &Value,
    snapshot: Option<&Value>,
) -> Result<RankingOutput, String> {
    validate_schema(frame, FRAME_SCHEMA_JSON, "decision_frame")?;
    let epoch = required_u64(frame, "decision_epoch", "decision_frame")?;
    if epoch > 0 && snapshot.is_none() {
        return Err(fail("later_epoch_requires_operational_state_snapshot"));
    }
    let case_id = required_string(frame, "case_id", "decision_frame")?.to_string();
    if required_string(frame, "benchmark_id", "decision_frame")? != BENCHMARK_ID {
        return Err(fail("benchmark_id_mismatch"));
    }
    let case = static_case(frame)?;
    if required_string(case, "case_id", "static_case")? != case_id {
        return Err(fail("static_case_id_mismatch"));
    }
    let operations = index_operations(case)?;
    let jobs = index_jobs(case)?;
    let resources = index_resources(case)?;
    let evidence = visible_evidence(frame, &resources)?;
    let live = match snapshot {
        Some(snapshot) => snapshot_live_state(
            frame,
            snapshot,
            case,
            &resources,
            &operations,
            &evidence,
        )?,
        None => initial_live_state(frame, case, &resources, &operations, &evidence)?,
    };
    let drafts = candidate_drafts(
        frame,
        case,
        &operations,
        &jobs,
        &resources,
        &evidence,
        &live,
    )?;
    let frame_digest = digest_value(frame)?;
    let mut candidates = drafts
        .into_iter()
        .map(|candidate| {
            let (primary_score, secondary_score) = score_candidate(policy, &candidate, epoch);
            let proposal = Proposal {
                schema_id: PROPOSAL_SCHEMA_ID,
                benchmark_id: BENCHMARK_ID,
                case_id: case_id.clone(),
                decision_epoch: epoch,
                decision_frame_digest: frame_digest.clone(),
                operation_id: candidate.operation_id.clone(),
                resource_id: candidate.resource_id.clone(),
                action_kind: candidate.action_kind.clone(),
                inspection_method_id: candidate.inspection_method_id.clone(),
            };
            RankedCandidate {
                rank: 0,
                primary_score,
                secondary_score,
                job_id: candidate.job_id,
                due_epoch: candidate.due_epoch,
                job_value_units: candidate.job_value_units,
                remaining_job_work_ticks: candidate.remaining_job_work_ticks,
                estimated_processing_ticks: candidate.processing_ticks,
                setup_duration_ticks: candidate.setup_ticks,
                operation_id: candidate.operation_id,
                resource_id: candidate.resource_id,
                action_kind: candidate.action_kind,
                proposal,
            }
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        (
            left.primary_score,
            left.secondary_score,
            &left.due_epoch,
            &left.job_id,
            &left.operation_id,
            &left.resource_id,
        )
            .cmp(&(
                right.primary_score,
                right.secondary_score,
                &right.due_epoch,
                &right.job_id,
                &right.operation_id,
                &right.resource_id,
            ))
    });
    for (index, candidate) in candidates.iter_mut().enumerate() {
        candidate.rank = index + 1;
        let proposal_value = serde_json::to_value(&candidate.proposal)
            .map_err(|error| fail(format!("proposal_serialize:{error}")))?;
        validate_schema(&proposal_value, PROPOSAL_SCHEMA_JSON, "action_proposal")?;
    }
    Ok(RankingOutput {
        schema_id: OUTPUT_SCHEMA_ID,
        benchmark_id: BENCHMARK_ID,
        case_id,
        decision_epoch: epoch,
        policy_id: policy.id(),
        candidate_count: candidates.len(),
        candidates,
        claim_ceiling: CLAIM_CEILING,
    })
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 && args.len() != 4 {
        return Err(
            "usage: mfg-policy-v02-dispatch-baselines <spt|edd|least-slack|most-work-remaining|critical-ratio|scarcity-first|setup-aware|value-density> <decision-frame.json> [operational-state-snapshot.json>"
                .into(),
        );
    }
    let policy = Policy::parse(&args[1])?;
    let frame_bytes = std::fs::read(&args[2])
        .map_err(|error| fail(format!("decision_frame_read:{error}")))?;
    let frame: Value = serde_json::from_slice(&frame_bytes)
        .map_err(|error| fail(format!("decision_frame_json:{error}")))?;
    let snapshot = if args.len() == 4 {
        let bytes = std::fs::read(&args[3])
            .map_err(|error| fail(format!("snapshot_read:{error}")))?;
        Some(
            serde_json::from_slice(&bytes)
                .map_err(|error| fail(format!("snapshot_json:{error}")))?,
        )
    } else {
        None
    };
    let output = rank(policy, &frame, snapshot.as_ref())?;
    println!(
        "{}",
        serde_json::to_string_pretty(&output)
            .map_err(|error| fail(format!("ranking_serialize:{error}")))?
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_frame() -> Value {
        json!({
            "schema_id": "https://luminousdynamics.io/schemas/mfg-policy-v0.2-decision-frame",
            "benchmark_id": BENCHMARK_ID,
            "case_id": "BASELINE-CASE-01",
            "decision_epoch": 0,
            "static_case": {
                "case_id": "BASELINE-CASE-01",
                "horizon_epochs": 4,
                "jobs": [
                    {"job_id": "JOB-1", "due_epoch": 4, "value_units": 10, "tardiness_penalty_per_epoch": 2, "unserved_penalty_units": 20, "operations": [{
                        "operation_id": "OP-1", "sequence": 1, "process_family": "CUTTING", "setup_family": "SETUP-A",
                        "predecessor_operation_ids": [], "eligible_resource_ids": ["RESOURCE-A", "RESOURCE-B"],
                        "processing_time_ticks_by_resource": {"RESOURCE-A": 4, "RESOURCE-B": 1},
                        "initial_status": "WAITING", "committed_resource_id": null, "remaining_processing_ticks": 0,
                        "inspection_required": false, "inspection_method_id": null
                    }]},
                    {"job_id": "JOB-2", "due_epoch": 2, "value_units": 30, "tardiness_penalty_per_epoch": 5, "unserved_penalty_units": 40, "operations": [{
                        "operation_id": "OP-2", "sequence": 1, "process_family": "CUTTING", "setup_family": "SETUP-A",
                        "predecessor_operation_ids": [], "eligible_resource_ids": ["RESOURCE-A", "RESOURCE-B"],
                        "processing_time_ticks_by_resource": {"RESOURCE-A": 2, "RESOURCE-B": 3},
                        "initial_status": "WAITING", "committed_resource_id": null, "remaining_processing_ticks": 0,
                        "inspection_required": false, "inspection_method_id": null
                    }]}
                ],
                "resources": [
                    {"resource_id": "RESOURCE-A", "capability_families": ["CUTTING"], "common_cause_domain": "POWER-1", "capacity_units_by_epoch": [1,1,1,1], "initial_setup_family": "SETUP-A", "initial_qualifications": [{"process_family":"CUTTING","disposition":"ADMISSIBLE","evidence_receipt_id":"QA"}]},
                    {"resource_id": "RESOURCE-B", "capability_families": ["CUTTING"], "common_cause_domain": "POWER-2", "capacity_units_by_epoch": [1,1,1,1], "initial_setup_family": "SETUP-A", "initial_qualifications": [{"process_family":"CUTTING","disposition":"ADMISSIBLE","evidence_receipt_id":"QB"}]}
                ],
                "setup_transitions": [],
                "inspection_station": {"station_id":"INSPECT-1","capacity_units_by_epoch":[1,1,1,1],"methods":[]}
            },
            "observable_history": [
                {"epoch":0,"resource_events":[],"qualification_updates":[],"inspection_capacity_events":[]}
            ],
            "claim_ceiling": "Synthetic policy-input projection only; no production authority."
        })
    }

    #[test]
    fn spt_uses_processing_time_and_resource_specific_times() {
        let output = rank(Policy::Spt, &sample_frame(), None).unwrap();
        assert_eq!(output.candidate_count, 4);
        assert_eq!(output.candidates[0].operation_id, "OP-1");
        assert_eq!(output.candidates[0].resource_id, "RESOURCE-B");
        assert_eq!(output.candidates[0].estimated_processing_ticks, 1);
    }

    #[test]
    fn edd_prioritizes_earliest_due_job_before_processing_time() {
        let output = rank(Policy::Edd, &sample_frame(), None).unwrap();
        assert_eq!(output.candidates[0].job_id, "JOB-2");
        assert_eq!(output.candidates[0].resource_id, "RESOURCE-A");
    }

    #[test]
    fn deterministic_ties_use_job_operation_and_resource_identity() {
        let mut frame = sample_frame();
        frame["static_case"]["jobs"][1]["due_epoch"] = Value::from(4);
        let output = rank(Policy::Edd, &frame, None).unwrap();
        let first = &output.candidates[0];
        assert_eq!(first.job_id, "JOB-1");
        assert_eq!(first.operation_id, "OP-1");
        assert_eq!(first.resource_id, "RESOURCE-B");
    }

    #[test]
    fn unknown_qualification_and_failed_resource_are_not_ranked() {
        let mut frame = sample_frame();
        frame["static_case"]["resources"][0]["initial_qualifications"][0]["disposition"] =
            Value::from("UNKNOWN");
        frame["observable_history"][0]["resource_events"] = json!([{
            "source_event_id": "FAIL-B",
            "resource_id": "RESOURCE-B",
            "kind": "FAILED",
            "occurred_at_epoch": 0,
            "observed_at_epoch": 0,
            "common_cause_id": null,
            "recovery_forecast_min_epochs": 1,
            "recovery_forecast_max_epochs": 2
        }]);
        let output = rank(Policy::Spt, &frame, None).unwrap();
        assert_eq!(output.candidate_count, 0);
    }

    #[test]
    fn a_dependent_operation_is_not_ranked_before_predecessor_completion() {
        let mut frame = sample_frame();
        frame["static_case"]["jobs"][0]["operations"][0]["predecessor_operation_ids"] =
            json!(["MISSING-PREDECESSOR"]);
        let output = rank(Policy::Spt, &frame, None).unwrap();
        assert_eq!(
            output
                .candidates
                .iter()
                .filter(|candidate| candidate.operation_id == "OP-1")
                .count(),
            0
        );
    }

    #[test]
    fn later_epoch_requires_a_snapshot() {
        let mut frame = sample_frame();
        frame["decision_epoch"] = Value::from(1);
        frame["observable_history"].as_array_mut().unwrap().push(json!({
            "epoch":1,"resource_events":[],"qualification_updates":[],"inspection_capacity_events":[]
        }));
        let error = rank(Policy::Spt, &frame, None).unwrap_err();
        assert_eq!(error, "later_epoch_requires_operational_state_snapshot");
    }

    #[test]
    fn action_proposals_are_bound_to_the_exact_decision_frame() {
        let frame = sample_frame();
        let output = rank(Policy::Spt, &frame, None).unwrap();
        let digest = digest_value(&frame).unwrap();
        assert!(output.candidates.iter().all(|candidate| {
            candidate.proposal.decision_frame_digest == digest
                && candidate.proposal.case_id == "BASELINE-CASE-01"
        }));
    }

    #[test]
    fn scarcity_first_prioritizes_the_operation_with_fewer_viable_routes() {
        let mut frame = sample_frame();
        frame["static_case"]["resources"][1]["initial_qualifications"][0]["disposition"] =
            Value::from("BLOCKED");
        let output = rank(Policy::ScarcityFirst, &frame, None).unwrap();
        assert!(output.candidates.iter().all(|candidate| candidate.resource_id == "RESOURCE-A"));
        assert_eq!(output.candidates[0].operation_id, "OP-1");
    }

    #[test]
    fn setup_aware_uses_processing_plus_setup_duration() {
        let mut frame = sample_frame();
        frame["static_case"]["resources"][1]["initial_setup_family"] = Value::from("SETUP-B");
        frame["static_case"]["setup_transitions"] = json!([{
            "resource_id":"RESOURCE-B","from_setup_family":"SETUP-B","to_setup_family":"SETUP-A","duration_ticks":3
        }]);
        let output = rank(Policy::SetupAware, &frame, None).unwrap();
        assert_eq!(output.candidates[0].resource_id, "RESOURCE-B");
        assert_eq!(output.candidates[0].operation_id, "OP-1");
        assert_eq!(output.candidates[0].setup_duration_ticks, 3);
    }
}
