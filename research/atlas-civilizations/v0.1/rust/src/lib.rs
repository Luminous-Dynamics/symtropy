//! Dependency-free urban portfolio decision primitives.
//! This is not a planner, physical solver, statutory authority or investment decision-maker.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateState { Pass, Fail, Pending, NotApplicable { rationale: String } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Maximize, Minimize }
#[derive(Clone, Debug, PartialEq)]
pub struct Metric { pub id: String, pub value: f64, pub unit: String, pub direction: Direction }
#[derive(Clone, Debug, PartialEq)]
pub struct Alternative { pub id: String, pub gates: BTreeMap<String, GateState>, pub metrics: Vec<Metric> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvalError {
    EmptyAlternatives, EmptyGateSet, DuplicateAlternativeId(String),
    DuplicateMetricId { alternative_id: String, metric_id: String },
    InconsistentMetricSchema(String),
    NonFiniteMetric { alternative_id: String, metric_id: String },
    EmptyMetricUnit { alternative_id: String, metric_id: String },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortfolioReport { pub eligible_ids: Vec<String>, pub blocked_ids: Vec<String>, pub pareto_frontier_ids: Vec<String> }

fn metric_map(a: &Alternative) -> Result<BTreeMap<&str, &Metric>, EvalError> {
    let mut map = BTreeMap::new();
    for m in &a.metrics {
        if m.id.is_empty() { return Err(EvalError::InconsistentMetricSchema(a.id.clone())); }
        if map.insert(m.id.as_str(), m).is_some() {
            return Err(EvalError::DuplicateMetricId { alternative_id: a.id.clone(), metric_id: m.id.clone() });
        }
        if !m.value.is_finite() { return Err(EvalError::NonFiniteMetric { alternative_id: a.id.clone(), metric_id: m.id.clone() }); }
        if m.unit.trim().is_empty() { return Err(EvalError::EmptyMetricUnit { alternative_id: a.id.clone(), metric_id: m.id.clone() }); }
    }
    Ok(map)
}
fn is_eligible(a: &Alternative, required: &BTreeSet<String>) -> bool {
    if a.gates.keys().cloned().collect::<BTreeSet<_>>() != *required { return false; }
    a.gates.values().all(|g| match g {
        GateState::Pass => true,
        GateState::NotApplicable { rationale } => !rationale.trim().is_empty(),
        GateState::Fail | GateState::Pending => false,
    })
}
fn dominates(left: &Alternative, right: &Alternative) -> bool {
    let lm = match metric_map(left) { Ok(v) => v, Err(_) => return false };
    let rm = match metric_map(right) { Ok(v) => v, Err(_) => return false };
    if lm.keys().ne(rm.keys()) { return false; }
    let mut strictly_better = false;
    for (id, l) in &lm {
        let Some(r) = rm.get(id) else { return false; };
        if l.unit != r.unit || l.direction != r.direction { return false; }
        match l.direction {
            Direction::Maximize => { if l.value < r.value { return false; } strictly_better |= l.value > r.value; }
            Direction::Minimize => { if l.value > r.value { return false; } strictly_better |= l.value < r.value; }
        }
    }
    strictly_better
}

/// Validate identities, matched metric schemas and hard gates, then return a deterministic Pareto frontier.
/// Only eligible alternatives enter the frontier. There is no weighted composite score.
pub fn evaluate_portfolio(alternatives: &[Alternative], required_gates: &BTreeSet<String>) -> Result<PortfolioReport, EvalError> {
    if alternatives.is_empty() { return Err(EvalError::EmptyAlternatives); }
    if required_gates.is_empty() { return Err(EvalError::EmptyGateSet); }
    let mut ids = BTreeSet::new();
    let mut expected_schema: Option<BTreeMap<String, (String, Direction)>> = None;
    for a in alternatives {
        if a.id.trim().is_empty() || !ids.insert(a.id.clone()) { return Err(EvalError::DuplicateAlternativeId(a.id.clone())); }
        let map = metric_map(a)?;
        let schema = map.iter().map(|(id, m)| ((*id).to_string(), (m.unit.clone(), m.direction))).collect::<BTreeMap<_, _>>();
        if let Some(expected) = &expected_schema {
            if &schema != expected { return Err(EvalError::InconsistentMetricSchema(a.id.clone())); }
        } else { expected_schema = Some(schema); }
    }
    let mut eligible = alternatives.iter().filter(|a| is_eligible(a, required_gates)).collect::<Vec<_>>();
    eligible.sort_by(|a, b| a.id.cmp(&b.id));
    let blocked = alternatives.iter().filter(|a| !is_eligible(a, required_gates)).map(|a| a.id.clone()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let mut frontier = Vec::new();
    for candidate in &eligible {
        if !eligible.iter().any(|other| other.id != candidate.id && dominates(other, candidate)) { frontier.push(candidate.id.clone()); }
    }
    frontier.sort();
    Ok(PortfolioReport { eligible_ids: eligible.iter().map(|a| a.id.clone()).collect(), blocked_ids: blocked, pareto_frontier_ids: frontier })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn required() -> BTreeSet<String> { ["LAND", "WATER", "ECOLOGY"].into_iter().map(|v| v.to_string()).collect() }
    fn gates(state: GateState) -> BTreeMap<String, GateState> { ["LAND", "WATER", "ECOLOGY"].into_iter().map(|k| (k.to_string(), state.clone())).collect() }
    fn alt(id: &str, access: f64, cost: f64) -> Alternative {
        Alternative { id: id.into(), gates: gates(GateState::Pass), metrics: vec![
            Metric { id: "access".into(), value: access, unit: "%".into(), direction: Direction::Maximize },
            Metric { id: "cost".into(), value: cost, unit: "ZAR_2026/household".into(), direction: Direction::Minimize },
        ] }
    }
    #[test] fn pareto_retains_tradeoffs() { let r=evaluate_portfolio(&[alt("repair",60.0,40.0),alt("infill",85.0,70.0),alt("dominated",55.0,80.0)],&required()).unwrap(); assert_eq!(r.pareto_frontier_ids,vec!["infill".to_string(),"repair".to_string()]); }
    #[test] fn pending_gate_blocks() { let mut a=alt("repair",60.0,40.0); a.gates.insert("WATER".into(),GateState::Pending); let r=evaluate_portfolio(&[a,alt("infill",85.0,70.0)],&required()).unwrap(); assert_eq!(r.blocked_ids,vec!["repair".to_string()]); }
    #[test] fn failed_gate_blocks() { let mut a=alt("unsafe",90.0,20.0); a.gates.insert("ECOLOGY".into(),GateState::Fail); let r=evaluate_portfolio(&[a],&required()).unwrap(); assert!(r.pareto_frontier_ids.is_empty()); }
    #[test] fn not_applicable_needs_reason() { let mut a=alt("a",80.0,40.0); a.gates.insert("ECOLOGY".into(),GateState::NotApplicable{rationale:" ".into()}); let r=evaluate_portfolio(&[a],&required()).unwrap(); assert_eq!(r.blocked_ids,vec!["a".to_string()]); }
    #[test] fn missing_gate_blocks() { let mut a=alt("a",80.0,40.0); a.gates.remove("WATER"); let r=evaluate_portfolio(&[a],&required()).unwrap(); assert_eq!(r.blocked_ids,vec!["a".to_string()]); }
    #[test] fn duplicate_alternative_rejected() { assert_eq!(evaluate_portfolio(&[alt("x",1.0,1.0),alt("x",2.0,2.0)],&required()).unwrap_err(),EvalError::DuplicateAlternativeId("x".into())); }
    #[test] fn nonfinite_metric_rejected() { let mut a=alt("a",1.0,1.0); a.metrics[0].value=f64::NAN; assert!(matches!(evaluate_portfolio(&[a],&required()),Err(EvalError::NonFiniteMetric{..}))); }
    #[test] fn duplicate_metric_rejected() { let mut a=alt("a",1.0,1.0); let m=a.metrics[0].clone(); a.metrics.push(m); assert!(matches!(evaluate_portfolio(&[a],&required()),Err(EvalError::DuplicateMetricId{..}))); }
    #[test] fn unit_mismatch_rejected() { let mut b=alt("b",2.0,2.0); b.metrics[0].unit="minutes".into(); assert!(matches!(evaluate_portfolio(&[alt("a",1.0,1.0),b],&required()),Err(EvalError::InconsistentMetricSchema(_)))); }
    #[test] fn ordering_is_deterministic() { let a=alt("a",60.0,40.0); let b=alt("b",85.0,70.0); assert_eq!(evaluate_portfolio(&[a.clone(),b.clone()],&required()).unwrap(),evaluate_portfolio(&[b,a],&required()).unwrap()); }
    #[test] fn empty_input_rejected() { assert_eq!(evaluate_portfolio(&[],&required()).unwrap_err(),EvalError::EmptyAlternatives); }
}
