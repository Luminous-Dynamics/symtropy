#![forbid(unsafe_code)]

//! Deterministic, dependency-free seed for PHYS-DIFF-FUZZ-001.
//!
//! This crate generates physically admissible one-dimensional point-impact cases
//! and evaluates their analytic event oracle. It does not execute a backend,
//! define portable scenario identity, or decide whether two engines are equivalent.
//! Those responsibilities remain with #4366, #1172/#3060, #443 and #460.

use std::error::Error;
use std::fmt;

/// A one-dimensional point mass above a rigid plane at y = 0.
///
/// SI units are used: height [m], velocity [m/s], gravity [m/s^2].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointImpactCase {
    pub initial_height_m: f64,
    pub initial_velocity_m_s: f64,
    pub gravity_m_s2: f64,
    pub restitution: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PostImpactMode {
    /// A rebound branch for 0 < restitution <= 1.
    Rebound { normal_velocity_m_s: f64 },
    /// A constrained resting-contact branch for zero restitution.
    ///
    /// This is not a free-flight rebound with a zero coefficient.
    RestingContact,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactPrediction {
    pub event_time_s: f64,
    pub pre_impact_velocity_m_s: f64,
    pub post_impact: PostImpactMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseError {
    NonFiniteInput,
    NonPositiveHeight,
    NonPositiveGravity,
    RestitutionOutsideUnitInterval,
    InvalidUnitScale,
    CandidateCountTooLarge,
    NonFiniteOracleResult,
    InvalidComparisonTolerance,
    NoCounterexample,
    InvalidMinimizationBudget,
}

impl fmt::Display for CaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteInput => formatter.write_str("case inputs must be finite"),
            Self::NonPositiveHeight => formatter.write_str("initial height must be positive"),
            Self::NonPositiveGravity => formatter.write_str("gravity magnitude must be positive"),
            Self::RestitutionOutsideUnitInterval => {
                formatter.write_str("restitution must lie in the closed interval [0, 1]")
            }
            Self::InvalidUnitScale => {
                formatter.write_str("length and time scales must be finite and positive")
            }
            Self::CandidateCountTooLarge => {
                formatter.write_str("candidate count exceeds the deterministic generator limit")
            }
            Self::NonFiniteOracleResult => {
                formatter.write_str("analytic impact prediction is non-finite or invalid")
            }
            Self::InvalidComparisonTolerance => {
                formatter.write_str("comparison tolerances must be finite and nonnegative")
            }
            Self::NoCounterexample => {
                formatter.write_str("the initial candidate does not exhibit a classified discrepancy")
            }
            Self::InvalidMinimizationBudget => {
                formatter.write_str("minimization budget must be between one and the declared maximum")
            }
        }
    }
}

impl Error for CaseError {}

impl PointImpactCase {
    pub fn validate(self) -> Result<(), CaseError> {
        if !self.initial_height_m.is_finite()
            || !self.initial_velocity_m_s.is_finite()
            || !self.gravity_m_s2.is_finite()
            || !self.restitution.is_finite()
        {
            return Err(CaseError::NonFiniteInput);
        }
        if self.initial_height_m <= 0.0 {
            return Err(CaseError::NonPositiveHeight);
        }
        if self.gravity_m_s2 <= 0.0 {
            return Err(CaseError::NonPositiveGravity);
        }
        if !(0.0..=1.0).contains(&self.restitution) {
            return Err(CaseError::RestitutionOutsideUnitInterval);
        }
        Ok(())
    }

