use jsonschema::draft202012;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::process::ExitCode;

const MANIFEST_JSON: &str =
    include_str!("../../../fixtures/manufacturing/mfg_dual_resource_policy_manifest_v0_2.json");
const MANIFEST_SCHEMA_JSON: &str = include_str!(
    "../../../schemas/manufacturing/mfg_dual_resource_policy_manifest_v0_2.schema.json"
);
const CORPUS_SCHEMA_JSON: &str =
    include_str!("../../../schemas/manufacturing/mfg_dual_resource_policy_cases_v0_2.schema.json");
const PROBABILITY_DENOMINATOR: u64 = 1_000_000;
const EXPECTED_FAMILIES: usize = 6;
const SEEDS_PER_FAMILY: usize = 20;
const EXPECTED_CASES: usize = EXPECTED_FAMILIES * SEEDS_PER_FAMILY;
const HORIZON_EPOCHS: u64 = 4;

fn fail(message: impl Into<String>) -> String {
    message.into()
}

fn validate_schema(instance: &Value, schema_source: &str) -> Result<(), String> {
    let schema: Value = serde_json::from_str(schema_source)
        .map_err(|error| fail(format!("schema_parse:{error}")))?;
    let validator = draft202012::options()
        .offline()
        .build(&schema)
        .map_err(|error| fail(format!("schema_compile:{error}")))?;
    validator
        .validate(instance)
        .map_err(|error| fail(format!("schema_validation:{error}")))
}

fn mix64(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

fn draw(master_seed: u64, family_index: u64, seed: u64, stream: u64) -> u64 {
    mix64(
        master_seed
            ^ family_index.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ seed.wrapping_mul(0xd1b5_4a32_d192_ed03)
            ^ stream.wrapping_mul(0x94d0_49bb_1331_11eb),
    )
}

fn required_string<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| fail(format!("missing_or_invalid_string:{key}")))
}

fn required_array<'a>(value: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| fail(format!("missing_or_invalid_array:{key}")))
}

fn required_u64(value: &Value, key: &str) -> Result<u64, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| fail(format!("missing_or_invalid_integer:{key}")))
}

fn optional_string<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn hash_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn machines_for_capability(capability: &str) -> &'static [&'static str] {
    match capability {
        "CAP-MACHINING" => &["MACHINE-0"],
        "CAP-ASSEMBLY" => &["MACHINE-0", "MACHINE-1"],
        "CAP-TEST" => &["MACHINE-1", "MACHINE-2"],
        "CAP-INSPECTION" => &["MACHINE-2"],
        _ => &[],
    }
}

fn workers_for_skill(skill: &str) -> &'static [&'static str] {
    match skill {
        "SKILL-ASSEMBLE" => &["WORKER-0", "WORKER-1"],
        "SKILL-TEST" => &["WORKER-1", "WORKER-2"],
        "SKILL-INSPECT" => &["WORKER-0", "WORKER-2"],
        "SKILL-REWORK" => &["WORKER-2"],
        _ => &[],
    }
}

fn make_mode(
    operation_id: &str,
    mode_index: usize,
    machine_id: Option<&str>,
    worker_id: Option<&str>,
    seed: u64,
    family_index: u64,
    operation_index: u64,
) -> Value {
    let sample = draw(seed, family_index, operation_index, mode_index as u64);
    json!({
        "mode_id": format!("{operation_id}-MODE-{mode_index}"),
        "machine_id": machine_id,
        "worker_id": worker_id,
        "duration_ticks": 2 + (sample % 3),
        "production_cost_units": 2 + ((sample >> 8) % 7),
    })
}

fn make_modes(
    operation_id: &str,
    operation_type: &str,
    capability: Option<&str>,
    skill: Option<&str>,
    seed: u64,
    family_index: u64,
    operation_index: u64,
) -> Vec<Value> {
    let machine_ids = capability.map(machines_for_capability).unwrap_or(&[]);
    let worker_ids = skill.map(workers_for_skill).unwrap_or(&[]);
    let mut modes = Vec::new();

    match operation_type {
        "MACHINE_ONLY" => {
            for (index, machine_id) in machine_ids.iter().enumerate() {
                modes.push(make_mode(
                    operation_id,
                    index,
                    Some(machine_id),
                    None,
                    seed,
                    family_index,
                    operation_index,
                ));
            }
        }
        "WORKER_ONLY" => {
            for (index, worker_id) in worker_ids.iter().enumerate() {
                modes.push(make_mode(
                    operation_id,
                    index,
                    None,
                    Some(worker_id),
                    seed,
                    family_index,
                    operation_index,
                ));
            }
        }
        "MACHINE_AND_WORKER" => {
            for machine_id in machine_ids {
                for worker_id in worker_ids {
                    let index = modes.len();
                    modes.push(make_mode(
                        operation_id,
                        index,
                        Some(machine_id),
                        Some(worker_id),
                        seed,
                        family_index,
                        operation_index,
                    ));
                }
            }
        }
        _ => {}
    }

    modes
}

struct OperationSpec<'a> {
    operation_id: &'a str,
    job_id: &'a str,
    predecessors: &'a [&'a str],
    operation_type: &'a str,
    capability: Option<&'a str>,
    skill: Option<&'a str>,
    setup_family: Option<&'a str>,
    cleaning_class: &'a str,
    state: &'a str,
    remaining_work_ticks: Option<u64>,
    operation_index: u64,
}

fn make_operation(spec: OperationSpec<'_>, seed: u64, family_index: u64) -> Value {
    json!({
        "operation_id": spec.operation_id,
        "job_id": spec.job_id,
        "predecessor_operation_ids": spec.predecessors,
        "operation_type": spec.operation_type,
        "required_capability": spec.capability,
        "required_skill_id": spec.skill,
        "setup_family_id": spec.setup_family,
        "cleaning_class_id": spec.cleaning_class,
        "state": spec.state,
        "remaining_work_ticks": spec.remaining_work_ticks,
        "modes": make_modes(
            spec.operation_id,
            spec.operation_type,
            spec.capability,
            spec.skill,
            seed,
            family_index,
            spec.operation_index,
        ),
    })
}

struct EventSpec<'a> {
    event_id: &'a str,
    event_type: &'a str,
    subject_id: &'a str,
    effective_epoch: u64,
    observed_epoch: u64,
    disposition: &'a str,
    status_value: &'a str,
    recovery_min_epoch: Option<u64>,
    recovery_max_epoch: Option<u64>,
    supersedes_event_id: Option<&'a str>,
}

fn make_event(event: EventSpec<'_>) -> Value {
    json!({
        "event_id": event.event_id,
        "source_id": "SYNTHETIC-SOURCE-01",
        "event_type": event.event_type,
        "subject_id": event.subject_id,
        "effective_epoch": event.effective_epoch,
        "observed_epoch": event.observed_epoch,
        "disposition": event.disposition,
        "status_value": event.status_value,
        "recovery_min_epoch": event.recovery_min_epoch,
        "recovery_max_epoch": event.recovery_max_epoch,
        "supersedes_event_id": event.supersedes_event_id,
    })
}

