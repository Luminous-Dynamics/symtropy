// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Temporal evidence model for rendering reconstruction.
//!
//! The API separates correspondence residuals and covariance, systematic motion
//! bias, radiance-gradient sensitivity, and correlated current/history noise.
//! Its minimum-MSE coefficient assumes a local-linear radiance model and that
//! supplied second moments characterize evaluation data. It is not universal
//! under heavy tails, distribution shift, or unmodelled dependence.

#![forbid(unsafe_code)]

use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    pub fn dot(self, rhs: Self) -> f64 {
        self.x.mul_add(rhs.x, self.y * rhs.y)
    }
}

/// Symmetric 2x2 covariance in a declared coordinate system and unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Covariance2 {
    pub xx: f64,
    pub xy: f64,
    pub yy: f64,
}

impl Covariance2 {
    pub const fn new(xx: f64, xy: f64, yy: f64) -> Self {
        Self { xx, xy, yy }
    }

    pub fn determinant(self) -> f64 {
        self.xx.mul_add(self.yy, -(self.xy * self.xy))
    }

    pub fn validate(self) -> Result<(), EvidenceError> {
        if !self.xx.is_finite() || !self.xy.is_finite() || !self.yy.is_finite() {
            return Err(EvidenceError::NonFiniteCovariance);
        }
        if self.xx <= 0.0 || self.yy <= 0.0 {
            return Err(EvidenceError::NonPositiveVariance);
        }
        let det = self.determinant();
        if !det.is_finite() || det <= 0.0 {
            return Err(EvidenceError::NonPositiveDefiniteCovariance);
        }
        Ok(())
    }

    pub fn mahalanobis_squared(self, residual: Vec2) -> Result<f64, EvidenceError> {
        self.validate()?;
        if !residual.is_finite() {
            return Err(EvidenceError::NonFiniteResidual);
        }

        let det = self.determinant();
        let x = (self.yy * residual.x - self.xy * residual.y) / det;
        let y = (-self.xy * residual.x + self.xx * residual.y) / det;
        let value = residual.dot(Vec2::new(x, y));
        if !value.is_finite() || value < -1.0e-10 {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(value.max(0.0))
    }

    pub fn projected_variance(self, gradient: Vec2) -> Result<f64, EvidenceError> {
        self.validate()?;
        if !gradient.is_finite() {
            return Err(EvidenceError::NonFiniteGradient);
        }

        let value = self.xx * gradient.x * gradient.x
            + 2.0 * self.xy * gradient.x * gradient.y
            + self.yy * gradient.y * gradient.y;
        if !value.is_finite() || value < -1.0e-10 {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(value.max(0.0))
    }
}

/// Sample statistics for a 2-D motion residual calibration cohort.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionCalibration {
    pub sample_count: usize,
    pub mean_residual: Vec2,
    pub covariance: Covariance2,
}

impl MotionCalibration {
    /// Estimate the residual mean and unbiased covariance from a dedicated,
    /// held-out calibration cohort. Do not fit and evaluate on the same frames.
    pub fn fit(residuals: &[Vec2]) -> Result<Self, EvidenceError> {
        if residuals.len() < 3 {
            return Err(EvidenceError::InsufficientCalibrationSamples);
        }
        if residuals.iter().any(|residual| !residual.is_finite()) {
            return Err(EvidenceError::NonFiniteResidual);
        }

        let n = residuals.len() as f64;
        let mean = Vec2::new(
            residuals.iter().map(|residual| residual.x).sum::<f64>() / n,
            residuals.iter().map(|residual| residual.y).sum::<f64>() / n,
        );

        let mut xx = 0.0;
        let mut xy = 0.0;
        let mut yy = 0.0;
        for residual in residuals {
            let dx = residual.x - mean.x;
            let dy = residual.y - mean.y;
            xx += dx * dx;
            xy += dx * dy;
            yy += dy * dy;
        }

        let denominator = n - 1.0;
        let covariance = Covariance2::new(
            xx / denominator,
            xy / denominator,
            yy / denominator,
        );
        covariance.validate()?;

        Ok(Self {
            sample_count: residuals.len(),
            mean_residual: mean,
            covariance,
        })
    }

