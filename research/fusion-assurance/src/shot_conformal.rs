//! Shot-grouped split-conformal calibration for simultaneous prediction bands.
//!
//! A tokamak discharge contains strongly correlated time slices. Treating every
//! frame or every pixel as an independent calibration example inflates the
//! effective sample size and can make uncertainty intervals overconfident.
//!
//! This module uses one calibration score per complete shot. The caller should
//! compute that score as the maximum standardized residual over the desired
//! frame/time/spatial domain for that shot. Under exchangeability of shots,
//! the finite-sample split-conformal rank gives simultaneous shot-level
//! coverage without assuming within-shot independence.
//!
//! This does not establish exchangeability across machines. A DIII-D-calibrated
//! quantile cannot be promoted to MAST coverage without separate domain-transfer
//! evidence; the public FEC MAST split has no released ground-truth labels.

use crate::ModelError;

/// Finite-sample shot-level conformal calibration result.
///
/// quantile can be +infinity when the calibration set is too small for a
/// non-vacuous interval at the requested alpha. This is correct conservative
/// behaviour, not a numerical failure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShotConformalCalibration {
    pub alpha: f64,
    pub quantile: f64,
    pub calibration_shots: usize,
    pub order_statistic_rank: usize,
}

/// Build a split-conformal quantile from one nonnegative score per independent
/// calibration shot.
///
/// The finite-sample rank is ceil((n + 1) * (1 - alpha)), using 1-based order
/// statistics. If the requested rank is greater than n, quantile is infinity.
/// Scores must be maximum standardized residuals over the full prediction
/// domain for each shot, not per-frame or per-pixel samples.
pub fn fit_shot_conformal(
    max_standardized_residual_by_shot: &[f64],
    alpha: f64,
) -> Result<ShotConformalCalibration, ModelError> {
    if !alpha.is_finite() || alpha <= 0.0 || alpha >= 1.0 {
        return Err(ModelError::InvalidValue("conformal alpha must be finite and in (0,1)"));
    }
    if max_standardized_residual_by_shot.is_empty() {
        return Err(ModelError::InvalidValue("conformal calibration requires independent shots"));
    }
    if max_standardized_residual_by_shot
        .iter()
        .any(|score| !score.is_finite() || *score < 0.0)
    {
        return Err(ModelError::InvalidValue(
            "shot conformal scores must be finite and >= 0",
        ));
    }

    let n = max_standardized_residual_by_shot.len();
    let rank = (((n + 1) as f64) * (1.0 - alpha)).ceil() as usize;
    let quantile = if rank > n {
        f64::INFINITY
    } else {
        let mut ordered = max_standardized_residual_by_shot.to_vec();
        ordered.sort_by(f64::total_cmp);
        ordered[rank - 1]
    };

    Ok(ShotConformalCalibration {
        alpha,
        quantile,
        calibration_shots: n,
        order_statistic_rank: rank,
    })
}

/// Compute the maximum absolute-residual / predicted-scale score for one shot.
///
/// The supplied residual and scale arrays are flattened over all selected
/// frames, pixels or physical outputs for that shot. They must have the same
/// length. Every scale must be finite and strictly positive.
pub fn max_standardized_residual_for_shot(
    absolute_residuals: &[f64],
    predicted_scales: &[f64],
) -> Result<f64, ModelError> {
    if absolute_residuals.is_empty() || absolute_residuals.len() != predicted_scales.len() {
        return Err(ModelError::DimensionMismatch(
            "shot residual and predicted-scale arrays",
        ));
    }

    let mut maximum: f64 = 0.0;
    for (residual, scale) in absolute_residuals.iter().zip(predicted_scales.iter()) {
        if !residual.is_finite() || *residual < 0.0 {
            return Err(ModelError::InvalidValue(
                "absolute shot residuals must be finite and >= 0",
            ));
        }
        if !scale.is_finite() || *scale <= 0.0 {
            return Err(ModelError::InvalidValue(
                "predicted uncertainty scales must be finite and > 0",
            ));
        }
        let score = residual / scale;
        if !score.is_finite() {
            return Err(ModelError::InvalidValue("standardized shot residual overflowed"));
        }
        maximum = maximum.max(score);
    }
    Ok(maximum)
}