fn family_disturbance(family_id: &str, seed: u64, family_index: u64) -> Vec<Value> {
    match family_id {
        "machine_bottleneck" => vec![make_event(EventSpec {
            event_id: "EVENT-MACHINE-OUTAGE",
            event_type: "RESOURCE_AVAILABILITY",
            subject_id: "MACHINE-0",
            effective_epoch: 1,
            observed_epoch: 1,
            disposition: "ADMITTED",
            status_value: "UNAVAILABLE",
            recovery_min_epoch: Some(2),
            recovery_max_epoch: Some(3 + (draw(seed, family_index, 1, 4) % 2)),
            supersedes_event_id: None,
        })],
        "skill_bottleneck" => vec![make_event(EventSpec {
            event_id: "EVENT-WORKER-ABSENCE",
            event_type: "RESOURCE_AVAILABILITY",
            subject_id: "WORKER-2",
            effective_epoch: 1,
            observed_epoch: 1,
            disposition: "ADMITTED",
            status_value: "UNAVAILABLE",
            recovery_min_epoch: Some(2),
            recovery_max_epoch: Some(3),
            supersedes_event_id: None,
        })],
        "joint_bottleneck" => vec![
            make_event(EventSpec {
                event_id: "EVENT-COMMON-MACHINE",
                event_type: "RESOURCE_AVAILABILITY",
                subject_id: "MACHINE-1",
                effective_epoch: 1,
                observed_epoch: 1,
                disposition: "ADMITTED",
                status_value: "UNAVAILABLE",
                recovery_min_epoch: Some(2),
                recovery_max_epoch: Some(4),
                supersedes_event_id: None,
            }),
            make_event(EventSpec {
                event_id: "EVENT-COMMON-WORKER",
                event_type: "RESOURCE_AVAILABILITY",
                subject_id: "WORKER-1",
                effective_epoch: 1,
                observed_epoch: 1,
                disposition: "ADMITTED",
                status_value: "UNAVAILABLE",
                recovery_min_epoch: Some(2),
                recovery_max_epoch: Some(4),
                supersedes_event_id: None,
            }),
        ],
        "setup_cleaning_dominant" => vec![make_event(EventSpec {
            event_id: "EVENT-CLEANING-EXTENSION",
            event_type: "SETUP_REQUIREMENT",
            subject_id: "POOL-B",
            effective_epoch: 1,
            observed_epoch: 1,
            disposition: "ADMITTED",
            status_value: "CLEANING_PLUS_2_TICKS",
            recovery_min_epoch: None,
            recovery_max_epoch: None,
            supersedes_event_id: None,
        })],
        "qualification_transition" => vec![
            make_event(EventSpec {
                event_id: "EVENT-QUALIFICATION-UNKNOWN",
                event_type: "QUALIFICATION_STATUS",
                subject_id: "QUAL-JOB-B-OP-1",
                effective_epoch: 0,
                observed_epoch: 0,
                disposition: "UNKNOWN",
                status_value: "UNKNOWN",
                recovery_min_epoch: None,
                recovery_max_epoch: None,
                supersedes_event_id: None,
            }),
            make_event(EventSpec {
                event_id: "EVENT-QUALIFICATION-CORRECTION",
                event_type: "QUALIFICATION_STATUS",
                subject_id: "QUAL-JOB-B-OP-1",
                effective_epoch: 0,
                observed_epoch: 2,
                disposition: "ADMITTED",
                status_value: "QUALIFIED",
                recovery_min_epoch: None,
                recovery_max_epoch: None,
                supersedes_event_id: Some("EVENT-QUALIFICATION-UNKNOWN"),
            }),
        ],
        "inspection_rework_contention" => vec![make_event(EventSpec {
            event_id: "EVENT-INSPECTION-QUEUE",
            event_type: "INSPECTION_AVAILABILITY",
            subject_id: "INSPECTION-STATION-01",
            effective_epoch: 1,
            observed_epoch: 1,
            disposition: "ADMITTED",
            status_value: "CONGESTED",
            recovery_min_epoch: Some(2),
            recovery_max_epoch: Some(3),
            supersedes_event_id: None,
        })],
        _ => Vec::new(),
    }
}

fn scenario_events(
    family_id: &str,
    seed: u64,
    family_index: u64,
    scenario_index: usize,
) -> Vec<Value> {
    match scenario_index {
        0 => Vec::new(),
        1 => family_disturbance(family_id, seed, family_index),
        2 => {
            let mut events = family_disturbance(family_id, seed.wrapping_add(1), family_index);
            if family_id != "qualification_transition" {
                events.push(make_event(EventSpec {
                    event_id: "EVENT-LONG-RECOVERY-UNCERTAINTY",
                    event_type: "RECOVERY_ESTIMATE",
                    subject_id: "RECOVERY-DOMAIN-01",
                    effective_epoch: 1,
                    observed_epoch: 1,
                    disposition: "UNKNOWN",
                    status_value: "INTERVAL_ESTIMATE_ONLY",
                    recovery_min_epoch: Some(2),
                    recovery_max_epoch: Some(4),
                    supersedes_event_id: None,
                }));
            }
            events
        }
        3 => vec![
            make_event(EventSpec {
                event_id: "EVENT-LATE-QUALIFICATION-UNKNOWN",
                event_type: "QUALIFICATION_STATUS",
                subject_id: "QUAL-JOB-C-OP-2",
                effective_epoch: 0,
                observed_epoch: 0,
                disposition: "UNKNOWN",
                status_value: "UNKNOWN",
                recovery_min_epoch: None,
                recovery_max_epoch: None,
                supersedes_event_id: None,
            }),
            make_event(EventSpec {
                event_id: "EVENT-LATE-QUALIFICATION-ADMITTED",
                event_type: "QUALIFICATION_STATUS",
                subject_id: "QUAL-JOB-C-OP-2",
                effective_epoch: 0,
                observed_epoch: 2,
                disposition: "ADMITTED",
                status_value: "QUALIFIED",
                recovery_min_epoch: None,
                recovery_max_epoch: None,
                supersedes_event_id: Some("EVENT-LATE-QUALIFICATION-UNKNOWN"),
            }),
        ],
        _ => Vec::new(),
    }
}

fn hidden_quality_outcomes(
    family_id: &str,
    seed: u64,
    family_index: u64,
    scenario_index: usize,
) -> Vec<Value> {
    let mut outcomes = Vec::new();
    let sample = draw(seed, family_index, scenario_index as u64, 88);
    let should_reject = match family_id {
        "qualification_transition" => scenario_index == 3,
        "inspection_rework_contention" => scenario_index >= 1,
        "joint_bottleneck" => scenario_index == 2,
        _ => sample.is_multiple_of(5),
    };
    if should_reject {
        outcomes.push(json!({
            "operation_id": "JOB-C-OP-2",
            "terminal_disposition": "REJECTED",
        }));
    }
    if family_id == "inspection_rework_contention" && scenario_index == 3 {
        outcomes.push(json!({
            "operation_id": "JOB-B-OP-1",
            "terminal_disposition": "REWORK_REQUIRED",
        }));
    }
    outcomes
}

