use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

const ENVELOPE_SCHEMA_JSON: &str = include_str!(
    "../../../schemas/manufacturing/dsbx_policy_decision_envelope.schema.json"
);
const SELECTION_SCHEMA_JSON: &str =
    include_str!("../../../schemas/manufacturing/dsbx_policy_selection.schema.json");

const ENVELOPE_SCHEMA_ID: &str =
    "https://luminousdynamics.io/schemas/dsbx-policy-decision-envelope";
const SELECTION_SCHEMA_ID: &str =
    "https://luminousdynamics.io/schemas/dsbx-policy-selection";
const BENCHMARK_ID: &str = "DynaSchedBench";
const BRIDGE_VERSION: &str = "symtropy-dsbx-bridge/0.1.0";
const CLAIM_CEILING: &str = "A selected action is copied from the supplied legal-action set and machine-candidate set. This verifies simulator-interface legality only; it does not certify source qualification, whole-schedule feasibility, physical acceptance or production authority.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    Spt,
    Edd,
    Mwkr,
    LeastSlack,
    CriticalRatio,
    ScarcityFirst,
    ValueDensity,
    PriorityFirst,
    Fifo,
    Lpt,
    Mopnr,
    Lopnr,
}

impl Policy {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "spt" => Ok(Self::Spt),
            "edd" => Ok(Self::Edd),
            "mwkr" => Ok(Self::Mwkr),
            "least-slack" => Ok(Self::LeastSlack),
            "critical-ratio" => Ok(Self::CriticalRatio),
            "scarcity-first" => Ok(Self::ScarcityFirst),
            "value-density" => Ok(Self::ValueDensity),
            "priority" => Ok(Self::PriorityFirst),
            "fifo" => Ok(Self::Fifo),
            "lpt" => Ok(Self::Lpt),
            "mopnr" => Ok(Self::Mopnr),
            "lopnr" => Ok(Self::Lopnr),
            _ => Err(format!("unsupported_policy:{value}")),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Spt => "SPT",
            Self::Edd => "EDD",
            Self::Mwkr => "MWKR",
            Self::LeastSlack => "LEAST_SLACK",
            Self::CriticalRatio => "CRITICAL_RATIO",
            Self::ScarcityFirst => "SCARCITY_FIRST",
            Self::ValueDensity => "VALUE_DENSITY",
            Self::PriorityFirst => "PRIORITY_FIRST",
            Self::Fifo => "FIFO",
            Self::Lpt => "LPT",
            Self::Mopnr => "MOPNR",
            Self::Lopnr => "LOPNR",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct SelectedAction {
    job_id: String,
    machine_group: String,
    machine_id: String,
}

#[derive(Debug, Clone, Serialize)]
struct RankedAction {
    rank: usize,
    primary_score: f64,
    secondary_score: f64,
    job_id: String,
    machine_group: String,
    machine_id: String,
    operation_index: u64,
    machine_status: String,
    machine_available_from: f64,
    effective_processing_time: f64,
}

#[derive(Debug, Clone, Serialize)]
struct SelectionOutput {
    schema_id: &'static str,
    benchmark_id: &'static str,
    bridge_version: &'static str,
    episode_id: String,
    decision_index: u64,
    observation_profile: String,
    policy_id: &'static str,
    decision_envelope_digest: String,
    status: String,
    candidate_count: usize,
    ranked_actions: Vec<RankedAction>,
    selected_action: Option<SelectedAction>,
    selected_action_is_legal: bool,
    claim_ceiling: &'static str,
}

#[derive(Debug, Clone)]
struct ReadyOperation {
    job_id: String,
    operation: u64,
    machine_group: String,
    process_time: f64,
    processing_by_machine: BTreeMap<String, f64>,
    remaining_work: f64,
    remaining_ops: u64,
    flexibility: u64,
    priority: f64,
    arrival_time: f64,
}

#[derive(Debug, Clone)]
struct JobAttributes {
    due_date: f64,
    weight: f64,
}

#[derive(Debug, Clone)]
struct MachineState {
    group: String,
    status: String,
    available_from: f64,
    speed: f64,
}

#[derive(Debug, Clone)]
struct Draft {
    job_id: String,
    machine_group: String,
    machine_id: String,
    machine_status: String,
    machine_available_from: f64,
    effective_processing_time: f64,
    primary_score: f64,
    secondary_score: f64,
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

fn required_f64(value: &Value, key: &str, context: &str) -> Result<f64, String> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .filter(|number| number.is_finite())
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn required_array<'a>(
    value: &'a Value,
    key: &str,
    context: &str,
) -> Result<&'a Vec<Value>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn digest_value(value: &Value) -> Result<String, String> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| fail(format!("decision_envelope_serialize:{error}")))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn validate_schema(instance: &Value, schema_text: &str, label: &str) -> Result<(), String> {
    let schema: Value = serde_json::from_str(schema_text)
        .map_err(|error| fail(format!("{label}_schema_json:{error}")))?;
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .map_err(|error| fail(format!("{label}_schema_compile:{error}")))?;
    validator
        .validate(instance)
        .map_err(|error| fail(format!("{label}_schema_validation:{error}")))
}

