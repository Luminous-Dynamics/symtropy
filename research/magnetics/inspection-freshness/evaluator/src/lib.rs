//! Component-state and inspection-freshness reference evaluator.
//!
//! This v0.2 research crate complements (but does not replace) the v0.1
//! operation-DAG evaluator. It validates causal event order, inspection
//! freshness per component, attempt-level state changes, and post-action
//! condition evidence. It does not authorize or control physical equipment.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const TRACE_SCHEMA_VERSION: &str = "magnetic-inspection-freshness-trace/0.2";

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AttemptDisposition {
    Completed,
    Failed,
    Censored,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InspectionDisposition {
    Completed,
    Failed,
    Censored,
    InsufficientCoverage,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StateEffect {
    NoChange,
    MayChange,
    Unknown,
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

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Qualified,
    Fail,
    Indeterminate,
    NotComparable,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ComponentEffect {
    pub component_id: String,
    pub effect: StateEffect,
    /// Required when asserting NoChange. This is an upstream evidence receipt,
    /// not a claim that the evaluator independently observes physical state.
    pub effect_receipt_id: Option<String>,
    pub effect_digest: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GateBinding {
    pub component_id: String,
    pub inspection_receipt_id: String,
    pub inspection_digest: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "event_type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    Inspection {
        sequence: u64,
        event_id: String,
        inspection_receipt_id: String,
        inspection_digest: String,
        method_id: String,
        observation_receipt_id: String,
        observation_digest: String,
        disposition: InspectionDisposition,
        component_ids: Vec<String>,
    },
    OperationAttempt {
        sequence: u64,
        event_id: String,
        operation_id: String,
        attempt_id: String,
        attempt_index: u32,
        disposition: AttemptDisposition,
        irreversible: bool,
        operation_receipt_id: String,
        operation_digest: String,
        effects: Vec<ComponentEffect>,
        gate_bindings: Vec<GateBinding>,
    },
    Intervention {
        sequence: u64,
        event_id: String,
        intervention_id: String,
        evidence_receipt_id: String,
        evidence_digest: String,
        effects: Vec<ComponentEffect>,
    },
    ComponentOutcome {
        sequence: u64,
        event_id: String,
        component_id: String,
        disposition: ComponentDisposition,
        damage: DamageDisposition,
        inspection_receipt_id: String,
        inspection_digest: String,
        destination_receipt_id: Option<String>,
        destination_digest: Option<String>,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    pub schema_version: String,
    pub plan_id: String,
    pub plan_digest: String,
    pub specimen_id: String,
    pub specimen_digest: String,
    pub clock_domain_id: String,
    pub component_ids: Vec<String>,
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Metrics {
    pub event_count: usize,
    pub inspections: usize,
    pub failed_inspections: usize,
    pub censored_inspections: usize,
    pub insufficient_coverage_inspections: usize,
    pub operation_attempts: usize,
    pub failed_attempts: usize,
    pub censored_attempts: usize,
    pub interventions: usize,
    pub stale_or_missing_gate_attempts: usize,
    pub reinspection_events: usize,
    pub components_with_final_inspection: usize,
    pub direct_reuse_accepted: usize,
    pub remanufacture_accepted: usize,
    pub recycling_feedstock_transferred: usize,
    pub rejected_components: usize,
    pub indeterminate_components: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Evaluation {
    pub disposition: Disposition,
    pub metrics: Metrics,
    pub blockers: Vec<String>,
    pub claim_ceiling: String,
}

#[derive(Clone, Debug)]
struct InspectionSnapshot {
    receipt_id: String,
    digest: String,
    sequence: u64,
    state_epoch: u64,
}

#[derive(Clone, Copy, Debug, Default)]
struct AttemptTracker {
    last_index: u32,
    completed_seen: bool,
    last_disposition: Option<AttemptDisposition>,
}

fn nonblank(value: &str) -> bool {
    !value.trim().is_empty()
}

fn valid_digest(value: &str) -> bool {
    let Some(hex) = value.strip_prefix("sha256:") else {
        return false;
    };
    hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn invalid_trace(message: &str) -> Evaluation {
    Evaluation {
        disposition: Disposition::NotComparable,
        metrics: Metrics::default(),
        blockers: vec![message.to_owned()],
        claim_ceiling: "Synthetic event-semantics conformance only; no physical inspection, safety, component condition, recovery yield, product capability, or lifecycle claim is qualified.".to_owned(),
    }
}

fn event_metadata(event: &Event) -> (u64, &str) {
    match event {
        Event::Inspection {
            sequence, event_id, ..
        }
        | Event::OperationAttempt {
            sequence, event_id, ..
        }
        | Event::Intervention {
            sequence, event_id, ..
        }
        | Event::ComponentOutcome {
            sequence, event_id, ..
        } => (*sequence, event_id),
    }
}

fn validate_component_list(
    component_ids: &[String],
    registered: &BTreeSet<String>,
) -> Result<BTreeSet<String>, String> {
    let mut unique = BTreeSet::new();
    for component_id in component_ids {
        if !nonblank(component_id) || !registered.contains(component_id) {
            return Err(format!("unknown or blank component identity: {component_id}"));
        }
        if !unique.insert(component_id.clone()) {
            return Err(format!("duplicate component identity: {component_id}"));
        }
    }
    if unique.is_empty() {
        return Err("event has an empty component scope".to_owned());
    }
    Ok(unique)
}

fn apply_effect(
    effect: &ComponentEffect,
    epochs: &mut BTreeMap<String, u64>,
    blockers: &mut Vec<String>,
    unresolved: &mut bool,
) {
    match effect.effect {
        StateEffect::NoChange => {
            let valid_no_change_receipt = effect
                .effect_receipt_id
                .as_deref()
                .is_some_and(nonblank)
                && effect
                    .effect_digest
                    .as_deref()
                    .is_some_and(valid_digest);
            if !valid_no_change_receipt {
                blockers.push(format!(
                    "component {} has an unsupported NoChange assertion",
                    effect.component_id
                ));
                *unresolved = true;
                *epochs.entry(effect.component_id.clone()).or_default() += 1;
            }
        }
        StateEffect::MayChange | StateEffect::Unknown => {
            *epochs.entry(effect.component_id.clone()).or_default() += 1;
        }
    }
}

pub fn evaluate(trace: &Trace) -> Evaluation {
    if trace.schema_version != TRACE_SCHEMA_VERSION {
        return invalid_trace("unsupported inspection-freshness trace schema");
    }
    for (field, value) in [
        ("plan_id", trace.plan_id.as_str()),
        ("specimen_id", trace.specimen_id.as_str()),
        ("clock_domain_id", trace.clock_domain_id.as_str()),
    ] {
        if !nonblank(value) {
            return invalid_trace(&format!("{field} is blank"));
        }
    }
    for (field, value) in [
        ("plan_digest", trace.plan_digest.as_str()),
        ("specimen_digest", trace.specimen_digest.as_str()),
    ] {
        if !valid_digest(value) {
            return invalid_trace(&format!("{field} is not a sha256 digest"));
        }
    }

    let registered: BTreeSet<String> = trace.component_ids.iter().cloned().collect();
    if registered.is_empty()
        || registered.len() != trace.component_ids.len()
        || registered.iter().any(|component_id| !nonblank(component_id))
    {
        return invalid_trace("component universe is empty, blank, or contains duplicates");
    }

    let mut metrics = Metrics {
        event_count: trace.events.len(),
        ..Metrics::default()
    };
    let mut blockers = Vec::new();
    let mut hard_failure = false;
    let mut unresolved = false;
    let mut previous_sequence = None;
    let mut event_ids = BTreeSet::new();
    let mut inspection_receipts = BTreeMap::<String, String>::new();
    let mut attempt_ids = BTreeSet::new();
    let mut attempts = BTreeMap::<String, AttemptTracker>::new();
    let mut epochs: BTreeMap<String, u64> = registered
        .iter()
        .map(|component_id| (component_id.clone(), 0))
        .collect();
    let mut latest_inspection = BTreeMap::<String, InspectionSnapshot>::new();
    let mut outcome_snapshots = BTreeMap::<String, u64>::new();
    let mut destination_receipts = BTreeSet::new();

    for event in &trace.events {
        let (sequence, event_id) = event_metadata(event);
        if !nonblank(event_id) || !event_ids.insert(event_id.to_owned()) {
            return invalid_trace("blank or duplicate event identity");
        }
        if previous_sequence.is_some_and(|previous| sequence <= previous) {
            return invalid_trace("event sequence is not strictly increasing");
        }
        previous_sequence = Some(sequence);

        match event {
            Event::Inspection {
                inspection_receipt_id,
                inspection_digest,
                method_id,
                observation_receipt_id,
                observation_digest,
                disposition,
                component_ids,
                ..
            } => {
                metrics.inspections += 1;
                if !nonblank(inspection_receipt_id)
                    || !valid_digest(inspection_digest)
                    || !nonblank(method_id)
                    || !nonblank(observation_receipt_id)
                    || !valid_digest(observation_digest)
                {
                    blockers.push("inspection lacks a valid receipt, method, or observation binding".to_owned());
                    unresolved = true;
                    for component_id in component_ids {
                        latest_inspection.remove(component_id);
                    }
                    continue;
                }
                if inspection_receipts
                    .insert(inspection_receipt_id.clone(), inspection_digest.clone())
                    .is_some()
                {
                    return invalid_trace("inspection receipt identity is reused");
                }
                let covered = match validate_component_list(component_ids, &registered) {
                    Ok(covered) => covered,
                    Err(error) => return invalid_trace(&error),
                };
                let is_reinspection = covered
                    .iter()
                    .any(|component_id| latest_inspection.contains_key(component_id));
                if is_reinspection {
                    metrics.reinspection_events += 1;
                }
                if *disposition != InspectionDisposition::Completed {
                    match disposition {
                        InspectionDisposition::Failed => metrics.failed_inspections += 1,
                        InspectionDisposition::Censored => metrics.censored_inspections += 1,
                        InspectionDisposition::InsufficientCoverage => {
                            metrics.insufficient_coverage_inspections += 1;
                        }
                        InspectionDisposition::Completed => {}
                    }
                    for component_id in covered {
                        latest_inspection.remove(&component_id);
                    }
                    continue;
                }
                for component_id in covered {
                    let state_epoch = *epochs.get(&component_id).unwrap_or(&0);
                    latest_inspection.insert(
                        component_id,
                        InspectionSnapshot {
                            receipt_id: inspection_receipt_id.clone(),
                            digest: inspection_digest.clone(),
                            sequence,
                            state_epoch,
                        },
                    );
                }
            }
            Event::OperationAttempt {
                operation_id,
                attempt_id,
                attempt_index,
                disposition,
                irreversible,
                operation_receipt_id,
                operation_digest,
                effects,
                gate_bindings,
                ..
            } => {
                metrics.operation_attempts += 1;
                if !nonblank(operation_id)
                    || !nonblank(attempt_id)
                    || !attempt_ids.insert(attempt_id.clone())
                    || !nonblank(operation_receipt_id)
                    || !valid_digest(operation_digest)
                {
                    blockers.push("operation attempt has invalid identity or execution receipt".to_owned());
                    unresolved = true;
                    continue;
                }
                if effects.is_empty() {
                    blockers.push(format!("operation {operation_id} has no component effects"));
                    unresolved = true;
                    continue;
                }
                let effect_components: BTreeSet<String> =
                    effects.iter().map(|effect| effect.component_id.clone()).collect();
                if effect_components.len() != effects.len()
                    || effect_components.iter().any(|component_id| !registered.contains(component_id))
                {
                    return invalid_trace("operation has duplicate or unregistered component effects");
                }

                let tracker = attempts.entry(operation_id.clone()).or_default();
                if *attempt_index != tracker.last_index + 1 {
                    blockers.push(format!("operation {operation_id} has non-contiguous attempt indices"));
                    unresolved = true;
                }
                if tracker.completed_seen {
                    blockers.push(format!("operation {operation_id} has an attempt after completion"));
                    hard_failure = true;
                }
                tracker.last_index = *attempt_index;
                tracker.last_disposition = Some(*disposition);
                if *disposition == AttemptDisposition::Completed {
                    tracker.completed_seen = true;
                }
                match disposition {
                    AttemptDisposition::Failed => metrics.failed_attempts += 1,
                    AttemptDisposition::Censored => metrics.censored_attempts += 1,
                    AttemptDisposition::Completed => {}
                }

                if *irreversible {
                    let mut bindings = BTreeMap::<String, &GateBinding>::new();
                    for binding in gate_bindings {
                        if bindings.insert(binding.component_id.clone(), binding).is_some() {
                            blockers.push(format!("operation {operation_id} repeats a gate binding"));
                            hard_failure = true;
                        }
                    }
                    for component_id in &effect_components {
                        let gate_matches = latest_inspection
                            .get(component_id)
                            .zip(bindings.get(component_id))
                            .is_some_and(|(inspection, binding)| {
                                inspection.state_epoch == *epochs.get(component_id).unwrap_or(&0)
                                    && inspection.sequence < sequence
                                    && inspection.receipt_id == binding.inspection_receipt_id
                                    && inspection.digest == binding.inspection_digest
                            });
                        if !gate_matches {
                            blockers.push(format!(
                                "irreversible operation {operation_id} has no causally fresh inspection for component {component_id}"
                            ));
                            metrics.stale_or_missing_gate_attempts += 1;
                            hard_failure = true;
                        }
                    }
                    if bindings.keys().any(|component_id| !effect_components.contains(component_id)) {
                        blockers.push(format!(
                            "operation {operation_id} binds an inspection outside its affected component scope"
                        ));
                        hard_failure = true;
                    }
                } else if !gate_bindings.is_empty() {
                    blockers.push(format!(
                        "reversible operation {operation_id} carries an unexpected irreversible-action gate"
                    ));
                    unresolved = true;
                }

                for effect in effects {
                    apply_effect(effect, &mut epochs, &mut blockers, &mut unresolved);
                }
            }
            Event::Intervention {
                intervention_id,
                evidence_receipt_id,
                evidence_digest,
                effects,
                ..
            } => {
                metrics.interventions += 1;
                if !nonblank(intervention_id)
                    || !nonblank(evidence_receipt_id)
                    || !valid_digest(evidence_digest)
                {
                    blockers.push("intervention lacks an identity or evidence receipt".to_owned());
                    unresolved = true;
                }
                if effects.is_empty() {
                    blockers.push("intervention has no declared component effects".to_owned());
                    unresolved = true;
                    continue;
                }
                let effect_components: BTreeSet<String> =
                    effects.iter().map(|effect| effect.component_id.clone()).collect();
                if effect_components.len() != effects.len()
                    || effect_components.iter().any(|component_id| !registered.contains(component_id))
                {
                    return invalid_trace("intervention has duplicate or unregistered component effects");
                }
                for effect in effects {
                    apply_effect(effect, &mut epochs, &mut blockers, &mut unresolved);
                }
            }
            Event::ComponentOutcome {
                component_id,
                disposition,
                damage,
                inspection_receipt_id,
                inspection_digest,
                destination_receipt_id,
                destination_digest,
                ..
            } => {
                if !registered.contains(component_id) {
                    return invalid_trace("component outcome references an unregistered component");
                }
                if outcome_snapshots.contains_key(component_id) {
                    blockers.push(format!("component {component_id} has duplicate outcomes"));
                    unresolved = true;
                    continue;
                }
                let final_inspection_matches = latest_inspection
                    .get(component_id)
                    .is_some_and(|inspection| {
                        inspection.state_epoch == *epochs.get(component_id).unwrap_or(&0)
                            && inspection.sequence < sequence
                            && inspection.receipt_id == *inspection_receipt_id
                            && inspection.digest == *inspection_digest
                    });
                if !final_inspection_matches {
                    blockers.push(format!(
                        "component {component_id} outcome is not bound to a current post-state inspection"
                    ));
                    unresolved = true;
                } else {
                    metrics.components_with_final_inspection += 1;
                }
                if matches!(
                    disposition,
                    ComponentDisposition::DirectReuseAccepted
                        | ComponentDisposition::RemanufactureAccepted
                ) {
                    match damage {
                        DamageDisposition::FunctionAffecting | DamageDisposition::Destructive => {
                            blockers.push(format!(
                                "component {component_id} is accepted despite incompatible damage"
                            ));
                            hard_failure = true;
                        }
                        DamageDisposition::Unknown => {
                            blockers.push(format!(
                                "component {component_id} is accepted with unknown damage"
                            ));
                            unresolved = true;
                        }
                        DamageDisposition::None | DamageDisposition::Recoverable => {}
                    }
                }
                let requires_destination = matches!(
                    disposition,
                    ComponentDisposition::DirectReuseAccepted
                        | ComponentDisposition::RemanufactureAccepted
                        | ComponentDisposition::RecyclingFeedstockTransferred
                );
                match (destination_receipt_id, destination_digest) {
                    (Some(id), Some(digest)) if nonblank(id) && valid_digest(digest) => {
                        if requires_destination && !destination_receipts.insert(id.clone()) {
                            blockers.push(format!("destination receipt {id} is credited more than once"));
                            unresolved = true;
                        }
                    }
                    (None, None) if !requires_destination => {}
                    _ => {
                        blockers.push(format!(
                            "component {component_id} lacks the required downstream destination receipt"
                        ));
                        if requires_destination {
                            unresolved = true;
                        }
                    }
                }
                match disposition {
                    ComponentDisposition::DirectReuseAccepted => metrics.direct_reuse_accepted += 1,
                    ComponentDisposition::RemanufactureAccepted => {
                        metrics.remanufacture_accepted += 1
                    }
                    ComponentDisposition::RecyclingFeedstockTransferred => {
                        metrics.recycling_feedstock_transferred += 1
                    }
                    ComponentDisposition::Rejected => metrics.rejected_components += 1,
                    ComponentDisposition::Indeterminate => {
                        metrics.indeterminate_components += 1;
                        unresolved = true;
                    }
                }
                if *damage == DamageDisposition::Unknown {
                    unresolved = true;
                }
                outcome_snapshots.insert(component_id.clone(), *epochs.get(component_id).unwrap_or(&0));
            }
        }
    }

    for component_id in &registered {
        match outcome_snapshots.get(component_id) {
            Some(outcome_epoch) if *outcome_epoch == *epochs.get(component_id).unwrap_or(&0) => {}
            Some(_) => {
                blockers.push(format!(
                    "component {component_id} changed state after its recorded final outcome"
                ));
                unresolved = true;
            }
            None => {
                blockers.push(format!("component {component_id} is missing from the outcome denominator"));
                unresolved = true;
            }
        }
    }
    for (operation_id, tracker) in &attempts {
        if tracker.last_disposition == Some(AttemptDisposition::Failed) {
            blockers.push(format!("operation {operation_id} has a failed terminal attempt"));
            hard_failure = true;
        }
        if tracker.last_disposition == Some(AttemptDisposition::Censored) {
            blockers.push(format!("operation {operation_id} has a censored terminal attempt"));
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
        claim_ceiling: "Synthetic component-state and inspection-freshness semantics only; no physical inspection method, safety, salvage condition, recovery yield, motor performance, LCA, or production capability is qualified.".to_owned(),
    }
}

pub fn evaluate_json(trace_json: &str) -> Result<Evaluation, String> {
    let trace: Trace = serde_json::from_str(trace_json)
        .map_err(|error| format!("trace JSON: {error}"))?;
    Ok(evaluate(&trace))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../fixtures/inspection-freshness-known-answer-v0.2.json");

    fn fixture() -> Trace {
        let value: serde_json::Value =
            serde_json::from_str(FIXTURE).expect("known-answer fixture parses");
        serde_json::from_value(value["trace"].clone()).expect("trace deserializes")
    }

    fn digest(character: char) -> String {
        format!("sha256:{}", character.to_string().repeat(64))
    }

    fn gate(component_id: &str, receipt: &str, character: char) -> GateBinding {
        GateBinding {
            component_id: component_id.to_owned(),
            inspection_receipt_id: receipt.to_owned(),
            inspection_digest: digest(character),
        }
    }

    #[test]
    fn known_answer_allows_retry_only_after_fresh_reinspection() {
        let trace = fixture();
        let result = evaluate(&trace);
        assert_eq!(result.disposition, Disposition::Qualified);
        assert_eq!(result.metrics.operation_attempts, 3);
        assert_eq!(result.metrics.failed_attempts, 1);
        assert_eq!(result.metrics.reinspection_events, 3);
        assert_eq!(result.metrics.components_with_final_inspection, 2);
        assert_eq!(result.metrics.direct_reuse_accepted, 1);
        assert_eq!(result.metrics.recycling_feedstock_transferred, 1);
    }

    #[test]
    fn stale_gate_after_failed_irreversible_attempt_fails() {
        let mut trace = fixture();
        let retry = trace.events.iter_mut().find_map(|event| match event {
            Event::OperationAttempt {
                operation_id,
                attempt_index,
                gate_bindings,
                ..
            } if operation_id == "op-remove" && *attempt_index == 2 => Some(gate_bindings),
            _ => None,
        }).expect("retry attempt");
        *retry = vec![
            gate("magnet", "inspection-initial", 'a'),
            gate("rotor", "inspection-initial", 'a'),
        ];
        assert_eq!(evaluate(&trace).disposition, Disposition::Fail);
    }

    #[test]
    fn second_irreversible_action_requires_a_new_inspection() {
        let mut trace = fixture();
        let liberation = trace.events.iter_mut().find_map(|event| match event {
            Event::OperationAttempt {
                operation_id,
                gate_bindings,
                ..
            } if operation_id == "op-liberate" => Some(gate_bindings),
            _ => None,
        }).expect("liberation attempt");
        *liberation = vec![gate("magnet", "inspection-after-failed-attempt", 'b')];
        assert_eq!(evaluate(&trace).disposition, Disposition::Fail);
    }

    #[test]
    fn prior_inspection_receipt_mutation_sweep_fails_closed() {
        let stale_cases = [
            ("op-remove", 2, "rotor", "inspection-initial", 'a'),
            ("op-liberate", 1, "magnet", "inspection-initial", 'a'),
            (
                "op-liberate",
                1,
                "magnet",
                "inspection-after-failed-attempt",
                'b',
            ),
        ];

        for (operation_id, attempt_index, component_id, stale_receipt, digest_character) in
            stale_cases
        {
            let mut trace = fixture();
            let bindings = trace.events.iter_mut().find_map(|event| match event {
                Event::OperationAttempt {
                    operation_id: actual_operation,
                    attempt_index: actual_index,
                    gate_bindings,
                    ..
                } if actual_operation == operation_id && *actual_index == attempt_index => {
                    Some(gate_bindings)
                }
                _ => None,
            }).expect("target irreversible operation attempt");
            let binding = bindings
                .iter_mut()
                .find(|binding| binding.component_id == component_id)
                .expect("target component gate binding");
            binding.inspection_receipt_id = stale_receipt.to_owned();
            binding.inspection_digest = digest(digest_character);
            assert_eq!(
                evaluate(&trace).disposition,
                Disposition::Fail,
                "stale gate accepted for {operation_id} attempt {attempt_index} component {component_id}"
            );
        }
    }

    #[test]
    fn pre_action_inspection_cannot_qualify_final_salvage_condition() {
        let mut trace = fixture();
        let outcome = trace.events.iter_mut().find_map(|event| match event {
            Event::ComponentOutcome {
                component_id,
                inspection_receipt_id,
                inspection_digest,
                ..
            } if component_id == "magnet" => Some((inspection_receipt_id, inspection_digest)),
            _ => None,
        }).expect("magnet outcome");
        *outcome.0 = "inspection-initial".to_owned();
        *outcome.1 = digest('a');
        assert_eq!(evaluate(&trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn failed_inspection_cannot_authorize_an_irreversible_attempt() {
        let mut trace = fixture();
        if let Some(Event::Inspection { disposition, .. }) = trace.events.iter_mut().find(|event| {
            matches!(event, Event::Inspection { inspection_receipt_id, .. } if inspection_receipt_id == "inspection-after-failed-attempt")
        }) {
            *disposition = InspectionDisposition::Failed;
        }
        assert_eq!(evaluate(&trace).disposition, Disposition::Fail);
    }

    #[test]
    fn a_later_completed_inspection_restores_current_state_evidence() {
        let mut trace = fixture();
        let failed_inspection = Event::Inspection {
            sequence: 3,
            event_id: "event-inspection-failed".to_owned(),
            inspection_receipt_id: "inspection-failed".to_owned(),
            inspection_digest: digest('f'),
            method_id: "synthetic-inspection-method-v0".to_owned(),
            observation_receipt_id: "observation-failed".to_owned(),
            observation_digest: digest('f'),
            disposition: InspectionDisposition::Failed,
            component_ids: vec!["rotor".to_owned(), "magnet".to_owned()],
        };
        trace.events.insert(2, failed_inspection);
        for event in trace.events.iter_mut().skip(3) {
            match event {
                Event::Inspection { sequence, .. }
                | Event::OperationAttempt { sequence, .. }
                | Event::Intervention { sequence, .. }
                | Event::ComponentOutcome { sequence, .. } => {
                    *sequence += 1;
                }
            }
        }
        assert_eq!(evaluate(&trace).disposition, Disposition::Qualified);
    }

    #[test]
    fn component_coverage_must_include_every_affected_part() {
        let mut trace = fixture();
        let initial = trace.events.iter_mut().find_map(|event| match event {
            Event::Inspection {
                inspection_receipt_id,
                component_ids,
                ..
            } if inspection_receipt_id == "inspection-initial" => Some(component_ids),
            _ => None,
        }).expect("initial inspection");
        initial.retain(|component_id| component_id != "rotor");
        assert_eq!(evaluate(&trace).disposition, Disposition::Fail);
    }

    #[test]
    fn intervening_manual_intervention_invalidates_the_old_inspection() {
        let mut trace = fixture();
        let insertion = Event::Intervention {
            sequence: 6,
            event_id: "event-manual-intervention".to_owned(),
            intervention_id: "manual-adjustment-001".to_owned(),
            evidence_receipt_id: "intervention-evidence-001".to_owned(),
            evidence_digest: digest('c'),
            effects: vec![ComponentEffect {
                component_id: "magnet".to_owned(),
                effect: StateEffect::Unknown,
                effect_receipt_id: None,
                effect_digest: None,
            }],
        };
        trace.events.insert(5, insertion);
        for event in trace.events.iter_mut().skip(6) {
            match event {
                Event::Inspection { sequence, .. }
                | Event::OperationAttempt { sequence, .. }
                | Event::Intervention { sequence, .. }
                | Event::ComponentOutcome { sequence, .. } => {
                    *sequence += 1;
                }
            }
        }
        assert_eq!(evaluate(&trace).disposition, Disposition::Fail);
    }

    #[test]
    fn outcome_is_invalidated_by_later_component_state_change() {
        let mut trace = fixture();
        let last_sequence = trace.events.last().map(|event| event_metadata(event).0).unwrap_or(0);
        trace.events.push(Event::Intervention {
            sequence: last_sequence + 1,
            event_id: "event-late-change".to_owned(),
            intervention_id: "late-adjustment-001".to_owned(),
            evidence_receipt_id: "late-evidence-001".to_owned(),
            evidence_digest: digest('d'),
            effects: vec![ComponentEffect {
                component_id: "magnet".to_owned(),
                effect: StateEffect::MayChange,
                effect_receipt_id: None,
                effect_digest: None,
            }],
        });
        assert_eq!(evaluate(&trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn missing_post_action_inspection_keeps_component_indeterminate() {
        let mut trace = fixture();
        trace.events.retain(|event| {
            !matches!(
                event,
                Event::Inspection {
                    inspection_receipt_id,
                    ..
                } if inspection_receipt_id == "inspection-final"
            )
        });
        assert_eq!(evaluate(&trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn no_change_requires_an_evidence_receipt() {
        let mut trace = fixture();
        let effects = trace.events.iter_mut().find_map(|event| match event {
            Event::OperationAttempt {
                operation_id,
                effects,
                ..
            } if operation_id == "op-remove" => Some(effects),
            _ => None,
        }).expect("removal attempt");
        effects[0].effect = StateEffect::NoChange;
        effects[0].effect_receipt_id = None;
        effects[0].effect_digest = None;
        assert_eq!(evaluate(&trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn a_censored_terminal_attempt_is_not_qualified() {
        let mut trace = fixture();
        if let Some(Event::OperationAttempt { disposition, .. }) = trace.events.iter_mut().find(|event| {
            matches!(event, Event::OperationAttempt { operation_id, .. } if operation_id == "op-liberate")
        }) {
            *disposition = AttemptDisposition::Censored;
        }
        assert_eq!(evaluate(&trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn sequence_reordering_is_not_comparable() {
        let mut trace = fixture();
        if let Some(Event::Inspection { sequence, .. }) = trace.events.get_mut(2) {
            *sequence = 1;
        }
        assert_eq!(evaluate(&trace).disposition, Disposition::NotComparable);
    }

    #[test]
    fn destination_receipts_cannot_be_credited_twice() {
        let mut trace = fixture();
        let first_destination = trace.events.iter().find_map(|event| match event {
            Event::ComponentOutcome {
                destination_receipt_id: Some(id),
                ..
            } => Some(id.clone()),
            _ => None,
        }).expect("first destination");
        if let Some(Event::ComponentOutcome {
            destination_receipt_id,
            destination_digest,
            ..
        }) = trace.events.iter_mut().find(|event| {
            matches!(event, Event::ComponentOutcome { component_id, .. } if component_id == "magnet")
        }) {
            *destination_receipt_id = Some(first_destination);
            *destination_digest = Some(digest('e'));
        }
        assert_eq!(evaluate(&trace).disposition, Disposition::Indeterminate);
    }

    #[test]
    fn accepted_reuse_with_destructive_damage_fails() {
        let mut trace = fixture();
        if let Some(Event::ComponentOutcome { damage, .. }) = trace.events.iter_mut().find(|event| {
            matches!(event, Event::ComponentOutcome { component_id, .. } if component_id == "rotor")
        }) {
            *damage = DamageDisposition::Destructive;
        }
        assert_eq!(evaluate(&trace).disposition, Disposition::Fail);
    }
}