fn make_scenarios(family_id: &str, seed: u64, family_index: u64) -> Vec<Value> {
    let ids = [
        ("LEAF-NOMINAL", 400_000_u64),
        ("LEAF-LOCAL-DISTURBANCE", 300_000_u64),
        ("LEAF-CORRELATED-OR-LONG", 200_000_u64),
        ("LEAF-LATE-EVIDENCE", 100_000_u64),
    ];
    ids.iter()
        .enumerate()
        .map(|(index, (scenario_id, probability_ppm))| {
            json!({
                "scenario_id": scenario_id,
                "probability_ppm": probability_ppm,
                "event_receipts": scenario_events(family_id, seed, family_index, index),
                "hidden_quality_outcomes": hidden_quality_outcomes(
                    family_id,
                    seed,
                    family_index,
                    index,
                ),
            })
        })
        .collect()
}

fn make_machines(family_id: &str) -> Vec<Value> {
    let capacity = |machine_id: &str| -> Vec<u64> {
        match (family_id, machine_id) {
            ("machine_bottleneck", "MACHINE-0") => vec![8, 4, 8, 8],
            ("joint_bottleneck", "MACHINE-1") => vec![8, 4, 4, 8],
            _ => vec![8, 8, 8, 8],
        }
    };
    let entries = [
        ("MACHINE-0", vec!["CAP-MACHINING", "CAP-ASSEMBLY"]),
        ("MACHINE-1", vec!["CAP-ASSEMBLY", "CAP-TEST"]),
        ("MACHINE-2", vec!["CAP-TEST", "CAP-INSPECTION"]),
    ];
    entries
        .iter()
        .map(|(resource_id, capabilities)| {
            json!({
                "resource_id": resource_id,
                "capabilities": capabilities,
                "setup_family_ids": [
                    "SETUP-ROUGH", "SETUP-ASSEMBLY", "SETUP-TEST", "SETUP-INSPECT"
                ],
                "capacity_ticks_by_epoch": capacity(resource_id),
            })
        })
        .collect()
}

fn make_workers(family_id: &str) -> Vec<Value> {
    let entries = [
        ("WORKER-0", vec!["SKILL-ASSEMBLE", "SKILL-INSPECT"]),
        ("WORKER-1", vec!["SKILL-ASSEMBLE", "SKILL-TEST"]),
        (
            "WORKER-2",
            vec!["SKILL-TEST", "SKILL-REWORK", "SKILL-INSPECT"],
        ),
    ];
    entries
        .iter()
        .map(|(worker_id, skills)| {
            let shift = match (family_id, *worker_id) {
                ("skill_bottleneck", "WORKER-2") => vec![8, 3, 3, 8],
                ("joint_bottleneck", "WORKER-1") => vec![8, 4, 4, 8],
                _ => vec![8, 8, 8, 8],
            };
            json!({
                "worker_id": worker_id,
                "skills": skills,
                "eligible_pools": ["POOL-A", "POOL-B", "POOL-C"],
                "shift_ticks_by_epoch": shift,
            })
        })
        .collect()
}

fn make_machine_setup_times(seed: u64, family_index: u64) -> Vec<Value> {
    let machines = ["MACHINE-0", "MACHINE-1", "MACHINE-2"];
    let families = [
        "SETUP-ROUGH",
        "SETUP-ASSEMBLY",
        "SETUP-TEST",
        "SETUP-INSPECT",
    ];
    let mut rows = Vec::new();
    for (machine_index, machine_id) in machines.iter().enumerate() {
        for from in &families {
            for to in &families {
                let duration = if from == to {
                    0
                } else if family_index == 3 {
                    3 + (draw(
                        seed,
                        family_index,
                        machine_index as u64,
                        (from.len() + to.len()) as u64,
                    ) % 3)
                } else {
                    1 + (draw(
                        seed,
                        family_index,
                        machine_index as u64,
                        (from.len() + to.len()) as u64,
                    ) % 3)
                };
                rows.push(json!({
                    "machine_id": machine_id,
                    "from_setup_family_id": from,
                    "to_setup_family_id": to,
                    "duration_ticks": duration,
                }));
            }
        }
    }
    rows
}

fn make_worker_transitions(seed: u64, family_index: u64) -> Vec<Value> {
    let workers = ["WORKER-0", "WORKER-1", "WORKER-2"];
    let pools = ["POOL-A", "POOL-B", "POOL-C"];
    let mut rows = Vec::new();
    for (worker_index, worker_id) in workers.iter().enumerate() {
        for from in &pools {
            for to in &pools {
                let changed = from != to;
                let sample = draw(
                    seed,
                    family_index,
                    worker_index as u64,
                    (from.len() * 17 + to.len()) as u64,
                );
                rows.push(json!({
                    "worker_id": worker_id,
                    "from_pool_id": from,
                    "to_pool_id": to,
                    "setup_ticks": if changed {
                        if family_index == 3 { 3 + (sample % 3) } else { 1 + (sample % 2) }
                    } else {
                        0
                    },
                    "cleaning_ticks": if changed && from != &"POOL-A" && to != &"POOL-A" {
                        if family_index == 3 { 2 } else { 1 }
                    } else {
                        0
                    },
                }));
            }
        }
    }
    rows
}

fn make_operation_time_windows(seed: u64, family_index: u64) -> Vec<Value> {
    let aging_max = 5 + (draw(seed, family_index, 201, 202) % 3);
    vec![
        json!({
            "constraint_id": "WINDOW-AGING-A-0-1",
            "from_operation_id": "JOB-A-OP-0",
            "to_operation_id": "JOB-A-OP-1",
            "window_type": "AGING_WINDOW",
            "minimum_lag_ticks": 1,
            "maximum_lag_ticks": aging_max,
            "material_state_id": "MATERIAL-AGE-STATE-A",
            "out_of_window_disposition": "HOLD_REQUALIFY",
        }),
        json!({
            "constraint_id": "WINDOW-INSPECTION-B-0-1",
            "from_operation_id": "JOB-B-OP-0",
            "to_operation_id": "JOB-B-OP-1",
            "window_type": "INSPECTION_EXPIRY_WINDOW",
            "minimum_lag_ticks": 0,
            "maximum_lag_ticks": 3,
            "material_state_id": "INSPECTION-VALIDITY-B",
            "out_of_window_disposition": "REINSPECT",
        }),
        json!({
            "constraint_id": "WINDOW-POOL-C-1-2",
            "from_operation_id": "JOB-C-OP-1",
            "to_operation_id": "JOB-C-OP-2",
            "window_type": "PROCESS_DWELL_WINDOW",
            "minimum_lag_ticks": 0,
            "maximum_lag_ticks": 5,
            "material_state_id": "PROCESS-DWELL-C",
            "out_of_window_disposition": "REWORK_REQUIRED",
        }),
    ]
}