fn parse_processing_by_machine(item: &Value) -> Result<BTreeMap<String, f64>, String> {
    let Some(raw) = item.get("proc_time_by_machine") else {
        return Ok(BTreeMap::new());
    };
    let values = raw
        .as_object()
        .ok_or_else(|| fail("proc_time_by_machine_must_be_object"))?;
    let mut output = BTreeMap::new();
    for (machine_id, value) in values {
        let duration = value
            .as_f64()
            .filter(|number| number.is_finite() && *number > 0.0)
            .ok_or_else(|| fail("machine_processing_time_invalid"))?;
        output.insert(machine_id.clone(), duration);
    }
    Ok(output)
}

fn parse_ready_operations(
    observation: &Value,
) -> Result<BTreeMap<(String, String), ReadyOperation>, String> {
    let mut operations = BTreeMap::new();
    for item in required_array(observation, "ready_ops", "observation")? {
        let operation = ReadyOperation {
            job_id: required_string(item, "job_id", "ready_operation")?.to_string(),
            operation: required_u64(item, "operation", "ready_operation")?,
            machine_group: required_string(item, "machine_group", "ready_operation")?
                .to_string(),
            process_time: required_f64(item, "process_time", "ready_operation")?,
            processing_by_machine: parse_processing_by_machine(item)?,
            remaining_work: required_f64(item, "remaining_work", "ready_operation")?,
            remaining_ops: required_u64(item, "remaining_ops", "ready_operation")?,
            flexibility: required_u64(item, "flexibility", "ready_operation")?,
            priority: required_f64(item, "priority", "ready_operation")?,
            arrival_time: required_f64(item, "arrival_time", "ready_operation")?,
        };
        if operation.process_time <= 0.0
            || operation.flexibility == 0
            || operations
                .insert(
                    (operation.job_id.clone(), operation.machine_group.clone()),
                    operation,
                )
                .is_some()
        {
            return Err(fail("ready_operation_duplicate_or_invalid"));
        }
    }
    Ok(operations)
}

fn parse_job_attributes(
    observation: &Value,
    ready_operations: &BTreeMap<(String, String), ReadyOperation>,
    observation_profile: &str,
) -> Result<BTreeMap<String, JobAttributes>, String> {
    let mut attributes = BTreeMap::new();
    let Some(raw) = observation.get("job_attributes") else {
        return Ok(attributes);
    };
    if observation_profile != "L3" {
        return Err(fail("job_attributes_only_allowed_in_l3_profile"));
    }
    let items = raw
        .as_array()
        .ok_or_else(|| fail("job_attributes_must_be_array"))?;
    let ready_job_ids: BTreeSet<&str> = ready_operations
        .values()
        .map(|operation| operation.job_id.as_str())
        .collect();
    for item in items {
        let job_id = required_string(item, "job_id", "job_attributes")?;
        if !ready_job_ids.contains(job_id) {
            return Err(fail("job_attributes_exposes_non_ready_job"));
        }
        let value = JobAttributes {
            due_date: required_f64(item, "due_date", "job_attributes")?,
            weight: required_f64(item, "weight", "job_attributes")?,
        };
        if value.weight <= 0.0 || attributes.insert(job_id.to_string(), value).is_some() {
            return Err(fail("job_attributes_duplicate_or_invalid"));
        }
    }
    Ok(attributes)
}