    /// Squared Mahalanobis distance around the calibrated residual mean.
    /// Chi-square thresholds assume approximately Gaussian residuals.
    pub fn normalized_error_squared(self, residual: Vec2) -> Result<f64, EvidenceError> {
        self.covariance.mahalanobis_squared(Vec2::new(
            residual.x - self.mean_residual.x,
            residual.y - self.mean_residual.y,
        ))
    }
}

/// Per-channel linear-radiance gradient in the same coordinates as covariance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RgbGradient {
    pub red: Vec2,
    pub green: Vec2,
    pub blue: Vec2,
}

impl RgbGradient {
    pub const fn new(red: Vec2, green: Vec2, blue: Vec2) -> Self {
        Self { red, green, blue }
    }

    pub fn motion_variance(self, covariance: Covariance2) -> Result<f64, EvidenceError> {
        let values = [
            covariance.projected_variance(self.red)?,
            covariance.projected_variance(self.green)?,
            covariance.projected_variance(self.blue)?,
        ];
        let mean = values.iter().sum::<f64>() / 3.0;
        if !mean.is_finite() {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(mean)
    }

    pub fn mean_bias_squared(self, mean_motion_error: Vec2) -> Result<f64, EvidenceError> {
        if !mean_motion_error.is_finite() {
            return Err(EvidenceError::NonFiniteResidual);
        }
        let values = [
            self.red.dot(mean_motion_error).powi(2),
            self.green.dot(mean_motion_error).powi(2),
            self.blue.dot(mean_motion_error).powi(2),
        ];
        let mean = values.iter().sum::<f64>() / 3.0;
        if !mean.is_finite() {
            return Err(EvidenceError::NumericalFailure);
        }
        Ok(mean)
    }
}

/// Centered current/history observation-noise moments averaged over RGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObservationNoise {
    pub current_variance: f64,
    pub history_variance: f64,
    pub cross_covariance: f64,
}