impl ShotConformalCalibration {
    /// Return a simultaneous interval center ± quantile*predicted_scale.
    ///
    /// An infinite quantile returns the vacuous interval (-infinity,+infinity)
    /// when too few independent calibration shots were available.
    pub fn interval(
        &self,
        center: f64,
        predicted_scale: f64,
    ) -> Result<(f64, f64), ModelError> {
        if !center.is_finite() {
            return Err(ModelError::InvalidValue("conformal interval center must be finite"));
        }
        if !predicted_scale.is_finite() || predicted_scale <= 0.0 {
            return Err(ModelError::InvalidValue(
                "conformal interval scale must be finite and > 0",
            ));
        }
        if !self.alpha.is_finite() || self.alpha <= 0.0 || self.alpha >= 1.0 {
            return Err(ModelError::InvalidValue("conformal alpha is invalid"));
        }
        if self.calibration_shots == 0 || self.order_statistic_rank == 0 {
            return Err(ModelError::InvalidValue("conformal calibration metadata is invalid"));
        }
        let expected_rank =
            (((self.calibration_shots + 1) as f64) * (1.0 - self.alpha)).ceil() as usize;
        if self.order_statistic_rank != expected_rank {
            return Err(ModelError::InvalidValue(
                "conformal rank does not match calibration size and alpha",
            ));
        }
        if self.quantile == f64::INFINITY {
            if self.order_statistic_rank <= self.calibration_shots {
                return Err(ModelError::InvalidValue(
                    "infinite conformal quantile is inconsistent with the stored rank",
                ));
            }
            return Ok((f64::NEG_INFINITY, f64::INFINITY));
        }
        if !self.quantile.is_finite() || self.quantile < 0.0 {
            return Err(ModelError::InvalidValue("conformal quantile is invalid"));
        }
        if self.order_statistic_rank > self.calibration_shots {
            return Err(ModelError::InvalidValue(
                "finite conformal quantile cannot have an out-of-range rank",
            ));
        }

        let radius = self.quantile * predicted_scale;
        let lower = center - radius;
        let upper = center + radius;
        if !radius.is_finite() || !lower.is_finite() || !upper.is_finite() {
            return Err(ModelError::InvalidValue("conformal interval arithmetic overflowed"));
        }
        Ok((lower, upper))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shot_level_quantile_uses_finite_sample_rank() {
        let scores: Vec<f64> = (1..=19).map(f64::from).collect();
        let calibration = fit_shot_conformal(&scores, 0.05).unwrap();
        assert_eq!(calibration.calibration_shots, 19);
        assert_eq!(calibration.order_statistic_rank, 19);
        assert_eq!(calibration.quantile, 19.0);
    }

    #[test]
    fn too_few_independent_shots_produce_vacuous_interval_not_false_confidence() {
        let scores: Vec<f64> = (1..=10).map(f64::from).collect();
        let calibration = fit_shot_conformal(&scores, 0.05).unwrap();
        assert_eq!(calibration.order_statistic_rank, 11);
        assert!(calibration.quantile.is_infinite());
        assert_eq!(
            calibration.interval(10.0, 2.0).unwrap(),
            (f64::NEG_INFINITY, f64::INFINITY),
        );
    }

    #[test]
    fn simultaneous_shot_score_is_max_over_all_correlated_frames() {
        let residuals = [0.5, 2.0, 1.0, 4.0];
        let scales = [1.0, 2.0, 0.5, 1.0];
        let score = max_standardized_residual_for_shot(&residuals, &scales).unwrap();
        assert_eq!(score, 4.0);
    }

    #[test]
    fn conformal_interval_scales_with_heteroscedastic_model_output() {
        let calibration = fit_shot_conformal(&[1.0; 19], 0.05).unwrap();
        assert_eq!(calibration.quantile, 1.0);
        assert_eq!(calibration.interval(5.0, 2.0).unwrap(), (3.0, 7.0));
    }

    #[test]
    fn invalid_alpha_scores_and_scales_fail_closed() {
        assert!(fit_shot_conformal(&[1.0, 2.0], 0.0).is_err());
        assert!(fit_shot_conformal(&[], 0.05).is_err());
        assert!(fit_shot_conformal(&[1.0, f64::NAN], 0.05).is_err());
        assert!(fit_shot_conformal(&[-1.0], 0.05).is_err());
        assert!(max_standardized_residual_for_shot(&[1.0], &[0.0]).is_err());
        assert!(max_standardized_residual_for_shot(&[1.0], &[f64::NAN]).is_err());
        assert!(max_standardized_residual_for_shot(&[], &[]).is_err());
    }

    #[test]
    fn forged_invalid_calibration_metadata_fails_closed() {
        let negative_infinity = ShotConformalCalibration {
            alpha: 0.05,
            quantile: f64::NEG_INFINITY,
            calibration_shots: 10,
            order_statistic_rank: 11,
        };
        let finite_bad_rank = ShotConformalCalibration {
            alpha: 0.05,
            quantile: 2.0,
            calibration_shots: 10,
            order_statistic_rank: 11,
        };
        let alpha_invalid = ShotConformalCalibration {
            alpha: f64::NAN,
            quantile: 2.0,
            calibration_shots: 10,
            order_statistic_rank: 1,
        };
        assert!(negative_infinity.interval(0.0, 1.0).is_err());
        assert!(finite_bad_rank.interval(0.0, 1.0).is_err());
        assert!(alpha_invalid.interval(0.0, 1.0).is_err());
    }

}