fn parse_machines(envelope: &Value) -> Result<BTreeMap<String, MachineState>, String> {
    let mut machines = BTreeMap::new();
    for item in required_array(envelope, "machine_states", "decision_envelope")? {
        let machine_id = required_string(item, "machine_id", "machine_state")?.to_string();
        let status = required_string(item, "status", "machine_state")?.to_string();
        if !["idle", "busy", "down_pm", "down_breakdown"].contains(&status.as_str()) {
            return Err(fail("machine_status_invalid"));
        }
        let state = MachineState {
            group: required_string(item, "group", "machine_state")?.to_string(),
            status,
            available_from: required_f64(item, "available_from", "machine_state")?,
            speed: required_f64(item, "speed", "machine_state")?,
        };
        if machines.insert(machine_id, state).is_some() {
            return Err(fail("machine_id_duplicate"));
        }
    }
    Ok(machines)
}

fn operation_score(
    policy: Policy,
    operation: &ReadyOperation,
    job: Option<&JobAttributes>,
    machine_specific_processing: f64,
    current_time: f64,
    machine_count: usize,
) -> Result<f64, String> {
    let remaining_work = operation.remaining_work.max(1e-9);
    let due_date = || {
        job.map(|value| value.due_date)
            .ok_or_else(|| fail("policy_requires_due_date_in_observation_profile"))
    };
    let weight = || {
        job.map(|value| value.weight)
            .ok_or_else(|| fail("policy_requires_job_weight_in_observation_profile"))
    };

    match policy {
        Policy::Spt => Ok(machine_specific_processing),
        Policy::Edd => due_date(),
        Policy::Mwkr => Ok(-operation.remaining_work),
        Policy::LeastSlack => Ok(due_date()? - current_time - operation.remaining_work),
        Policy::CriticalRatio => Ok((due_date()? - current_time) / remaining_work),
        Policy::ScarcityFirst => Ok(machine_count as f64),
        Policy::ValueDensity => Ok(-(weight()? / remaining_work)),
        Policy::PriorityFirst => Ok(operation.priority),
        Policy::Fifo => Ok(operation.arrival_time),
        Policy::Lpt => Ok(-machine_specific_processing),
        Policy::Mopnr => Ok(-(operation.remaining_ops as f64)),
        Policy::Lopnr => Ok(operation.remaining_ops as f64),
    }
}