impl ObservationNoise {
    pub fn validate(self) -> Result<(), EvidenceError> {
        if !self.current_variance.is_finite()
            || !self.history_variance.is_finite()
            || !self.cross_covariance.is_finite()
            || self.current_variance < 0.0
            || self.history_variance < 0.0
        {
            return Err(EvidenceError::InvalidObservationNoise);
        }

        // Geometric mean avoids overflowing the variance product. The
        // tolerance is relative to the admissible bound, so zero-variance
        // channels cannot hide a nonzero cross-covariance behind an absolute
        // epsilon measured in unrelated radiance units.
        let bound = self.current_variance.sqrt() * self.history_variance.sqrt();
        let tolerance = 16.0 * f64::EPSILON * bound.max(f64::MIN_POSITIVE);
        if self.cross_covariance.abs() > bound + tolerance {
            return Err(EvidenceError::NonPositiveSemidefiniteObservationNoise);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Reuse,
    RejectCorrespondenceOutlier,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HistoryAssessment {
    pub decision: Decision,
    pub history_weight: f64,
    pub normalized_error_squared: f64,
    pub motion_induced_variance: f64,
    pub motion_bias_squared: f64,
    pub unconstrained_history_weight: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssessmentConfig {
    /// Calibrated squared-residual score threshold. 9.21034 is the chi-square(2)
    /// 99th percentile only under a Gaussian residual model; the advanced API
    /// also accepts a split-conformal score quantile from a disjoint cohort.
    pub mahalanobis_limit: f64,
    pub maximum_history_weight: f64,
}

impl Default for AssessmentConfig {
    fn default() -> Self {
        Self {
            mahalanobis_limit: 9.210_340_371_976_184,
            maximum_history_weight: 0.9,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceError {
    NonFiniteCovariance,
    NonPositiveVariance,
    NonPositiveDefiniteCovariance,
    NonFiniteResidual,
    NonFiniteGradient,
    NonFiniteHessian,
    InsufficientCalibrationSamples,
    InvalidConformalAlpha,
    InvalidConformalScore,
    EmptyMotionMixture,
    InvalidHypothesisPrior,
    InvalidIdentityPosteriorThreshold,
    TooManyMotionHypotheses,
    InvalidObservationNoise,
    NonPositiveSemidefiniteObservationNoise,
    InvalidMahalanobisLimit,
    InvalidMaximumHistoryWeight,
    NumericalFailure,
}

impl fmt::Display for EvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for EvidenceError {}

/// Compute a selective, MSE-derived temporal history coefficient.
///
/// With current variance Vc, history measurement variance Vh, centered
/// current/history covariance C, projected motion variance Vm, and systematic
/// radiance bias squared B2, the unconstrained coefficient is:
///
///     w = (Vc - C) / (Vc + Vh + Vm + B2 - 2C)
///
/// The coefficient is clipped to the policy interval. A Mahalanobis outlier
/// rejects history entirely.
pub fn assess_history(
    measured_residual: Vec2,
    calibration: MotionCalibration,
    gradient: RgbGradient,
    noise: ObservationNoise,
    config: AssessmentConfig,
) -> Result<HistoryAssessment, EvidenceError> {
    noise.validate()?;
    if !config.mahalanobis_limit.is_finite() || config.mahalanobis_limit <= 0.0 {
        return Err(EvidenceError::InvalidMahalanobisLimit);
    }
    if !config.maximum_history_weight.is_finite()
        || !(0.0..=1.0).contains(&config.maximum_history_weight)
    {
        return Err(EvidenceError::InvalidMaximumHistoryWeight);
    }

    let normalized_error_squared = calibration.normalized_error_squared(measured_residual)?;
    let motion_induced_variance = gradient.motion_variance(calibration.covariance)?;
    let motion_bias_squared = gradient.mean_bias_squared(calibration.mean_residual)?;
    let numerator = noise.current_variance - noise.cross_covariance;
    let denominator = noise.current_variance
        + noise.history_variance
        + motion_induced_variance
        + motion_bias_squared
        - 2.0 * noise.cross_covariance;
    if !denominator.is_finite()
        || denominator <= 0.0
        || !numerator.is_finite()
        || !motion_induced_variance.is_finite()
        || !motion_bias_squared.is_finite()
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
        motion_induced_variance,
        motion_bias_squared,
        unconstrained_history_weight: unconstrained,
    })
}

pub mod advanced;
pub mod mixture;
pub use advanced::{
    assess_history_with_jet, conformal_upper_threshold, Hessian2,
    MotionRadianceMoments, RadianceJet, RgbHessian,
};
pub use mixture::{
    CorrespondenceDecision, MixtureAssessment, MotionHypothesis,
    MotionHypothesisSet, MAX_MOTION_HYPOTHESES,
};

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

    fn flat_gradient() -> RgbGradient {
        RgbGradient::new(
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 0.0),
        )
    }

    fn noise(cross_covariance: f64) -> ObservationNoise {
        ObservationNoise {
            current_variance: 0.01,
            history_variance: 0.01,
            cross_covariance,
        }
    }

    #[test]
    fn spd_covariance_accepts() {
        assert_eq!(covariance().validate(), Ok(()));
    }

    #[test]
    fn singular_covariance_fails_closed() {
        assert_eq!(
            Covariance2::new(1.0, 1.0, 1.0).validate(),
            Err(EvidenceError::NonPositiveDefiniteCovariance)
        );
    }

    #[test]
    fn calibration_requires_three_samples() {
        assert_eq!(
            MotionCalibration::fit(&[Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0)]),
            Err(EvidenceError::InsufficientCalibrationSamples)
        );
    }

    #[test]
    fn calibration_recovers_mean_and_covariance() {
        let points = [
            Vec2::new(-1.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, -1.0),
            Vec2::new(0.0, 1.0),
        ];
        let fit = MotionCalibration::fit(&points).unwrap();
        assert!(fit.mean_residual.x.abs() < 1.0e-12);
        assert!(fit.mean_residual.y.abs() < 1.0e-12);
        assert!((fit.covariance.xx - 2.0 / 3.0).abs() < 1.0e-12);
        assert!((fit.covariance.yy - 2.0 / 3.0).abs() < 1.0e-12);
    }

    #[test]
    fn covariance_residual_uses_calibrated_mean() {
        let fit = MotionCalibration {
            sample_count: 20,
            mean_residual: Vec2::new(0.5, -0.25),
            covariance: covariance(),
        };
        assert!(
            fit.normalized_error_squared(Vec2::new(0.5, -0.25))
                .unwrap()
                < 1.0e-12
        );
    }

    #[test]
    fn observation_noise_rejects_impossible_cross_covariance() {
        let invalid = ObservationNoise {
            current_variance: 0.01,
            history_variance: 0.01,
            cross_covariance: 0.02,
        };
        assert_eq!(
            invalid.validate(),
            Err(EvidenceError::NonPositiveSemidefiniteObservationNoise)
        );
    }

    #[test]
    fn zero_variance_rejects_any_nonzero_cross_covariance() {
        let invalid = ObservationNoise {
            current_variance: 0.0,
            history_variance: 0.0,
            cross_covariance: 1.0e-100,
        };
        assert_eq!(
            invalid.validate(),
            Err(EvidenceError::NonPositiveSemidefiniteObservationNoise)
        );
    }

    #[test]
    fn positive_correlated_noise_reduces_history_weight() {
        let independent = assess_history(
            Vec2::new(0.0, 0.0),
            calibration(),
            flat_gradient(),
            noise(0.0),
            AssessmentConfig::default(),
        )
        .unwrap();
        let correlated = assess_history(
            Vec2::new(0.0, 0.0),
            calibration(),
            flat_gradient(),
            noise(0.005),
            AssessmentConfig::default(),
        )
        .unwrap();
        assert!(correlated.history_weight < independent.history_weight);
    }

    #[test]
    fn negative_correlated_noise_increases_history_weight() {
        let independent = assess_history(
            Vec2::new(0.0, 0.0),
            calibration(),
            flat_gradient(),
            noise(0.0),
            AssessmentConfig::default(),
        )
        .unwrap();
        let anti_correlated = assess_history(
            Vec2::new(0.0, 0.0),
            calibration(),
            flat_gradient(),
            noise(-0.005),
            AssessmentConfig::default(),
        )
        .unwrap();
        assert!(anti_correlated.history_weight > independent.history_weight);
    }

    #[test]
    fn local_gradient_reduces_history_weight() {
        let smooth = assess_history(
            Vec2::new(0.0, 0.0),
            calibration(),
            flat_gradient(),
            noise(0.0),
            AssessmentConfig::default(),
        )
        .unwrap();
        let edge_gradient = RgbGradient::new(
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 0.0),
        );
        let edge = assess_history(
            Vec2::new(0.0, 0.0),
            calibration(),
            edge_gradient,
            noise(0.0),
            AssessmentConfig::default(),
        )
        .unwrap();
        assert!(edge.history_weight < smooth.history_weight);
    }

    #[test]
    fn calibrated_mean_bias_reduces_history_weight() {
        let unbiased = calibration();
        let biased = MotionCalibration {
            sample_count: 100,
            mean_residual: Vec2::new(0.25, 0.0),
            covariance: covariance(),
        };
        let gradient = RgbGradient::new(
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 0.0),
        );
        let a = assess_history(
            Vec2::new(0.0, 0.0),
            unbiased,
            gradient,
            noise(0.0),
            AssessmentConfig::default(),
        )
        .unwrap();
        let b = assess_history(
            Vec2::new(0.25, 0.0),
            biased,
            gradient,
            noise(0.0),
            AssessmentConfig::default(),
        )
        .unwrap();
        assert!(b.history_weight < a.history_weight);
    }

