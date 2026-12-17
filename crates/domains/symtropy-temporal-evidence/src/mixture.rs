// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Multi-hypothesis temporal correspondence.
//!
//! A single Gaussian can place its mean between multiple valid motion modes,
//! even when no correspondence exists there. This module preserves discrete
//! hypotheses and associates each mode with a persistent surface identity.
//! A conformal score threshold controls marginal mixture-density coverage;
//! a separate identity-posterior threshold controls whether a specific surface
//! is a plausible explanation for the sampled history point.

use crate::{Covariance2, EvidenceError, Vec2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionHypothesis {
    pub surface_identity: u64,
    pub prior: f64,
    pub mean_residual: Vec2,
    pub covariance: Covariance2,
}

/// Conservative reference ceiling; renderer adapters may choose a smaller per-pixel budget.
pub const MAX_MOTION_HYPOTHESES: usize = 16;

#[derive(Clone, Debug, PartialEq)]
pub struct MotionHypothesisSet {
    hypotheses: Vec<MotionHypothesis>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CorrespondenceDecision {
    Reuse,
    RejectMixtureScore,
    RejectSurfaceIdentityPosterior,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixtureAssessment {
    pub decision: CorrespondenceDecision,
    pub negative_two_log_density: f64,
    pub expected_surface_posterior: f64,
}

impl MotionHypothesisSet {
    pub fn new(mut hypotheses: Vec<MotionHypothesis>) -> Result<Self, EvidenceError> {
        if hypotheses.is_empty() {
            return Err(EvidenceError::EmptyMotionMixture);
        }
        if hypotheses.len() > MAX_MOTION_HYPOTHESES {
            return Err(EvidenceError::TooManyMotionHypotheses);
        }

        let mut prior_sum = 0.0;
        for hypothesis in &hypotheses {
            if hypothesis.surface_identity == 0
                || !hypothesis.prior.is_finite()
                || hypothesis.prior <= 0.0
            {
                return Err(EvidenceError::InvalidHypothesisPrior);
            }
            if !hypothesis.mean_residual.is_finite() {
                return Err(EvidenceError::NonFiniteResidual);
            }
            hypothesis.covariance.validate()?;
            prior_sum += hypothesis.prior;
        }

        if !prior_sum.is_finite() || prior_sum <= 0.0 {
            return Err(EvidenceError::InvalidHypothesisPrior);
        }
        for hypothesis in &mut hypotheses {
            hypothesis.prior /= prior_sum;
        }

        Ok(Self { hypotheses })
    }

    pub fn hypotheses(&self) -> &[MotionHypothesis] {
        &self.hypotheses
    }

    fn log_component_density(
        residual: Vec2,
        hypothesis: MotionHypothesis,
    ) -> Result<f64, EvidenceError> {
        if !residual.is_finite() {
            return Err(EvidenceError::NonFiniteResidual);
        }
        let delta = Vec2::new(
            residual.x - hypothesis.mean_residual.x,
            residual.y - hypothesis.mean_residual.y,
        );
        let d2 = hypothesis.covariance.mahalanobis_squared(delta)?;
        let determinant = hypothesis.covariance.determinant();
        let log_normalizer = std::f64::consts::TAU.ln() + 0.5 * determinant.ln();
        let value = hypothesis.prior.ln() - log_normalizer - 0.5 * d2;
        if !value.is_finite() {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(value)
    }

    fn log_density_terms(&self, residual: Vec2) -> Result<Vec<f64>, EvidenceError> {
        self.hypotheses
            .iter()
            .copied()
            .map(|hypothesis| Self::log_component_density(residual, hypothesis))
            .collect()
    }

    fn log_sum_exp(terms: &[f64]) -> Result<f64, EvidenceError> {
        if terms.is_empty() {
            return Err(EvidenceError::EmptyMotionMixture);
        }
        let maximum = terms.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if !maximum.is_finite() {
            return Err(EvidenceError::NumericalFailure);
        }
        let sum = terms.iter().map(|term| (term - maximum).exp()).sum::<f64>();
        let value = maximum + sum.ln();
        if !value.is_finite() {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(value)
    }

    /// Negative twice the log of the full mixture density.
    ///
    /// This score may be negative when a narrow, high-density component is
    /// evaluated near its mode. Conformal calibration accepts any finite real
    /// score, not only nonnegative Mahalanobis distances.
    pub fn nonconformity_score(&self, residual: Vec2) -> Result<f64, EvidenceError> {
        Ok(-2.0 * Self::log_sum_exp(&self.log_density_terms(residual)?)?)
    }

    /// Posterior mass assigned to a persistent surface identity after observing
    /// a motion residual. Multiple modes may belong to the same surface.
    pub fn posterior_for_surface(
        &self,
        residual: Vec2,
        surface_identity: u64,
    ) -> Result<f64, EvidenceError> {
        if surface_identity == 0 {
            return Err(EvidenceError::InvalidHypothesisPrior);
        }
        let terms = self.log_density_terms(residual)?;
        let total = Self::log_sum_exp(&terms)?;
        let own_terms = self
            .hypotheses
            .iter()
            .zip(terms.iter())
            .filter_map(|(hypothesis, term)| {
                (hypothesis.surface_identity == surface_identity).then_some(*term)
            })
            .collect::<Vec<_>>();
        if own_terms.is_empty() {
            return Ok(0.0);
        }
        let own = Self::log_sum_exp(&own_terms)?;
        let posterior = (own - total).exp();
        if !posterior.is_finite() {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(posterior.clamp(0.0, 1.0))
    }

    /// Require both a calibrated mixture-density score and sufficient posterior
    /// support for the expected persistent surface identity.
    ///
    /// The score threshold must come from a held-out split-conformal score
    /// cohort. The identity-posterior threshold is a semantic risk policy and
    /// must be tuned on labelled correspondence data, not inferred from
    /// conformal coverage.
    pub fn assess_surface(
        &self,
        residual: Vec2,
        expected_surface_identity: u64,
        score_threshold: f64,
        minimum_surface_posterior: f64,
    ) -> Result<MixtureAssessment, EvidenceError> {
        if score_threshold.is_nan() || score_threshold == f64::NEG_INFINITY {
            return Err(EvidenceError::InvalidConformalScore);
        }
        if !minimum_surface_posterior.is_finite()
            || !(0.0..=1.0).contains(&minimum_surface_posterior)
        {
            return Err(EvidenceError::InvalidIdentityPosteriorThreshold);
        }

        let score = self.nonconformity_score(residual)?;
        let posterior = self.posterior_for_surface(residual, expected_surface_identity)?;
        let decision = if score > score_threshold {
            CorrespondenceDecision::RejectMixtureScore
        } else if posterior < minimum_surface_posterior {
            CorrespondenceDecision::RejectSurfaceIdentityPosterior
        } else {
            CorrespondenceDecision::Reuse
        };

        Ok(MixtureAssessment {
            decision,
            negative_two_log_density: score,
            expected_surface_posterior: posterior,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_modes() -> MotionHypothesisSet {
        MotionHypothesisSet::new(vec![
            MotionHypothesis {
                surface_identity: 11,
                prior: 0.5,
                mean_residual: Vec2::new(-2.0, 0.0),
                covariance: Covariance2::new(0.04, 0.0, 0.04),
            },
            MotionHypothesis {
                surface_identity: 22,
                prior: 0.5,
                mean_residual: Vec2::new(2.0, 0.0),
                covariance: Covariance2::new(0.04, 0.0, 0.04),
            },
        ])
        .unwrap()
    }

    #[test]
    fn empty_hypothesis_set_is_rejected() {
        assert_eq!(
            MotionHypothesisSet::new(Vec::new()),
            Err(EvidenceError::EmptyMotionMixture)
        );
    }

    #[test]
    fn hypothesis_capacity_is_bounded() {
        let hypothesis = MotionHypothesis {
            surface_identity: 1,
            prior: 1.0,
            mean_residual: Vec2::new(0.0, 0.0),
            covariance: Covariance2::new(1.0, 0.0, 1.0),
        };
        assert_eq!(
            MotionHypothesisSet::new(vec![hypothesis; MAX_MOTION_HYPOTHESES + 1]),
            Err(EvidenceError::TooManyMotionHypotheses)
        );
    }

    #[test]
    fn mixture_priors_are_normalized() {
        let set = MotionHypothesisSet::new(vec![
            MotionHypothesis {
                surface_identity: 1,
                prior: 2.0,
                mean_residual: Vec2::new(-1.0, 0.0),
                covariance: Covariance2::new(1.0, 0.0, 1.0),
            },
            MotionHypothesis {
                surface_identity: 2,
                prior: 1.0,
                mean_residual: Vec2::new(1.0, 0.0),
                covariance: Covariance2::new(1.0, 0.0, 1.0),
            },
        ])
        .unwrap();
        assert!((set.hypotheses()[0].prior - 2.0 / 3.0).abs() < 1.0e-12);
        assert!((set.hypotheses()[1].prior - 1.0 / 3.0).abs() < 1.0e-12);
    }

    #[test]
    fn posterior_selects_the_matching_surface_mode() {
        let set = two_modes();
        assert!(set
            .posterior_for_surface(Vec2::new(-2.0, 0.0), 11)
            .unwrap()
            > 0.999);
        assert!(set
            .posterior_for_surface(Vec2::new(2.0, 0.0), 22)
            .unwrap()
            > 0.999);
    }

    #[test]
    fn impossible_midpoint_has_low_identity_posterior() {
        let set = two_modes();
        assert!(
            (set.posterior_for_surface(Vec2::new(0.0, 0.0), 11).unwrap() - 0.5).abs()
                < 1.0e-12
        );
        let assessed = set.assess_surface(Vec2::new(0.0, 0.0), 11, f64::INFINITY, 0.9).unwrap();
        assert_eq!(assessed.decision, CorrespondenceDecision::RejectSurfaceIdentityPosterior);
    }

    #[test]
    fn real_mode_is_accepted_with_calibrated_score() {
        let set = two_modes();
        let score = set.nonconformity_score(Vec2::new(-2.0, 0.0)).unwrap();
        let assessed = set
            .assess_surface(Vec2::new(-2.0, 0.0), 11, score + 0.1, 0.9)
            .unwrap();
        assert_eq!(assessed.decision, CorrespondenceDecision::Reuse);
    }

    #[test]
    fn multiple_modes_for_one_surface_accumulate_posterior_mass() {
        let set = MotionHypothesisSet::new(vec![
            MotionHypothesis {
                surface_identity: 11,
                prior: 0.25,
                mean_residual: Vec2::new(-2.0, 0.0),
                covariance: Covariance2::new(0.04, 0.0, 0.04),
            },
            MotionHypothesis {
                surface_identity: 11,
                prior: 0.25,
                mean_residual: Vec2::new(2.0, 0.0),
                covariance: Covariance2::new(0.04, 0.0, 0.04),
            },
            MotionHypothesis {
                surface_identity: 22,
                prior: 0.5,
                mean_residual: Vec2::new(0.0, 3.0),
                covariance: Covariance2::new(0.04, 0.0, 0.04),
            },
        ])
        .unwrap();
        assert!(set
            .posterior_for_surface(Vec2::new(-2.0, 0.0), 11)
            .unwrap()
            > 0.999);
    }

    #[test]
    fn nonexistent_surface_has_zero_posterior() {
        assert_eq!(
            two_modes()
                .posterior_for_surface(Vec2::new(0.0, 0.0), 999)
                .unwrap(),
            0.0
        );
    }

    #[test]
    fn invalid_hypothesis_prior_is_rejected() {
        let invalid = MotionHypothesisSet::new(vec![MotionHypothesis {
            surface_identity: 1,
            prior: -1.0,
            mean_residual: Vec2::new(0.0, 0.0),
            covariance: Covariance2::new(1.0, 0.0, 1.0),
        }]);
        assert_eq!(
            invalid,
            Err(EvidenceError::InvalidHypothesisPrior)
        );
    }

    #[test]
    fn negative_conformal_scores_are_valid() {
        let threshold = crate::advanced::conformal_upper_threshold(
            &[-3.0, -2.0, -1.0],
            0.25,
        )
        .unwrap();
        assert_eq!(threshold, -1.0);
    }
}
