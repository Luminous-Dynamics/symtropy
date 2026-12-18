//! Hard-gated, interval-aware Pareto selection.
//!
//! This module deliberately avoids weighted-sum "best plan" scores. Hard
//! eligibility is evaluated upstream; only explicitly eligible alternatives
//! enter the Pareto comparison. Interval dominance is conservative: a plan
//! dominates another only when its worst case is no worse than the other's
//! best case on every objective and strictly better on at least one.

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectiveDirection {
    Minimize,
    Maximize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectiveInterval {
    pub name: String,
    pub unit: String,
    pub direction: ObjectiveDirection,
    pub lower_bound: f64,
    pub upper_bound: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateEligibility {
    Eligible,
    Ineligible,
    Unassessed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AlternativeProfile {
    pub candidate_id: String,
    pub eligibility: CandidateEligibility,
    pub objectives: Vec<ObjectiveInterval>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParetoExclusionReason {
    HardConstraintFailed,
    HardConstraintUnassessed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExcludedAlternative {
    pub candidate_id: String,
    pub reason: ParetoExclusionReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParetoFrontierResult {
    pub frontier_ids: Vec<String>,
    pub dominated_ids: Vec<String>,
    pub excluded: Vec<ExcludedAlternative>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParetoModelError {
    EmptyCandidateSet,
    EmptyCandidateId,
    DuplicateCandidateId(String),
    EligibleCandidateHasNoObjectives(String),
    EmptyObjectiveName(String),
    EmptyObjectiveUnit(String),
    DuplicateObjectiveName {
        candidate_id: String,
        objective_name: String,
    },
    NonFiniteObjectiveBound {
        candidate_id: String,
        objective_name: String,
    },
    ReversedObjectiveInterval {
        candidate_id: String,
        objective_name: String,
    },
    ObjectiveSchemaMismatch(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ObjectiveSchema {
    name: String,
    unit: String,
    direction: ObjectiveDirection,
}

fn normalized_objectives(
    candidate: &AlternativeProfile,
) -> Result<Vec<ObjectiveInterval>, ParetoModelError> {
    if candidate.objectives.is_empty() {
        return Err(ParetoModelError::EligibleCandidateHasNoObjectives(
            candidate.candidate_id.clone(),
        ));
    }

    let mut seen = HashSet::with_capacity(candidate.objectives.len());
    let mut objectives = candidate.objectives.clone();
    for objective in &objectives {
        if objective.name.trim().is_empty() {
            return Err(ParetoModelError::EmptyObjectiveName(
                candidate.candidate_id.clone(),
            ));
        }
        if objective.unit.trim().is_empty() {
            return Err(ParetoModelError::EmptyObjectiveUnit(
                candidate.candidate_id.clone(),
            ));
        }
        if !seen.insert(objective.name.as_str()) {
            return Err(ParetoModelError::DuplicateObjectiveName {
                candidate_id: candidate.candidate_id.clone(),
                objective_name: objective.name.clone(),
            });
        }
        if !objective.lower_bound.is_finite() || !objective.upper_bound.is_finite() {
            return Err(ParetoModelError::NonFiniteObjectiveBound {
                candidate_id: candidate.candidate_id.clone(),
                objective_name: objective.name.clone(),
            });
        }
        if objective.lower_bound > objective.upper_bound {
            return Err(ParetoModelError::ReversedObjectiveInterval {
                candidate_id: candidate.candidate_id.clone(),
                objective_name: objective.name.clone(),
            });
        }
    }

    objectives.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(objectives)
}

fn schema_for(objectives: &[ObjectiveInterval]) -> Vec<ObjectiveSchema> {
    objectives
        .iter()
        .map(|objective| ObjectiveSchema {
            name: objective.name.clone(),
            unit: objective.unit.clone(),
            direction: objective.direction,
        })
        .collect()
}

/// Conservative robust dominance over interval-valued objectives.
///
/// For minimization, A must have upper(A) <= lower(B). For maximization,
/// lower(A) >= upper(B). At least one objective must be strictly better.
/// Overlapping intervals therefore remain incomparable rather than being
/// ordered by their means or by an arbitrary confidence midpoint.
fn robustly_dominates(
    left: &[ObjectiveInterval],
    right: &[ObjectiveInterval],
) -> bool {
    let mut strictly_better = false;

    for (a, b) in left.iter().zip(right) {
        let no_worse = match a.direction {
            ObjectiveDirection::Minimize => a.upper_bound <= b.lower_bound,
            ObjectiveDirection::Maximize => a.lower_bound >= b.upper_bound,
        };
        if !no_worse {
            return false;
        }

        let strictly = match a.direction {
            ObjectiveDirection::Minimize => a.upper_bound < b.lower_bound,
            ObjectiveDirection::Maximize => a.lower_bound > b.upper_bound,
        };
        strictly_better |= strictly;
    }

    strictly_better
}

/// Return the robust Pareto frontier without collapsing unlike objectives.
///
/// Candidates marked Ineligible or Unassessed are preserved in the exclusion
/// list and never enter the objective comparison. All Eligible candidates
/// must expose the same objective names, units and directions. Objective
/// order in each input candidate is irrelevant.
pub fn robust_pareto_frontier(
    candidates: &[AlternativeProfile],
) -> Result<ParetoFrontierResult, ParetoModelError> {
    if candidates.is_empty() {
        return Err(ParetoModelError::EmptyCandidateSet);
    }

    let mut candidate_ids = HashSet::with_capacity(candidates.len());
    let mut eligible: Vec<(&AlternativeProfile, Vec<ObjectiveInterval>)> = Vec::new();
    let mut excluded = Vec::new();

    for candidate in candidates {
        if candidate.candidate_id.trim().is_empty() {
            return Err(ParetoModelError::EmptyCandidateId);
        }
        if !candidate_ids.insert(candidate.candidate_id.as_str()) {
            return Err(ParetoModelError::DuplicateCandidateId(
                candidate.candidate_id.clone(),
            ));
        }

        match candidate.eligibility {
            CandidateEligibility::Eligible => {
                let objectives = normalized_objectives(candidate)?;
                eligible.push((candidate, objectives));
            }
            CandidateEligibility::Ineligible => excluded.push(ExcludedAlternative {
                candidate_id: candidate.candidate_id.clone(),
                reason: ParetoExclusionReason::HardConstraintFailed,
            }),
            CandidateEligibility::Unassessed => excluded.push(ExcludedAlternative {
                candidate_id: candidate.candidate_id.clone(),
                reason: ParetoExclusionReason::HardConstraintUnassessed,
            }),
        }
    }

    if let Some((_, first_objectives)) = eligible.first() {
        let expected_schema = schema_for(first_objectives);
        for (candidate, objectives) in eligible.iter().skip(1) {
            if schema_for(objectives) != expected_schema {
                return Err(ParetoModelError::ObjectiveSchemaMismatch(
                    candidate.candidate_id.clone(),
                ));
            }
        }
    }

    let mut dominated = vec![false; eligible.len()];
    for left_index in 0..eligible.len() {
        for right_index in 0..eligible.len() {
            if left_index == right_index || dominated[right_index] {
                continue;
            }
            if robustly_dominates(&eligible[left_index].1, &eligible[right_index].1) {
                dominated[right_index] = true;
            }
        }
    }

    let mut frontier_ids = Vec::new();
    let mut dominated_ids = Vec::new();
    for ((candidate, _), is_dominated) in eligible.into_iter().zip(dominated) {
        if is_dominated {
            dominated_ids.push(candidate.candidate_id.clone());
        } else {
            frontier_ids.push(candidate.candidate_id.clone());
        }
    }

    frontier_ids.sort();
    dominated_ids.sort();
    excluded.sort_by(|left, right| left.candidate_id.cmp(&right.candidate_id));

    Ok(ParetoFrontierResult {
        frontier_ids,
        dominated_ids,
        excluded,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interval(
        name: &str,
        unit: &str,
        direction: ObjectiveDirection,
        lower_bound: f64,
        upper_bound: f64,
    ) -> ObjectiveInterval {
        ObjectiveInterval {
            name: name.to_owned(),
            unit: unit.to_owned(),
            direction,
            lower_bound,
            upper_bound,
        }
    }

    fn eligible(
        id: &str,
        cost: (f64, f64),
        harvest: (f64, f64),
    ) -> AlternativeProfile {
        AlternativeProfile {
            candidate_id: id.to_owned(),
            eligibility: CandidateEligibility::Eligible,
            objectives: vec![
                interval("water_litres_per_kg", "L/kg", ObjectiveDirection::Minimize, cost.0, cost.1),
                interval("edible_harvest_kg", "kg", ObjectiveDirection::Maximize, harvest.0, harvest.1),
            ],
        }
    }

    #[test]
    fn robust_frontier_excludes_alternatives_dominated_on_every_objective() {
        let result = robust_pareto_frontier(&[
            eligible("a", (1.0, 1.0), (8.0, 8.0)),
            eligible("b", (2.0, 2.0), (7.0, 7.0)),
            eligible("c", (1.5, 1.5), (9.0, 9.0)),
        ])
        .expect("consistent objective schema");
        assert_eq!(result.frontier_ids, vec!["a", "c"]);
        assert_eq!(result.dominated_ids, vec!["b"]);
    }

    #[test]
    fn interval_dominance_requires_worst_case_to_beat_other_best_case() {
        let result = robust_pareto_frontier(&[
            eligible("robust-winner", (1.0, 2.0), (10.0, 11.0)),
            eligible("robust-loser", (3.0, 4.0), (8.0, 9.0)),
        ])
        .expect("consistent objective schema");
        assert_eq!(result.frontier_ids, vec!["robust-winner"]);
        assert_eq!(result.dominated_ids, vec!["robust-loser"]);
    }

    #[test]
    fn overlapping_uncertainty_intervals_remain_incomparable() {
        let result = robust_pareto_frontier(&[
            eligible("a", (1.0, 3.0), (8.0, 10.0)),
            eligible("b", (2.0, 4.0), (9.0, 11.0)),
        ])
        .expect("consistent objective schema");
        assert_eq!(result.frontier_ids, vec!["a", "b"]);
        assert!(result.dominated_ids.is_empty());
    }

    #[test]
    fn failed_and_unknown_hard_constraints_are_not_traded_for_objectives() {
        let mut failed = eligible("failed", (0.0, 0.0), (1_000.0, 1_000.0));
        failed.eligibility = CandidateEligibility::Ineligible;
        let mut unknown = eligible("unknown", (0.0, 0.0), (1_000.0, 1_000.0));
        unknown.eligibility = CandidateEligibility::Unassessed;

        let result = robust_pareto_frontier(&[
            eligible("valid", (2.0, 3.0), (5.0, 6.0)),
            failed,
            unknown,
        ])
        .expect("ineligible objective values are not compared");
        assert_eq!(result.frontier_ids, vec!["valid"]);
        assert_eq!(
            result.excluded,
            vec![
                ExcludedAlternative {
                    candidate_id: "failed".to_owned(),
                    reason: ParetoExclusionReason::HardConstraintFailed,
                },
                ExcludedAlternative {
                    candidate_id: "unknown".to_owned(),
                    reason: ParetoExclusionReason::HardConstraintUnassessed,
                },
            ]
        );
    }

    #[test]
    fn candidate_and_objective_order_do_not_change_the_frontier() {
        let original = vec![
            eligible("a", (1.0, 2.0), (10.0, 11.0)),
            eligible("b", (3.0, 4.0), (8.0, 9.0)),
            eligible("c", (1.0, 4.0), (9.0, 12.0)),
        ];
        let forward = robust_pareto_frontier(&original).expect("valid profiles");
        let mut reversed = original;
        reversed.reverse();
        for candidate in &mut reversed {
            candidate.objectives.reverse();
        }
        let backward = robust_pareto_frontier(&reversed).expect("permuted profiles");
        assert_eq!(forward, backward);
    }

    #[test]
    fn mismatched_objective_units_are_rejected() {
        let mut second = eligible("second", (2.0, 2.0), (7.0, 7.0));
        second.objectives[0].unit = "m3/kg".to_owned();
        assert_eq!(
            robust_pareto_frontier(&[eligible("first", (1.0, 1.0), (8.0, 8.0)), second]),
            Err(ParetoModelError::ObjectiveSchemaMismatch("second".to_owned()))
        );
    }

    #[test]
    fn duplicate_objective_names_are_rejected() {
        let mut candidate = eligible("duplicate", (1.0, 1.0), (8.0, 8.0));
        candidate.objectives[1].name = candidate.objectives[0].name.clone();
        assert!(matches!(
            robust_pareto_frontier(&[candidate]),
            Err(ParetoModelError::DuplicateObjectiveName { .. })
        ));
    }

    #[test]
    fn reversed_intervals_are_rejected() {
        let mut candidate = eligible("invalid", (2.0, 1.0), (8.0, 8.0));
        assert!(matches!(
            robust_pareto_frontier(&[candidate.clone()]),
            Err(ParetoModelError::ReversedObjectiveInterval { .. })
        ));
        candidate.objectives[0].upper_bound = f64::INFINITY;
        assert!(matches!(
            robust_pareto_frontier(&[candidate]),
            Err(ParetoModelError::NonFiniteObjectiveBound { .. })
        ));
    }

    #[test]
    fn touching_intervals_can_dominate_when_another_objective_is_strictly_better() {
        let result = robust_pareto_frontier(&[
            eligible("a", (1.0, 2.0), (10.0, 10.0)),
            eligible("b", (2.0, 3.0), (9.0, 9.0)),
        ])
        .expect("touching interval endpoints are valid");
        assert_eq!(result.frontier_ids, vec!["a"]);
        assert_eq!(result.dominated_ids, vec!["b"]);
    }

    #[test]
    fn identical_objective_intervals_remain_non_dominated_ties() {
        let result = robust_pareto_frontier(&[
            eligible("a", (1.0, 1.0), (10.0, 10.0)),
            eligible("b", (1.0, 1.0), (10.0, 10.0)),
        ])
        .expect("identical objective intervals are valid");
        assert_eq!(result.frontier_ids, vec!["a", "b"]);
        assert!(result.dominated_ids.is_empty());
    }

    #[test]
    fn objective_direction_mismatch_is_rejected() {
        let mut second = eligible("second", (2.0, 2.0), (7.0, 7.0));
        second.objectives[0].direction = ObjectiveDirection::Maximize;
        assert_eq!(
            robust_pareto_frontier(&[eligible("first", (1.0, 1.0), (8.0, 8.0)), second]),
            Err(ParetoModelError::ObjectiveSchemaMismatch("second".to_owned()))
        );
    }

    #[test]
    fn empty_candidate_set_is_rejected() {
        assert_eq!(
            robust_pareto_frontier(&[]),
            Err(ParetoModelError::EmptyCandidateSet)
        );
    }

    #[test]
    fn no_eligible_candidates_returns_only_the_exclusion_ledger() {
        let mut failed = eligible("failed", (1.0, 1.0), (1.0, 1.0));
        failed.eligibility = CandidateEligibility::Ineligible;
        let result = robust_pareto_frontier(&[failed]).expect("all candidates excluded");
        assert!(result.frontier_ids.is_empty());
        assert!(result.dominated_ids.is_empty());
        assert_eq!(result.excluded.len(), 1);
    }

    #[test]
    fn duplicate_candidate_ids_are_rejected() {
        assert_eq!(
            robust_pareto_frontier(&[
                eligible("same", (1.0, 1.0), (8.0, 8.0)),
                eligible("same", (2.0, 2.0), (7.0, 7.0)),
            ]),
            Err(ParetoModelError::DuplicateCandidateId("same".to_owned()))
        );
    }
}