fn make_case(family: &Value, seed: u64, master_seed: u64, family_index: u64) -> Value {
    let family_id = family["scenario_family_id"]
        .as_str()
        .unwrap_or("invalid-family");
    let split = family["split"].as_str().unwrap_or("development");
    let due_date_regime = if seed.is_multiple_of(2) {
        "END_OF_HORIZON"
    } else {
        "DISTRIBUTED"
    };
    let (due_a, due_b, due_c) = if due_date_regime == "END_OF_HORIZON" {
        (4_u64, 4_u64, 4_u64)
    } else {
        (
            2 + (draw(master_seed, family_index, seed, 101) % 2),
            3 + (draw(master_seed, family_index, seed, 102) % 2),
            4_u64,
        )
    };

    let jobs = vec![
        json!({
            "job_id": "JOB-A",
            "pool_id": "POOL-A",
            "product_class": "PRODUCT-ALPHA",
            "product_revision": "REV-A",
            "lot_id": format!("LOT-{family_id}-{seed:02}-A"),
            "due_epoch": due_a.min(HORIZON_EPOCHS),
            "tardiness_penalty_units": 5 + (seed % 4),
            "unserved_penalty_units": 100,
            "demand_units": 2,
            "operation_ids": ["JOB-A-OP-0", "JOB-A-OP-1", "JOB-A-OP-2"],
        }),
        json!({
            "job_id": "JOB-B",
            "pool_id": "POOL-B",
            "product_class": "PRODUCT-BETA",
            "product_revision": "REV-B",
            "lot_id": format!("LOT-{family_id}-{seed:02}-B"),
            "due_epoch": due_b.min(HORIZON_EPOCHS),
            "tardiness_penalty_units": 7 + (seed % 3),
            "unserved_penalty_units": 120,
            "demand_units": 1,
            "operation_ids": ["JOB-B-OP-0", "JOB-B-OP-1", "JOB-B-OP-2"],
        }),
        json!({
            "job_id": "JOB-C",
            "pool_id": "POOL-C",
            "product_class": "PRODUCT-GAMMA",
            "product_revision": "REV-C",
            "lot_id": format!("LOT-{family_id}-{seed:02}-C"),
            "due_epoch": due_c.min(HORIZON_EPOCHS),
            "tardiness_penalty_units": 9 + (seed % 5),
            "unserved_penalty_units": 140,
            "demand_units": 1,
            "operation_ids": ["JOB-C-OP-0", "JOB-C-OP-1", "JOB-C-OP-2"],
        }),
    ];

    let operations = vec![
        make_operation(
            OperationSpec {
                operation_id: "JOB-A-OP-0",
                job_id: "JOB-A",
                predecessors: &[],
                operation_type: "MACHINE_ONLY",
                capability: Some("CAP-MACHINING"),
                skill: None,
                setup_family: Some("SETUP-ROUGH"),
                cleaning_class: "CLEAN-ROUGH",
                state: "IN_PROCESS",
                remaining_work_ticks: Some(1 + (seed % 2)),
                operation_index: 0,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-A-OP-1",
                job_id: "JOB-A",
                predecessors: &["JOB-A-OP-0"],
                operation_type: "MACHINE_AND_WORKER",
                capability: Some("CAP-ASSEMBLY"),
                skill: Some("SKILL-ASSEMBLE"),
                setup_family: Some("SETUP-ASSEMBLY"),
                cleaning_class: "CLEAN-ASSEMBLY",
                state: "NOT_RELEASED",
                remaining_work_ticks: None,
                operation_index: 1,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-A-OP-2",
                job_id: "JOB-A",
                predecessors: &["JOB-A-OP-1"],
                operation_type: "MACHINE_AND_WORKER",
                capability: Some("CAP-TEST"),
                skill: Some("SKILL-TEST"),
                setup_family: Some("SETUP-TEST"),
                cleaning_class: "CLEAN-TEST",
                state: "NOT_RELEASED",
                remaining_work_ticks: None,
                operation_index: 2,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-B-OP-0",
                job_id: "JOB-B",
                predecessors: &[],
                operation_type: "WORKER_ONLY",
                capability: None,
                skill: Some("SKILL-INSPECT"),
                setup_family: None,
                cleaning_class: "CLEAN-INSPECT",
                state: "READY",
                remaining_work_ticks: None,
                operation_index: 3,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-B-OP-1",
                job_id: "JOB-B",
                predecessors: &["JOB-B-OP-0"],
                operation_type: "MACHINE_AND_WORKER",
                capability: Some("CAP-INSPECTION"),
                skill: Some("SKILL-INSPECT"),
                setup_family: Some("SETUP-INSPECT"),
                cleaning_class: "CLEAN-INSPECT",
                state: "NOT_RELEASED",
                remaining_work_ticks: None,
                operation_index: 4,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-B-OP-2",
                job_id: "JOB-B",
                predecessors: &["JOB-B-OP-1"],
                operation_type: "MACHINE_ONLY",
                capability: Some("CAP-TEST"),
                skill: None,
                setup_family: Some("SETUP-TEST"),
                cleaning_class: "CLEAN-TEST",
                state: "NOT_RELEASED",
                remaining_work_ticks: None,
                operation_index: 5,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-C-OP-0",
                job_id: "JOB-C",
                predecessors: &[],
                operation_type: "MACHINE_AND_WORKER",
                capability: Some("CAP-ASSEMBLY"),
                skill: Some("SKILL-ASSEMBLE"),
                setup_family: Some("SETUP-ASSEMBLY"),
                cleaning_class: "CLEAN-ASSEMBLY",
                state: "READY",
                remaining_work_ticks: None,
                operation_index: 6,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-C-OP-1",
                job_id: "JOB-C",
                predecessors: &["JOB-C-OP-0"],
                operation_type: "WORKER_ONLY",
                capability: None,
                skill: Some("SKILL-REWORK"),
                setup_family: None,
                cleaning_class: "CLEAN-REWORK",
                state: "NOT_RELEASED",
                remaining_work_ticks: None,
                operation_index: 7,
            },
            seed,
            family_index,
        ),
        make_operation(
            OperationSpec {
                operation_id: "JOB-C-OP-2",
                job_id: "JOB-C",
                predecessors: &["JOB-C-OP-0", "JOB-C-OP-1"],
                operation_type: "MACHINE_AND_WORKER",
                capability: Some("CAP-TEST"),
                skill: Some("SKILL-TEST"),
                setup_family: Some("SETUP-TEST"),
                cleaning_class: "CLEAN-TEST",
                state: "NOT_RELEASED",
                remaining_work_ticks: None,
                operation_index: 8,
            },
            seed,
            family_index,
        ),
    ];

    let capacity_reservation = json!({
        "resource_type": "MACHINE",
        "resource_id": "MACHINE-0",
        "operation_id": "JOB-A-OP-0",
        "remaining_ticks": 1 + (seed % 2),
    });

    json!({
        "case_id": format!("CASE-{family_id}-{seed:02}"),
        "scenario_family_id": family_id,
        "split": split,
        "seed": seed,
        "due_date_regime": due_date_regime,
        "horizon_epochs": HORIZON_EPOCHS,
        "ticks_per_epoch": 8,
        "jobs": jobs,
        "operations": operations,
        "operation_time_windows": make_operation_time_windows(seed, family_index),
        "machines": make_machines(family_id),
        "workers": make_workers(family_id),
        "machine_setup_times": make_machine_setup_times(seed, family_index),
        "worker_transition_times": make_worker_transitions(seed, family_index),
        "initial_reservations": [capacity_reservation],
        "inspection_actions": [{
            "action_id": "INSPECTION-ACTION-01",
            "subject_operation_id": "JOB-B-OP-1",
            "machine_id": "MACHINE-2",
            "worker_id": "WORKER-0",
            "required_skill_id": "SKILL-INSPECT",
            "duration_ticks": 2,
            "cost_units": 3,
            "qualification_id": "QUAL-INSPECT-REV-01",
            "measurement_model_id": "SYNTHETIC-MEASUREMENT-MODEL-01",
        }],
        "scenarios": make_scenarios(family_id, seed, family_index),
    })
}

