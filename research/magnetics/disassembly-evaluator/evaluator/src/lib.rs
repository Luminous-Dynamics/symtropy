//! Evidence-gated disassembly operation and salvage-integrity evaluator.
//!
//! This crate validates operation precedence and observed execution receipts.
//! It does not generate repair instructions, authorize hazardous work, estimate
//! physical damage, or replace the recovery passport / lifecycle evaluators.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const PLAN_SCHEMA_VERSION: &str = "magnetic-disassembly-plan/0.1";
pub const TRACE_SCHEMA_VERSION: &str = "magnetic-disassembly-trace/0.1";

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Interval {
    pub lower: f64,
    pub upper: f64,
}

impl Interval {
    pub const fn new(lower: f64, upper: f64) -> Self { Self { lower, upper } }
    pub fn is_valid(self) -> bool {
        self.lower.is_finite() && self.upper.is_finite() && self.lower >= 0.0 && self.lower <= self.upper
    }
    pub fn add(self, rhs: Self) -> Self {
        Self::new(self.lower + rhs.lower, self.upper + rhs.upper)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    SafeIsolation,
    Diagnosis,
    Access,
    Removal,
    Inspection,
    Cleaning,
    MagnetLiberation,
    Transfer,
    Other,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub operation_id: String,
    pub kind: OperationKind,
    pub predecessor_ids: Vec<String>,
    /// Components physically touched or inspected by this operation.
    pub component_ids: Vec<String>,
    pub irreversible: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema_version: String,
    pub plan_id: String,
    /// Digest issued by the upstream immutable plan manifest. This evaluator
    /// checks exact binding and format; issuer authenticity is external.
    pub plan_digest: String,
    pub benchmark_scope_digest: String,
    pub application_contract_digest: String,
    pub operator_protocol_digest: String,
    pub tool_budget_digest: String,
    pub clock_domain_id: String,
    pub component_ids: Vec<String>,
    pub operations: Vec<Operation>,
    pub required_operation_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AttemptDisposition {
    Completed,
    Failed,
    Censored,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OperationReceipt {
    pub operation_id: String,
    pub attempt_id: String,
    pub attempt_index: u32,
    pub disposition: AttemptDisposition,
    /// Nanoseconds from the plan's single declared monotonic clock domain.
    pub started_monotonic_ns: u64,
    pub ended_monotonic_ns: u64,
    pub active_labor_s: Interval,
    pub machine_s: Interval,
    pub energy_wh: Interval,
    pub evidence_receipt_id: String,
    pub evidence_digest: String,
    /// Required for every attempt of an irreversible operation. Must identify
    /// an upstream completed inspection receipt in this exact execution.
    pub decision_gate_receipt_id: Option<String>,
    pub decision_gate_digest: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ComponentDisposition {
    DirectReuseAccepted,
    RemanufactureAccepted,
    RecyclingFeedstockTransferred,
    Rejected,
    Indeterminate,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DamageDisposition {
    None,
    Recoverable,
    FunctionAffecting,
    Destructive,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ComponentOutcome {
    pub component_id: String,
    pub disposition: ComponentDisposition,
    pub damage: DamageDisposition,
    pub inspection_receipt_id: String,
    pub inspection_digest: String,
    /// Downstream acceptance for reuse/remanufacture, or recycler intake /
    /// transfer acceptance for recycling feedstock. Not a recycling yield.
    pub destination_receipt_id: Option<String>,
    pub destination_digest: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    pub schema_version: String,
    pub plan_id: String,
    pub plan_digest: String,
    pub clock_domain_id: String,
    pub selected_operation_ids: Vec<String>,
    pub operation_receipts: Vec<OperationReceipt>,
    pub component_outcomes: Vec<ComponentOutcome>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Qualified,
    Fail,
    Indeterminate,
    NotComparable,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Metrics {
    pub selected_operations: usize,
    pub completed_operations: usize,
    pub failed_attempts: usize,
    pub censored_operations: usize,
    pub elapsed_s: Option<f64>,
    pub critical_path_s: Option<f64>,
    pub active_labor_s: Interval,
    pub machine_s: Interval,
    pub energy_wh: Interval,
    pub direct_reuse_accepted: usize,
    pub remanufacture_accepted: usize,
    pub recycling_feedstock_transferred: usize,
    pub rejected_components: usize,
    pub indeterminate_components: usize,
    pub function_affecting_damage: usize,
    pub destructive_damage: usize,
    pub unknown_damage: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Evaluation {
    pub disposition: Disposition,
    pub metrics: Metrics,
    pub blockers: Vec<String>,
    pub claim_ceiling: String,
}

impl Default for Interval {
    fn default() -> Self { Self::new(0.0, 0.0) }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DimensionResult {
    CandidateBetter,
    BaselineBetter,
    Equal,
    Overlap,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonDecision {
    CandidateDominates,
    BaselineDominates,
    Tradeoff,
    Equivalent,
    Indeterminate,
    NotComparable,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    pub name: String,
    pub result: DimensionResult,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub decision: ComparisonDecision,
    pub dimensions: Vec<Dimension>,
    pub blockers: Vec<String>,
    pub claim_ceiling: String,
}

fn nonblank(value: &str) -> bool { !value.trim().is_empty() }

fn valid_digest(value: &str) -> bool {
    let Some(hex) = value.strip_prefix("sha256:") else { return false; };
    hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn add_interval(target: &mut Interval, value: Interval) -> bool {
    *target = target.add(value);
    target.is_valid()
}

fn plan_graph(plan: &Plan) -> Result<(BTreeMap<String, Operation>, BTreeMap<String, BTreeSet<String>>, Vec<String>), Vec<String>> {
    let mut errors = Vec::new();
    if plan.schema_version != PLAN_SCHEMA_VERSION { errors.push("unsupported plan schema version".to_owned()); }
    for (name, value) in [
        ("plan_id", plan.plan_id.as_str()),
        ("clock_domain_id", plan.clock_domain_id.as_str()),
    ] {
        if !nonblank(value) { errors.push(format!("{name} is blank")); }
    }
    for (name, value) in [
        ("plan_digest", plan.plan_digest.as_str()),
        ("benchmark_scope_digest", plan.benchmark_scope_digest.as_str()),
        ("application_contract_digest", plan.application_contract_digest.as_str()),
        ("operator_protocol_digest", plan.operator_protocol_digest.as_str()),
        ("tool_budget_digest", plan.tool_budget_digest.as_str()),
    ] {
        if !valid_digest(value) { errors.push(format!("{name} is not a sha256 digest")); }
    }

    let mut components = BTreeSet::new();
    for component in &plan.component_ids {
        if !nonblank(component) || !components.insert(component) {
            errors.push(format!("blank or duplicate component identity: {component}"));
        }
    }
    if components.is_empty() { errors.push("plan has no registered components".to_owned()); }

    let mut operations = BTreeMap::new();
    for operation in &plan.operations {
        if !nonblank(&operation.operation_id) {
            errors.push("operation identity is blank".to_owned());
            continue;
        }
        if operations.insert(operation.operation_id.clone(), operation.clone()).is_some() {
            errors.push(format!("duplicate operation identity: {}", operation.operation_id));
        }
    }
    if operations.is_empty() { errors.push("plan has no operations".to_owned()); }

    let mut adjacency = BTreeMap::<String, BTreeSet<String>>::new();
    let mut reverse = BTreeMap::<String, BTreeSet<String>>::new();
    let mut indegree = BTreeMap::<String, usize>::new();
    for id in operations.keys() {
        adjacency.insert(id.clone(), BTreeSet::new());
        reverse.insert(id.clone(), BTreeSet::new());
        indegree.insert(id.clone(), 0);
    }
    for operation in operations.values() {
        let mut scoped_components = BTreeSet::new();
        for component in &operation.component_ids {
            if !components.contains(component) {
                errors.push(format!("operation {} references unregistered component {component}", operation.operation_id));
            }
            if !scoped_components.insert(component) {
                errors.push(format!("operation {} repeats component scope {component}", operation.operation_id));
            }
        }
        if (operation.kind == OperationKind::Inspection || operation.irreversible) && scoped_components.is_empty() {
            errors.push(format!("inspection or irreversible operation {} must declare component scope", operation.operation_id));
        }
        let mut seen_predecessors = BTreeSet::new();
        for predecessor in &operation.predecessor_ids {
            if predecessor == &operation.operation_id {
                errors.push(format!("operation {} depends on itself", operation.operation_id));
                continue;
            }
            if !operations.contains_key(predecessor) {
                errors.push(format!("operation {} has unknown predecessor {predecessor}", operation.operation_id));
                continue;
            }
            if !seen_predecessors.insert(predecessor) {
                errors.push(format!("operation {} repeats predecessor {predecessor}", operation.operation_id));
                continue;
            }
            adjacency.get_mut(predecessor).expect("known graph node").insert(operation.operation_id.clone());
            reverse.get_mut(&operation.operation_id).expect("known graph node").insert(predecessor.clone());
            *indegree.get_mut(&operation.operation_id).expect("known graph node") += 1;
        }
    }

    let mut required = BTreeSet::new();
    for id in &plan.required_operation_ids {
        if !required.insert(id) { errors.push(format!("duplicate required operation {id}")); }
        if !operations.contains_key(id) { errors.push(format!("unknown required operation {id}")); }
    }
    if required.is_empty() { errors.push("plan has no required operations".to_owned()); }

    let mut ready: VecDeque<String> = indegree.iter()
        .filter_map(|(id, degree)| (*degree == 0).then_some(id.clone()))
        .collect();
    let mut topo = Vec::with_capacity(operations.len());
    while let Some(id) = ready.pop_front() {
        topo.push(id.clone());
        if let Some(children) = adjacency.get(&id) {
            for child in children {
                if let Some(degree) = indegree.get_mut(child) {
                    *degree = degree.saturating_sub(1);
                    if *degree == 0 { ready.push_back(child.clone()); }
                }
            }
        }
    }
    if topo.len() != operations.len() { errors.push("operation graph contains a cycle".to_owned()); }

    for operation in operations.values().filter(|operation| operation.irreversible) {
        let mut pending = vec![operation.operation_id.clone()];
        let mut visited = BTreeSet::new();
        let mut has_inspection_ancestor = false;
        while let Some(current) = pending.pop() {
            if !visited.insert(current.clone()) { continue; }
            if current != operation.operation_id {
                if let Some(candidate) = operations.get(&current) {
                    let inspected: BTreeSet<_> = candidate.component_ids.iter().collect();
                    let operated: BTreeSet<_> = operation.component_ids.iter().collect();
                    if candidate.kind == OperationKind::Inspection && operated.is_subset(&inspected) {
                        has_inspection_ancestor = true;
                        break;
                    }
                }
            }
            if let Some(parents) = reverse.get(&current) { pending.extend(parents.iter().cloned()); }
        }
        if !has_inspection_ancestor {
            errors.push(format!("irreversible operation {} has no inspection ancestor", operation.operation_id));
        }
    }

    if errors.is_empty() { Ok((operations, reverse, topo)) } else { Err(errors) }
}

fn interval_valid(value: Interval) -> bool { value.is_valid() }

fn empty_evaluation(disposition: Disposition, blockers: Vec<String>) -> Evaluation {
    Evaluation {
        disposition,
        metrics: Metrics::default(),
        blockers,
        claim_ceiling: "Synthetic process-model conformance only; no physical disassembly, safety, recovery yield, product value, LCA, or production capability is qualified.".to_owned(),
    }
}

pub fn evaluate(plan: &Plan, trace: &Trace) -> Evaluation {
    let (operations, reverse, topo) = match plan_graph(plan) {
        Ok(graph) => graph,
        Err(blockers) => return empty_evaluation(Disposition::NotComparable, blockers),
    };

    if trace.schema_version != TRACE_SCHEMA_VERSION
        || trace.plan_id != plan.plan_id
        || trace.plan_digest != plan.plan_digest
        || trace.clock_domain_id != plan.clock_domain_id
    {
        return empty_evaluation(Disposition::NotComparable, vec![
            "trace does not bind to the exact plan identity, digest, schema, and clock domain".to_owned()
        ]);
    }

    let mut blockers = Vec::new();
    let mut hard_failure = false;
    let mut unresolved = false;
    let mut metrics = Metrics::default();
    let mut selected = BTreeSet::new();

    for id in &trace.selected_operation_ids {
        if !selected.insert(id.clone()) {
            blockers.push(format!("duplicate selected operation {id}"));
            unresolved = true;
        }
        if !operations.contains_key(id) {
            blockers.push(format!("selected operation {id} is not in the plan"));
            unresolved = true;
        }
    }
    metrics.selected_operations = selected.len();

    for required in &plan.required_operation_ids {
        if !selected.contains(required) {
            blockers.push(format!("required operation {required} was not selected"));
            unresolved = true;
        }
    }
    for id in &selected {
        if let Some(operation) = operations.get(id) {
            for predecessor in &operation.predecessor_ids {
                if !selected.contains(predecessor) {
                    blockers.push(format!("selected operation {id} omits required predecessor {predecessor}"));
                    unresolved = true;
                }
            }
        }
    }

    let mut receipts_by_operation = BTreeMap::<String, Vec<&OperationReceipt>>::new();
    let mut attempt_ids = BTreeSet::new();
    let mut evidence_ids = BTreeMap::<String, String>::new();
    let mut earliest_ns: Option<u64> = None;
    let mut latest_ns: Option<u64> = None;

    for receipt in &trace.operation_receipts {
        let Some(operation) = operations.get(&receipt.operation_id) else {
            blockers.push(format!("receipt references unknown operation {}", receipt.operation_id));
            unresolved = true;
            continue;
        };
        if !selected.contains(&receipt.operation_id) {
            blockers.push(format!("receipt exists for unselected operation {}", receipt.operation_id));
            unresolved = true;
        }
        if !nonblank(&receipt.attempt_id) || !attempt_ids.insert(receipt.attempt_id.clone()) {
            blockers.push(format!("blank or duplicate attempt identity {}", receipt.attempt_id));
            unresolved = true;
        }
        if receipt.attempt_index == 0 {
            blockers.push(format!("operation {} has zero-based attempt index", receipt.operation_id));
            unresolved = true;
        }
        if receipt.started_monotonic_ns >= receipt.ended_monotonic_ns {
            blockers.push(format!("operation {} has invalid monotonic timestamps", receipt.operation_id));
            unresolved = true;
        }
        if !interval_valid(receipt.active_labor_s) || !interval_valid(receipt.machine_s) || !interval_valid(receipt.energy_wh) {
            blockers.push(format!("operation {} has invalid resource interval", receipt.operation_id));
            unresolved = true;
        } else {
            if !add_interval(&mut metrics.active_labor_s, receipt.active_labor_s)
                || !add_interval(&mut metrics.machine_s, receipt.machine_s)
                || !add_interval(&mut metrics.energy_wh, receipt.energy_wh)
            {
                blockers.push("aggregate resource interval overflowed or became invalid".to_owned());
                unresolved = true;
            }
        }
        if !nonblank(&receipt.evidence_receipt_id) || !valid_digest(&receipt.evidence_digest) {
            blockers.push(format!("operation {} lacks a valid evidence receipt", receipt.operation_id));
            unresolved = true;
        } else if evidence_ids.insert(receipt.evidence_receipt_id.clone(), receipt.evidence_digest.clone()).is_some() {
            blockers.push(format!("duplicate operation evidence receipt {}", receipt.evidence_receipt_id));
            unresolved = true;
        }
        if operation.irreversible {
            match (&receipt.decision_gate_receipt_id, &receipt.decision_gate_digest) {
                (Some(id), Some(digest)) if nonblank(id) && valid_digest(digest) => {}
                _ => {
                    blockers.push(format!("irreversible operation {} lacks a decision-gate receipt", operation.operation_id));
                    hard_failure = true;
                }
            }
        }
        earliest_ns = Some(earliest_ns.map_or(receipt.started_monotonic_ns, |v| v.min(receipt.started_monotonic_ns)));
        latest_ns = Some(latest_ns.map_or(receipt.ended_monotonic_ns, |v| v.max(receipt.ended_monotonic_ns)));
        receipts_by_operation.entry(receipt.operation_id.clone()).or_default().push(receipt);
    }

    let mut completion_ns = BTreeMap::<String, u64>::new();
    let mut first_start_ns = BTreeMap::<String, u64>::new();
    let mut successful_inspections = BTreeMap::<String, (String, String, u64, BTreeSet<String>)>::new();
    let mut duration_by_operation = BTreeMap::<String, f64>::new();

    for id in &selected {
        let Some(operation) = operations.get(id) else { continue; };
        let Some(attempts) = receipts_by_operation.get_mut(id) else {
            blockers.push(format!("selected operation {id} has no execution receipt"));
            unresolved = true;
            continue;
        };
        attempts.sort_by_key(|receipt| receipt.attempt_index);
        // A failed irreversible attempt may have changed the physical component.
        // The v0.1 plan model cannot represent an intervening re-inspection cycle,
        // so fail closed rather than reusing the pre-attempt inspection gate.
        if operation.irreversible && attempts.len() > 1 {
            blockers.push(format!(
                "irreversible operation {id} has multiple attempts; v0.1 requires an explicit re-inspection model before retry"
            ));
            hard_failure = true;
        }
        let mut previous_index = 0;
        let mut previous_end = None;
        let mut completed_seen = false;
        let mut total_duration_s = 0.0;
        for attempt in attempts.iter() {
            if attempt.attempt_index != previous_index + 1 {
                blockers.push(format!("operation {id} has non-contiguous attempt indices"));
                unresolved = true;
            }
            if previous_end.is_some_and(|end| attempt.started_monotonic_ns < end) {
                blockers.push(format!("operation {id} retries overlap or run out of order"));
                hard_failure = true;
            }
            if completed_seen {
                blockers.push(format!("operation {id} has an attempt after completion"));
                hard_failure = true;
            }
            if attempt.started_monotonic_ns < attempt.ended_monotonic_ns {
                total_duration_s += (attempt.ended_monotonic_ns - attempt.started_monotonic_ns) as f64 / 1_000_000_000.0;
            }
            previous_index = attempt.attempt_index;
            previous_end = Some(attempt.ended_monotonic_ns);
            if attempt.disposition == AttemptDisposition::Completed {
                completed_seen = true;
            }
        }
        duration_by_operation.insert(id.clone(), total_duration_s);
        let first_start = attempts.first().map(|receipt| receipt.started_monotonic_ns).unwrap_or(0);
        first_start_ns.insert(id.clone(), first_start);
        match attempts.last().map(|receipt| receipt.disposition) {
            Some(AttemptDisposition::Completed) => {
                metrics.completed_operations += 1;
                if let Some(last) = attempts.last() {
                    completion_ns.insert(id.clone(), last.ended_monotonic_ns);
                    if operation.kind == OperationKind::Inspection {
                        successful_inspections.insert(id.clone(), (
                            last.evidence_receipt_id.clone(),
                            last.evidence_digest.clone(),
                            last.ended_monotonic_ns,
                            operation.component_ids.iter().cloned().collect(),
                        ));
                    }
                }
            }
            Some(AttemptDisposition::Failed) => {
                blockers.push(format!("operation {id} did not complete"));
                hard_failure = true;
            }
            Some(AttemptDisposition::Censored) => {
                metrics.censored_operations += 1;
                unresolved = true;
                blockers.push(format!("operation {id} is censored"));
            }
            None => {
                blockers.push(format!("operation {id} has no attempts"));
                unresolved = true;
            }
        }
        metrics.failed_attempts += attempts.iter().filter(|r| r.disposition == AttemptDisposition::Failed).count();
    }

    for id in &selected {
        let Some(operation) = operations.get(id) else { continue; };
        let Some(first_start) = first_start_ns.get(id).copied() else { continue; };
        for predecessor in &operation.predecessor_ids {
            if !selected.contains(predecessor) { continue; }
            match completion_ns.get(predecessor) {
                Some(completed_at) if *completed_at <= first_start => {}
                Some(_) => {
                    blockers.push(format!("operation {id} started before predecessor {predecessor} completed"));
                    hard_failure = true;
                }
                None => {
                    blockers.push(format!("operation {id} has no completed predecessor {predecessor}"));
                    unresolved = true;
                }
            }
        }
        if operation.irreversible {
            let mut valid_gate = false;
            for attempt in receipts_by_operation.get(id).into_iter().flatten() {
                let gate_matches = attempt.decision_gate_receipt_id.as_ref().zip(attempt.decision_gate_digest.as_ref())
                    .is_some_and(|(gate_id, gate_digest)| {
                        successful_inspections.iter().any(|(inspection_id, (receipt_id, digest, ended_at, inspected_components))| {
                            let mut pending = reverse.get(id).cloned().unwrap_or_default();
                            let mut visited = BTreeSet::new();
                            let mut is_ancestor = false;
                            while let Some(current) = pending.pop_first() {
                                if !visited.insert(current.clone()) { continue; }
                                if current == *inspection_id { is_ancestor = true; break; }
                                if let Some(parents) = reverse.get(&current) { pending.extend(parents.iter().cloned()); }
                            }
                            let operated_components: BTreeSet<_> = operation.component_ids.iter().collect();
                            let inspected_component_set: BTreeSet<_> = inspected_components.iter().collect();
                            is_ancestor && operated_components.is_subset(&inspected_component_set)
                                && gate_id == receipt_id && gate_digest == digest && *ended_at <= first_start
                        })
                    });
                if !gate_matches {
                    blockers.push(format!("irreversible operation {id} is not bound to a completed upstream inspection"));
                    hard_failure = true;
                } else {
                    valid_gate = true;
                }
            }
            if !valid_gate {
                blockers.push(format!("irreversible operation {id} has no valid inspection gate"));
                hard_failure = true;
            }
        }
    }

    let mut critical_path = BTreeMap::<String, f64>::new();
    for id in &topo {
        if !selected.contains(id) { continue; }
        let duration = duration_by_operation.get(id).copied().unwrap_or(0.0);
        let longest_predecessor = operations.get(id).into_iter().flat_map(|op| op.predecessor_ids.iter())
            .filter_map(|parent| critical_path.get(parent).copied())
            .fold(0.0_f64, f64::max);
        critical_path.insert(id.clone(), longest_predecessor + duration);
    }
    if critical_path.len() == selected.iter().filter(|id| operations.contains_key(*id)).count() {
        metrics.critical_path_s = critical_path.values().copied().reduce(f64::max);
    }
    if let (Some(start), Some(end)) = (earliest_ns, latest_ns) {
        if end >= start { metrics.elapsed_s = Some((end - start) as f64 / 1_000_000_000.0); }
    }

    let completed_receipts: BTreeMap<String, String> = receipts_by_operation.iter()
        .filter_map(|(_, attempts)| attempts.iter().filter(|receipt| receipt.disposition == AttemptDisposition::Completed)
            .map(|receipt| (receipt.evidence_receipt_id.clone(), receipt.evidence_digest.clone())).next_back())
        .collect();
    let mut outcomes = BTreeSet::new();
    let mut destination_receipts = BTreeSet::new();
    for outcome in &trace.component_outcomes {
        if !plan.component_ids.contains(&outcome.component_id) {
            blockers.push(format!("outcome references unregistered component {}", outcome.component_id));
            unresolved = true;
            continue;
        }
        if !outcomes.insert(outcome.component_id.clone()) {
            blockers.push(format!("duplicate component outcome {}", outcome.component_id));
            unresolved = true;
            continue;
        }
        if !valid_digest(&outcome.inspection_digest)
            || completed_receipts.get(&outcome.inspection_receipt_id) != Some(&outcome.inspection_digest)
            || !successful_inspections.values().any(|(id, digest, _, inspected_components)| {
                id == &outcome.inspection_receipt_id && digest == &outcome.inspection_digest
                    && inspected_components.contains(&outcome.component_id)
            })
        {
            blockers.push(format!("component {} is not bound to a completed inspection", outcome.component_id));
            unresolved = true;
        }
        if matches!(outcome.disposition, ComponentDisposition::DirectReuseAccepted | ComponentDisposition::RemanufactureAccepted)
            && matches!(outcome.damage, DamageDisposition::FunctionAffecting | DamageDisposition::Destructive | DamageDisposition::Unknown)
        {
            blockers.push(format!("component {} is accepted despite incompatible or unknown damage", outcome.component_id));
            hard_failure = true;
        }
        let requires_destination = matches!(
            outcome.disposition,
            ComponentDisposition::DirectReuseAccepted | ComponentDisposition::RemanufactureAccepted
                | ComponentDisposition::RecyclingFeedstockTransferred
        );
        match (&outcome.destination_receipt_id, &outcome.destination_digest) {
            (Some(id), Some(digest)) if nonblank(id) && valid_digest(digest) => {
                if requires_destination && !destination_receipts.insert(id.clone()) {
                    blockers.push(format!("destination receipt {id} is credited more than once"));
                    unresolved = true;
                }
            }
            (None, None) if !requires_destination => {}
            _ => {
                blockers.push(format!("component {} lacks the required downstream acceptance or transfer receipt", outcome.component_id));
                if requires_destination { unresolved = true; }
            }
        }
        match outcome.disposition {
            ComponentDisposition::DirectReuseAccepted => metrics.direct_reuse_accepted += 1,
            ComponentDisposition::RemanufactureAccepted => metrics.remanufacture_accepted += 1,
            ComponentDisposition::RecyclingFeedstockTransferred => metrics.recycling_feedstock_transferred += 1,
            ComponentDisposition::Rejected => metrics.rejected_components += 1,
            ComponentDisposition::Indeterminate => {
                metrics.indeterminate_components += 1;
                unresolved = true;
            }
        }
        match outcome.damage {
            DamageDisposition::FunctionAffecting => metrics.function_affecting_damage += 1,
            DamageDisposition::Destructive => metrics.destructive_damage += 1,
            DamageDisposition::Unknown => {
                metrics.unknown_damage += 1;
                unresolved = true;
            }
            DamageDisposition::None | DamageDisposition::Recoverable => {}
        }
    }
    for component in &plan.component_ids {
        if !outcomes.contains(component) {
            blockers.push(format!("component {component} is missing from the outcome denominator"));
            unresolved = true;
        }
    }

    let disposition = if hard_failure {
        Disposition::Fail
    } else if unresolved {
        Disposition::Indeterminate
    } else {
        Disposition::Qualified
    };
    Evaluation {
        disposition,
        metrics,
        blockers,
        claim_ceiling: "Observed process-trace conformance only. Component reuse/remanufacture requires downstream acceptance; recycling output means accepted feedstock transfer, not recovered elemental yield. No physical safety, magnetic quality, lifecycle impact, cost, or production capability is qualified.".to_owned(),
    }
}

fn compare_lower(candidate: Interval, baseline: Interval) -> DimensionResult {
    if candidate.upper < baseline.lower { DimensionResult::CandidateBetter }
    else if baseline.upper < candidate.lower { DimensionResult::BaselineBetter }
    else if candidate.lower.to_bits() == baseline.lower.to_bits() && candidate.upper.to_bits() == baseline.upper.to_bits() { DimensionResult::Equal }
    else { DimensionResult::Overlap }
}

fn compare_higher(candidate: Interval, baseline: Interval) -> DimensionResult {
    match compare_lower(candidate, baseline) {
        DimensionResult::CandidateBetter => DimensionResult::BaselineBetter,
        DimensionResult::BaselineBetter => DimensionResult::CandidateBetter,
        other => other,
    }
}

fn scalar(value: f64) -> Interval { Interval::new(value, value) }

pub fn compare(
    candidate_plan: &Plan,
    candidate: &Evaluation,
    baseline_plan: &Plan,
    baseline: &Evaluation,
) -> Comparison {
    if candidate.disposition != Disposition::Qualified || baseline.disposition != Disposition::Qualified {
        return Comparison {
            decision: ComparisonDecision::Indeterminate,
            dimensions: Vec::new(),
            blockers: vec!["both execution traces must be fully qualified before comparison".to_owned()],
            claim_ceiling: "No comparative claim from incomplete or failed traces.".to_owned(),
        };
    }
    let mut candidate_components = candidate_plan.component_ids.clone();
    let mut baseline_components = baseline_plan.component_ids.clone();
    candidate_components.sort();
    baseline_components.sort();
    if candidate_plan.benchmark_scope_digest != baseline_plan.benchmark_scope_digest
        || candidate_plan.application_contract_digest != baseline_plan.application_contract_digest
        || candidate_plan.operator_protocol_digest != baseline_plan.operator_protocol_digest
        || candidate_plan.tool_budget_digest != baseline_plan.tool_budget_digest
        || candidate_components != baseline_components
    {
        return Comparison {
            decision: ComparisonDecision::NotComparable,
            dimensions: Vec::new(),
            blockers: vec!["benchmark scope, application contract, operator protocol, tool budget, or component universe differs".to_owned()],
            claim_ceiling: "Not comparable; scope alignment is a prerequisite.".to_owned(),
        };
    }

    let mut dimensions = Vec::new();
    let mut push = |name: &str, result: DimensionResult| dimensions.push(Dimension { name: name.to_owned(), result });
    if let (Some(c), Some(b)) = (candidate.metrics.elapsed_s, baseline.metrics.elapsed_s) {
        push("elapsed_s", compare_lower(scalar(c), scalar(b)));
    } else { push("elapsed_s", DimensionResult::Overlap); }
    if let (Some(c), Some(b)) = (candidate.metrics.critical_path_s, baseline.metrics.critical_path_s) {
        push("critical_path_s", compare_lower(scalar(c), scalar(b)));
    } else { push("critical_path_s", DimensionResult::Overlap); }
    push("active_labor_s", compare_lower(candidate.metrics.active_labor_s, baseline.metrics.active_labor_s));
    push("machine_s", compare_lower(candidate.metrics.machine_s, baseline.metrics.machine_s));
    push("energy_wh", compare_lower(candidate.metrics.energy_wh, baseline.metrics.energy_wh));
    push("direct_reuse_accepted", compare_higher(scalar(candidate.metrics.direct_reuse_accepted as f64), scalar(baseline.metrics.direct_reuse_accepted as f64)));
    push("remanufacture_accepted", compare_higher(scalar(candidate.metrics.remanufacture_accepted as f64), scalar(baseline.metrics.remanufacture_accepted as f64)));
    push("function_affecting_damage", compare_lower(scalar(candidate.metrics.function_affecting_damage as f64), scalar(baseline.metrics.function_affecting_damage as f64)));
    push("destructive_damage", compare_lower(scalar(candidate.metrics.destructive_damage as f64), scalar(baseline.metrics.destructive_damage as f64)));
    push("unknown_damage", compare_lower(scalar(candidate.metrics.unknown_damage as f64), scalar(baseline.metrics.unknown_damage as f64)));

    let candidate_better = dimensions.iter().any(|d| d.result == DimensionResult::CandidateBetter);
    let baseline_better = dimensions.iter().any(|d| d.result == DimensionResult::BaselineBetter);
    let overlap = dimensions.iter().any(|d| d.result == DimensionResult::Overlap);
    let decision = match (candidate_better, baseline_better, overlap) {
        (true, true, _) => ComparisonDecision::Tradeoff,
        (true, false, false) => ComparisonDecision::CandidateDominates,
        (false, true, false) => ComparisonDecision::BaselineDominates,
        (false, false, false) => ComparisonDecision::Equivalent,
        _ => ComparisonDecision::Indeterminate,
    };
    Comparison {
        decision,
        dimensions,
        blockers: Vec::new(),
        claim_ceiling: "Robust interval Pareto comparison of process measurements and accepted component outcomes only; not a lifecycle, cost, magnetic-performance, or safety superiority claim.".to_owned(),
    }
}

pub fn evaluate_json(plan_json: &str, trace_json: &str) -> Result<Evaluation, String> {
    let plan: Plan = serde_json::from_str(plan_json).map_err(|error| format!("plan JSON: {error}"))?;
    let trace: Trace = serde_json::from_str(trace_json).map_err(|error| format!("trace JSON: {error}"))?;
    Ok(evaluate(&plan, &trace))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../fixtures/magnetic-disassembly-known-answer-v0.1.json");

    fn fixture() -> (Plan, Trace) {
        let value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture JSON parses");
        let plan: Plan = serde_json::from_value(value["plan"].clone()).expect("plan deserializes");
        let trace: Trace = serde_json::from_value(value["trace"].clone()).expect("trace deserializes");
        (plan, trace)
    }

    #[test]
    fn synthetic_known_answer_qualifies_only_accepted_destinations() {
        let (plan, trace) = fixture();
        let result = evaluate(&plan, &trace);
        let fixture_value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture JSON parses");
        let expected = &fixture_value["expected"];
        assert_eq!(serde_json::to_value(result.disposition).expect("disposition serializes"), expected["disposition"]);
        assert_eq!(result.disposition, Disposition::Qualified);
        assert_eq!(result.metrics.selected_operations, 5);
        assert_eq!(result.metrics.completed_operations, 5);
        assert_eq!(result.metrics.direct_reuse_accepted, 1);
        assert_eq!(result.metrics.recycling_feedstock_transferred, 1);
        assert_eq!(result.metrics.rejected_components, 1);
        assert_eq!(result.metrics.indeterminate_components, 0);
        assert_eq!(result.metrics.elapsed_s, expected["elapsed_s"].as_f64());
        assert_eq!(result.metrics.critical_path_s, expected["critical_path_s"].as_f64());
        assert_eq!(result.metrics.direct_reuse_accepted, expected["direct_reuse_accepted"].as_u64().expect("count") as usize);
        assert_eq!(result.metrics.recycling_feedstock_transferred, expected["recycling_feedstock_transferred"].as_u64().expect("count") as usize);
    }

    #[test]
    fn exact_plan_digest_mismatch_is_not_comparable() {
        let (plan, mut trace) = fixture();
        trace.plan_digest = format!("sha256:{}", "b".repeat(64));
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::NotComparable);
    }

    #[test]
    fn cyclic_operation_graph_is_not_comparable() {
        let (mut plan, trace) = fixture();
        let final_operation_id = plan.operations[4].operation_id.clone();
        plan.operations[0].predecessor_ids.push(final_operation_id);
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::NotComparable);
    }

    #[test]
    fn selected_operation_cannot_omit_a_predecessor() {
        let (plan, mut trace) = fixture();
        trace.selected_operation_ids.retain(|id| id != "op-inspect");
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn irreversible_operation_requires_an_upstream_inspection_receipt() {
        let (plan, mut trace) = fixture();
        let receipt = trace.operation_receipts.iter_mut().find(|r| r.operation_id == "op-remove").expect("removal receipt");
        receipt.decision_gate_receipt_id = None;
        receipt.decision_gate_digest = None;
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Fail);
    }

    #[test]
    fn irreversible_operation_retry_cannot_reuse_pre_attempt_inspection() {
        let (plan, mut trace) = fixture();
        let retry = {
            let first = trace.operation_receipts.iter_mut()
                .find(|r| r.operation_id == "op-remove")
                .expect("removal receipt");
            first.disposition = AttemptDisposition::Failed;
            let mut retry = first.clone();
            retry.attempt_id = "attempt-remove-retry-002".to_owned();
            retry.attempt_index = 2;
            retry.disposition = AttemptDisposition::Completed;
            retry.started_monotonic_ns = 56_000_000_000;
            retry.ended_monotonic_ns = 58_000_000_000;
            retry.evidence_receipt_id = "receipt-remove-retry-002".to_owned();
            retry.evidence_digest = format!("sha256:{}", "9".repeat(64));
            retry
        };
        trace.operation_receipts.push(retry);
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Fail);
    }

    #[test]
    fn irreversible_gate_must_cover_every_operated_component() {
        let (mut plan, trace) = fixture();
        let inspection = plan.operations.iter_mut().find(|op| op.operation_id == "op-inspect").expect("inspection operation");
        inspection.component_ids.retain(|component| component != "magnet");
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::NotComparable);
    }

    #[test]
    fn component_outcome_must_reference_an_inspection_of_that_component() {
        let (mut plan, mut trace) = fixture();
        let inspection = plan.operations.iter_mut().find(|op| op.operation_id == "op-inspect").expect("inspection operation");
        inspection.component_ids.retain(|component| component != "stator");
        let stator = trace.component_outcomes.iter_mut().find(|outcome| outcome.component_id == "stator").expect("stator outcome");
        assert_eq!(stator.inspection_receipt_id, "receipt-inspect-001");
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn actual_precedence_violation_fails_closed() {
        let (plan, mut trace) = fixture();
        let inspect = trace.operation_receipts.iter_mut().find(|r| r.operation_id == "op-inspect").expect("inspection receipt");
        inspect.started_monotonic_ns = 40_000_000_000;
        inspect.ended_monotonic_ns = 50_000_000_000;
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Fail);
    }

    #[test]
    fn censored_operation_is_not_a_pass() {
        let (plan, mut trace) = fixture();
        let receipt = trace.operation_receipts.iter_mut().find(|r| r.operation_id == "op-transfer").expect("transfer receipt");
        receipt.disposition = AttemptDisposition::Censored;
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn failed_terminal_attempt_is_a_failure_even_if_prior_attempts_exist() {
        let (plan, mut trace) = fixture();
        let receipt = trace.operation_receipts.iter_mut().find(|r| r.operation_id == "op-transfer").expect("transfer receipt");
        receipt.disposition = AttemptDisposition::Failed;
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Fail);
    }

    #[test]
    fn reuse_requires_downstream_acceptance() {
        let (plan, mut trace) = fixture();
        let outcome = trace.component_outcomes.iter_mut().find(|o| o.component_id == "rotor").expect("rotor outcome");
        outcome.destination_receipt_id = None;
        outcome.destination_digest = None;
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn destructive_damage_cannot_be_counted_as_reuse() {
        let (plan, mut trace) = fixture();
        let outcome = trace.component_outcomes.iter_mut().find(|o| o.component_id == "rotor").expect("rotor outcome");
        outcome.damage = DamageDisposition::Destructive;
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Fail);
    }

    #[test]
    fn missing_component_outcome_stays_in_denominator() {
        let (plan, mut trace) = fixture();
        trace.component_outcomes.retain(|o| o.component_id != "stator");
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn duplicate_attempt_identity_is_not_credited_twice() {
        let (plan, mut trace) = fixture();
        let mut duplicate = trace.operation_receipts[0].clone();
        duplicate.operation_id = "op-transfer".to_owned();
        duplicate.attempt_id = trace.operation_receipts[0].attempt_id.clone();
        duplicate.attempt_index = 1;
        trace.operation_receipts.push(duplicate);
        assert_eq!(evaluate(&plan, &trace).disposition, Disposition::Fail);
    }

    #[test]
    fn equal_replays_are_equivalent_not_a_performance_win() {
        let (plan, trace) = fixture();
        let result = evaluate(&plan, &trace);
        let comparison = compare(&plan, &result, &plan, &result);
        assert_eq!(comparison.decision, ComparisonDecision::Equivalent);
    }

    #[test]
    fn unmatched_tool_budget_is_not_comparable() {
        let (plan, trace) = fixture();
        let result = evaluate(&plan, &trace);
        let mut baseline_plan = plan.clone();
        baseline_plan.tool_budget_digest = format!("sha256:{}", "c".repeat(64));
        let comparison = compare(&plan, &result, &baseline_plan, &result);
        assert_eq!(comparison.decision, ComparisonDecision::NotComparable);
    }
}
