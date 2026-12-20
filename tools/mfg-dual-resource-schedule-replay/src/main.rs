use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::process::ExitCode;

const CASE_JSON: &str =
    include_str!("../../../fixtures/manufacturing/mfg_dual_resource_schedule_case_v0_1.json");
const CERTIFICATE_JSON: &str = include_str!(
    "../../../fixtures/manufacturing/mfg_dual_resource_schedule_certificate_v0_1.json"
);
const CASE_SCHEMA_JSON: &str =
    include_str!("../../../schemas/manufacturing/mfg_dual_resource_schedule_case_v0_1.schema.json");
const CERTIFICATE_SCHEMA_JSON: &str = include_str!(
    "../../../schemas/manufacturing/mfg_dual_resource_schedule_certificate_v0_1.schema.json"
);

fn fail(message: impl Into<String>) -> String {
    message.into()
}

fn validate_schema(instance: &serde_json::Value, schema_source: &str) -> Result<(), String> {
    let schema: serde_json::Value = serde_json::from_str(schema_source)
        .map_err(|error| fail(format!("schema_parse:{error}")))?;
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .map_err(|error| fail(format!("schema_compile:{error}")))?;
    validator
        .validate(instance)
        .map_err(|error| fail(format!("schema_validation:{error}")))
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Interval {
    start_tick: u64,
    end_tick: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MachineSetup {
    from_setup_family_id: String,
    to_setup_family_id: String,
    duration_ticks: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerTransition {
    from_pool_id: String,
    to_pool_id: String,
    setup_ticks: u64,
    cleaning_ticks: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Machine {
    resource_id: String,
    capabilities: Vec<String>,
    initial_setup_family_id: String,
    availability: Vec<Interval>,
    setup_transitions: Vec<MachineSetup>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Worker {
    worker_id: String,
    skills: Vec<String>,
    initial_pool_id: String,
    availability: Vec<Interval>,
    transitions: Vec<WorkerTransition>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum OperationType {
    MachineOnly,
    WorkerOnly,
    MachineAndWorker,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mode {
    mode_id: String,
    machine_id: Option<String>,
    worker_id: Option<String>,
    duration_ticks: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum OperationState {
    Ready,
    InProcess,
    Committed,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum ResourceType {
    Machine,
    Worker,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Operation {
    operation_id: String,
    job_id: String,
    predecessor_operation_ids: Vec<String>,
    operation_type: OperationType,
    required_capability: Option<String>,
    required_skill_id: Option<String>,
    setup_family_id: Option<String>,
    pool_id: Option<String>,
    initial_state: OperationState,
    remaining_work_ticks: Option<u64>,
    modes: Vec<Mode>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct CarryInReservation {
    resource_type: ResourceType,
    resource_id: String,
    operation_id: String,
    start_tick: u64,
    end_tick: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProcessWindow {
    from_operation_id: String,
    to_operation_id: String,
    minimum_lag_ticks: u64,
    maximum_lag_ticks: u64,
    out_of_window_disposition: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(rename = "$schema")]
    json_schema: String,
    schema_id: String,
    case_id: String,
    horizon_ticks: u64,
    machines: Vec<Machine>,
    workers: Vec<Worker>,
    operations: Vec<Operation>,
    initial_reservations: Vec<CarryInReservation>,
    process_windows: Vec<ProcessWindow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    operation_id: String,
    mode_id: String,
    start_tick: u64,
    end_tick: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum TransitionType {
    MachineSetup,
    WorkerSetup,
    WorkerCleaning,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResourceTransition {
    transition_id: String,
    transition_type: TransitionType,
    resource_id: String,
    owner_operation_id: String,
    from_state: String,
    to_state: String,
    start_tick: u64,
    end_tick: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScheduleCertificate {
    #[serde(rename = "$schema")]
    json_schema: String,
    schema_id: String,
    certificate_id: String,
    case_id: String,
    assignments: Vec<Assignment>,
    transitions: Vec<ResourceTransition>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct ReplayReport {
    case_id: String,
    certificate_id: String,
    operation_count: usize,
    makespan_ticks: u64,
    machine_setup_ticks: u64,
    worker_setup_ticks: u64,
    worker_cleaning_ticks: u64,
    tiny_oracle_best_makespan_ticks: u64,
    tiny_oracle_candidate_count: usize,
    tiny_oracle_feasible_schedule_count: usize,
    candidate_makespan_regret_ticks: u64,
    hard_violations: usize,
    physical_schedule_verified: bool,
    production_release_authorized: bool,
    machine_commands_issued: bool,
    claim_ceiling: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ResourceKind {
    Machine,
    Worker,
}

#[derive(Debug, Clone)]
struct Reservation {
    resource_kind: ResourceKind,
    resource_id: String,
    owner_id: String,
    start_tick: u64,
    end_tick: u64,
}

fn interval_is_valid(start: u64, end: u64, horizon: u64) -> bool {
    start < end && end <= horizon
}

fn fits_one_availability_interval(interval: &Interval, start: u64, end: u64) -> bool {
    interval.start_tick <= start && end <= interval.end_tick
}

fn validate_case(case: &Case) -> Result<(), String> {
    if case.json_schema != "https://json-schema.org/draft/2020-12/schema"
        || case.schema_id != "mfg-dual-resource-schedule-case-v0.1"
        || case.case_id.trim().is_empty()
        || case.horizon_ticks == 0
    {
        return Err(fail("case_metadata_invalid"));
    }

    let mut machine_ids = HashSet::new();
    for machine in &case.machines {
        if machine.resource_id.trim().is_empty()
            || !machine_ids.insert(machine.resource_id.as_str())
            || machine.capabilities.is_empty()
        {
            return Err(fail("machine_identity_or_capabilities_invalid"));
        }
        let mut setup_keys = HashSet::new();
        for setup in &machine.setup_transitions {
            if setup.from_setup_family_id.trim().is_empty()
                || setup.to_setup_family_id.trim().is_empty()
                || !setup_keys.insert((
                    setup.from_setup_family_id.as_str(),
                    setup.to_setup_family_id.as_str(),
                ))
            {
                return Err(fail("machine_setup_matrix_invalid"));
            }
        }
    }

    let mut worker_ids = HashSet::new();
    for worker in &case.workers {
        if worker.worker_id.trim().is_empty()
            || !worker_ids.insert(worker.worker_id.as_str())
            || worker.skills.is_empty()
        {
            return Err(fail("worker_identity_or_skills_invalid"));
        }
        let mut transition_keys = HashSet::new();
        for transition in &worker.transitions {
            if transition.from_pool_id.trim().is_empty()
                || transition.to_pool_id.trim().is_empty()
                || !transition_keys.insert((
                    transition.from_pool_id.as_str(),
                    transition.to_pool_id.as_str(),
                ))
            {
                return Err(fail("worker_transition_matrix_invalid"));
            }
        }
    }

    let mut operation_ids = HashSet::new();
    for operation in &case.operations {
        if operation.operation_id.trim().is_empty()
            || operation.job_id.trim().is_empty()
            || !operation_ids.insert(operation.operation_id.as_str())
            || operation.modes.is_empty()
        {
            return Err(fail("operation_identity_or_modes_invalid"));
        }
        match operation.operation_type {
            OperationType::MachineOnly
                if operation.required_capability.is_some()
                    && operation.required_skill_id.is_none()
                    && operation.pool_id.is_none() => {}
            OperationType::WorkerOnly
                if operation.required_capability.is_none()
                    && operation.required_skill_id.is_some()
                    && operation.pool_id.is_some() => {}
            OperationType::MachineAndWorker
                if operation.required_capability.is_some()
                    && operation.required_skill_id.is_some()
                    && operation.setup_family_id.is_some()
                    && operation.pool_id.is_some() => {}
            _ => return Err(fail("operation_type_requirement_mismatch")),
        }
        for mode in &operation.modes {
            match operation.operation_type {
                OperationType::MachineOnly
                    if mode.machine_id.is_some() && mode.worker_id.is_none() => {}
                OperationType::WorkerOnly
                    if mode.machine_id.is_none() && mode.worker_id.is_some() => {}
                OperationType::MachineAndWorker
                    if mode.machine_id.is_some() && mode.worker_id.is_some() => {}
                _ => return Err(fail("mode_resource_bundle_mismatches_operation_type")),
            }
            if let (Some(machine_id), Some(capability)) = (
                mode.machine_id.as_ref(),
                operation.required_capability.as_ref(),
            ) {
                let machine = case
                    .machines
                    .iter()
                    .find(|machine| machine.resource_id == *machine_id)
                    .ok_or_else(|| fail("mode_references_unknown_machine"))?;
                if !machine.capabilities.contains(capability) {
                    return Err(fail("machine_lacks_required_capability"));
                }
            }
            if let (Some(worker_id), Some(skill)) = (
                mode.worker_id.as_ref(),
                operation.required_skill_id.as_ref(),
            ) {
                let worker = case
                    .workers
                    .iter()
                    .find(|worker| worker.worker_id == *worker_id)
                    .ok_or_else(|| fail("mode_references_unknown_worker"))?;
                if !worker.skills.contains(skill) {
                    return Err(fail("worker_lacks_required_skill"));
                }
            }
        }
    }

    for operation in &case.operations {
        match operation.initial_state {
            OperationState::InProcess => {
                if operation.remaining_work_ticks.unwrap_or(0) == 0 || operation.modes.len() != 1 {
                    return Err(fail(
                        "in_process_operation_requires_remaining_work_and_one_frozen_mode",
                    ));
                }
            }
            OperationState::Ready | OperationState::Committed => {
                if operation.remaining_work_ticks.is_some() {
                    return Err(fail("non_in_process_operation_has_remaining_work"));
                }
            }
        }
    }

    let mut carry_in_by_operation: HashMap<&str, Vec<&CarryInReservation>> = HashMap::new();
    let mut carry_in_resource_keys = HashSet::new();
    for reservation in &case.initial_reservations {
        if reservation.operation_id.trim().is_empty()
            || reservation.resource_id.trim().is_empty()
            || !interval_is_valid(
                reservation.start_tick,
                reservation.end_tick,
                case.horizon_ticks,
            )
            || reservation.start_tick != 0
            || !carry_in_resource_keys.insert((
                reservation.resource_type,
                reservation.resource_id.as_str(),
                reservation.operation_id.as_str(),
            ))
        {
            return Err(fail("carry_in_reservation_identity_or_interval_invalid"));
        }
        let operation = case
            .operations
            .iter()
            .find(|operation| operation.operation_id == reservation.operation_id)
            .ok_or_else(|| fail("carry_in_reservation_operation_unknown"))?;
        if operation.initial_state != OperationState::InProcess
            || operation.remaining_work_ticks != Some(reservation.end_tick - reservation.start_tick)
        {
            return Err(fail(
                "carry_in_reservation_not_bound_to_in_process_operation",
            ));
        }
        let resource_exists = match reservation.resource_type {
            ResourceType::Machine => case
                .machines
                .iter()
                .any(|machine| machine.resource_id == reservation.resource_id),
            ResourceType::Worker => case
                .workers
                .iter()
                .any(|worker| worker.worker_id == reservation.resource_id),
        };
        if !resource_exists {
            return Err(fail("carry_in_reservation_resource_unknown"));
        }
        carry_in_by_operation
            .entry(reservation.operation_id.as_str())
            .or_default()
            .push(reservation);
    }
    for operation in &case.operations {
        if operation.initial_state == OperationState::InProcess {
            let reservations = carry_in_by_operation
                .get(operation.operation_id.as_str())
                .ok_or_else(|| fail("in_process_operation_missing_carry_in_reservation"))?;
            let mode = &operation.modes[0];
            let mut expected = BTreeSet::new();
            if let Some(machine_id) = mode.machine_id.as_deref() {
                expected.insert((ResourceType::Machine, machine_id));
            }
            if let Some(worker_id) = mode.worker_id.as_deref() {
                expected.insert((ResourceType::Worker, worker_id));
            }
            let actual: BTreeSet<(ResourceType, &str)> = reservations
                .iter()
                .map(|reservation| {
                    (reservation.resource_type, reservation.resource_id.as_str())
                })
                .collect();
            if actual != expected
                || mode.duration_ticks != operation.remaining_work_ticks.unwrap_or(0)
            {
                return Err(fail(
                    "carry_in_reservation_resource_bundle_or_duration_mismatch",
                ));
            }
        }
    }

    for operation in &case.operations {
        for predecessor in &operation.predecessor_operation_ids {
            if !operation_ids.contains(predecessor.as_str()) {
                return Err(fail("precedence_references_unknown_operation"));
            }
            let predecessor_operation = case
                .operations
                .iter()
                .find(|candidate| candidate.operation_id == *predecessor)
                .expect("operation ID validated");
            if predecessor_operation.job_id != operation.job_id {
                return Err(fail("cross_job_precedence_not_supported"));
            }
        }
    }

    for window in &case.process_windows {
        let operation = case
            .operations
            .iter()
            .find(|operation| operation.operation_id == window.to_operation_id)
            .ok_or_else(|| fail("process_window_target_unknown"))?;
        if !operation
            .predecessor_operation_ids
            .contains(&window.from_operation_id)
        {
            return Err(fail("process_window_not_bound_to_precedence_edge"));
        }
        if window.minimum_lag_ticks > window.maximum_lag_ticks
            || window.out_of_window_disposition.trim().is_empty()
        {
            return Err(fail("process_window_bounds_or_disposition_invalid"));
        }
    }
    Ok(())
}

fn find_mode<'a>(operation: &'a Operation, mode_id: &str) -> Result<&'a Mode, String> {
    operation
        .modes
        .iter()
        .find(|mode| mode.mode_id == mode_id)
        .ok_or_else(|| fail("assignment_uses_unknown_mode"))
}

fn validate_certificate(
    case: &Case,
    certificate: &ScheduleCertificate,
) -> Result<ReplayReport, String> {
    validate_case(case)?;
    if certificate.json_schema != "https://json-schema.org/draft/2020-12/schema"
        || certificate.schema_id != "mfg-dual-resource-schedule-certificate-v0.1"
        || certificate.case_id != case.case_id
        || certificate.certificate_id.trim().is_empty()
    {
        return Err(fail("certificate_metadata_invalid"));
    }

    let operations_by_id: HashMap<&str, &Operation> = case
        .operations
        .iter()
        .map(|operation| (operation.operation_id.as_str(), operation))
        .collect();
    let mut assignment_by_operation: HashMap<&str, &Assignment> = HashMap::new();
    let mut assignment_mode_by_operation: HashMap<&str, &Mode> = HashMap::new();
    let mut reservations = Vec::new();

    for assignment in &certificate.assignments {
        if !interval_is_valid(
            assignment.start_tick,
            assignment.end_tick,
            case.horizon_ticks,
        ) {
            return Err(fail("assignment_interval_invalid"));
        }
        let operation = operations_by_id
            .get(assignment.operation_id.as_str())
            .ok_or_else(|| fail("assignment_references_unknown_operation"))?;
        if assignment_by_operation
            .insert(assignment.operation_id.as_str(), assignment)
            .is_some()
        {
            return Err(fail("duplicate_operation_assignment"));
        }
        let mode = find_mode(operation, &assignment.mode_id)?;
        if assignment.end_tick - assignment.start_tick != mode.duration_ticks {
            return Err(fail("assignment_duration_mismatch"));
        }
        if operation.initial_state == OperationState::InProcess {
            let carry_in: Vec<&CarryInReservation> = case
                .initial_reservations
                .iter()
                .filter(|reservation| reservation.operation_id == assignment.operation_id)
                .collect();
            if assignment.start_tick != 0
                || assignment.end_tick != operation.remaining_work_ticks.unwrap_or(0)
                || carry_in.iter().any(|reservation| {
                    reservation.start_tick != assignment.start_tick
                        || reservation.end_tick != assignment.end_tick
                        || match reservation.resource_type {
                            ResourceType::Machine => {
                                mode.machine_id.as_deref() != Some(reservation.resource_id.as_str())
                            }
                            ResourceType::Worker => {
                                mode.worker_id.as_deref() != Some(reservation.resource_id.as_str())
                            }
                        }
                })
            {
                return Err(fail("carry_in_assignment_mismatch"));
            }
        }
        assignment_mode_by_operation.insert(assignment.operation_id.as_str(), mode);
        if let Some(machine_id) = mode.machine_id.as_ref() {
            reservations.push(Reservation {
                resource_kind: ResourceKind::Machine,
                resource_id: machine_id.clone(),
                owner_id: assignment.operation_id.clone(),
                start_tick: assignment.start_tick,
                end_tick: assignment.end_tick,
            });
        }
        if let Some(worker_id) = mode.worker_id.as_ref() {
            reservations.push(Reservation {
                resource_kind: ResourceKind::Worker,
                resource_id: worker_id.clone(),
                owner_id: assignment.operation_id.clone(),
                start_tick: assignment.start_tick,
                end_tick: assignment.end_tick,
            });
        }
    }

    if assignment_by_operation.len() != case.operations.len() {
        return Err(fail("schedule_does_not_cover_all_operations"));
    }

    let mut transition_ids = HashSet::new();
    let mut used_transition_ids = HashSet::new();
    for transition in &certificate.transitions {
        if transition.transition_id.trim().is_empty()
            || !transition_ids.insert(transition.transition_id.as_str())
            || !interval_is_valid(
                transition.start_tick,
                transition.end_tick,
                case.horizon_ticks,
            )
        {
            return Err(fail("resource_transition_identity_or_interval_invalid"));
        }
        let owner = operations_by_id
            .get(transition.owner_operation_id.as_str())
            .ok_or_else(|| fail("resource_transition_owner_unknown"))?;
        let allowed = match transition.transition_type {
            TransitionType::MachineSetup => {
                owner.setup_family_id.is_some()
                    && case
                        .machines
                        .iter()
                        .any(|machine| machine.resource_id == transition.resource_id)
            }
            TransitionType::WorkerSetup | TransitionType::WorkerCleaning => {
                owner.pool_id.is_some()
                    && case
                        .workers
                        .iter()
                        .any(|worker| worker.worker_id == transition.resource_id)
            }
        };
        if !allowed || transition.from_state == transition.to_state {
            return Err(fail("resource_transition_scope_invalid"));
        }
        let kind = match transition.transition_type {
            TransitionType::MachineSetup => ResourceKind::Machine,
            TransitionType::WorkerSetup | TransitionType::WorkerCleaning => ResourceKind::Worker,
        };
        reservations.push(Reservation {
            resource_kind: kind,
            resource_id: transition.resource_id.clone(),
            owner_id: transition.owner_operation_id.clone(),
            start_tick: transition.start_tick,
            end_tick: transition.end_tick,
        });
    }

    for assignment in &certificate.assignments {
        let operation = operations_by_id[assignment.operation_id.as_str()];
        for predecessor_id in &operation.predecessor_operation_ids {
            let predecessor = assignment_by_operation
                .get(predecessor_id.as_str())
                .ok_or_else(|| fail("predecessor_assignment_missing"))?;
            if predecessor.end_tick > assignment.start_tick {
                return Err(fail("precedence_violation"));
            }
            if let Some(window) = case.process_windows.iter().find(|window| {
                window.from_operation_id == *predecessor_id
                    && window.to_operation_id == operation.operation_id
            }) {
                let lag = assignment.start_tick - predecessor.end_tick;
                if lag < window.minimum_lag_ticks || lag > window.maximum_lag_ticks {
                    return Err(fail(format!(
                        "process_window_violation:{}:{}",
                        window.from_operation_id, window.to_operation_id
                    )));
                }
            }
        }
    }

    let mut by_resource: BTreeMap<(ResourceKind, String), Vec<&Reservation>> = BTreeMap::new();
    for reservation in &reservations {
        by_resource
            .entry((reservation.resource_kind, reservation.resource_id.clone()))
            .or_default()
            .push(reservation);
    }
    for intervals in by_resource.values_mut() {
        intervals.sort_by(|left, right| {
            left.start_tick
                .cmp(&right.start_tick)
                .then_with(|| left.end_tick.cmp(&right.end_tick))
                .then_with(|| left.owner_id.cmp(&right.owner_id))
        });
        if intervals
            .windows(2)
            .any(|pair| pair[0].end_tick > pair[1].start_tick)
        {
            return Err(fail("resource_interval_overlap"));
        }
    }

    let mut machine_setup_ticks = 0_u64;
    let mut worker_setup_ticks = 0_u64;
    let mut worker_cleaning_ticks = 0_u64;

    for machine in &case.machines {
        let mut machine_assignments: Vec<(&Assignment, &Operation)> = certificate
            .assignments
            .iter()
            .filter_map(|assignment| {
                let operation = operations_by_id[assignment.operation_id.as_str()];
                let mode = assignment_mode_by_operation[assignment.operation_id.as_str()];
                (mode.machine_id.as_deref() == Some(machine.resource_id.as_str()))
                    .then_some((assignment, operation))
            })
            .collect();
        machine_assignments.sort_by_key(|(assignment, _)| assignment.start_tick);
        let mut previous_family = machine.initial_setup_family_id.as_str();
        for (assignment, operation) in machine_assignments {
            let next_family = operation
                .setup_family_id
                .as_deref()
                .ok_or_else(|| fail("machine_operation_missing_setup_family"))?;
            let expected = machine
                .setup_transitions
                .iter()
                .find(|transition| {
                    transition.from_setup_family_id == previous_family
                        && transition.to_setup_family_id == next_family
                })
                .ok_or_else(|| fail("machine_setup_transition_not_defined"))?;
            let matching: Vec<&ResourceTransition> = certificate
                .transitions
                .iter()
                .filter(|transition| {
                    transition.transition_type == TransitionType::MachineSetup
                        && transition.resource_id == machine.resource_id
                        && transition.owner_operation_id == operation.operation_id
                })
                .collect();
            if expected.duration_ticks == 0 {
                if !matching.is_empty() {
                    return Err(fail("unnecessary_machine_setup_interval"));
                }
            } else {
                if matching.len() != 1 {
                    return Err(fail("machine_setup_interval_missing_or_duplicated"));
                }
                let transition = matching[0];
                if transition.from_state != previous_family
                    || transition.to_state != next_family
                    || transition.end_tick != assignment.start_tick
                    || transition.end_tick - transition.start_tick != expected.duration_ticks
                {
                    return Err(fail("machine_setup_interval_incorrect"));
                }
                used_transition_ids.insert(transition.transition_id.as_str());
                machine_setup_ticks += expected.duration_ticks;
            }
            previous_family = next_family;
        }
    }

    for worker in &case.workers {
        let mut worker_assignments: Vec<(&Assignment, &Operation)> = certificate
            .assignments
            .iter()
            .filter_map(|assignment| {
                let operation = operations_by_id[assignment.operation_id.as_str()];
                let mode = assignment_mode_by_operation[assignment.operation_id.as_str()];
                (mode.worker_id.as_deref() == Some(worker.worker_id.as_str()))
                    .then_some((assignment, operation))
            })
            .collect();
        worker_assignments.sort_by_key(|(assignment, _)| assignment.start_tick);
        let mut previous_pool = worker.initial_pool_id.as_str();
        for (assignment, operation) in worker_assignments {
            let next_pool = operation
                .pool_id
                .as_deref()
                .ok_or_else(|| fail("worker_operation_missing_pool"))?;
            let expected = worker
                .transitions
                .iter()
                .find(|transition| {
                    transition.from_pool_id == previous_pool && transition.to_pool_id == next_pool
                })
                .ok_or_else(|| fail("worker_pool_transition_not_defined"))?;
            let setup: Vec<&ResourceTransition> = certificate
                .transitions
                .iter()
                .filter(|transition| {
                    transition.transition_type == TransitionType::WorkerSetup
                        && transition.resource_id == worker.worker_id
                        && transition.owner_operation_id == operation.operation_id
                })
                .collect();
            let cleaning: Vec<&ResourceTransition> = certificate
                .transitions
                .iter()
                .filter(|transition| {
                    transition.transition_type == TransitionType::WorkerCleaning
                        && transition.resource_id == worker.worker_id
                        && transition.owner_operation_id == operation.operation_id
                })
                .collect();

            if expected.setup_ticks == 0 {
                if !setup.is_empty() {
                    return Err(fail("unnecessary_worker_setup_interval"));
                }
            } else {
                if setup.len() != 1 {
                    return Err(fail("worker_setup_interval_missing_or_duplicated"));
                }
                let transition = setup[0];
                if transition.from_state != previous_pool
                    || transition.to_state != next_pool
                    || transition.end_tick - transition.start_tick != expected.setup_ticks
                {
                    return Err(fail("worker_setup_interval_incorrect"));
                }
                used_transition_ids.insert(transition.transition_id.as_str());
                worker_setup_ticks += expected.setup_ticks;
            }

            if expected.cleaning_ticks == 0 {
                if !cleaning.is_empty() {
                    return Err(fail("unnecessary_worker_cleaning_interval"));
                }
            } else {
                if cleaning.len() != 1 {
                    return Err(fail("worker_cleaning_interval_missing_or_duplicated"));
                }
                let transition = cleaning[0];
                if transition.from_state != previous_pool
                    || transition.to_state != next_pool
                    || transition.end_tick - transition.start_tick != expected.cleaning_ticks
                {
                    return Err(fail("worker_cleaning_interval_incorrect"));
                }
                used_transition_ids.insert(transition.transition_id.as_str());
                worker_cleaning_ticks += expected.cleaning_ticks;
            }

            if let Some(setup_transition) = setup.first() {
                if let Some(cleaning_transition) = cleaning.first() {
                    if setup_transition.end_tick != cleaning_transition.start_tick
                        || cleaning_transition.end_tick != assignment.start_tick
                    {
                        return Err(fail("worker_setup_cleaning_chronology_invalid"));
                    }
                } else if setup_transition.end_tick != assignment.start_tick {
                    return Err(fail("worker_setup_chronology_invalid"));
                }
            } else if let Some(cleaning_transition) = cleaning.first()
                && cleaning_transition.end_tick != assignment.start_tick
            {
                return Err(fail("worker_cleaning_chronology_invalid"));
            }
            previous_pool = next_pool;
        }
    }

    if used_transition_ids.len() != certificate.transitions.len() {
        return Err(fail("unused_or_unbound_resource_transition"));
    }

    for reservation in &reservations {
        let availability = match reservation.resource_kind {
            ResourceKind::Machine => {
                &case
                    .machines
                    .iter()
                    .find(|machine| machine.resource_id == reservation.resource_id)
                    .ok_or_else(|| fail("reservation_machine_missing"))?
                    .availability
            }
            ResourceKind::Worker => {
                &case
                    .workers
                    .iter()
                    .find(|worker| worker.worker_id == reservation.resource_id)
                    .ok_or_else(|| fail("reservation_worker_missing"))?
                    .availability
            }
        };
        if !availability.iter().any(|interval| {
            fits_one_availability_interval(interval, reservation.start_tick, reservation.end_tick)
        }) {
            return Err(fail("resource_reservation_outside_availability"));
        }
    }

    let makespan_ticks = certificate
        .assignments
        .iter()
        .map(|assignment| assignment.end_tick)
        .max()
        .unwrap_or(0);

    Ok(ReplayReport {
        case_id: case.case_id.clone(),
        certificate_id: certificate.certificate_id.clone(),
        operation_count: certificate.assignments.len(),
        makespan_ticks,
        machine_setup_ticks,
        worker_setup_ticks,
        worker_cleaning_ticks,
        tiny_oracle_best_makespan_ticks: 0,
        tiny_oracle_candidate_count: 0,
        tiny_oracle_feasible_schedule_count: 0,
        candidate_makespan_regret_ticks: 0,
        hard_violations: 0,
        physical_schedule_verified: false,
        production_release_authorized: false,
        machine_commands_issued: false,
        claim_ceiling: "Synthetic deterministic schedule-certificate replay only; no physical execution or product acceptance claim.",
    })
}

#[derive(Debug, Clone, Default)]
struct OracleOutcome {
    best_makespan_ticks: Option<u64>,
    candidate_count: usize,
    feasible_schedule_count: usize,
}

fn derive_resource_transitions(
    case: &Case,
    assignments: &[Assignment],
) -> Result<Vec<ResourceTransition>, String> {
    let operation_by_id: HashMap<&str, &Operation> = case
        .operations
        .iter()
        .map(|operation| (operation.operation_id.as_str(), operation))
        .collect();
    let mut transitions = Vec::new();

    for machine in &case.machines {
        let mut sequence: Vec<(&Assignment, &Operation)> = assignments
            .iter()
            .filter_map(|assignment| {
                let operation = operation_by_id[assignment.operation_id.as_str()];
                let mode = operation
                    .modes
                    .iter()
                    .find(|mode| mode.mode_id == assignment.mode_id)?;
                (mode.machine_id.as_deref() == Some(machine.resource_id.as_str()))
                    .then_some((assignment, operation))
            })
            .collect();
        sequence.sort_by_key(|(assignment, _)| {
            (assignment.start_tick, assignment.operation_id.as_str())
        });

        let mut previous_family = machine.initial_setup_family_id.as_str();
        let mut previous_end_tick = 0_u64;
        for (assignment, operation) in sequence {
            let next_family = operation
                .setup_family_id
                .as_deref()
                .ok_or_else(|| fail("oracle_machine_operation_missing_setup_family"))?;
            let setup = machine
                .setup_transitions
                .iter()
                .find(|setup| {
                    setup.from_setup_family_id == previous_family
                        && setup.to_setup_family_id == next_family
                })
                .ok_or_else(|| fail("oracle_machine_setup_transition_missing"))?;
            if setup.duration_ticks > 0 {
                let start_tick = assignment
                    .start_tick
                    .checked_sub(setup.duration_ticks)
                    .ok_or_else(|| fail("oracle_machine_setup_before_horizon"))?;
                if start_tick < previous_end_tick {
                    return Err(fail("oracle_machine_setup_overlaps_previous_operation"));
                }
                transitions.push(ResourceTransition {
                    transition_id: format!(
                        "ORACLE-MACHINE-SETUP-{}-{}",
                        machine.resource_id, operation.operation_id
                    ),
                    transition_type: TransitionType::MachineSetup,
                    resource_id: machine.resource_id.clone(),
                    owner_operation_id: operation.operation_id.clone(),
                    from_state: previous_family.to_owned(),
                    to_state: next_family.to_owned(),
                    start_tick,
                    end_tick: assignment.start_tick,
                });
            }
            previous_family = next_family;
            previous_end_tick = assignment.end_tick;
        }
    }

    for worker in &case.workers {
        let mut sequence: Vec<(&Assignment, &Operation)> = assignments
            .iter()
            .filter_map(|assignment| {
                let operation = operation_by_id[assignment.operation_id.as_str()];
                let mode = operation
                    .modes
                    .iter()
                    .find(|mode| mode.mode_id == assignment.mode_id)?;
                (mode.worker_id.as_deref() == Some(worker.worker_id.as_str()))
                    .then_some((assignment, operation))
            })
            .collect();
        sequence.sort_by_key(|(assignment, _)| {
            (assignment.start_tick, assignment.operation_id.as_str())
        });

        let mut previous_pool = worker.initial_pool_id.as_str();
        let mut previous_end_tick = 0_u64;
        for (assignment, operation) in sequence {
            let next_pool = operation
                .pool_id
                .as_deref()
                .ok_or_else(|| fail("oracle_worker_operation_missing_pool"))?;
            let required = worker
                .transitions
                .iter()
                .find(|transition| {
                    transition.from_pool_id == previous_pool && transition.to_pool_id == next_pool
                })
                .ok_or_else(|| fail("oracle_worker_pool_transition_missing"))?;
            let total_transition_ticks = required
                .setup_ticks
                .checked_add(required.cleaning_ticks)
                .ok_or_else(|| fail("oracle_worker_transition_duration_overflow"))?;
            let transition_start = assignment
                .start_tick
                .checked_sub(total_transition_ticks)
                .ok_or_else(|| fail("oracle_worker_transition_before_horizon"))?;
            if transition_start < previous_end_tick {
                return Err(fail("oracle_worker_transition_overlaps_previous_operation"));
            }

            if required.setup_ticks > 0 {
                let setup_end = assignment.start_tick - required.cleaning_ticks;
                transitions.push(ResourceTransition {
                    transition_id: format!(
                        "ORACLE-WORKER-SETUP-{}-{}",
                        worker.worker_id, operation.operation_id
                    ),
                    transition_type: TransitionType::WorkerSetup,
                    resource_id: worker.worker_id.clone(),
                    owner_operation_id: operation.operation_id.clone(),
                    from_state: previous_pool.to_owned(),
                    to_state: next_pool.to_owned(),
                    start_tick: transition_start,
                    end_tick: setup_end,
                });
            }
            if required.cleaning_ticks > 0 {
                let cleaning_start = assignment.start_tick - required.cleaning_ticks;
                transitions.push(ResourceTransition {
                    transition_id: format!(
                        "ORACLE-WORKER-CLEAN-{}-{}",
                        worker.worker_id, operation.operation_id
                    ),
                    transition_type: TransitionType::WorkerCleaning,
                    resource_id: worker.worker_id.clone(),
                    owner_operation_id: operation.operation_id.clone(),
                    from_state: previous_pool.to_owned(),
                    to_state: next_pool.to_owned(),
                    start_tick: cleaning_start,
                    end_tick: assignment.start_tick,
                });
            }
            previous_pool = next_pool;
            previous_end_tick = assignment.end_tick;
        }
    }

    Ok(transitions)
}

fn enumerate_tiny_schedules(
    case: &Case,
    operation_index: usize,
    assignments: &mut Vec<Assignment>,
    outcome: &mut OracleOutcome,
) {
    if operation_index == case.operations.len() {
        outcome.candidate_count += 1;
        let Ok(transitions) = derive_resource_transitions(case, assignments) else {
            return;
        };
        let certificate = ScheduleCertificate {
            json_schema: "https://json-schema.org/draft/2020-12/schema".to_owned(),
            schema_id: "mfg-dual-resource-schedule-certificate-v0.1".to_owned(),
            certificate_id: "CERT-EXHAUSTIVE-TINY-ORACLE".to_owned(),
            case_id: case.case_id.clone(),
            assignments: assignments.clone(),
            transitions,
        };
        if let Ok(report) = validate_certificate(case, &certificate) {
            outcome.feasible_schedule_count += 1;
            outcome.best_makespan_ticks = Some(
                outcome
                    .best_makespan_ticks
                    .map_or(report.makespan_ticks, |best| {
                        best.min(report.makespan_ticks)
                    }),
            );
        }
        return;
    }

    let operation = &case.operations[operation_index];
    if operation.initial_state == OperationState::InProcess {
        let Some(reservation) = case
            .initial_reservations
            .iter()
            .find(|reservation| reservation.operation_id == operation.operation_id)
        else {
            return;
        };
        let Some(mode) = operation.modes.first() else {
            return;
        };
        assignments.push(Assignment {
            operation_id: operation.operation_id.clone(),
            mode_id: mode.mode_id.clone(),
            start_tick: reservation.start_tick,
            end_tick: reservation.end_tick,
        });
        enumerate_tiny_schedules(case, operation_index + 1, assignments, outcome);
        assignments.pop();
        return;
    }
    for mode in &operation.modes {
        for start_tick in 0..case.horizon_ticks {
            let end_tick = start_tick + mode.duration_ticks;
            if end_tick > case.horizon_ticks {
                continue;
            }
            assignments.push(Assignment {
                operation_id: operation.operation_id.clone(),
                mode_id: mode.mode_id.clone(),
                start_tick,
                end_tick,
            });
            enumerate_tiny_schedules(case, operation_index + 1, assignments, outcome);
            assignments.pop();
        }
    }
}

fn exact_tiny_oracle(case: &Case) -> Result<OracleOutcome, String> {
    validate_case(case)?;
    if case.operations.len() > 8 || case.horizon_ticks > 16 {
        return Err(fail("tiny_exact_oracle_envelope_exceeded"));
    }
    let mut outcome = OracleOutcome::default();
    enumerate_tiny_schedules(case, 0, &mut Vec::new(), &mut outcome);
    if outcome.feasible_schedule_count == 0 || outcome.best_makespan_ticks.is_none() {
        return Err(fail("tiny_exact_oracle_found_no_feasible_schedule"));
    }
    Ok(outcome)
}

fn load() -> Result<ReplayReport, String> {
    let case_value: serde_json::Value =
        serde_json::from_str(CASE_JSON).map_err(|error| fail(format!("case_parse:{error}")))?;
    let certificate_value: serde_json::Value = serde_json::from_str(CERTIFICATE_JSON)
        .map_err(|error| fail(format!("certificate_parse:{error}")))?;
    validate_schema(&case_value, CASE_SCHEMA_JSON)?;
    validate_schema(&certificate_value, CERTIFICATE_SCHEMA_JSON)?;
    let case: Case = serde_json::from_value(case_value)
        .map_err(|error| fail(format!("case_deserialize:{error}")))?;
    let certificate: ScheduleCertificate = serde_json::from_value(certificate_value)
        .map_err(|error| fail(format!("certificate_deserialize:{error}")))?;
    let mut report = validate_certificate(&case, &certificate)?;
    let oracle = exact_tiny_oracle(&case)?;
    let best = oracle
        .best_makespan_ticks
        .ok_or_else(|| fail("tiny_exact_oracle_missing_best_makespan"))?;
    report.tiny_oracle_best_makespan_ticks = best;
    report.tiny_oracle_candidate_count = oracle.candidate_count;
    report.tiny_oracle_feasible_schedule_count = oracle.feasible_schedule_count;
    report.candidate_makespan_regret_ticks = report.makespan_ticks - best;
    Ok(report)
}

fn main() -> ExitCode {
    match load().and_then(|report| {
        serde_json::to_string_pretty(&report)
            .map_err(|error| fail(format!("report_serialize:{error}")))
    }) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mfg_dual_resource_schedule_replay_failed:{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixtures() -> (Case, ScheduleCertificate) {
        let case: Case = serde_json::from_str(CASE_JSON).expect("case fixture");
        let certificate: ScheduleCertificate =
            serde_json::from_str(CERTIFICATE_JSON).expect("certificate fixture");
        (case, certificate)
    }

    #[test]
    fn strict_schemas_and_frozen_schedule_replay_pass() {
        let report = load().expect("frozen schedule replay");
        assert_eq!(report.operation_count, 3);
        assert_eq!(report.makespan_ticks, 7);
        assert_eq!(report.machine_setup_ticks, 1);
        assert_eq!(report.worker_setup_ticks, 1);
        assert_eq!(report.worker_cleaning_ticks, 1);
        assert_eq!(report.hard_violations, 0);
        assert!(!report.physical_schedule_verified);
        assert!(!report.production_release_authorized);
        assert!(!report.machine_commands_issued);
    }

    #[test]
    fn exhaustive_tiny_oracle_finds_better_schedule_than_frozen_candidate() {
        let report = load().expect("candidate and exact oracle");
        assert_eq!(report.makespan_ticks, 7);
        assert_eq!(report.tiny_oracle_best_makespan_ticks, 5);
        assert_eq!(report.candidate_makespan_regret_ticks, 2);
        assert_eq!(report.tiny_oracle_candidate_count, 480);
        assert!(report.tiny_oracle_feasible_schedule_count > 0);
    }

    #[test]
    fn case_contains_two_machines_and_two_workers_with_carry_in() {
        let (case, _) = fixtures();
        assert_eq!(case.machines.len(), 2);
        assert_eq!(case.workers.len(), 2);
        let in_process = case
            .operations
            .iter()
            .find(|operation| operation.initial_state == OperationState::InProcess)
            .unwrap();
        assert_eq!(in_process.operation_id, "JOB-A-OP-0");
        assert_eq!(case.initial_reservations.len(), 1);
        assert_eq!(case.initial_reservations[0].resource_id, "MACHINE-0");
    }

    #[test]
    fn in_process_carry_in_assignment_cannot_be_moved() {
        let (case, mut certificate) = fixtures();
        let carry_in = certificate
            .assignments
            .iter_mut()
            .find(|assignment| assignment.operation_id == "JOB-A-OP-0")
            .unwrap();
        carry_in.start_tick = 1;
        carry_in.end_tick = 3;
        assert_eq!(
            validate_certificate(&case, &certificate),
            Err("carry_in_assignment_mismatch".to_owned())
        );
    }

    #[test]
    fn duplicate_operation_assignment_fails_closed() {
        let (case, mut certificate) = fixtures();
        certificate
            .assignments
            .push(certificate.assignments[0].clone());
        assert_eq!(
            validate_certificate(&case, &certificate),
            Err("duplicate_operation_assignment".to_owned())
        );
    }

    #[test]
    fn omitted_operation_assignment_fails_closed() {
        let (case, mut certificate) = fixtures();
        certificate.assignments.pop();
        assert_eq!(
            validate_certificate(&case, &certificate),
            Err("schedule_does_not_cover_all_operations".to_owned())
        );
    }

    #[test]
    fn resource_overlap_fails_closed() {
        let (case, mut certificate) = fixtures();
        let cleaning = certificate
            .transitions
            .iter_mut()
            .find(|transition| transition.transition_type == TransitionType::WorkerCleaning)
            .unwrap();
        cleaning.start_tick = 3;
        cleaning.end_tick = 4;
        assert_eq!(
            validate_certificate(&case, &certificate),
            Err("resource_interval_overlap".to_owned())
        );
    }

    #[test]
    fn precedence_violation_fails_closed() {
        let (mut case, mut certificate) = fixtures();
        let predecessor_operation = case
            .operations
            .iter_mut()
            .find(|operation| operation.operation_id == "JOB-A-OP-0")
            .unwrap();
        predecessor_operation.initial_state = OperationState::Ready;
        predecessor_operation.remaining_work_ticks = None;
        predecessor_operation.modes[0].duration_ticks = 6;
        case.initial_reservations.clear();
        let predecessor = certificate
            .assignments
            .iter_mut()
            .find(|assignment| assignment.operation_id == "JOB-A-OP-0")
            .unwrap();
        predecessor.end_tick = 6;
        assert_eq!(
            validate_certificate(&case, &certificate),
            Err("precedence_violation".to_owned())
        );
    }

    #[test]
    fn process_aging_window_violation_fails_closed() {
        let (case, mut certificate) = fixtures();
        let assignment = certificate
            .assignments
            .iter_mut()
            .find(|assignment| assignment.operation_id == "JOB-A-OP-1")
            .unwrap();
        assignment.start_tick = 7;
        assignment.end_tick = 9;
        let setup = certificate
            .transitions
            .iter_mut()
            .find(|transition| transition.transition_id == "M-SETUP-A-1")
            .unwrap();
        setup.start_tick = 6;
        setup.end_tick = 7;
        let worker_setup = certificate
            .transitions
            .iter_mut()
            .find(|transition| transition.transition_id == "W-SETUP-A-1")
            .unwrap();
        worker_setup.start_tick = 5;
        worker_setup.end_tick = 6;
        let worker_clean = certificate
            .transitions
            .iter_mut()
            .find(|transition| transition.transition_id == "W-CLEAN-A-1")
            .unwrap();
        worker_clean.start_tick = 6;
        worker_clean.end_tick = 7;
        assert!(
            validate_certificate(&case, &certificate)
                .unwrap_err()
                .starts_with("process_window_violation:")
        );
    }

    #[test]
    fn missing_machine_setup_fails_closed() {
        let (case, mut certificate) = fixtures();
        certificate
            .transitions
            .retain(|transition| transition.transition_type != TransitionType::MachineSetup);
        assert_eq!(
            validate_certificate(&case, &certificate),
            Err("machine_setup_interval_missing_or_duplicated".to_owned())
        );
    }

    #[test]
    fn missing_worker_cleaning_fails_closed() {
        let (case, mut certificate) = fixtures();
        certificate
            .transitions
            .retain(|transition| transition.transition_type != TransitionType::WorkerCleaning);
        assert_eq!(
            validate_certificate(&case, &certificate),
            Err("worker_cleaning_interval_missing_or_duplicated".to_owned())
        );
    }

    #[test]
    fn input_order_is_irrelevant_to_replay_report() {
        let (case, certificate) = fixtures();
        let expected = validate_certificate(&case, &certificate).expect("original replay");
        let mut permuted_case = case.clone();
        permuted_case.machines.reverse();
        permuted_case.workers.reverse();
        permuted_case.operations.reverse();
        let mut permuted_certificate = certificate.clone();
        permuted_certificate.assignments.reverse();
        permuted_certificate.transitions.reverse();
        let actual =
            validate_certificate(&permuted_case, &permuted_certificate).expect("permuted replay");
        assert_eq!(actual, expected);
    }
}