fn validate_operation_graph(case: &Value) -> Result<(), String> {
    let operations = required_array(case, "operations")?;
    let mut by_id: HashMap<&str, &Value> = HashMap::new();
    for operation in operations {
        let id = required_string(operation, "operation_id")?;
        if by_id.insert(id, operation).is_some() {
            return Err(fail("duplicate_operation_id"));
        }
    }

    let mut indegree: HashMap<&str, usize> = by_id.keys().map(|id| (*id, 0)).collect();
    let mut successors: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut join_found = false;
    for operation in operations {
        let id = required_string(operation, "operation_id")?;
        let predecessors = required_array(operation, "predecessor_operation_ids")?;
        if predecessors.len() >= 2 {
            join_found = true;
        }
        let job_id = required_string(operation, "job_id")?;
        for predecessor in predecessors {
            let predecessor_id = predecessor
                .as_str()
                .ok_or_else(|| fail("predecessor_id_not_string"))?;
            let predecessor_operation = by_id
                .get(predecessor_id)
                .ok_or_else(|| fail("predecessor_operation_missing"))?;
            if required_string(predecessor_operation, "job_id")? != job_id {
                return Err(fail("cross_job_precedence_not_supported_in_v0_2"));
            }
            *indegree.get_mut(id).expect("operation inserted") += 1;
            successors.entry(predecessor_id).or_default().push(id);
        }
    }

    let mut ready: BTreeSet<&str> = indegree
        .iter()
        .filter_map(|(id, degree)| (*degree == 0).then_some(*id))
        .collect();
    let mut visited = 0_usize;
    while let Some(node) = ready.pop_first() {
        visited += 1;
        for successor in successors.get(node).into_iter().flatten() {
            let degree = indegree.get_mut(successor).expect("successor exists");
            *degree -= 1;
            if *degree == 0 {
                ready.insert(successor);
            }
        }
    }
    if visited != operations.len() {
        return Err(fail("operation_precedence_graph_contains_cycle"));
    }
    if !join_found {
        return Err(fail("operation_graph_missing_multi_predecessor_join"));
    }
    Ok(())
}

