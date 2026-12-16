//! FAS-CONF-02 finite-grid cumulative query-leakage model.
//!
//! This model measures the information in a sequence of authorized hit/miss
//! responses. It assumes a uniform prior over a finite grid and does not model
//! timing, traffic or other side channels.

#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CircularQuery {
    pub origin: Point,
    pub radius: u32,
    pub visibility_budget_epoch: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub query: CircularQuery,
    pub hit: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Grid {
    pub min: i32,
    pub max: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeakageReport {
    pub prior_candidates: usize,
    pub posterior_candidates: usize,
    pub posterior_fraction: f64,
    pub information_gain_bits: f64,
    pub observations: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelError {
    InvalidGrid,
    GridTooLarge,
    RadiusTooLarge,
    NoConsistentCandidate,
    InvalidBudget,
    StaleVisibilityBudgetEpoch { expected: u64, actual: u64 },
    QueryBudgetExhausted,
    AuthorityEpochNotMonotonic,
    VisibilityBudgetEpochNotMonotonic,
    UnauthorizedBudgetReset,
}

impl Grid {
    pub fn validate(self) -> Result<(), ModelError> {
        if self.min > self.max {
            return Err(ModelError::InvalidGrid);
        }
        let side = i64::from(self.max) - i64::from(self.min) + 1;
        if side <= 0 || side > 256 {
            return Err(ModelError::GridTooLarge);
        }
        Ok(())
    }

    pub fn points(self) -> Result<Vec<Point>, ModelError> {
        self.validate()?;
        let mut points = Vec::new();
        for x in self.min..=self.max {
            for y in self.min..=self.max {
                points.push(Point { x, y });
            }
        }
        Ok(points)
    }
}

impl CircularQuery {
    pub fn validate(self) -> Result<(), ModelError> {
        if self.radius > 65_535 {
            return Err(ModelError::RadiusTooLarge);
        }
        Ok(())
    }

    pub fn contains(self, point: Point) -> Result<bool, ModelError> {
        self.validate()?;
        let dx = i64::from(point.x) - i64::from(self.origin.x);
        let dy = i64::from(point.y) - i64::from(self.origin.y);
        let distance_squared = dx
            .checked_mul(dx)
            .and_then(|x| dy.checked_mul(dy).and_then(|y| x.checked_add(y)))
            .ok_or(ModelError::RadiusTooLarge)?;
        let radius = i64::from(self.radius);
        let radius_squared = radius
            .checked_mul(radius)
            .ok_or(ModelError::RadiusTooLarge)?;
        Ok(distance_squared <= radius_squared)
    }
}

/// Return all hidden positions consistent with the complete observation log.
///
/// Observations from different visibility-budget epochs remain cumulative:
/// previously learned information is not erased by a later policy reset.
pub fn posterior_candidates(
    grid: Grid,
    observations: &[Observation],
) -> Result<Vec<Point>, ModelError> {
    let mut candidates = grid.points()?;
    for observation in observations {
        observation.query.validate()?;
        let mut consistent = Vec::with_capacity(candidates.len());
        for point in candidates {
            if observation.query.contains(point)? == observation.hit {
                consistent.push(point);
            }
        }
        candidates = consistent;
        if candidates.is_empty() {
            return Err(ModelError::NoConsistentCandidate);
        }
    }
    Ok(candidates)
}

/// Compute idealized information gain under a uniform prior over the grid.
pub fn analyze_transcript(
    grid: Grid,
    observations: &[Observation],
) -> Result<LeakageReport, ModelError> {
    let prior_candidates = grid.points()?.len();
    let posterior_candidates = posterior_candidates(grid, observations)?.len();
    let posterior_fraction = posterior_candidates as f64 / prior_candidates as f64;
    let information_gain_bits =
        (prior_candidates as f64).log2() - (posterior_candidates as f64).log2();

    Ok(LeakageReport {
        prior_candidates,
        posterior_candidates,
        posterior_fraction,
        information_gain_bits,
        observations: observations.len(),
    })
}

/// Bounded query allowance scoped to a visibility policy, not a validator set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QueryBudget {
    pub authority_epoch: u64,
    pub visibility_budget_epoch: u64,
    pub maximum: u8,
    pub remaining: u8,
}

impl QueryBudget {
    pub fn new(
        authority_epoch: u64,
        visibility_budget_epoch: u64,
        maximum: u8,
    ) -> Result<Self, ModelError> {
        if maximum == 0 {
            return Err(ModelError::InvalidBudget);
        }
        Ok(Self {
            authority_epoch,
            visibility_budget_epoch,
            maximum,
            remaining: maximum,
        })
    }

    /// Authority handover preserves the policy-scoped visibility allowance.
    pub fn handover(&mut self, next_authority_epoch: u64) -> Result<(), ModelError> {
        if next_authority_epoch <= self.authority_epoch {
            return Err(ModelError::AuthorityEpochNotMonotonic);
        }
        self.authority_epoch = next_authority_epoch;
        Ok(())
    }

    /// A query consumes budget regardless of hit/miss outcome.
    pub fn record_query(
        &mut self,
        visibility_budget_epoch: u64,
        _hit: bool,
    ) -> Result<(), ModelError> {
        if visibility_budget_epoch != self.visibility_budget_epoch {
            return Err(ModelError::StaleVisibilityBudgetEpoch {
                expected: self.visibility_budget_epoch,
                actual: visibility_budget_epoch,
            });
        }
        if self.remaining == 0 {
            return Err(ModelError::QueryBudgetExhausted);
        }
        self.remaining -= 1;
        Ok(())
    }

    /// Reset requires explicit policy authorization and a strictly newer epoch.
    pub fn reset_visibility_policy(
        &mut self,
        next_visibility_budget_epoch: u64,
        next_maximum: u8,
        authorized: bool,
    ) -> Result<(), ModelError> {
        if !authorized {
            return Err(ModelError::UnauthorizedBudgetReset);
        }
        if next_visibility_budget_epoch <= self.visibility_budget_epoch {
            return Err(ModelError::VisibilityBudgetEpochNotMonotonic);
        }
        if next_maximum == 0 {
            return Err(ModelError::InvalidBudget);
        }
        self.visibility_budget_epoch = next_visibility_budget_epoch;
        self.maximum = next_maximum;
        self.remaining = next_maximum;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID: Grid = Grid { min: -4, max: 4 };
    const TARGET: Point = Point { x: 2, y: 3 };

    fn query(origin: Point, radius: u32, budget_epoch: u64) -> CircularQuery {
        CircularQuery {
            origin,
            radius,
            visibility_budget_epoch: budget_epoch,
        }
    }

    fn observe(target: Point, query: CircularQuery) -> Observation {
        Observation {
            query,
            hit: query.contains(target).expect("fixture query is bounded"),
        }
    }

    fn triangulation_trace() -> Vec<Observation> {
        [
            query(Point { x: 0, y: 0 }, 4, 5),
            query(Point { x: 4, y: 0 }, 4, 5),
            query(Point { x: 0, y: 4 }, 4, 6),
            query(Point { x: 4, y: 4 }, 3, 6),
        ]
        .into_iter()
        .map(|query| observe(TARGET, query))
        .collect()
    }

    #[test]
    fn empty_transcript_has_zero_information_gain() {
        let report = analyze_transcript(GRID, &[]).expect("valid grid");
        assert_eq!(report.prior_candidates, 81);
        assert_eq!(report.posterior_candidates, 81);
        assert_eq!(report.information_gain_bits, 0.0);
    }

    #[test]
    fn one_hit_miss_observation_reduces_candidate_set_and_keeps_target() {
        let observations = [observe(TARGET, query(Point { x: 0, y: 0 }, 4, 5))];
        let posterior = posterior_candidates(GRID, &observations).expect("consistent");
        assert!(posterior.contains(&TARGET));
        assert_eq!(posterior.len(), 49);
    }

    #[test]
    fn four_query_triangulation_matches_frozen_known_answer_vector() {
        let observations = triangulation_trace();
        let expected_counts = [49, 19, 7, 3];
        for (index, _) in observations.iter().enumerate() {
            let report = analyze_transcript(GRID, &observations[..=index])
                .expect("transcript remains consistent");
            assert_eq!(report.posterior_candidates, expected_counts[index]);
        }
        let posterior = posterior_candidates(GRID, &observations).expect("consistent");
        assert_eq!(
            posterior,
            vec![
                Point { x: 2, y: 2 },
                Point { x: 2, y: 3 },
                Point { x: 3, y: 2 }
            ]
        );
        let report = analyze_transcript(GRID, &observations).expect("valid report");
        assert_eq!(report.observations, 4);
        assert!((report.information_gain_bits - 27_f64.log2()).abs() < 1e-12);
    }

    #[test]
    fn cumulative_transcript_combines_observations_across_budget_epochs() {
        let observations = triangulation_trace();
        assert_eq!(observations[0].query.visibility_budget_epoch, 5);
        assert_eq!(observations[3].query.visibility_budget_epoch, 6);
        assert_eq!(
            posterior_candidates(GRID, &observations)
                .expect("combined transcript")
                .len(),
            3
        );
    }

    #[test]
    fn malformed_query_radius_is_returned_not_silently_treated_as_a_miss() {
        let observations = [Observation {
            query: query(Point { x: 0, y: 0 }, 65_536, 5),
            hit: false,
        }];
        assert_eq!(
            posterior_candidates(GRID, &observations),
            Err(ModelError::RadiusTooLarge)
        );
    }

    #[test]
    fn contradictory_observations_return_no_consistent_candidate() {
        let query = query(Point { x: 0, y: 0 }, 4, 5);
        let observations = [
            Observation { query, hit: true },
            Observation { query, hit: false },
        ];
        assert_eq!(
            posterior_candidates(GRID, &observations),
            Err(ModelError::NoConsistentCandidate)
        );
    }

    #[test]
    fn grid_and_radius_bounds_fail_closed() {
        assert_eq!(
            Grid { min: 5, max: -5 }.points(),
            Err(ModelError::InvalidGrid)
        );
        assert_eq!(
            Grid {
                min: -1000,
                max: 1000
            }
            .points(),
            Err(ModelError::GridTooLarge)
        );
        assert_eq!(
            query(Point { x: 0, y: 0 }, 65_536, 5).contains(TARGET),
            Err(ModelError::RadiusTooLarge)
        );
    }

    #[test]
    fn query_budget_consumes_on_hit_and_miss_and_survives_authority_handover() {
        let mut budget = QueryBudget::new(9, 5, 2).expect("valid budget");
        budget.record_query(5, true).expect("hit consumes one");
        assert_eq!(budget.remaining, 1);
        budget.handover(10).expect("monotonic authority handover");
        assert_eq!(budget.visibility_budget_epoch, 5);
        budget
            .record_query(5, false)
            .expect("miss consumes the last unit");
        assert_eq!(budget.remaining, 0);
        assert_eq!(
            budget.record_query(5, true),
            Err(ModelError::QueryBudgetExhausted)
        );
    }

    #[test]
    fn visibility_budget_reset_requires_authorization_and_new_epoch() {
        let mut budget = QueryBudget::new(9, 5, 1).expect("valid budget");
        budget.record_query(5, false).expect("miss consumes budget");
        assert_eq!(
            budget.reset_visibility_policy(6, 1, false),
            Err(ModelError::UnauthorizedBudgetReset)
        );
        budget
            .reset_visibility_policy(6, 2, true)
            .expect("authorized policy reset");
        assert_eq!(budget.visibility_budget_epoch, 6);
        assert_eq!(budget.maximum, 2);
        assert_eq!(budget.remaining, 2);
    }

    #[test]
    fn stale_and_nonmonotonic_epoch_changes_are_rejected() {
        let mut budget = QueryBudget::new(9, 5, 1).expect("valid budget");
        assert_eq!(
            budget.record_query(4, true),
            Err(ModelError::StaleVisibilityBudgetEpoch {
                expected: 5,
                actual: 4
            })
        );
        assert_eq!(
            budget.handover(9),
            Err(ModelError::AuthorityEpochNotMonotonic)
        );
        assert_eq!(
            budget.reset_visibility_policy(5, 1, true),
            Err(ModelError::VisibilityBudgetEpochNotMonotonic)
        );
    }
}