    #[test]
    fn mahalanobis_outlier_rejects_history() {
        let assessment = assess_history(
            Vec2::new(2.0, 2.0),
            calibration(),
            flat_gradient(),
            noise(0.0),
            AssessmentConfig::default(),
        )
        .unwrap();
        assert_eq!(assessment.decision, Decision::RejectCorrespondenceOutlier);
        assert_eq!(assessment.history_weight, 0.0);
    }

    #[test]
    fn history_weight_respects_policy_ceiling() {
        let calibration = MotionCalibration {
            sample_count: 100,
            mean_residual: Vec2::new(0.0, 0.0),
            covariance: Covariance2::new(0.001, 0.0, 0.001),
        };
        let observation_noise = ObservationNoise {
            current_variance: 1.0,
            history_variance: 0.0,
            cross_covariance: 0.0,
        };
        let assessment = assess_history(
            Vec2::new(0.0, 0.0),
            calibration,
            flat_gradient(),
            observation_noise,
            AssessmentConfig {
                mahalanobis_limit: 9.21,
                maximum_history_weight: 0.3,
            },
        )
        .unwrap();
        assert_eq!(assessment.history_weight, 0.3);
    }

    #[test]
    fn invalid_noise_and_threshold_are_rejected() {
        assert_eq!(
            assess_history(
                Vec2::new(0.0, 0.0),
                calibration(),
                flat_gradient(),
                noise(0.02),
                AssessmentConfig::default(),
            ),
            Err(EvidenceError::NonPositiveSemidefiniteObservationNoise)
        );
        assert_eq!(
            assess_history(
                Vec2::new(0.0, 0.0),
                calibration(),
                flat_gradient(),
                noise(0.0),
                AssessmentConfig {
                    mahalanobis_limit: f64::NAN,
                    maximum_history_weight: 0.9,
                },
            ),
            Err(EvidenceError::InvalidMahalanobisLimit)
        );
    }
}