fn validate_case(case: &Value) -> Result<(), String> {
    if required_u64(case, "horizon_epochs")? < HORIZON_EPOCHS {
        return Err(fail("case_horizon_below_minimum"));
    }
    if required_u64(case, "ticks_per_epoch")? != 8 {
        return Err(fail("ticks_per_epoch_invalid"));
    }
    let jobs = required_array(case, "jobs")?;
    let machines = required_array(case, "machines")?;
    let workers = required_array(case, "workers")?;
    let operations = required_array(case, "operations")?;
    if jobs.len() < 3 || machines.len() < 3 || workers.len() < 3 || operations.len() < 9 {
        return Err(fail(
            "case_below_minimum_jobs_machines_workers_or_operations",
        ));
    }

    let mut job_ids = HashSet::new();
    let mut job_operations: HashMap<&str, HashSet<&str>> = HashMap::new();
    for job in jobs {
        let job_id = required_string(job, "job_id")?;
        if !job_ids.insert(job_id) {
            return Err(fail("duplicate_job_id"));
        }
        let mut operation_ids = HashSet::new();
        for operation_id in required_array(job, "operation_ids")? {
            let operation_id = operation_id
                .as_str()
                .ok_or_else(|| fail("job_operation_id_not_string"))?;
            if !operation_ids.insert(operation_id) {
                return Err(fail("duplicate_job_operation_id"));
            }
        }
        if operation_ids.len() < 3 {
            return Err(fail("job_has_fewer_than_three_operations"));
        }
        job_operations.insert(job_id, operation_ids);
    }

    let mut machine_caps: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut machine_setup_families: HashMap<&str, HashSet<&str>> = HashMap::new();
    for machine in machines {
        let id = required_string(machine, "resource_id")?;
        let caps = required_array(machine, "capabilities")?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let setup_families: HashSet<&str> = required_array(machine, "setup_family_ids")?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if machine_caps.insert(id, caps).is_some()
            || machine_setup_families.insert(id, setup_families).is_some()
        {
            return Err(fail("duplicate_machine_id"));
        }
        if required_array(machine, "capacity_ticks_by_epoch")?.len() != HORIZON_EPOCHS as usize {
            return Err(fail("machine_capacity_calendar_length_invalid"));
        }
    }

    let mut worker_skills_map: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut worker_pools: HashMap<&str, HashSet<&str>> = HashMap::new();
    for worker in workers {
        let id = required_string(worker, "worker_id")?;
        let skills = required_array(worker, "skills")?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let pools = required_array(worker, "eligible_pools")?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if worker_skills_map.insert(id, skills).is_some()
            || worker_pools.insert(id, pools).is_some()
        {
            return Err(fail("duplicate_worker_id"));
        }
        if required_array(worker, "shift_ticks_by_epoch")?.len() != HORIZON_EPOCHS as usize {
            return Err(fail("worker_shift_calendar_length_invalid"));
        }
    }

    let mut operation_states = HashMap::new();
    for operation in operations {
        let operation_id = required_string(operation, "operation_id")?;
        let job_id = required_string(operation, "job_id")?;
        if !job_ids.contains(job_id)
            || !job_operations
                .get(job_id)
                .is_some_and(|declared| declared.contains(operation_id))
        {
            return Err(fail("operation_not_declared_by_its_job"));
        }
        operation_states.insert(operation_id, required_string(operation, "state")?);

        let op_type = required_string(operation, "operation_type")?;
        let capability = optional_string(operation, "required_capability");
        let skill = optional_string(operation, "required_skill_id");
        match op_type {
            "MACHINE_ONLY" if capability.is_some() && skill.is_none() => {}
            "WORKER_ONLY" if capability.is_none() && skill.is_some() => {}
            "MACHINE_AND_WORKER" if capability.is_some() && skill.is_some() => {}
            _ => return Err(fail("operation_required_capability_skill_mismatch")),
        }
        let modes = required_array(operation, "modes")?;
        if modes.is_empty() {
            return Err(fail("operation_has_no_eligible_modes"));
        }
        let mut mode_ids = HashSet::new();
        for mode in modes {
            let mode_id = required_string(mode, "mode_id")?;
            if !mode_ids.insert(mode_id) {
                return Err(fail("duplicate_operation_mode_id"));
            }
            let machine_id = optional_string(mode, "machine_id");
            let worker_id = optional_string(mode, "worker_id");
            match op_type {
                "MACHINE_ONLY" if machine_id.is_some() && worker_id.is_none() => {}
                "WORKER_ONLY" if machine_id.is_none() && worker_id.is_some() => {}
                "MACHINE_AND_WORKER" if machine_id.is_some() && worker_id.is_some() => {}
                _ => return Err(fail("operation_mode_resource_bundle_mismatches_type")),
            }
            if let (Some(machine), Some(cap)) = (machine_id, capability)
                && !machine_caps
                    .get(machine)
                    .is_some_and(|capabilities| capabilities.contains(cap))
            {
                return Err(fail("operation_mode_machine_lacks_required_capability"));
            }
            if let (Some(worker), Some(required_skill)) = (worker_id, skill)
                && !worker_skills_map
                    .get(worker)
                    .is_some_and(|skills| skills.contains(required_skill))
            {
                return Err(fail("operation_mode_worker_lacks_required_skill"));
            }
        }
        if required_string(operation, "state")? == "IN_PROCESS"
            && required_u64(operation, "remaining_work_ticks")? == 0
        {
            return Err(fail("in_process_operation_requires_remaining_work"));
        }
    }

    validate_operation_graph(case)?;

    let mut machine_setup_keys = HashSet::new();
    for row in required_array(case, "machine_setup_times")? {
        let machine_id = required_string(row, "machine_id")?;
        let from = required_string(row, "from_setup_family_id")?;
        let to = required_string(row, "to_setup_family_id")?;
        if !machine_setup_families
            .get(machine_id)
            .is_some_and(|families| families.contains(from) && families.contains(to))
        {
            return Err(fail("machine_setup_references_unknown_machine_or_family"));
        }
        if !machine_setup_keys.insert((machine_id, from, to)) {
            return Err(fail("duplicate_machine_setup_transition"));
        }
    }
    for (machine_id, families) in &machine_setup_families {
        if machine_setup_keys
            .iter()
            .filter(|(id, _, _)| id == machine_id)
            .count()
            != families.len() * families.len()
        {
            return Err(fail("machine_setup_matrix_incomplete"));
        }
    }

    let mut worker_transition_keys = HashSet::new();
    for row in required_array(case, "worker_transition_times")? {
        let worker_id = required_string(row, "worker_id")?;
        let from = required_string(row, "from_pool_id")?;
        let to = required_string(row, "to_pool_id")?;
        if !worker_pools
            .get(worker_id)
            .is_some_and(|pools| pools.contains(from) && pools.contains(to))
        {
            return Err(fail("worker_transition_references_unknown_worker_or_pool"));
        }
        if !worker_transition_keys.insert((worker_id, from, to)) {
            return Err(fail("duplicate_worker_transition"));
        }
    }
    for (worker_id, pools) in &worker_pools {
        if worker_transition_keys
            .iter()
            .filter(|(id, _, _)| id == worker_id)
            .count()
            != pools.len() * pools.len()
        {
            return Err(fail("worker_transition_matrix_incomplete"));
        }
    }

    for reservation in required_array(case, "initial_reservations")? {
        let resource_type = required_string(reservation, "resource_type")?;
        let resource_id = required_string(reservation, "resource_id")?;
        let operation_id = required_string(reservation, "operation_id")?;
        if !matches!(resource_type, "MACHINE" | "WORKER")
            || (resource_type == "MACHINE" && !machine_caps.contains_key(resource_id))
            || (resource_type == "WORKER" && !worker_skills_map.contains_key(resource_id))
            || operation_states.get(operation_id).copied() != Some("IN_PROCESS")
        {
            return Err(fail(
                "initial_reservation_not_bound_to_in_process_operation",
            ));
        }
    }

    for action in required_array(case, "inspection_actions")? {
        let machine_id = required_string(action, "machine_id")?;
        let worker_id = required_string(action, "worker_id")?;
        let required_skill = required_string(action, "required_skill_id")?;
        let subject_operation = required_string(action, "subject_operation_id")?;
        if !machine_caps
            .get(machine_id)
            .is_some_and(|caps| caps.contains("CAP-INSPECTION"))
            || !worker_skills_map
                .get(worker_id)
                .is_some_and(|skills| skills.contains(required_skill))
            || !operation_states.contains_key(subject_operation)
        {
            return Err(fail("inspection_action_machine_worker_or_subject_invalid"));
        }
    }

    let mut direct_edges = HashSet::new();
    for operation in operations {
        let operation_id = required_string(operation, "operation_id")?;
        for predecessor in required_array(operation, "predecessor_operation_ids")? {
            let predecessor_id = predecessor
                .as_str()
                .ok_or_else(|| fail("predecessor_id_not_string"))?;
            direct_edges.insert((predecessor_id.to_owned(), operation_id.to_owned()));
        }
    }
    let mut window_ids = HashSet::new();
    let mut aging_window_found = false;
    for window in required_array(case, "operation_time_windows")? {
        let window_id = required_string(window, "constraint_id")?;
        if !window_ids.insert(window_id) {
            return Err(fail("duplicate_operation_time_window_id"));
        }
        let from_operation = required_string(window, "from_operation_id")?;
        let to_operation = required_string(window, "to_operation_id")?;
        if !direct_edges.contains(&(from_operation.to_owned(), to_operation.to_owned())) {
            return Err(fail("operation_time_window_not_on_direct_precedence_edge"));
        }
        let minimum = required_u64(window, "minimum_lag_ticks")?;
        let maximum = required_u64(window, "maximum_lag_ticks")?;
        if minimum > maximum {
            return Err(fail("operation_time_window_bounds_inverted"));
        }
        if required_string(window, "window_type")? == "AGING_WINDOW" {
            aging_window_found = true;
            if minimum == 0 {
                return Err(fail("aging_window_requires_positive_minimum_dwell"));
            }
        }
        required_string(window, "material_state_id")?;
        required_string(window, "out_of_window_disposition")?;
    }
    if !aging_window_found {
        return Err(fail("case_missing_aging_window"));
    }

    let mut total_probability = 0_u64;
    for scenario in required_array(case, "scenarios")? {
        total_probability = total_probability
            .checked_add(required_u64(scenario, "probability_ppm")?)
            .ok_or_else(|| fail("scenario_probability_overflow"))?;
        let receipts = required_array(scenario, "event_receipts")?;
        let mut event_ids = HashSet::new();
        for event in receipts {
            let event_id = required_string(event, "event_id")?;
            if !event_ids.insert(event_id) {
                return Err(fail("duplicate_event_id_in_scenario"));
            }
            let effective = required_u64(event, "effective_epoch")?;
            let observed = required_u64(event, "observed_epoch")?;
            if effective >= HORIZON_EPOCHS || observed >= HORIZON_EPOCHS || observed < effective {
                return Err(fail("event_effective_or_observed_epoch_invalid"));
            }
            if let (Some(minimum), Some(maximum)) = (
                event.get("recovery_min_epoch").and_then(Value::as_u64),
                event.get("recovery_max_epoch").and_then(Value::as_u64),
            ) && minimum > maximum
            {
                return Err(fail("recovery_duration_interval_inverted"));
            }
        }
        for event in receipts {
            if let Some(supersedes) = optional_string(event, "supersedes_event_id")
                && (!event_ids.contains(supersedes)
                    || supersedes == optional_string(event, "event_id").unwrap_or(""))
            {
                return Err(fail("event_correction_target_missing_or_self_referential"));
            }
        }
        for outcome in required_array(scenario, "hidden_quality_outcomes")? {
            let operation_id = required_string(outcome, "operation_id")?;
            if !operations.iter().any(|operation| {
                operation.get("operation_id").and_then(Value::as_str) == Some(operation_id)
            }) {
                return Err(fail("hidden_quality_outcome_references_unknown_operation"));
            }
        }
    }
    if total_probability != PROBABILITY_DENOMINATOR {
        return Err(fail("scenario_probabilities_must_sum_to_one_million_ppm"));
    }
    Ok(())
}
fn validate_corpus(corpus: &Value) -> Result<(), String> {
    if required_string(corpus, "schema_id")?
        != "https://luminousdynamics.io/schemas/mfg-policy-hardness-cases-v0.2"
        || required_string(corpus, "benchmark_id")? != "MFG-POLICY-HARDNESS-002"
        || required_string(corpus, "evidence_class")? != "synthetic_offline_generated"
        || required_u64(corpus, "horizon_epochs")? != HORIZON_EPOCHS
        || required_u64(corpus, "case_count")? as usize != EXPECTED_CASES
    {
        return Err(fail("generated_corpus_metadata_invalid"));
    }

    let family_manifest = required_array(corpus, "family_manifest")?;
    if family_manifest.len() != EXPECTED_FAMILIES {
        return Err(fail("generated_family_manifest_count_invalid"));
    }

    let mut families = HashMap::new();
    let mut held_out_count = 0_usize;
    for family in family_manifest {
        let id = required_string(family, "scenario_family_id")?;
        let split = required_string(family, "split")?;
        if families.insert(id, split).is_some() {
            return Err(fail("duplicate_generated_family"));
        }
        if required_u64(family, "case_count")? as usize != SEEDS_PER_FAMILY {
            return Err(fail("generated_family_case_count_invalid"));
        }
        if split == "held_out" {
            held_out_count += 1;
        } else if split != "development" {
            return Err(fail("unknown_evaluation_split"));
        }
    }
    if held_out_count != 3 {
        return Err(fail("entire_family_holdout_must_have_three_families"));
    }

    let cases = required_array(corpus, "cases")?;
    if cases.len() != EXPECTED_CASES {
        return Err(fail("generated_case_count_invalid"));
    }
    let mut case_ids = HashSet::new();
    let mut family_counts: HashMap<&str, usize> = HashMap::new();
    let mut family_seeds: HashMap<&str, BTreeSet<u64>> = HashMap::new();
    for case in cases {
        let case_id = required_string(case, "case_id")?;
        let family_id = required_string(case, "scenario_family_id")?;
        let split = required_string(case, "split")?;
        let seed = required_u64(case, "seed")?;
        if !case_ids.insert(case_id)
            || families.get(family_id).copied() != Some(split)
            || !(1..=SEEDS_PER_FAMILY as u64).contains(&seed)
            || !family_seeds.entry(family_id).or_default().insert(seed)
        {
            return Err(fail("generated_case_family_split_or_seed_invalid"));
        }
        *family_counts.entry(family_id).or_default() += 1;
        validate_case(case)?;
    }
    for family_id in families.keys() {
        if family_counts.get(family_id).copied() != Some(SEEDS_PER_FAMILY)
            || family_seeds.get(family_id).map(BTreeSet::len) != Some(SEEDS_PER_FAMILY)
        {
            return Err(fail("generated_family_seed_coverage_invalid"));
        }
    }
    Ok(())
}