    /// Analytic first-impact event for
    /// y(t) = h + v0 t - (1/2) g t^2, with h > 0 and g > 0.
    ///
    /// The event time uses a branch-stable quadratic expression to reduce
    /// cancellation when the initial velocity is strongly downward.
    pub fn predict(self) -> Result<ImpactPrediction, CaseError> {
        self.validate()?;

        let height = self.initial_height_m;
        let velocity = self.initial_velocity_m_s;
        let gravity = self.gravity_m_s2;
        let discriminant = velocity.mul_add(velocity, 2.0 * gravity * height);
        if !discriminant.is_finite() || discriminant <= 0.0 {
            return Err(CaseError::NonFiniteOracleResult);
        }

        let impact_speed = discriminant.sqrt();
        let event_time = if velocity >= 0.0 {
            (velocity + impact_speed) / gravity
        } else {
            (2.0 * height) / (impact_speed - velocity)
        };
        let pre_impact_velocity = velocity - gravity * event_time;

        if !event_time.is_finite()
            || event_time <= 0.0
            || !pre_impact_velocity.is_finite()
            || pre_impact_velocity >= 0.0
        {
            return Err(CaseError::NonFiniteOracleResult);
        }

        let post_impact = if self.restitution == 0.0 {
            PostImpactMode::RestingContact
        } else {
            PostImpactMode::Rebound {
                normal_velocity_m_s: -self.restitution * pre_impact_velocity,
            }
        };

        Ok(ImpactPrediction {
            event_time_s: event_time,
            pre_impact_velocity_m_s: pre_impact_velocity,
            post_impact,
        })
    }

    /// Dimensionless coordinates for comparing unit-equivalent cases.
    ///
    /// eta = v0 / sqrt(g h), tau = t_hit sqrt(g / h).
    pub fn similarity(self) -> Result<ImpactSimilarity, CaseError> {
        let prediction = self.predict()?;
        let velocity_scale = (self.gravity_m_s2 * self.initial_height_m).sqrt();
        let similarity = ImpactSimilarity {
            dimensionless_initial_velocity: self.initial_velocity_m_s / velocity_scale,
            dimensionless_event_time: prediction.event_time_s
                * (self.gravity_m_s2 / self.initial_height_m).sqrt(),
            restitution: self.restitution,
        };
        if !similarity.dimensionless_initial_velocity.is_finite()
            || !similarity.dimensionless_event_time.is_finite()
        {
            return Err(CaseError::NonFiniteOracleResult);
        }
        Ok(similarity)
    }

    /// Apply a coherent length/time unit scaling without changing the physical case.
    ///
    /// If length is multiplied by L and time by T:
    /// height -> L h, velocity -> (L/T) v, gravity -> (L/T^2) g.
    pub fn rescale_units(self, length_scale: f64, time_scale: f64) -> Result<Self, CaseError> {
        self.validate()?;
        if !length_scale.is_finite()
            || !time_scale.is_finite()
            || length_scale <= 0.0
            || time_scale <= 0.0
        {
            return Err(CaseError::InvalidUnitScale);
        }

        let scaled = Self {
            initial_height_m: length_scale * self.initial_height_m,
            initial_velocity_m_s: (length_scale / time_scale) * self.initial_velocity_m_s,
            gravity_m_s2: (length_scale / (time_scale * time_scale)) * self.gravity_m_s2,
            restitution: self.restitution,
        };
        scaled.validate()?;
        if !scaled.initial_height_m.is_finite()
            || !scaled.initial_velocity_m_s.is_finite()
            || !scaled.gravity_m_s2.is_finite()
        {
            return Err(CaseError::NonFiniteOracleResult);
        }
        Ok(scaled)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactSimilarity {
    pub dimensionless_initial_velocity: f64,
    pub dimensionless_event_time: f64,
    pub restitution: f64,
}

/// One generated candidate. Seed and ordinal identify the generator invocation,
/// not the portable physical-scenario identity owned by #3060.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeneratedCandidate {
    pub seed: u64,
    pub ordinal: u64,
    pub case: PointImpactCase,
}

/// Small, explicit SplitMix64 implementation for deterministic candidate generation.
#[derive(Clone, Copy, Debug)]
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn unit_interval(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1_u64 << 53) as f64);
        ((self.next_u64() >> 11) as f64) * SCALE
    }

    fn symmetric_unit(&mut self) -> f64 {
        2.0 * self.unit_interval() - 1.0
    }
}

/// Maximum number of candidates accepted by one generator invocation.
pub const MAX_CANDIDATES: usize = 100_000;

