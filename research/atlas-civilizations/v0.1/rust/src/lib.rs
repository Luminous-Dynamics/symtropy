//! Dependency-free urban portfolio decision primitives.
//!
//! This is not a planner, physical solver, statutory authority, or investment
//! decision-maker. It implements hard-gate filtering and a deterministic
//! Pareto-frontier calculation for matched metric vectors.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateState {
    Pass,
    Fail,
    Pending,
    NotApplicable { rationale: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Maximize,
    Minimize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Metric {
    pub id: String,
    pub value: f64,
    pub unit: String,
    pub direction: Direction,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alternative {
    pub id: String,
    pub gates: BTreeMap<String, GateState>,
    pub metrics: Vec<Metric>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvalError {
    EmptyAlternatives,
    EmptyGateSet,
    DuplicateAlternativeId(String),
    DuplicateMetricId {
        alternative_id: String,
        metric_id: String,
    },
    InconsistentMetricSchema(String),
    NonFiniteMetric {
        alternative_id: String,
        metric_id: String,
    },
    EmptyMetricUnit {
        alternative_id: String,
        metric_id: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortfolioReport {
    pub eligible_ids: Vec<String>,
    pub blocked_ids: Vec<String>,
    pub pareto_frontier_ids: Vec<String>,
}

fn metric_map(alternative: &Alternative) -> Result<BTreeMap<String, &Metric>, EvalError> {
    let mut map = BTreeMap::new();

    for metric in &alternative.metrics {
        if metric.id.trim().is_empty() {
            return Err(EvalError::InconsistentMetricSchema(
                alternative.id.clone(),
            ));
        }

        if map.insert(metric.id.clone(), metric).is_some() {
            return Err(EvalError::DuplicateMetricId {
                alternative_id: alternative.id.clone(),
                metric_id: metric.id.clone(),
            });
        }

        if !metric.value.is_finite() {
            return Err(EvalError::NonFiniteMetric {
                alternative_id: alternative.id.clone(),
                metric_id: metric.id.clone(),
            });
        }

        if metric.unit.trim().is_empty() {
            return Err(EvalError::EmptyMetricUnit {
                alternative_id: alternative.id.clone(),
                metric_id: metric.id.clone(),
            });
        }
    }

    Ok(map)
}

fn is_eligible(alternative: &Alternative, required: &BTreeSet<String>) -> bool {
    let supplied = alternative.gates.keys().cloned().collect::<BTreeSet<_>>();
    if supplied != *required {
        return false;
    }

    alternative.gates.values().all(|gate| match gate {
        GateState::Pass => true,
        GateState::NotApplicable { rationale } => !rationale.trim().is_empty(),
        GateState::Fail | GateState::Pending => false,
    })
}

fn dominates(left: &Alternative, right: &Alternative) -> bool {
    let left_metrics = match metric_map(left) {
        Ok(metrics) => metrics,
        Err(_) => return false,
    };
    let right_metrics = match metric_map(right) {
        Ok(metrics) => metrics,
        Err(_) => return false,
    };

    if left_metrics.keys().ne(right_metrics.keys()) {
        return false;
    }

    let mut strictly_better = false;

    for (metric_id, left_metric) in &left_metrics {
        let Some(right_metric) = right_metrics.get(metric_id) else {
            return false;
        };

        if left_metric.unit != right_metric.unit
            || left_metric.direction != right_metric.direction
        {
            return false;
        }

        match left_metric.direction {
            Direction::Maximize => {
                if left_metric.value < right_metric.value {
                    return false;
                }
                strictly_better |= left_metric.value > right_metric.value;
            }
            Direction::Minimize => {
                if left_metric.value > right_metric.value {
                    return false;
                }
                strictly_better |= left_metric.value < right_metric.value;
            }
        }
    }

    strictly_better
}

/// Validate identities, matched metric schemas, and hard gates, then return a
/// deterministic Pareto frontier. Only eligible alternatives enter the
/// frontier. There is no weighted composite score.
pub fn evaluate_portfolio(
    alternatives: &[Alternative],
    required_gates: &BTreeSet<String>,
) -> Result<PortfolioReport, EvalError> {
    if alternatives.is_empty() {
        return Err(EvalError::EmptyAlternatives);
    }
    if required_gates.is_empty() {
        return Err(EvalError::EmptyGateSet);
    }

    let mut alternative_ids = BTreeSet::new();
    let mut expected_schema: Option<BTreeMap<String, (String, Direction)>> = None;

    for alternative in alternatives {
        if alternative.id.trim().is_empty()
            || !alternative_ids.insert(alternative.id.clone())
        {
            return Err(EvalError::DuplicateAlternativeId(
                alternative.id.clone(),
            ));
        }

        let metrics = metric_map(alternative)?;
        let schema = metrics
            .iter()
            .map(|(metric_id, metric)| {
                (
                    metric_id.clone(),
                    (metric.unit.clone(), metric.direction),
                )
            })
            .collect::<BTreeMap<_, _>>();

        if let Some(expected) = &expected_schema {
            if &schema != expected {
                return Err(EvalError::InconsistentMetricSchema(
                    alternative.id.clone(),
                ));
            }
        } else {
            expected_schema = Some(schema);
        }
    }

    let mut eligible = alternatives
        .iter()
        .filter(|alternative| is_eligible(alternative, required_gates))
        .collect::<Vec<_>>();
    eligible.sort_by(|left, right| left.id.cmp(&right.id));

    let blocked = alternatives
        .iter()
        .filter(|alternative| !is_eligible(alternative, required_gates))
        .map(|alternative| alternative.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    let mut frontier = Vec::new();
    for candidate in &eligible {
        let is_dominated = eligible
            .iter()
            .any(|other| other.id != candidate.id && dominates(other, candidate));

        if !is_dominated {
            frontier.push(candidate.id.clone());
        }
    }
    frontier.sort();

    Ok(PortfolioReport {
        eligible_ids: eligible
            .iter()
            .map(|alternative| alternative.id.clone())
            .collect(),
        blocked_ids: blocked,
        pareto_frontier_ids: frontier,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn required() -> BTreeSet<String> {
        ["LAND", "WATER", "ECOLOGY"]
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    fn gates(state: GateState) -> BTreeMap<String, GateState> {
        ["LAND", "WATER", "ECOLOGY"]
            .into_iter()
            .map(|key| (key.to_string(), state.clone()))
            .collect()
    }

    fn alternative(id: &str, access: f64, cost: f64) -> Alternative {
        Alternative {
            id: id.into(),
            gates: gates(GateState::Pass),
            metrics: vec![
                Metric {
                    id: "access".into(),
                    value: access,
                    unit: "%".into(),
                    direction: Direction::Maximize,
                },
                Metric {
                    id: "cost".into(),
                    value: cost,
                    unit: "ZAR_2026/household".into(),
                    direction: Direction::Minimize,
                },
            ],
        }
    }

    #[test]
    fn pareto_retains_tradeoffs() {
        let result = evaluate_portfolio(
            &[
                alternative("repair", 60.0, 40.0),
                alternative("infill", 85.0, 70.0),
                alternative("dominated", 55.0, 80.0),
            ],
            &required(),
        )
        .unwrap();

        assert_eq!(
            result.pareto_frontier_ids,
            vec!["infill".to_string(), "repair".to_string()]
        );
    }

    #[test]
    fn pending_gate_blocks() {
        let mut repair = alternative("repair", 60.0, 40.0);
        repair.gates.insert("WATER".into(), GateState::Pending);
        let result = evaluate_portfolio(
            &[repair, alternative("infill", 85.0, 70.0)],
            &required(),
        )
        .unwrap();

        assert_eq!(result.blocked_ids, vec!["repair".to_string()]);
    }

    #[test]
    fn failed_gate_blocks() {
        let mut unsafe_option = alternative("unsafe", 90.0, 20.0);
        unsafe_option
            .gates
            .insert("ECOLOGY".into(), GateState::Fail);
        let result = evaluate_portfolio(&[unsafe_option], &required()).unwrap();

        assert!(result.pareto_frontier_ids.is_empty());
    }

    #[test]
    fn not_applicable_requires_a_rationale() {
        let mut option = alternative("option", 80.0, 40.0);
        option.gates.insert(
            "ECOLOGY".into(),
            GateState::NotApplicable {
                rationale: " ".into(),
            },
        );
        let result = evaluate_portfolio(&[option], &required()).unwrap();

        assert_eq!(result.blocked_ids, vec!["option".to_string()]);
    }

    #[test]
    fn missing_gate_blocks() {
        let mut option = alternative("option", 80.0, 40.0);
        option.gates.remove("WATER");
        let result = evaluate_portfolio(&[option], &required()).unwrap();

        assert_eq!(result.blocked_ids, vec!["option".to_string()]);
    }

    #[test]
    fn duplicate_alternative_is_rejected() {
        let result = evaluate_portfolio(
            &[
                alternative("duplicate", 1.0, 1.0),
                alternative("duplicate", 2.0, 2.0),
            ],
            &required(),
        );

        assert_eq!(
            result.unwrap_err(),
            EvalError::DuplicateAlternativeId("duplicate".into())
        );
    }

    #[test]
    fn non_finite_metric_is_rejected() {
        let mut option = alternative("option", 1.0, 1.0);
        option.metrics[0].value = f64::NAN;

        assert!(matches!(
            evaluate_portfolio(&[option], &required()),
            Err(EvalError::NonFiniteMetric { .. })
        ));
    }

    #[test]
    fn duplicate_metric_is_rejected() {
        let mut option = alternative("option", 1.0, 1.0);
        let duplicate = option.metrics[0].clone();
        option.metrics.push(duplicate);

        assert!(matches!(
            evaluate_portfolio(&[option], &required()),
            Err(EvalError::DuplicateMetricId { .. })
        ));
    }

    #[test]
    fn unit_mismatch_is_rejected() {
        let mut mismatched = alternative("mismatched", 2.0, 2.0);
        mismatched.metrics[0].unit = "minutes".into();

        assert!(matches!(
            evaluate_portfolio(
                &[alternative("base", 1.0, 1.0), mismatched],
                &required()
            ),
            Err(EvalError::InconsistentMetricSchema(_))
        ));
    }

    #[test]
    fn input_order_does_not_change_results() {
        let first = alternative("first", 60.0, 40.0);
        let second = alternative("second", 85.0, 70.0);

        assert_eq!(
            evaluate_portfolio(&[first.clone(), second.clone()], &required()).unwrap(),
            evaluate_portfolio(&[second, first], &required()).unwrap()
        );
    }

    #[test]
    fn empty_input_is_rejected() {
        assert_eq!(
            evaluate_portfolio(&[], &required()).unwrap_err(),
            EvalError::EmptyAlternatives
        );
    }
}