fn generate_corpus(manifest: &Value) -> Result<Value, String> {
    let master_seed = required_u64(manifest, "master_seed")?;
    let seed_values = required_array(manifest, "seeds")?;
    let families = required_array(manifest, "families")?;
    let mut cases = Vec::with_capacity(EXPECTED_CASES);
    let mut family_manifest = Vec::with_capacity(EXPECTED_FAMILIES);

    for (family_index, family) in families.iter().enumerate() {
        let family_id = required_string(family, "scenario_family_id")?;
        let split = required_string(family, "split")?;
        for seed_value in seed_values {
            let seed = seed_value
                .as_u64()
                .ok_or_else(|| fail("manifest_seed_not_unsigned_integer"))?;
            cases.push(make_case(family, seed, master_seed, family_index as u64));
        }
        family_manifest.push(json!({
            "scenario_family_id": family_id,
            "split": split,
            "case_count": seed_values.len(),
        }));
    }

    let corpus = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "schema_id": "https://luminousdynamics.io/schemas/mfg-policy-hardness-cases-v0.2",
        "benchmark_id": "MFG-POLICY-HARDNESS-002",
        "evidence_class": "synthetic_offline_generated",
        "generator_version": required_string(manifest, "generator_version")?,
        "master_seed": master_seed,
        "horizon_epochs": HORIZON_EPOCHS,
        "family_manifest": family_manifest,
        "case_count": cases.len(),
        "cases": cases,
        "claim_ceiling": "Generated synthetic benchmark corpus only; no workforce, process, physical, product-acceptance or industrial performance claim.",
    });
    Ok(corpus)
}

fn build() -> Result<(Value, String), String> {
    let manifest: Value = serde_json::from_str(MANIFEST_JSON)
        .map_err(|error| fail(format!("manifest_parse:{error}")))?;
    validate_schema(&manifest, MANIFEST_SCHEMA_JSON)?;
    if required_string(&manifest, "schema_id")?
        != "https://luminousdynamics.io/schemas/mfg-dual-resource-policy-manifest-v0.2"
        || required_string(&manifest, "benchmark_id")? != "MFG-POLICY-HARDNESS-002"
    {
        return Err(fail("manifest_identity_invalid"));
    }
    let seeds = required_array(&manifest, "seeds")?;
    let families = required_array(&manifest, "families")?;
    if seeds.len() != SEEDS_PER_FAMILY || families.len() != EXPECTED_FAMILIES {
        return Err(fail("manifest_seed_or_family_count_invalid"));
    }
    for (expected_seed, seed) in (1_u64..).zip(seeds.iter()) {
        if seed.as_u64() != Some(expected_seed) {
            return Err(fail("manifest_seeds_must_be_contiguous_one_through_twenty"));
        }
    }
    let development_count = families
        .iter()
        .filter(|family| family.get("split").and_then(Value::as_str) == Some("development"))
        .count();
    let held_out_count = families
        .iter()
        .filter(|family| family.get("split").and_then(Value::as_str) == Some("held_out"))
        .count();
    if development_count != 3 || held_out_count != 3 {
        return Err(fail(
            "manifest_requires_three_development_and_three_held_out_families",
        ));
    }

    let corpus = generate_corpus(&manifest)?;
    validate_schema(&corpus, CORPUS_SCHEMA_JSON)?;
    validate_corpus(&corpus)?;
    let bytes =
        serde_json::to_vec(&corpus).map_err(|error| fail(format!("corpus_serialize:{error}")))?;
    Ok((corpus, hash_hex(&bytes)))
}