/// Generate bounded, physically valid point-impact candidates in a deterministic order.
///
/// A hard count cap bounds allocation and execution cost. Height and gravity are
/// sampled log-uniformly over declared ranges. Initial
/// velocity is sampled relative to sqrt(g h), avoiding a scale-dependent velocity
/// distribution. Every sixteenth candidate exercises e=0 and e=1 explicitly.
pub fn generate_candidates(seed: u64, count: usize) -> Result<Vec<GeneratedCandidate>, CaseError> {
    if count > MAX_CANDIDATES {
        return Err(CaseError::CandidateCountTooLarge);
    }
    let mut rng = SplitMix64::new(seed);
    let mut candidates = Vec::with_capacity(count);

    for ordinal in 0..count {
        let height_exponent = -2.0 + 5.0 * rng.unit_interval();
        let gravity_exponent = -2.0 + 3.0 * rng.unit_interval();
        let height = 10.0_f64.powf(height_exponent);
        let gravity = 10.0_f64.powf(gravity_exponent);
        let velocity_scale = (height * gravity).sqrt();
        let initial_velocity = 3.0 * rng.symmetric_unit() * velocity_scale;
        let restitution = match ordinal % 16 {
            0 => 0.0,
            1 => 1.0,
            _ => rng.unit_interval(),
        };

        let case = PointImpactCase {
            initial_height_m: height,
            initial_velocity_m_s: initial_velocity,
            gravity_m_s2: gravity,
            restitution,
        };
        case.validate()?;
        case.predict()?;
        candidates.push(GeneratedCandidate {
            seed,
            ordinal: ordinal as u64,
            case,
        });
    }

    Ok(candidates)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        let scale = 1.0_f64.max(actual.abs()).max(expected.abs());
        assert!(
            (actual - expected).abs() <= tolerance * scale,
            "actual={actual:.17e}, expected={expected:.17e}, tolerance={tolerance:.3e}"
        );
    }

    #[test]
    fn first_impact_matches_the_closed_form_for_a_released_mass() {
        let case = PointImpactCase {
            initial_height_m: 2.0,
            initial_velocity_m_s: 0.0,
            gravity_m_s2: 9.81,
            restitution: 0.5,
        };
        let result = case.predict().expect("valid impact case");
        assert_close(result.event_time_s, (4.0_f64 / 9.81).sqrt(), 1.0e-14);
        assert_close(
            result.pre_impact_velocity_m_s,
            -(2.0_f64 * 9.81 * 2.0).sqrt(),
            1.0e-14,
        );
        assert_eq!(
            result.post_impact,
            PostImpactMode::Rebound {
                normal_velocity_m_s: -result.pre_impact_velocity_m_s * 0.5,
            }
        );
    }

    #[test]
    fn zero_restitution_is_a_resting_contact_mode_not_a_rebound() {
        let case = PointImpactCase {
            initial_height_m: 1.0,
            initial_velocity_m_s: -0.25,
            gravity_m_s2: 9.81,
            restitution: 0.0,
        };
        assert_eq!(
            case.predict().expect("valid inelastic impact").post_impact,
            PostImpactMode::RestingContact
        );
    }

    #[test]
    fn unit_rescaling_preserves_dimensionless_impact_and_scales_time() {
        let case = PointImpactCase {
            initial_height_m: 1.7,
            initial_velocity_m_s: -0.8,
            gravity_m_s2: 9.81,
            restitution: 0.73,
        };
        let scale_length = 3.25;
        let scale_time = 0.4;
        let original = case.predict().expect("original impact");
        let original_similarity = case.similarity().expect("original similarity");
        let scaled = case
            .rescale_units(scale_length, scale_time)
            .expect("valid coherent unit scaling");
        let scaled_prediction = scaled.predict().expect("scaled impact");
        let scaled_similarity = scaled.similarity().expect("scaled similarity");

        assert_close(
            scaled_prediction.event_time_s,
            scale_time * original.event_time_s,
            1.0e-13,
        );
        assert_close(
            scaled_prediction.pre_impact_velocity_m_s,
            (scale_length / scale_time) * original.pre_impact_velocity_m_s,
            1.0e-13,
        );
        assert_close(
            scaled_similarity.dimensionless_initial_velocity,
            original_similarity.dimensionless_initial_velocity,
            1.0e-13,
        );
        assert_close(
            scaled_similarity.dimensionless_event_time,
            original_similarity.dimensionless_event_time,
            1.0e-13,
        );
    }

    #[test]
    fn generator_is_deterministic_and_includes_restitution_extremes() {
        let first = generate_candidates(0xD1FF_EE71, 128).expect("valid generated corpus");
        let second = generate_candidates(0xD1FF_EE71, 128).expect("same seed");
        assert_eq!(first, second);
        assert_eq!(first[0].case.restitution, 0.0);
        assert_eq!(first[1].case.restitution, 1.0);
        assert!(
            first
                .iter()
                .all(|candidate| candidate.case.validate().is_ok())
        );
    }

    #[test]
    fn generated_oracles_satisfy_the_impact_guard_and_restitution_law() {
        for candidate in generate_candidates(0xC0FF_EE12, 2_048).expect("valid corpus") {
            let case = candidate.case;
            let prediction = case.predict().expect("valid prediction");
            let t = prediction.event_time_s;
            let guard = case.initial_height_m + case.initial_velocity_m_s * t
                - 0.5 * case.gravity_m_s2 * t * t;
            assert_close(guard, 0.0, 5.0e-12);

            let expected_incoming = -(case.initial_velocity_m_s.mul_add(
                case.initial_velocity_m_s,
                2.0 * case.gravity_m_s2 * case.initial_height_m,
            ))
            .sqrt();
            assert_close(
                prediction.pre_impact_velocity_m_s,
                expected_incoming,
                5.0e-12,
            );

            match prediction.post_impact {
                PostImpactMode::RestingContact => assert_eq!(case.restitution, 0.0),
                PostImpactMode::Rebound {
                    normal_velocity_m_s,
                } => {
                    assert!(case.restitution > 0.0);
                    assert_close(
                        normal_velocity_m_s,
                        -case.restitution * prediction.pre_impact_velocity_m_s,
                        1.0e-14,
                    );
                }
            }
        }
    }

    #[test]
    fn generator_enforces_its_declared_count_and_parameter_bounds() {
        assert_eq!(
            generate_candidates(7, MAX_CANDIDATES + 1),
            Err(CaseError::CandidateCountTooLarge)
        );
        for candidate in generate_candidates(9, 4_096).expect("bounded corpus") {
            let case = candidate.case;
            assert!((1.0e-2..=1.0e3).contains(&case.initial_height_m));
            assert!((1.0e-2..=1.0e1).contains(&case.gravity_m_s2));
            assert!((-3.0..=3.0).contains(
                &(case.initial_velocity_m_s / (case.initial_height_m * case.gravity_m_s2).sqrt())
            ));
            assert!((0.0..=1.0).contains(&case.restitution));
        }
    }

    #[test]
    fn invalid_cases_and_invalid_unit_scales_fail_closed() {
        let mut invalid = PointImpactCase {
            initial_height_m: 1.0,
            initial_velocity_m_s: 0.0,
            gravity_m_s2: 9.81,
            restitution: 0.5,
        };
        invalid.initial_height_m = f64::NAN;
        assert_eq!(invalid.validate(), Err(CaseError::NonFiniteInput));

        let valid = PointImpactCase {
            initial_height_m: 1.0,
            initial_velocity_m_s: 0.0,
            gravity_m_s2: 9.81,
            restitution: 0.5,
        };
        assert_eq!(
            valid.rescale_units(1.0, 0.0),
            Err(CaseError::InvalidUnitScale)
        );
    }
}


