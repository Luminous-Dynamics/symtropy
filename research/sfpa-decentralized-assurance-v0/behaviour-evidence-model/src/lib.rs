//! FAS-BEH-01 calibration and non-authoritative behavioural evidence oracle.
//!
//! The crate consumes supplied scores/labels and frozen output records. It
//! does not train a classifier or authorize a sanction or state transition.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Digest(pub [u8; 32]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Prediction {
    /// Predicted probability in basis points: 0..=10_000.
    pub probability_bps: u16,
    pub actual_cheat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalibrationReport {
    pub samples: usize,
    pub positive_count: usize,
    pub negative_count: usize,
    pub brier_score: f64,
    pub expected_calibration_error: f64,
    pub true_positive: usize,
    pub false_positive: usize,
    pub true_negative: usize,
    pub false_negative: usize,
    pub precision: Option<f64>,
    pub recall: Option<f64>,
    pub false_positive_rate: Option<f64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GroupPrediction {
    /// Synthetic cohort label; no personal or sensitive attribute is required.
    pub group_id: u16,
    pub prediction: Prediction,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupCalibrationReport {
    pub group_id: u16,
    pub report: CalibrationReport,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetricsError {
    EmptyCohort,
    InvalidThreshold,
    ProbabilityOutOfRange,
}

const ECE_BINS: usize = 10;

/// Report calibration and detection metrics at one declared threshold.
///
/// ECE uses ten fixed-width probability bins. Empty bins are ignored and the
/// absolute confidence/empirical-frequency difference is weighted by bin size.
pub fn evaluate_cohort(
    predictions: &[Prediction],
    threshold_bps: u16,
) -> Result<CalibrationReport, MetricsError> {
    if predictions.is_empty() {
        return Err(MetricsError::EmptyCohort);
    }
    if threshold_bps > 10_000 {
        return Err(MetricsError::InvalidThreshold);
    }
    if predictions.iter().any(|p| p.probability_bps > 10_000) {
        return Err(MetricsError::ProbabilityOutOfRange);
    }

    let mut brier_sum = 0.0_f64;
    let mut positive_count = 0_usize;
    let mut negative_count = 0_usize;
    let mut true_positive = 0_usize;
    let mut false_positive = 0_usize;
    let mut true_negative = 0_usize;
    let mut false_negative = 0_usize;
    let mut bin_count = [0_usize; ECE_BINS];
    let mut bin_probability_sum = [0_u64; ECE_BINS];
    let mut bin_positive_sum = [0_usize; ECE_BINS];

    for prediction in predictions {
        let probability = prediction.probability_bps as f64 / 10_000.0;
        let label = if prediction.actual_cheat { 1.0 } else { 0.0 };
        let error = probability - label;
        brier_sum += error * error;

        if prediction.actual_cheat {
            positive_count += 1;
        } else {
            negative_count += 1;
        }

        let predicted_positive = prediction.probability_bps >= threshold_bps;
        match (predicted_positive, prediction.actual_cheat) {
            (true, true) => true_positive += 1,
            (true, false) => false_positive += 1,
            (false, false) => true_negative += 1,
            (false, true) => false_negative += 1,
        }

        let bin = ((usize::from(prediction.probability_bps) * ECE_BINS) / 10_000).min(ECE_BINS - 1);
        bin_count[bin] += 1;
        bin_probability_sum[bin] += u64::from(prediction.probability_bps);
        if prediction.actual_cheat {
            bin_positive_sum[bin] += 1;
        }
    }

    let sample_count = predictions.len();
    let mut ece = 0.0_f64;
    for (index, count) in bin_count.iter().copied().enumerate() {
        if count == 0 {
            continue;
        }
        let mean_probability = bin_probability_sum[index] as f64 / (count as f64 * 10_000.0);
        let observed_frequency = bin_positive_sum[index] as f64 / count as f64;
        ece += (count as f64 / sample_count as f64) * (mean_probability - observed_frequency).abs();
    }

    let predicted_positive_count = true_positive + false_positive;
    let precision = (predicted_positive_count > 0)
        .then_some(true_positive as f64 / predicted_positive_count as f64);
    let recall = (positive_count > 0).then_some(true_positive as f64 / positive_count as f64);
    let false_positive_rate =
        (negative_count > 0).then_some(false_positive as f64 / negative_count as f64);

    Ok(CalibrationReport {
        samples: sample_count,
        positive_count,
        negative_count,
        brier_score: brier_sum / sample_count as f64,
        expected_calibration_error: ece,
        true_positive,
        false_positive,
        true_negative,
        false_negative,
        precision,
        recall,
        false_positive_rate,
    })
}

/// Evaluate each declared cohort group separately in deterministic group-ID order.
///
/// This function reports subgroup metrics; it does not infer sensitive traits
/// or claim fairness merely because group-wise values are available.
pub fn evaluate_by_group(
    predictions: &[GroupPrediction],
    threshold_bps: u16,
) -> Result<Vec<GroupCalibrationReport>, MetricsError> {
    if predictions.is_empty() {
        return Err(MetricsError::EmptyCohort);
    }
    let mut groups: BTreeMap<u16, Vec<Prediction>> = BTreeMap::new();
    for item in predictions {
        groups
            .entry(item.group_id)
            .or_default()
            .push(item.prediction);
    }

    groups
        .into_iter()
        .map(|(group_id, cohort)| {
            let report = evaluate_cohort(&cohort, threshold_bps)?;
            Ok(GroupCalibrationReport { group_id, report })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModelOutput {
    pub match_id: u64,
    pub player_pseudonym: [u8; 16],
    pub window_start_tick: u64,
    pub window_end_tick: u64,
    pub ruleset_digest: Digest,
    pub feature_schema_digest: Digest,
    pub model_digest: Digest,
    pub calibration_digest: Digest,
    pub probability_bps: u16,
    pub confidence_bps: u16,
    pub telemetry_complete: bool,
    pub out_of_distribution: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecisionContext {
    pub current_tick: u64,
    pub max_window_age_ticks: u64,
    pub expected_ruleset_digest: Digest,
    pub expected_feature_schema_digest: Digest,
    pub expected_model_digest: Digest,
    pub expected_calibration_digest: Digest,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecisionPolicy {
    pub soft_review_threshold_bps: u16,
    pub human_review_threshold_bps: u16,
    pub minimum_confidence_bps: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotAssessableReason {
    IncompleteTelemetry,
    OutOfDistribution,
    MalformedWindow,
    StaleWindow,
    ProfileMismatch,
    InvalidProbability,
    InvalidConfidence,
    InsufficientConfidence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    NoEscalation,
    SoftReview,
    HumanReview,
    NotAssessable(NotAssessableReason),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecisionError {
    InvalidPolicy,
}

impl DecisionPolicy {
    pub fn validate(self) -> Result<(), DecisionError> {
        if self.soft_review_threshold_bps > 10_000
            || self.human_review_threshold_bps > 10_000
            || self.minimum_confidence_bps > 10_000
            || self.soft_review_threshold_bps >= self.human_review_threshold_bps
        {
            return Err(DecisionError::InvalidPolicy);
        }
        Ok(())
    }
}

/// Map an eligible model output to an investigation disposition only.
///
/// There is intentionally no ban/kick/finality enum variant in this API.
pub fn decide(
    output: ModelOutput,
    context: DecisionContext,
    policy: DecisionPolicy,
) -> Result<Decision, DecisionError> {
    policy.validate()?;

    if !output.telemetry_complete {
        return Ok(Decision::NotAssessable(
            NotAssessableReason::IncompleteTelemetry,
        ));
    }
    if output.out_of_distribution {
        return Ok(Decision::NotAssessable(
            NotAssessableReason::OutOfDistribution,
        ));
    }
    if output.window_start_tick > output.window_end_tick
        || output.window_end_tick > context.current_tick
    {
        return Ok(Decision::NotAssessable(
            NotAssessableReason::MalformedWindow,
        ));
    }
    if context.current_tick - output.window_end_tick > context.max_window_age_ticks {
        return Ok(Decision::NotAssessable(
                NotAssessableReason::StaleWindow
            ));
    }
    if output.ruleset_digest != context.expected_ruleset_digest
        || output.feature_schema_digest != context.expected_feature_schema_digest
        || output.model_digest != context.expected_model_digest
        || output.calibration_digest != context.expected_calibration_digest
    {
        return Ok(Decision::NotAssessable(
            NotAssessableReason::ProfileMismatch,
        ));
    }
    if output.probability_bps > 10_000 {
        return Ok(Decision::NotAssessable(
            NotAssessableReason::InvalidProbability,
        ));
    }
    if output.confidence_bps > 10_000 {
        return Ok(Decision::NotAssessable(
            NotAssessableReason::InvalidConfidence,
        ));
    }
    if output.confidence_bps < policy.minimum_confidence_bps {
        return Ok(Decision::NotAssessable(
            NotAssessableReason::InsufficientConfidence,
        ));
    }

    if output.probability_bps >= policy.human_review_threshold_bps {
        Ok(Decision::HumanReview)
    } else if output.probability_bps >= policy.soft_review_threshold_bps {
        Ok(Decision::SoftReview)
    } else {
        Ok(Decision::NoEscalation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULESET: Digest = Digest([0x11; 32]);
    const FEATURES: Digest = Digest([0x22; 32]);
    const MODEL: Digest = Digest([0x33; 32]);
    const CALIBRATION: Digest = Digest([0x44; 32]);

    fn context() -> DecisionContext {
        DecisionContext {
            current_tick: 1_000,
            max_window_age_ticks: 100,
            expected_ruleset_digest: RULESET,
            expected_feature_schema_digest: FEATURES,
            expected_model_digest: MODEL,
            expected_calibration_digest: CALIBRATION,
        }
    }

    fn output(probability_bps: u16) -> ModelOutput {
        ModelOutput {
            match_id: 10,
            player_pseudonym: [0x55; 16],
            window_start_tick: 850,
            window_end_tick: 900,
            ruleset_digest: RULESET,
            feature_schema_digest: FEATURES,
            model_digest: MODEL,
            calibration_digest: CALIBRATION,
            probability_bps,
            confidence_bps: 9_500,
            telemetry_complete: true,
            out_of_distribution: false,
        }
    }

    fn policy() -> DecisionPolicy {
        DecisionPolicy {
            soft_review_threshold_bps: 6_000,
            human_review_threshold_bps: 8_500,
            minimum_confidence_bps: 7_000,
        }
    }

    #[test]
    fn known_answer_cohort_has_expected_brier_and_ece() {
        let cohort = [
            Prediction { probability_bps: 1_000, actual_cheat: false },
            Prediction { probability_bps: 2_000, actual_cheat: false },
            Prediction { probability_bps: 8_000, actual_cheat: true },
            Prediction { probability_bps: 9_000, actual_cheat: true },
        ];
        let report = evaluate_cohort(&cohort, 8_000).expect("valid cohort");
        assert_eq!(report.samples, 4);
        assert_eq!(report.positive_count, 2);
        assert_eq!(report.negative_count, 2);
        assert!((report.brier_score - 0.025).abs() < 1e-12);
        assert!((report.expected_calibration_error - 0.15).abs() < 1e-12);
        assert_eq!(report.true_positive, 2);
        assert_eq!(report.false_positive, 0);
    }

    #[test]
    fn perfectly_calibrated_two_point_cohort_has_zero_ece() {
        let cohort = [
            Prediction {
                probability_bps: 0,
                actual_cheat: false,
            },
            Prediction { probability_bps: 10_000, actual_cheat: true },
        ];
        let report = evaluate_cohort(&cohort, 5_000).expect("valid cohort");
        assert_eq!(report.expected_calibration_error, 0.0);
        assert_eq!(report.false_positive_rate, Some(0.0));
        assert_eq!(report.precision, Some(1.0));
        assert_eq!(report.recall, Some(1.0));
    }

    #[test]
    fn confusion_matrix_metrics_respect_explicit_threshold() {
        let cohort = [
            Prediction { probability_bps: 9_000, actual_cheat: true },
            Prediction { probability_bps: 7_000, actual_cheat: false },
            Prediction { probability_bps: 2_000, actual_cheat: true },
            Prediction { probability_bps: 1_000, actual_cheat: false },
        ];
        let report = evaluate_cohort(&cohort, 6_000).expect("valid cohort");
        assert_eq!(report.true_positive, 1);
        assert_eq!(report.false_positive, 1);
        assert_eq!(report.true_negative, 1);
        assert_eq!(report.false_negative, 1);
        assert_eq!(report.precision, Some(0.5));
        assert_eq!(report.recall, Some(0.5));
        assert_eq!(report.false_positive_rate, Some(0.5));
    }

    #[test]
    fn subgroup_metrics_are_returned_in_stable_group_order() {
        let cohort = [
            GroupPrediction {
                group_id: 9,
                prediction: Prediction { probability_bps: 9_000, actual_cheat: true },
            },
            GroupPrediction {
                group_id: 2,
                prediction: Prediction { probability_bps: 1_000, actual_cheat: false },
            },
            GroupPrediction {
                group_id: 9,
                prediction: Prediction { probability_bps: 8_000, actual_cheat: false },
            },
        ];
        let reports = evaluate_by_group(&cohort, 8_000).expect("valid groups");
        assert_eq!(reports.len(), 2);
        assert_eq!(reports[0].group_id, 2);
        assert_eq!(reports[1].group_id, 9);
        assert_eq!(reports[0].report.samples, 1);
        assert_eq!(reports[1].report.samples, 2);
    }

    #[test]
    fn subgroup_reports_do_not_hide_false_positive_disparity() {
        let cohort = [
            GroupPrediction {
                group_id: 1,
                prediction: Prediction { probability_bps: 9_000, actual_cheat: false },
            },
            GroupPrediction {
                group_id: 1,
                prediction: Prediction { probability_bps: 9_000, actual_cheat: false },
            },
            GroupPrediction {
                group_id: 2,
                prediction: Prediction { probability_bps: 1_000, actual_cheat: false },
            },
            GroupPrediction {
                group_id: 2,
                prediction: Prediction { probability_bps: 1_000, actual_cheat: false },
            },
        ];
        let reports = evaluate_by_group(&cohort, 8_000).expect("valid groups");
        assert_eq!(reports[0].report.false_positive_rate, Some(1.0));
        assert_eq!(reports[1].report.false_positive_rate, Some(0.0));
    }

    #[test]
    fn rare_base_rate_changes_precision_despite_high_recall() {
        let mut cohort = Vec::new();
        for index in 0..990 {
            cohort.push(Prediction {
                probability_bps: if index < 10 { 9_000 } else { 1_000 },
                actual_cheat: false,
            });
        }
        for index in 0..10 {
            cohort.push(Prediction {
                probability_bps: if index < 8 { 9_000 } else { 1_000 },
                actual_cheat: true,
            });
        }
        let report = evaluate_cohort(&cohort, 8_000).expect("valid rare-base-rate cohort");
        assert_eq!(report.true_positive, 8);
        assert_eq!(report.false_positive, 10);
        assert!((report.precision.expect("predicted positives") - (8.0 / 18.0)).abs() < 1e-12);
        assert_eq!(report.recall, Some(0.8));
    }

    #[test]
    fn empty_cohort_and_out_of_range_predictions_reject() {
        assert_eq!(evaluate_cohort(&[], 5_000), Err(MetricsError::EmptyCohort));
        assert_eq!(
            evaluate_cohort(
                &[Prediction { probability_bps: 10_001, actual_cheat: false }],
                5_000
            ),
            Err(MetricsError::ProbabilityOutOfRange)
        );
        assert_eq!(
            evaluate_cohort(
                &[Prediction {
                    probability_bps: 100,
                    actual_cheat: false,
                }],
                10_001
            ),
            Err(MetricsError::InvalidThreshold)
        );
    }

    #[test]
    fn stale_ood_incomplete_and_profile_mismatch_are_not_assessable() {
        let policy = policy();
        let ctx = context();

        let mut candidate = output(9_000);
        candidate.telemetry_complete = false;
        assert_eq!(
            decide(candidate, ctx, policy),
            Ok(Decision::NotAssessable(
                NotAssessableReason::IncompleteTelemetry
            ))
        );

        let mut candidate = output(9_000);
        candidate.out_of_distribution = true;
        assert_eq!(
            decide(candidate, ctx, policy),
            Ok(Decision::NotAssessable(
                NotAssessableReason::OutOfDistribution
            ))
        );

        let mut candidate = output(9_000);
        candidate.calibration_digest.0[0] ^= 1;
        assert_eq!(
            decide(candidate, ctx, policy),
            Ok(Decision::NotAssessable(
                NotAssessableReason::ProfileMismatch
            ))
        );

        let mut candidate = output(9_000);
        candidate.window_end_tick = 800;
        assert_eq!(
            decide(candidate, ctx, policy),
            Ok(Decision::NotAssessable(
                NotAssessableReason::StaleWindow
            ))
        );
    }

    #[test]
    fn malformed_window_and_low_confidence_abstain() {
        let mut candidate = output(9_000);
        candidate.window_start_tick = 950;
        candidate.window_end_tick = 900;
        assert_eq!(
            decide(candidate, context(), policy()),
            Ok(Decision::NotAssessable(
                NotAssessableReason::MalformedWindow
            ))
        );

        let mut candidate = output(9_000);
        candidate.confidence_bps = 1_000;
        assert_eq!(
            decide(candidate, context(), policy()),
            Ok(Decision::NotAssessable(
                NotAssessableReason::InsufficientConfidence
            ))
        );
    }

    #[test]
    fn policy_returns_only_no_escalation_soft_review_or_human_review() {
        assert_eq!(
            decide(output(2_000), context(), policy()),
            Ok(Decision::NoEscalation)
        );
        assert_eq!(
            decide(output(7_000), context(), policy()),
            Ok(Decision::SoftReview)
        );
        assert_eq!(
            decide(output(9_000), context(), policy()),
            Ok(Decision::HumanReview)
        );
    }

    #[test]
    fn invalid_policy_threshold_order_is_rejected() {
        assert_eq!(
            DecisionPolicy {
                soft_review_threshold_bps: 9_000,
                human_review_threshold_bps: 8_000,
                minimum_confidence_bps: 5_000,
            }
            .validate(),
            Err(DecisionError::InvalidPolicy)
        );
    }

    #[test]
    fn stale_or_future_model_window_never_escalates() {
        let mut candidate = output(9_000);
        candidate.window_end_tick = context().current_tick + 1;
        assert_eq!(
            decide(candidate, context(), policy()),
            Ok(Decision::NotAssessable(
                NotAssessableReason::MalformedWindow
            ))
        );
    }

    #[test]
    fn score_below_threshold_is_not_proof_of_legitimacy() {
        let decision = decide(output(1_000), context(), policy()).expect("valid model output");
        assert_eq!(decision, Decision::NoEscalation);
        // The policy says only "no escalation"; it is not a proof of innocence.
    }

    #[test]
    fn probability_equal_to_threshold_escalates_conservatively() {
        assert_eq!(
            decide(output(6_000), context(), policy()),
            Ok(Decision::SoftReview)
        );
        assert_eq!(
            decide(output(8_500), context(), policy()),
            Ok(Decision::HumanReview)
        );
    }

    #[test]
    fn missing_or_stale_telemetry_does_not_mean_cheating() {
        let mut candidate = output(10_000);
        candidate.telemetry_complete = false;
        assert_eq!(
            decide(candidate, context(), policy()),
            Ok(Decision::NotAssessable(
                NotAssessableReason::IncompleteTelemetry
            ))
        );
    }
}
