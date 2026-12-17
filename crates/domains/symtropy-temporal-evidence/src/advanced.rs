// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Higher-order and distribution-robust temporal evidence extensions.
//!
//! The second-order propagation is a local quadratic delta-method model. The
//! conformal threshold provides finite-sample marginal score coverage under
//! exchangeability; it is not a semantic correspondence classifier.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hessian2 {
    pub xx: f64,
    pub xy: f64,
    pub yy: f64,
}

impl Hessian2 {
    pub const fn new(xx: f64, xy: f64, yy: f64) -> Self {
        Self { xx, xy, yy }
    }

    fn projected_moments(
        self,
        gradient: Vec2,
        mean: Vec2,
        covariance: Covariance2,
    ) -> Result<(f64, f64), EvidenceError> {
        if [self.xx, self.xy, self.yy]
            .iter()
            .any(|value| !value.is_finite())
        {
            return Err(EvidenceError::NonFiniteHessian);
        }
        if !gradient.is_finite() || !mean.is_finite() {
            return Err(EvidenceError::NonFiniteGradient);
        }

        // For delta ~ N(mu, Sigma), the quadratic Taylor expansion gives
        // E[df] = g^T mu + 1/2 (tr(H Sigma) + mu^T H mu).
        let h_mu = Vec2::new(
            self.xx.mul_add(mean.x, self.xy * mean.y),
            self.xy.mul_add(mean.x, self.yy * mean.y),
        );
        let effective_gradient = Vec2::new(
            gradient.x + h_mu.x,
            gradient.y + h_mu.y,
        );
        let trace_h_sigma = self.xx * covariance.xx
            + 2.0 * self.xy * covariance.xy
            + self.yy * covariance.yy;
        let mean_shift =
            gradient.dot(mean) + 0.5 * (trace_h_sigma + mean.dot(h_mu));

        // Var(1/2 delta^T H delta) contributes 1/2 tr((H Sigma)^2).
        let a = self.xx * covariance.xx + self.xy * covariance.xy;
        let b = self.xx * covariance.xy + self.xy * covariance.yy;
        let c = self.xy * covariance.xx + self.yy * covariance.xy;
        let d = self.xy * covariance.xy + self.yy * covariance.yy;
        let trace_square = a * a + 2.0 * b * c + d * d;
        let variance = covariance.projected_variance(effective_gradient)?
            + 0.5 * trace_square.max(0.0);

        if !mean_shift.is_finite() || !variance.is_finite() || variance < -1.0e-10 {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok((mean_shift, variance.max(0.0)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RgbHessian {
    pub red: Hessian2,
    pub green: Hessian2,
    pub blue: Hessian2,
}

impl RgbHessian {
    pub const ZERO: Self = Self {
        red: Hessian2::new(0.0, 0.0, 0.0),
        green: Hessian2::new(0.0, 0.0, 0.0),
        blue: Hessian2::new(0.0, 0.0, 0.0),
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadianceJet {
    pub gradient: RgbGradient,
    pub hessian: RgbHessian,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionRadianceMoments {
    pub mean_bias_squared: f64,
    pub variance: f64,
}

impl RadianceJet {
    /// First/second-order delta-method moments averaged across RGB channels.
    /// The variance expression assumes approximately Gaussian coordinate error.
    pub fn motion_moments(
        self,
        mean_motion_error: Vec2,
        covariance: Covariance2,
    ) -> Result<MotionRadianceMoments, EvidenceError> {
        let (red_bias, red_variance) = self.hessian.red.projected_moments(
            self.gradient.red,
            mean_motion_error,
            covariance,
        )?;
        let (green_bias, green_variance) = self.hessian.green.projected_moments(
            self.gradient.green,
            mean_motion_error,
            covariance,
        )?;
        let (blue_bias, blue_variance) = self.hessian.blue.projected_moments(
            self.gradient.blue,
            mean_motion_error,
            covariance,
        )?;

        let mean_bias_squared =
            (red_bias * red_bias + green_bias * green_bias + blue_bias * blue_bias) / 3.0;
        let variance = (red_variance + green_variance + blue_variance) / 3.0;
        if !mean_bias_squared.is_finite() || !variance.is_finite() {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(MotionRadianceMoments {
            mean_bias_squared,
            variance,
        })
    }
}

/// Split-conformal upper quantile for nonconformity scores.
///
/// Scores must come from a cohort independent of model fitting and evaluation.
/// Under exchangeability this gives finite-sample marginal coverage. It does
/// not guarantee conditional coverage or semantic match correctness.
pub fn conformal_upper_threshold(
    scores: &[f64],
    alpha: f64,
) -> Result<f64, EvidenceError> {
    if scores.is_empty() {
        return Err(EvidenceError::InsufficientCalibrationSamples);
    }
    if !alpha.is_finite() || !(0.0..1.0).contains(&alpha) {
        return Err(EvidenceError::InvalidConformalAlpha);
    }
    if scores
        .iter()
        .any(|score| !score.is_finite() || *score < 0.0)
    {
        return Err(EvidenceError::InvalidConformalScore);
    }

    let rank = (((scores.len() + 1) as f64) * (1.0 - alpha)).ceil() as usize;
    if rank > scores.len() {
        return Ok(f64::INFINITY);
    }
    let mut ordered = scores.to_vec();
    ordered.select_nth_unstable_by(rank - 1, f64::total_cmp);
    Ok(ordered[rank - 1])
}

/// Second-order MSE-derived history coefficient. The supplied correspondence
/// threshold may be a Gaussian chi-square cutoff or held-out conformal score
/// threshold. The caller must calibrate it on a cohort separate from model fit.
pub fn assess_history_with_jet(
    measured_residual: Vec2,
    calibration: MotionCalibration,
    jet: RadianceJet,
    noise: ObservationNoise,
    config: AssessmentConfig,
) -> Result<HistoryAssessment, EvidenceError> {
    noise.validate()?;
    if config.mahalanobis_limit.is_nan() || config.mahalanobis_limit <= 0.0 {
        return Err(EvidenceError::InvalidMahalanobisLimit);
    }
    if !config.maximum_history_weight.is_finite()
        || !(0.0..=1.0).contains(&config.maximum_history_weight)
    {
        return Err(EvidenceError::InvalidMaximumHistoryWeight);
    }

    let normalized_error_squared = calibration.normalized_error_squared(measured_residual)?;
    let moments =
        jet.motion_moments(calibration.mean_residual, calibration.covariance)?;
    let numerator = noise.current_variance - noise.cross_covariance;
    let denominator = noise.current_variance
        + noise.history_variance
        + moments.variance
        + moments.mean_bias_squared
        - 2.0 * noise.cross_covariance;

    if !denominator.is_finite()
        || denominator <= 0.0
        || !numerator.is_finite()
        || !moments.variance.is_finite()
        || !moments.mean_bias_squared.is_finite()
    {
        return Err(EvidenceError::NumericalFailure);
    }

    let unconstrained = numerator / denominator;
    if !unconstrained.is_finite() {
        return Err(EvidenceError::NumericalFailure);
    }

    let decision = if normalized_error_squared > config.mahalanobis_limit {
        Decision::RejectCorrespondenceOutlier
    } else {
        Decision::Reuse
    };
    let history_weight = match decision {
        Decision::Reuse => unconstrained.clamp(0.0, config.maximum_history_weight),
        Decision::RejectCorrespondenceOutlier => 0.0,
    };

    Ok(HistoryAssessment {
        decision,
        history_weight,
        normalized_error_squared,
        motion_induced_variance: moments.variance,
        motion_bias_squared: moments.mean_bias_squared,
        unconstrained_history_weight: unconstrained,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covariance() -> Covariance2 {
        Covariance2::new(0.04, 0.01, 0.09)
    }

    fn calibration() -> MotionCalibration {
        MotionCalibration {
            sample_count: 100,
            mean_residual: Vec2::new(0.0, 0.0),
            covariance: covariance(),
        }
    }

    fn noise() -> ObservationNoise {
        ObservationNoise {
            current_variance: 0.01,
            history_variance: 0.01,
            cross_covariance: 0.0,
        }
    }

    #[test]
    fn conformal_threshold_uses_finite_sample_rank() {
        let scores = [9.0, 1.0, 5.0, 3.0, 7.0, 2.0, 4.0, 6.0, 8.0];
        assert_eq!(conformal_upper_threshold(&scores, 0.2).unwrap(), 8.0);
    }

    #[test]
    fn conformal_threshold_returns_infinity_when_sample_is_too_small() {
        assert_eq!(
            conformal_upper_threshold(&[1.0, 2.0, 3.0], 0.01).unwrap(),
            f64::INFINITY
        );
    }

    #[test]
    fn conformal_threshold_rejects_nonfinite_scores() {
        assert_eq!(
            conformal_upper_threshold(&[1.0, f64::NAN, 2.0], 0.1),
            Err(EvidenceError::InvalidConformalScore)
        );
    }

    #[test]
    fn second_order_curvature_increases_motion_variance() {
        let gradient = RgbGradient::new(
            Vec2::new(0.4, 0.2),
            Vec2::new(0.3, -0.1),
            Vec2::new(0.2, 0.5),
        );
        let flat = RadianceJet {
            gradient,
            hessian: RgbHessian::ZERO,
        };
        let curved = RadianceJet {
            gradient,
            hessian: RgbHessian {
                red: Hessian2::new(2.0, 0.5, -1.0),
                green: Hessian2::new(-1.5, 0.2, 1.0),
                blue: Hessian2::new(1.0, -0.4, 1.8),
            },
        };
        let flat_moments = flat
            .motion_moments(Vec2::new(0.0, 0.0), covariance())
            .unwrap();
        let curved_moments = curved
            .motion_moments(Vec2::new(0.0, 0.0), covariance())
            .unwrap();
        assert!(curved_moments.variance > flat_moments.variance);
    }

    #[test]
    fn curvature_mean_shift_reduces_history_weight() {
        let gradient = RgbGradient::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 0.0),
        );
        let flat = RadianceJet {
            gradient,
            hessian: RgbHessian::ZERO,
        };
        let curved = RadianceJet {
            gradient,
            hessian: RgbHessian {
                red: Hessian2::new(4.0, 0.0, 4.0),
                green: Hessian2::new(4.0, 0.0, 4.0),
                blue: Hessian2::new(4.0, 0.0, 4.0),
            },
        };
        let first_order = assess_history_with_jet(
            Vec2::new(0.0, 0.0),
            calibration(),
            flat,
            noise(),
            AssessmentConfig::default(),
        )
        .unwrap();
        let second_order = assess_history_with_jet(
            Vec2::new(0.0, 0.0),
            calibration(),
            curved,
            noise(),
            AssessmentConfig::default(),
        )
        .unwrap();

        assert!(second_order.history_weight < first_order.history_weight);
        assert!(second_order.motion_bias_squared > first_order.motion_bias_squared);
    }
}