/// An observed backend result for the first point-plane impact.
///
/// Missing observables remain absent values; they are never silently interpreted as zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactObservation {
    pub event_count: u32,
    pub event_time_s: Option<f64>,
    pub pre_impact_velocity_m_s: Option<f64>,
    pub post_impact: Option<PostImpactMode>,
}

impl ImpactObservation {
    pub fn from_prediction(prediction: ImpactPrediction) -> Self {
        Self {
            event_count: 1,
            event_time_s: Some(prediction.event_time_s),
            pre_impact_velocity_m_s: Some(prediction.pre_impact_velocity_m_s),
            post_impact: Some(prediction.post_impact),
        }
    }
}

/// Absolute-plus-relative comparison tolerances for one-dimensional impact outputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactTolerance {
    pub event_time_abs_s: f64,
    pub event_time_rel: f64,
    pub velocity_abs_m_s: f64,
    pub velocity_rel: f64,
}

impl ImpactTolerance {
    pub const fn strict_default() -> Self {
        Self {
            event_time_abs_s: 1.0e-12,
            event_time_rel: 1.0e-10,
            velocity_abs_m_s: 1.0e-11,
            velocity_rel: 1.0e-10,
        }
    }

    fn validate(self) -> Result<(), CaseError> {
        let values = [
            self.event_time_abs_s,
            self.event_time_rel,
            self.velocity_abs_m_s,
            self.velocity_rel,
        ];
        if values.iter().any(|value| !value.is_finite() || *value < 0.0) {
            return Err(CaseError::InvalidComparisonTolerance);
        }
        Ok(())
    }
}