fn rank(
    policy: Policy,
    envelope: &Value,
) -> Result<SelectionOutput, String> {
    validate_schema(envelope, ENVELOPE_SCHEMA_JSON, "decision_envelope")?;
    if required_string(envelope, "schema_id", "decision_envelope")? != ENVELOPE_SCHEMA_ID
        || required_string(envelope, "benchmark_id", "decision_envelope")? != BENCHMARK_ID
        || required_string(envelope, "bridge_version", "decision_envelope")? != BRIDGE_VERSION
    {
        return Err(fail("decision_envelope_identity_mismatch"));
    }

    let episode_id = required_string(envelope, "episode_id", "decision_envelope")?.to_string();
    let decision_index = required_u64(envelope, "decision_index", "decision_envelope")?;
    let observation_profile =
        required_string(envelope, "observation_profile", "decision_envelope")?.to_string();
    let observation = envelope
        .get("observation")
        .ok_or_else(|| fail("observation_missing"))?;
    let current_time = required_f64(observation, "time", "observation")?;
    let operations = parse_ready_operations(observation)?;
    let job_attributes = parse_job_attributes(observation, &operations, &observation_profile)?;
    let machines = parse_machines(envelope)?;
    let observed_machines = observation
        .get("machines")
        .and_then(Value::as_object)
        .ok_or_else(|| fail("observation_machines_must_be_object"))?;
    if observed_machines.len() != machines.len() {
        return Err(fail("observation_machine_set_mismatch"));
    }
    for (machine_id, state) in &machines {
        let observed_available = observed_machines
            .get(machine_id)
            .and_then(Value::as_f64)
            .ok_or_else(|| fail("observation_machine_availability_missing"))?;
        if (observed_available - state.available_from).abs() > 1e-9 {
            return Err(fail("observation_machine_availability_mismatch"));
        }
    }
    let legal_actions = required_array(envelope, "legal_actions", "decision_envelope")?;

    if legal_actions.is_empty() {
        return Ok(SelectionOutput {
            schema_id: SELECTION_SCHEMA_ID,
            benchmark_id: BENCHMARK_ID,
            bridge_version: BRIDGE_VERSION,
            episode_id,
            decision_index,
            observation_profile,
            policy_id: policy.id(),
            decision_envelope_digest: digest_value(envelope)?,
            status: "NO_ACTION".to_string(),
            candidate_count: 0,
            ranked_actions: Vec::new(),
            selected_action: None,
            selected_action_is_legal: true,
            claim_ceiling: CLAIM_CEILING,
        });
    }

    let mut seen_legal_actions = BTreeSet::new();
    let mut drafts = Vec::new();
    for legal_action in legal_actions {
        let job_id = required_string(legal_action, "job_id", "legal_action")?;
        let machine_group = required_string(legal_action, "machine_group", "legal_action")?;
        if !seen_legal_actions.insert((job_id.to_string(), machine_group.to_string())) {
            return Err(fail("legal_action_duplicate"));
        }
        let operation = operations
            .get(&(job_id.to_string(), machine_group.to_string()))
            .ok_or_else(|| fail("legal_action_has_no_matching_ready_operation"))?;

        let candidates = required_array(
            legal_action,
            "machine_candidates",
            "legal_action",
        )?;
        let machine_count = candidates.len();
        if operation.flexibility as usize != machine_count {
            return Err(fail("ready_operation_flexibility_disagrees_with_legal_candidates"));
        }
        for candidate in candidates {
            let machine_id = candidate
                .as_str()
                .filter(|text| !text.trim().is_empty())
                .ok_or_else(|| fail("legal_action_machine_candidate_invalid"))?;
            let machine = machines
                .get(machine_id)
                .ok_or_else(|| fail("legal_action_machine_missing_from_snapshot"))?;
            if machine.group != machine_group {
                return Err(fail("legal_action_machine_group_mismatch"));
            }
            let raw_processing_time = operation
                .processing_by_machine
                .get(machine_id)
                .copied()
                .unwrap_or(operation.process_time);
            let effective_processing_time = raw_processing_time / machine.speed;
            let attributes = job_attributes.get(job_id);
            let primary_score = operation_score(
                policy,
                operation,
                attributes,
                effective_processing_time,
                current_time,
                machine_count,
            )?;
            // The machine-level tie-break follows DynaSchedBench's LIT convention:
            // earliest available_from, then machine ID. Speed is already reflected
            // in the machine-specific processing duration.
            let secondary_score = machine.available_from.max(current_time);
            drafts.push(Draft {
                job_id: job_id.to_string(),
                machine_group: machine_group.to_string(),
                machine_id: machine_id.to_string(),
                operation_index: operation.operation,
                machine_status: machine.status.clone(),
                machine_available_from: machine.available_from,
                effective_processing_time,
                primary_score,
                secondary_score,
            });
        }
    }

    if drafts.is_empty() {
        return Err(fail("legal_action_set_produced_no_machine_candidates"));
    }

    drafts.sort_by(|left, right| {
        left.primary_score
            .total_cmp(&right.primary_score)
            .then_with(|| left.secondary_score.total_cmp(&right.secondary_score))
            .then_with(|| left.job_id.cmp(&right.job_id))
            .then_with(|| left.machine_group.cmp(&right.machine_group))
            .then_with(|| left.machine_id.cmp(&right.machine_id))
    });

    // Deduplicate a job/group action: the first machine is its LIT selection.
    let mut seen_operations = BTreeSet::new();
    let mut ranked_actions = Vec::new();
    for draft in drafts {
        if !seen_operations.insert((draft.job_id.clone(), draft.machine_group.clone())) {
            continue;
        }
        ranked_actions.push(RankedAction {
            rank: ranked_actions.len() + 1,
            primary_score: draft.primary_score,
            secondary_score: draft.secondary_score,
            job_id: draft.job_id,
            machine_group: draft.machine_group,
            machine_id: draft.machine_id,
            operation_index: draft.operation_index,
            machine_status: draft.machine_status,
            machine_available_from: draft.machine_available_from,
            effective_processing_time: draft.effective_processing_time,
        });
    }

    let first = ranked_actions
        .first()
        .ok_or_else(|| fail("ranked_action_list_empty"))?;
    let selected = SelectedAction {
        job_id: first.job_id.clone(),
        machine_group: first.machine_group.clone(),
        machine_id: first.machine_id.clone(),
    };

    // Re-check the exact (job, group, machine) tuple against the input legal set.
    let selected_is_legal = legal_actions.iter().any(|item| {
        item.get("job_id").and_then(Value::as_str) == Some(selected.job_id.as_str())
            && item.get("machine_group").and_then(Value::as_str)
                == Some(selected.machine_group.as_str())
            && item
                .get("machine_candidates")
                .and_then(Value::as_array)
                .is_some_and(|items| {
                    items
                        .iter()
                        .any(|machine| machine.as_str() == Some(selected.machine_id.as_str()))
                })
    });
    if !selected_is_legal {
        return Err(fail("selected_action_not_in_legal_action_set"));
    }

    Ok(SelectionOutput {
        schema_id: SELECTION_SCHEMA_ID,
        benchmark_id: BENCHMARK_ID,
        bridge_version: BRIDGE_VERSION,
        episode_id,
        decision_index,
        observation_profile,
        policy_id: policy.id(),
        decision_envelope_digest: digest_value(envelope)?,
        status: "SELECTED".to_string(),
        candidate_count: ranked_actions.len(),
        ranked_actions,
        selected_action: Some(selected),
        selected_action_is_legal: selected_is_legal,
        claim_ceiling: CLAIM_CEILING,
    })
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        return Err(
            "usage: mfg-policy-dsbx-bridge <spt|edd|mwkr|least-slack|critical-ratio|scarcity-first|value-density|priority|fifo|lpt|mopnr|lopnr> <decision-envelope.json>"
                .into(),
        );
    }
    let policy = Policy::parse(&args[1])?;
    let bytes =
        std::fs::read(&args[2]).map_err(|error| fail(format!("decision_envelope_read:{error}")))?;
    let envelope: Value = serde_json::from_slice(&bytes)
        .map_err(|error| fail(format!("decision_envelope_json:{error}")))?;
    let output = rank(policy, &envelope)?;
    let output_value = serde_json::to_value(&output)
        .map_err(|error| fail(format!("policy_selection_serialize:{error}")))?;
    validate_schema(&output_value, SELECTION_SCHEMA_JSON, "policy_selection")?;
    println!(
        "{}",
        serde_json::to_string_pretty(&output_value)
            .map_err(|error| fail(format!("policy_selection_json:{error}")))?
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

    const UPSTREAM_COMMIT: &str = "08975bf4a0473c5dff9177393bc6743db9ddc946";

    fn envelope(profile: &str) -> Value {
        let mut value = json!({
            "schema_id": ENVELOPE_SCHEMA_ID,
            "benchmark_id": BENCHMARK_ID,
            "bridge_version": BRIDGE_VERSION,
            "upstream_package_version": "0.3.0",
            "upstream_commit_sha": UPSTREAM_COMMIT,
            "episode_id": "EPISODE-01",
            "decision_index": 4,
            "observation_profile": profile,
            "observation": {
                "time": 10.0,
                "ready_ops": [
                    {
                        "job_id": "JOB-1", "operation": 0, "machine_group": "CUT",
                        "process_time": 4.0, "proc_time_by_machine": {"M-1": 4.0, "M-2": 1.0},
                        "remaining_work": 10.0, "remaining_ops": 2, "flexibility": 2,
                        "priority": 1.0, "release_time": 0.0, "arrival_time": 0.0
                    },
                    {
                        "job_id": "JOB-2", "operation": 0, "machine_group": "CUT",
                        "process_time": 2.0, "proc_time_by_machine": {"M-1": 2.0},
                        "remaining_work": 4.0, "remaining_ops": 1, "flexibility": 1,
                        "priority": 2.0, "release_time": 2.0, "arrival_time": 2.0
                    }
                ],
                "machines": {"M-1": 12.0, "M-2": 10.0}
            },
            "legal_actions": [
                {"job_id": "JOB-1", "machine_group": "CUT", "machine_candidates": ["M-1", "M-2"]},
                {"job_id": "JOB-2", "machine_group": "CUT", "machine_candidates": ["M-1"]}
            ],
            "machine_states": [
                {"machine_id": "M-1", "group": "CUT", "status": "busy", "available_from": 12.0, "speed": 1.0},
                {"machine_id": "M-2", "group": "CUT", "status": "idle", "available_from": 10.0, "speed": 1.0}
            ],
            "claim_ceiling": "Sanitized DynaSchedBench policy decision only. This envelope contains no pending-event stream, scenario seed, scenario ID, evaluator label or external qualification proof; selected actions remain simulator proposals and are not production authorization."
        });
        if profile == "L2" || profile == "L3" {
            value["observation"]["system_context"] = json!({
                "wip_count": 2,
                "num_jobs_arrived": 2,
                "num_jobs_completed": 0,
                "num_jobs_cancelled": 0,
                "event_counters": {}
            });
        }
        if profile == "L3" {
            value["observation"]["job_attributes"] = json!([
                {"job_id": "JOB-1", "due_date": 24.0, "weight": 1.0},
                {"job_id": "JOB-2", "due_date": 16.0, "weight": 5.0}
            ]);
        }
        value
    }

    #[test]
    fn spt_scores_with_resource_specific_processing_times_and_lit_tiebreak() {
        let output = rank(Policy::Spt, &envelope("L1")).unwrap();
        assert_eq!(output.status, "SELECTED");
        assert_eq!(output.selected_action.as_ref().unwrap().job_id, "JOB-1");
        assert_eq!(output.selected_action.as_ref().unwrap().machine_id, "M-2");
        assert!(output.selected_action_is_legal);
    }

    #[test]
    fn edd_requires_due_date_context_and_selects_earliest_due_job() {
        let output = rank(Policy::Edd, &envelope("L3")).unwrap();
        assert_eq!(output.selected_action.unwrap().job_id, "JOB-2");
    }

    #[test]
    fn mwkr_prioritizes_more_remaining_work() {
        let output = rank(Policy::Mwkr, &envelope("L1")).unwrap();
        assert_eq!(output.selected_action.unwrap().job_id, "JOB-1");
    }

    #[test]
    fn scarcity_first_prioritizes_fewer_legal_machine_candidates() {
        let output = rank(Policy::ScarcityFirst, &envelope("L1")).unwrap();
        assert_eq!(output.selected_action.unwrap().job_id, "JOB-2");
    }

    #[test]
    fn value_density_uses_weighted_remaining_work() {
        let output = rank(Policy::ValueDensity, &envelope("L3")).unwrap();
        assert_eq!(output.selected_action.unwrap().job_id, "JOB-2");
    }

    #[test]
    fn missing_profile_specific_due_date_fails_closed() {
        let mut input = envelope("L1");
        input["observation"].as_object_mut().unwrap().remove("job_attributes");
        let error = rank(Policy::Edd, &input).unwrap_err();
        assert_eq!(error, "policy_requires_due_date_in_observation_profile");
    }

    #[test]
    fn no_legal_actions_returns_no_action_for_environment_time_advance() {
        let mut input = envelope("L1");
        input["legal_actions"] = json!([]);
        let output = rank(Policy::Spt, &input).unwrap();
        assert_eq!(output.status, "NO_ACTION");
        assert!(output.selected_action.is_none());
    }

    #[test]
    fn future_event_stream_and_seed_metadata_are_rejected_by_schema() {
        let mut input = envelope("L1");
        input["pending_events"] = json!([{"time": 11.0, "event_type": "BREAKDOWN"}]);
        let error = rank(Policy::Spt, &input).unwrap_err();
        assert!(error.starts_with("decision_envelope_schema_validation:"));
    }

    #[test]
    fn legal_action_machine_must_exist_and_match_group() {
        let mut input = envelope("L1");
        input["legal_actions"][0]["machine_candidates"] = json!(["MISSING"]);
        let error = rank(Policy::Spt, &input).unwrap_err();
        assert_eq!(error, "legal_action_machine_missing_from_snapshot");
    }

    #[test]
    fn profile_specific_attributes_cannot_describe_non_ready_jobs() {
        let mut input = envelope("L3");
        input["observation"]["job_attributes"][1]["job_id"] = Value::from("FUTURE-JOB");
        let error = rank(Policy::Spt, &input).unwrap_err();
        assert_eq!(error, "job_attributes_exposes_non_ready_job");
    }
}