fn main() -> ExitCode {
    match build() {
        Ok((corpus, digest)) => {
            if std::env::args().any(|argument| argument == "--check") {
                let summary = json!({
                    "benchmark_id": corpus["benchmark_id"],
                    "generator_version": corpus["generator_version"],
                    "case_count": corpus["case_count"],
                    "family_count": corpus["family_manifest"].as_array().map(Vec::len).unwrap_or(0),
                    "held_out_family_count": 3,
                    "cases_per_family": SEEDS_PER_FAMILY,
                    "jobs_per_case": 3,
                    "machines_per_case": 3,
                    "workers_per_case": 3,
                    "decision_epochs": HORIZON_EPOCHS,
                    "sha256_canonical_generated_corpus": digest,
                    "operation_graphs_validated": true,
                    "dual_resource_modes_validated": true,
                    "hidden_quality_separated": true,
                    "physical_evidence_claimed": false,
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&summary).unwrap_or_default()
                );
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&corpus).unwrap_or_default()
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mfg_dual_resource_corpus_failed:{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corpus() -> Value {
        build()
            .expect("manifest and generated corpus must validate")
            .0
    }

    #[test]
    fn schemas_and_corpus_contract_pass() {
        let generated = corpus();
        assert_eq!(generated["case_count"].as_u64(), Some(120));
        assert_eq!(generated["family_manifest"].as_array().unwrap().len(), 6);
    }

    #[test]
    fn generation_is_byte_deterministic() {
        let (first, first_digest) = build().expect("first generation");
        let (second, second_digest) = build().expect("second generation");
        assert_eq!(
            serde_json::to_vec(&first).unwrap(),
            serde_json::to_vec(&second).unwrap()
        );
        assert_eq!(first_digest, second_digest);
    }

    #[test]
    fn entire_families_are_held_out() {
        let generated = corpus();
        let manifest = generated["family_manifest"].as_array().unwrap();
        assert_eq!(
            manifest
                .iter()
                .filter(|family| family["split"] == "held_out")
                .count(),
            3
        );
        for family in manifest {
            assert_eq!(family["case_count"].as_u64(), Some(20));
        }
    }

    #[test]
    fn all_cases_have_dual_resource_scale_and_four_epochs() {
        let generated = corpus();
        for case in generated["cases"].as_array().unwrap() {
            assert_eq!(case["jobs"].as_array().unwrap().len(), 3);
            assert_eq!(case["machines"].as_array().unwrap().len(), 3);
            assert_eq!(case["workers"].as_array().unwrap().len(), 3);
            assert_eq!(case["horizon_epochs"].as_u64(), Some(4));
        }
    }

    #[test]
    fn operation_graphs_include_joins_and_in_process_commitments() {
        let generated = corpus();
        for case in generated["cases"].as_array().unwrap() {
            assert!(
                case["operations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|operation| operation["predecessor_operation_ids"]
                        .as_array()
                        .unwrap()
                        .len()
                        >= 2)
            );
            assert!(
                case["operations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|operation| operation["state"] == "IN_PROCESS")
            );
            validate_operation_graph(case).expect("DAG and join contract");
        }
    }

    #[test]
    fn machine_only_worker_only_and_joint_modes_are_present() {
        let generated = corpus();
        let mut operation_types = BTreeSet::new();
        for case in generated["cases"].as_array().unwrap() {
            for operation in case["operations"].as_array().unwrap() {
                operation_types.insert(operation["operation_type"].as_str().unwrap().to_owned());
            }
        }
        assert!(operation_types.contains("MACHINE_ONLY"));
        assert!(operation_types.contains("WORKER_ONLY"));
        assert!(operation_types.contains("MACHINE_AND_WORKER"));
    }

    #[test]
    fn late_qualification_correction_is_not_visible_before_receipt() {
        let generated = corpus();
        let case = generated["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["scenario_family_id"] == "qualification_transition")
            .unwrap();
        let scenario = case["scenarios"]
            .as_array()
            .unwrap()
            .iter()
            .find(|scenario| scenario["scenario_id"] == "LEAF-LATE-EVIDENCE")
            .unwrap();
        let correction = scenario["event_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["event_id"] == "EVENT-LATE-QUALIFICATION-ADMITTED")
            .unwrap();
        assert_eq!(correction["effective_epoch"].as_u64(), Some(0));
        assert_eq!(correction["observed_epoch"].as_u64(), Some(2));
    }

    #[test]
    fn hidden_quality_is_separate_from_visible_event_receipts() {
        let generated = corpus();
        for case in generated["cases"].as_array().unwrap() {
            for scenario in case["scenarios"].as_array().unwrap() {
                assert!(scenario.get("hidden_quality_outcomes").is_some());
                assert!(scenario.get("event_receipts").is_some());
                for event in scenario["event_receipts"].as_array().unwrap() {
                    assert!(event.get("terminal_disposition").is_none());
                }
            }
        }
    }

    #[test]
    fn setup_cleaning_dominant_family_has_explicit_large_transition_costs() {
        let generated = corpus();
        let case = generated["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["scenario_family_id"] == "setup_cleaning_dominant")
            .unwrap();
        assert!(
            case["machine_setup_times"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["duration_ticks"].as_u64().unwrap() >= 3)
        );
        assert!(
            case["worker_transition_times"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["cleaning_ticks"].as_u64().unwrap() >= 2)
        );
    }

    #[test]
    fn due_date_regimes_are_balanced_within_every_family() {
        let generated = corpus();
        for family in generated["family_manifest"].as_array().unwrap() {
            let family_id = family["scenario_family_id"].as_str().unwrap();
            let cases: Vec<&Value> = generated["cases"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|case| case["scenario_family_id"] == family_id)
                .collect();
            assert_eq!(
                cases
                    .iter()
                    .filter(|case| case["due_date_regime"] == "END_OF_HORIZON")
                    .count(),
                10
            );
            assert_eq!(
                cases
                    .iter()
                    .filter(|case| case["due_date_regime"] == "DISTRIBUTED")
                    .count(),
                10
            );
        }
    }

    #[test]
    fn process_time_windows_are_on_precedence_edges() {
        let generated = corpus();
        for case in generated["cases"].as_array().unwrap() {
            let windows = case["operation_time_windows"].as_array().unwrap();
            assert!(
                windows
                    .iter()
                    .any(|window| window["window_type"] == "AGING_WINDOW")
            );
            for window in windows {
                let from = window["from_operation_id"].as_str().unwrap();
                let to = window["to_operation_id"].as_str().unwrap();
                assert!(
                    case["operations"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|operation| {
                            operation["operation_id"] == to
                                && operation["predecessor_operation_ids"]
                                    .as_array()
                                    .unwrap()
                                    .iter()
                                    .any(|predecessor| predecessor.as_str() == Some(from))
                        })
                );
            }
        }
    }

    #[test]
    fn inverted_process_time_window_fails_closed() {
        let mut generated = corpus();
        let case = &mut generated["cases"][0];
        case["operation_time_windows"][0]["maximum_lag_ticks"] = json!(0);
        assert_eq!(
            validate_case(case),
            Err("operation_time_window_bounds_inverted".to_owned())
        );
    }

    #[test]
    fn scenario_probabilities_sum_to_one_million() {
        let generated = corpus();
        for case in generated["cases"].as_array().unwrap() {
            let total: u64 = case["scenarios"]
                .as_array()
                .unwrap()
                .iter()
                .map(|scenario| scenario["probability_ppm"].as_u64().unwrap())
                .sum();
            assert_eq!(total, PROBABILITY_DENOMINATOR);
        }
    }

    #[test]
    fn invalid_operation_cycle_fails_closed() {
        let mut generated = corpus();
        let case = &mut generated["cases"][0];
        case["operations"][0]["predecessor_operation_ids"] = json!(["JOB-A-OP-2"]);
        assert_eq!(
            validate_operation_graph(case),
            Err("operation_precedence_graph_contains_cycle".to_owned())
        );
    }

    #[test]
    fn invalid_resource_bundle_fails_closed() {
        let mut generated = corpus();
        let case = &mut generated["cases"][0];
        case["operations"][0]["modes"][0]["worker_id"] = json!("WORKER-0");
        assert_eq!(
            validate_case(case),
            Err("operation_mode_resource_bundle_mismatches_type".to_owned())
        );
    }
}