/// Native discrepancy classes for the first-impact comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImpactDiscrepancy {
    EventCount,
    MissingEventTime,
    NonFiniteEventTime,
    EventTime,
    MissingPreImpactVelocity,
    NonFinitePreImpactVelocity,
    PreImpactVelocity,
    MissingPostImpactOutcome,
    PostImpactMode,
    NonFinitePostImpactVelocity,
    PostImpactVelocity,
}

impl PointImpactCase {
    /// Compare a candidate observation with the independent analytic impact oracle.
    ///
    /// Every discrepancy is returned separately. Event-count mismatch does not
    /// suppress checks of any observables that were actually supplied.
    pub fn compare_observation(
        self,
        observed: ImpactObservation,
        tolerance: ImpactTolerance,
    ) -> Result<Vec<ImpactDiscrepancy>, CaseError> {
        tolerance.validate()?;
        let expected = self.predict()?;
        let mut discrepancies = Vec::new();

        if observed.event_count != 1 {
            discrepancies.push(ImpactDiscrepancy::EventCount);
        }

        match observed.event_time_s {
            None => discrepancies.push(ImpactDiscrepancy::MissingEventTime),
            Some(actual) if !actual.is_finite() => {
                discrepancies.push(ImpactDiscrepancy::NonFiniteEventTime);
            }
            Some(actual) => {
                if !within_absolute_relative(
                    actual,
                    expected.event_time_s,
                    tolerance.event_time_abs_s,
                    tolerance.event_time_rel,
                ) {
                    discrepancies.push(ImpactDiscrepancy::EventTime);
                }
            }
        }

        match observed.pre_impact_velocity_m_s {
            None => discrepancies.push(ImpactDiscrepancy::MissingPreImpactVelocity),
            Some(actual) if !actual.is_finite() => {
                discrepancies.push(ImpactDiscrepancy::NonFinitePreImpactVelocity);
            }
            Some(actual) => {
                if !within_absolute_relative(
                    actual,
                    expected.pre_impact_velocity_m_s,
                    tolerance.velocity_abs_m_s,
                    tolerance.velocity_rel,
                ) {
                    discrepancies.push(ImpactDiscrepancy::PreImpactVelocity);
                }
            }
        }

        match (expected.post_impact, observed.post_impact) {
            (_, None) => discrepancies.push(ImpactDiscrepancy::MissingPostImpactOutcome),
            (PostImpactMode::RestingContact, Some(PostImpactMode::RestingContact)) => {}
            (
                PostImpactMode::Rebound {
                    normal_velocity_m_s: expected_velocity,
                },
                Some(PostImpactMode::Rebound {
                    normal_velocity_m_s: actual_velocity,
                }),
            ) => {
                if !actual_velocity.is_finite() {
                    discrepancies.push(ImpactDiscrepancy::NonFinitePostImpactVelocity);
                } else if !within_absolute_relative(
                    actual_velocity,
                    expected_velocity,
                    tolerance.velocity_abs_m_s,
                    tolerance.velocity_rel,
                ) {
                    discrepancies.push(ImpactDiscrepancy::PostImpactVelocity);
                }
            }
            _ => discrepancies.push(ImpactDiscrepancy::PostImpactMode),
        }

        Ok(discrepancies)
    }
}

fn within_absolute_relative(actual: f64, expected: f64, absolute: f64, relative: f64) -> bool {
    (actual - expected).abs()
        <= absolute + relative * actual.abs().max(expected.abs())
}

/// Maximum number of candidate observations permitted during one minimization.
pub const MAX_MINIMIZATION_ATTEMPTS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinimizationStatus {
    /// No one-coordinate shrink in the declared proposal set preserves the target.
    LocallyMinimal,
    /// The attempt budget was consumed; no minimality claim is made.
    BudgetExhausted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MinimizedImpactCounterexample {
    pub original: PointImpactCase,
    pub minimized: PointImpactCase,
    pub original_discrepancies: Vec<ImpactDiscrepancy>,
    pub remaining_discrepancies: Vec<ImpactDiscrepancy>,
    pub attempts: usize,
    pub accepted_shrinks: usize,
    pub status: MinimizationStatus,
}

/// Deterministic coordinate-wise shrinking for the bounded analytic impact seed.
///
/// The observer is expected to invoke a backend adapter or a test-only injected
/// mutation. The shrinker preserves the first discrepancy class found on the
/// original case. It does not create portable scenario IDs or publish cases.
pub fn minimize_point_impact_counterexample<F>(
    initial: PointImpactCase,
    tolerance: ImpactTolerance,
    max_attempts: usize,
    mut observe: F,
) -> Result<MinimizedImpactCounterexample, CaseError>
where
    F: FnMut(PointImpactCase) -> ImpactObservation,
{
    tolerance.validate()?;
    if max_attempts == 0 || max_attempts > MAX_MINIMIZATION_ATTEMPTS {
        return Err(CaseError::InvalidMinimizationBudget);
    }

    let original_observation = observe(initial);
    let original_discrepancies = initial.compare_observation(original_observation, tolerance)?;
    if original_discrepancies.is_empty() {
        return Err(CaseError::NoCounterexample);
    }

    let mut current = initial;
    let mut attempts = 0;
    let mut accepted_shrinks = 0;
    let mut exhausted = false;

    loop {
        let mut accepted_this_pass = false;
        let proposals = shrink_proposals(current);
        for proposal in proposals {
            if attempts >= max_attempts {
                exhausted = true;
                break;
            }
            attempts += 1;

            if case_complexity(proposal) >= case_complexity(current) - 1.0e-12 {
                continue;
            }
            if proposal.validate().is_err() {
                continue;
            }

            let observation = observe(proposal);
            let discrepancies = proposal.compare_observation(observation, tolerance)?;
            if discrepancies == original_discrepancies {
                current = proposal;
                accepted_shrinks += 1;
                accepted_this_pass = true;
                break;
            }
        }

        if exhausted || !accepted_this_pass {
            break;
        }
    }

    let final_observation = observe(current);
    let remaining_discrepancies = current.compare_observation(final_observation, tolerance)?;
    if remaining_discrepancies != original_discrepancies {
        return Err(CaseError::NoCounterexample);
    }

    Ok(MinimizedImpactCounterexample {
        original: initial,
        minimized: current,
        original_discrepancies,
        remaining_discrepancies,
        attempts,
        accepted_shrinks,
        status: if exhausted {
            MinimizationStatus::BudgetExhausted
        } else {
            MinimizationStatus::LocallyMinimal
        },
    })
}

fn case_complexity(case: PointImpactCase) -> f64 {
    case.initial_height_m.log10().abs()
        + (case.initial_velocity_m_s
            / (case.initial_height_m * case.gravity_m_s2).sqrt())
            .abs()
        + case.gravity_m_s2.log10().abs()
        + (case.restitution - 0.5).abs()
}

fn shrink_proposals(case: PointImpactCase) -> Vec<PointImpactCase> {
    let mut proposals = Vec::with_capacity(12);
    for height in [1.0, 0.1, 10.0] {
        if height != case.initial_height_m {
            proposals.push(PointImpactCase {
                initial_height_m: height,
                ..case
            });
        }
    }
    for velocity in [0.0, case.initial_velocity_m_s * 0.5] {
        if velocity != case.initial_velocity_m_s {
            proposals.push(PointImpactCase {
                initial_velocity_m_s: velocity,
                ..case
            });
        }
    }
    for gravity in [1.0, 0.1, 10.0] {
        if gravity != case.gravity_m_s2 {
            proposals.push(PointImpactCase {
                gravity_m_s2: gravity,
                ..case
            });
        }
    }
    for restitution in [0.5, 0.0, 1.0] {
        if restitution != case.restitution {
            proposals.push(PointImpactCase {
                restitution,
                ..case
            });
        }
    }
    proposals
}

#[cfg(test)]
mod differential_tests {
    use super::*;

    #[derive(Clone, Copy)]
    enum InjectedFault {
        EventTimeScale,
        ReboundSign,
        DuplicateEvent,
        NonFiniteEventTime,
        EventTimeScaleAndDuplicate,
    }

    fn candidate_observation(case: PointImpactCase, fault: InjectedFault) -> ImpactObservation {
        let prediction = case.predict().expect("test cases are valid");
        let mut observation = ImpactObservation::from_prediction(prediction);
        match fault {
            InjectedFault::EventTimeScale => {
                observation.event_time_s = observation.event_time_s.map(|value| value * 1.25);
            }
            InjectedFault::ReboundSign => {
                if let Some(PostImpactMode::Rebound { normal_velocity_m_s }) =
                    observation.post_impact
                {
                    observation.post_impact = Some(PostImpactMode::Rebound {
                        normal_velocity_m_s: -normal_velocity_m_s,
                    });
                }
            }
            InjectedFault::DuplicateEvent => observation.event_count = 2,
            InjectedFault::NonFiniteEventTime => {
                observation.event_time_s = Some(f64::NAN);
            }
            InjectedFault::EventTimeScaleAndDuplicate => {
                observation.event_time_s = observation.event_time_s.map(|value| value * 1.25);
                observation.event_count = 2;
            }
        }
        observation
    }

    fn fixture() -> PointImpactCase {
        PointImpactCase {
            initial_height_m: 5.0,
            initial_velocity_m_s: -2.0,
            gravity_m_s2: 9.81,
            restitution: 0.73,
        }
    }

    #[test]
    fn oracle_observation_is_consistent_and_missing_data_never_becomes_zero() {
        let case = fixture();
        let prediction = case.predict().unwrap();
        let observed = ImpactObservation::from_prediction(prediction);
        assert!(
            case.compare_observation(observed, ImpactTolerance::strict_default())
                .unwrap()
                .is_empty()
        );

        let missing = ImpactObservation {
            event_count: 1,
            event_time_s: None,
            pre_impact_velocity_m_s: None,
            post_impact: None,
        };
        let discrepancies = case
            .compare_observation(missing, ImpactTolerance::strict_default())
            .unwrap();
        assert!(discrepancies.contains(&ImpactDiscrepancy::MissingEventTime));
        assert!(discrepancies.contains(&ImpactDiscrepancy::MissingPreImpactVelocity));
        assert!(discrepancies.contains(&ImpactDiscrepancy::MissingPostImpactOutcome));
    }

    #[test]
    fn fault_injection_sensitivity_detects_each_declared_mutation() {
        let case = fixture();
        let tolerance = ImpactTolerance::strict_default();
        let mutations = [
            (InjectedFault::EventTimeScale, ImpactDiscrepancy::EventTime),
            (InjectedFault::ReboundSign, ImpactDiscrepancy::PostImpactVelocity),
            (InjectedFault::DuplicateEvent, ImpactDiscrepancy::EventCount),
            (InjectedFault::NonFiniteEventTime, ImpactDiscrepancy::NonFiniteEventTime),
        ];
        for (fault, expected) in mutations {
            let observation = candidate_observation(case, fault);
            let discrepancies = case.compare_observation(observation, tolerance).unwrap();
            assert!(
                discrepancies.contains(&expected),
                "fault did not trigger {expected:?}: {discrepancies:?}"
            );
        }
    }

    #[test]
    fn minimizer_preserves_the_same_failure_class_and_replays_final_case() {
        let original = fixture();
        let tolerance = ImpactTolerance::strict_default();
        let result = minimize_point_impact_counterexample(
            original,
            tolerance,
            MAX_MINIMIZATION_ATTEMPTS,
            |case| candidate_observation(case, InjectedFault::ReboundSign),
        )
        .unwrap();

        assert_eq!(
            result.original_discrepancies,
            vec![ImpactDiscrepancy::PostImpactVelocity]
        );
        assert_eq!(result.remaining_discrepancies, result.original_discrepancies);
        assert!(result.accepted_shrinks > 0);
        assert_eq!(result.status, MinimizationStatus::LocallyMinimal);
        assert_eq!(result.minimized.initial_height_m, 1.0);
        assert_eq!(result.minimized.initial_velocity_m_s, 0.0);
        assert_eq!(result.minimized.gravity_m_s2, 1.0);
        assert_eq!(result.minimized.restitution, 0.5);
    }


    #[test]
    fn minimizer_preserves_the_complete_multi_metric_failure_signature() {
        let result = minimize_point_impact_counterexample(
            fixture(),
            ImpactTolerance::strict_default(),
            MAX_MINIMIZATION_ATTEMPTS,
            |case| candidate_observation(case, InjectedFault::EventTimeScaleAndDuplicate),
        )
        .unwrap();
        assert_eq!(
            result.original_discrepancies,
            vec![ImpactDiscrepancy::EventCount, ImpactDiscrepancy::EventTime]
        );
        assert_eq!(result.remaining_discrepancies, result.original_discrepancies);
        assert_eq!(result.status, MinimizationStatus::LocallyMinimal);
    }

    #[test]
    fn minimization_is_deterministic_for_the_same_seeded_failure() {
        let original = fixture();
        let tolerance = ImpactTolerance::strict_default();
        let first = minimize_point_impact_counterexample(
            original,
            tolerance,
            MAX_MINIMIZATION_ATTEMPTS,
            |case| candidate_observation(case, InjectedFault::EventTimeScale),
        )
        .unwrap();
        let second = minimize_point_impact_counterexample(
            original,
            tolerance,
            MAX_MINIMIZATION_ATTEMPTS,
            |case| candidate_observation(case, InjectedFault::EventTimeScale),
        )
        .unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn minimization_budget_exhaustion_is_explicit() {
        let result = minimize_point_impact_counterexample(
            fixture(),
            ImpactTolerance::strict_default(),
            1,
            |case| candidate_observation(case, InjectedFault::EventTimeScale),
        )
        .unwrap();
        assert_eq!(result.status, MinimizationStatus::BudgetExhausted);
        assert_eq!(result.remaining_discrepancies, result.original_discrepancies);
    }

    #[test]
    fn invalid_tolerances_and_empty_failure_inputs_are_rejected() {
        let invalid_tolerance = ImpactTolerance {
            event_time_abs_s: -1.0,
            ..ImpactTolerance::strict_default()
        };
        let case = fixture();
        let observed = ImpactObservation::from_prediction(case.predict().unwrap());
        assert_eq!(
            case.compare_observation(observed, invalid_tolerance),
            Err(CaseError::InvalidComparisonTolerance)
        );
        assert_eq!(
            minimize_point_impact_counterexample(
                case,
                ImpactTolerance::strict_default(),
                0,
                |_| observed
            ),
            Err(CaseError::InvalidMinimizationBudget)
        );
        assert_eq!(
            minimize_point_impact_counterexample(
                case,
                ImpactTolerance::strict_default(),
                10,
                |_| observed
            ),
            Err(CaseError::NoCounterexample)
        );
    }
}
