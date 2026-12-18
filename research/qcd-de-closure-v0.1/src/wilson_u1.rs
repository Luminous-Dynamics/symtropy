//! Exact finite-volume benchmark for two-dimensional lattice U(1) Wilson theory.
//!
//! Bonati & Rossi, Phys. Rev. D 99, 054503 (2019), arXiv:1901.09830,
//! Eq. (40), give the finite-lattice U(1) partition function
//!
//!     Z(theta) = sum_{n in Z} [ I_{n + theta/(2 pi)}(2 beta) ]^P,
//!
//! where I_nu(x) = (1/2 pi) integral_{-pi}^{pi}
//! exp(i nu phi + x cos(phi)) d phi.
//!
//! This module evaluates that formula and its theta derivatives using
//! deterministic composite Simpson quadrature and an explicit Fourier-mode
//! cutoff. It is a numerical exact-formula oracle, not a Monte Carlo sampler.
//!
//! The finite-lattice Wilson model is separate from the continuum heat-kernel
//! sector model implemented in topology.rs. The two are compared only in the
//! controlled large-beta / continuum regime.

use std::error::Error as StdError;
use std::f64::consts::PI;
use std::fmt;

const TAU: f64 = 2.0 * PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WilsonU1Error {
    InvalidBeta,
    InvalidPlaquetteCount,
    InvalidFourierCutoff,
    InvalidQuadrature,
    NonFiniteEvaluation,
    NonPositivePartition,
}

impl fmt::Display for WilsonU1Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBeta => write!(f, "Wilson beta must be positive and finite"),
            Self::InvalidPlaquetteCount => write!(f, "plaquette count must be positive and fit the exponent type"),
            Self::InvalidFourierCutoff => write!(f, "Fourier mode cutoff must be positive"),
            Self::InvalidQuadrature => write!(f, "Simpson interval count must be even and at least 512"),
            Self::NonFiniteEvaluation => write!(f, "Wilson U(1) quadrature produced a non-finite value"),
            Self::NonPositivePartition => write!(f, "Wilson U(1) finite-volume partition function is not positive"),
        }
    }
}

impl StdError for WilsonU1Error {}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PlaquetteCoefficient {
    /// I_n(2 beta) / I_0(2 beta)
    ratio: f64,
    /// (d/d theta) I_{n + theta/(2 pi)}(2 beta) / I_0 at theta=0
    first_theta_ratio: f64,
    /// (d^2/d theta^2) I_{n + theta/(2 pi)}(2 beta) / I_0 at theta=0
    second_theta_ratio: f64,
}

fn simpson_coefficient(index: usize, intervals: usize) -> f64 {
    if index == 0 || index == intervals {
        1.0
    } else if index % 2 == 0 {
        2.0
    } else {
        4.0
    }
}

/// Evaluate I_nu(2 beta) / I_0(2 beta) and its first two theta derivatives.
///
/// A common exp(-2 beta) factor is removed from numerator and denominator
/// before integration, preventing overflow without changing any ratio.
fn integrate_mode(
    beta: f64,
    nu: f64,
    intervals: usize,
) -> Result<PlaquetteCoefficient, WilsonU1Error> {
    let mut value = 0.0_f64;
    let mut first_theta = 0.0_f64;
    let mut second_theta = 0.0_f64;
    let normalization = 1.0 / (3.0 * intervals as f64);
    let step = TAU / intervals as f64;
    let x = 2.0 * beta;

    for index in 0..=intervals {
        let phi = -PI + index as f64 * step;
        let weight = normalization * simpson_coefficient(index, intervals);
        let exponential = (x * (phi.cos() - 1.0)).exp();
        let phase = nu * phi;
        let cosine = phase.cos();
        let sine = phase.sin();
        let common = weight * exponential;

        value += common * cosine;
        first_theta -= common * phi * sine / TAU;
        second_theta -= common * phi * phi * cosine / (TAU * TAU);
    }

    let result = PlaquetteCoefficient {
        ratio: value,
        first_theta_ratio: first_theta,
        second_theta_ratio: second_theta,
    };
    if [
        result.ratio,
        result.first_theta_ratio,
        result.second_theta_ratio,
    ]
    .iter()
    .all(|x| x.is_finite())
    {
        Ok(result)
    } else {
        Err(WilsonU1Error::NonFiniteEvaluation)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WilsonU1FiniteLattice {
    beta: f64,
    plaquettes: usize,
    max_fourier_mode: usize,
    simpson_intervals: usize,
    base_integral: f64,
    positive_modes: Vec<PlaquetteCoefficient>,
}

impl WilsonU1FiniteLattice {
    /// Construct the finite-volume U(1) Wilson benchmark.
    ///
    /// max_fourier_mode truncates the infinite representation sum to
    /// n=-N,...,+N. Increase it until observables are stable at the required
    /// precision. simpson_intervals is the even composite-Simpson grid used
    /// for the one-plaquette character integral.
    pub fn new(
        beta: f64,
        plaquettes: usize,
        max_fourier_mode: usize,
        simpson_intervals: usize,
    ) -> Result<Self, WilsonU1Error> {
        if !beta.is_finite() || beta <= 0.0 {
            return Err(WilsonU1Error::InvalidBeta);
        }
        if plaquettes == 0 || plaquettes > i32::MAX as usize {
            return Err(WilsonU1Error::InvalidPlaquetteCount);
        }
        if max_fourier_mode == 0 {
            return Err(WilsonU1Error::InvalidFourierCutoff);
        }
        if simpson_intervals < 512 || simpson_intervals % 2 != 0 {
            return Err(WilsonU1Error::InvalidQuadrature);
        }

        let base = integrate_mode(beta, 0.0, simpson_intervals)?.ratio;
        if !base.is_finite() || base <= 0.0 {
            return Err(WilsonU1Error::NonPositivePartition);
        }

        let mut positive_modes = Vec::with_capacity(max_fourier_mode + 1);
        for mode in 0..=max_fourier_mode {
            let mut coefficient =
                integrate_mode(beta, mode as f64, simpson_intervals)?;
            coefficient.ratio /= base;
            coefficient.first_theta_ratio /= base;
            coefficient.second_theta_ratio /= base;
            if coefficient.ratio <= 0.0
                || !coefficient.ratio.is_finite()
                || !coefficient.first_theta_ratio.is_finite()
                || !coefficient.second_theta_ratio.is_finite()
            {
                return Err(WilsonU1Error::NonFiniteEvaluation);
            }
            positive_modes.push(coefficient);
        }

        Ok(Self {
            beta,
            plaquettes,
            max_fourier_mode,
            simpson_intervals,
            base_integral: base,
            positive_modes,
        })
    }

    pub fn beta(&self) -> f64 {
        self.beta
    }

    pub fn plaquettes(&self) -> usize {
        self.plaquettes
    }

    pub fn max_fourier_mode(&self) -> usize {
        self.max_fourier_mode
    }

    pub fn simpson_intervals(&self) -> usize {
        self.simpson_intervals
    }

    /// Return Z(theta) / I_0(2 beta)^P using the finite Fourier cutoff.
    pub fn partition_ratio(&self, theta: f64) -> Result<f64, WilsonU1Error> {
        if !theta.is_finite() {
            return Err(WilsonU1Error::NonFiniteEvaluation);
        }
        let alpha = theta / TAU;
        let exponent = self.plaquettes as i32;
        let mut partition = 0.0_f64;

        for mode in -(self.max_fourier_mode as i64)..=(self.max_fourier_mode as i64) {
            let nu = mode as f64 + alpha;
            let coefficient =
                integrate_mode(self.beta, nu, self.simpson_intervals)?;
            let ratio = coefficient.ratio / self.base_integral;
            partition += ratio.powi(exponent);
        }

        if partition.is_finite() && partition > 0.0 {
            Ok(partition)
        } else {
            Err(WilsonU1Error::NonPositivePartition)
        }
    }

    /// Finite-lattice susceptibility per plaquette:
    /// chi_t = -1/P * d^2 ln Z(theta)/d theta^2 at theta=0.
    ///
    /// CP symmetry pairs n and -n, so the first derivative of the total
    /// partition function vanishes. The second derivative then reduces to
    /// -sum_n w_n [A_n''/A_n + (P-1)(A_n'/A_n)^2].
    pub fn topological_susceptibility(&self) -> Result<f64, WilsonU1Error> {
        let exponent = self.plaquettes as i32;
        let mut normalization = 1.0_f64;
        let mut weighted_second = self.positive_modes[0].second_theta_ratio;
        let mut weighted_first_squared = 0.0_f64;

        for coefficient in self.positive_modes.iter().skip(1) {
            let weight = coefficient.ratio.powi(exponent);
            let first_log_derivative =
                coefficient.first_theta_ratio / coefficient.ratio;
            let second_log_derivative =
                coefficient.second_theta_ratio / coefficient.ratio;

            normalization += 2.0 * weight;
            weighted_second += 2.0 * weight * second_log_derivative;
            weighted_first_squared +=
                2.0 * weight * first_log_derivative.powi(2);
        }

        let susceptibility = -(weighted_second / normalization)
            - (self.plaquettes.saturating_sub(1) as f64)
                * weighted_first_squared
                / normalization;

        if susceptibility.is_finite() {
            Ok(susceptibility)
        } else {
            Err(WilsonU1Error::NonFiniteEvaluation)
        }
    }

    /// Infinite-volume limit at fixed lattice coupling:
    /// chi_t(infinity) = -I''_0(2 beta) / I_0(2 beta).
    pub fn infinite_volume_susceptibility(&self) -> Result<f64, WilsonU1Error> {
        let coefficient = self.positive_modes[0];
        let susceptibility =
            -coefficient.second_theta_ratio / coefficient.ratio;
        if susceptibility.is_finite() && susceptibility >= 0.0 {
            Ok(susceptibility)
        } else {
            Err(WilsonU1Error::NonFiniteEvaluation)
        }
    }

    /// Large-beta continuum asymptote in these Wilson conventions:
    /// chi_t(infinity) ~ 1 / (8 pi^2 beta).
    pub fn continuum_asymptotic_susceptibility(&self) -> f64 {
        1.0 / (8.0 * PI.powi(2) * self.beta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(beta: f64, plaquettes: usize) -> WilsonU1FiniteLattice {
        WilsonU1FiniteLattice::new(beta, plaquettes, 28, 4096).unwrap()
    }

    #[test]
    fn theta_zero_partition_is_normalized_to_the_plaquette_reference() {
        let model = model(2.5, 16);
        let theta_zero = model.partition_ratio(0.0).unwrap();
        let expected = 1.0
            + 2.0
                * model
                    .positive_modes
                    .iter()
                    .skip(1)
                    .map(|coefficient| coefficient.ratio.powi(16))
                    .sum::<f64>();
        assert!((theta_zero - expected).abs() < 1.0e-12);
    }

    #[test]
    fn theta_partition_is_cp_even_and_periodic() {
        let model = model(2.5, 16);
        let theta = 0.37;
        let positive = model.partition_ratio(theta).unwrap();
        let negative = model.partition_ratio(-theta).unwrap();
        let shifted = model.partition_ratio(theta + TAU).unwrap();

        assert!((positive - negative).abs() < 1.0e-9);
        assert!((positive - shifted).abs() < 1.0e-8);
    }

    #[test]
    fn one_plaquette_topological_susceptibility_vanishes() {
        let model = model(2.5, 1);
        assert!(model.topological_susceptibility().unwrap().abs() < 1.0e-8);
    }

    #[test]
    fn finite_volume_susceptibility_converges_to_single_plaquette_limit() {
        let beta = 2.5;
        let infinite = model(beta, 512)
            .infinite_volume_susceptibility()
            .unwrap();
        let p16 = model(beta, 16).topological_susceptibility().unwrap();
        let p64 = model(beta, 64).topological_susceptibility().unwrap();
        let p128 = model(beta, 128).topological_susceptibility().unwrap();

        assert!((p16 - infinite).abs() > (p64 - infinite).abs());
        assert!((p64 - infinite).abs() > (p128 - infinite).abs());
        assert!((p128 - infinite).abs() < 2.0e-4);
    }

    #[test]
    fn large_beta_infinite_volume_limit_matches_continuum_asymptote() {
        let model = model(80.0, 128);
        let measured = model.infinite_volume_susceptibility().unwrap();
        let continuum = model.continuum_asymptotic_susceptibility();
        let relative_error = (measured / continuum - 1.0).abs();
        assert!(relative_error < 0.004, "relative error={relative_error}");
    }

    #[test]
    fn higher_fourier_cutoff_stabilizes_susceptibility() {
        let low = WilsonU1FiniteLattice::new(2.5, 32, 16, 4096).unwrap();
        let high = WilsonU1FiniteLattice::new(2.5, 32, 28, 4096).unwrap();
        assert!(
            (low.topological_susceptibility().unwrap()
                - high.topological_susceptibility().unwrap())
            .abs()
                < 1.0e-9
        );
    }

    #[test]
    fn finer_quadrature_stabilizes_susceptibility() {
        let coarse = WilsonU1FiniteLattice::new(2.5, 32, 28, 2048).unwrap();
        let fine = WilsonU1FiniteLattice::new(2.5, 32, 28, 8192).unwrap();
        assert!(
            (coarse.topological_susceptibility().unwrap()
                - fine.topological_susceptibility().unwrap())
            .abs()
                < 1.0e-10
        );
    }

    #[test]
    fn invalid_wilson_parameters_fail_closed() {
        assert_eq!(
            WilsonU1FiniteLattice::new(0.0, 16, 8, 1024).unwrap_err(),
            WilsonU1Error::InvalidBeta
        );
        assert_eq!(
            WilsonU1FiniteLattice::new(2.0, 16, 8, 511).unwrap_err(),
            WilsonU1Error::InvalidQuadrature
        );
        assert_eq!(
            WilsonU1FiniteLattice::new(2.0, 16, 0, 1024).unwrap_err(),
            WilsonU1Error::InvalidFourierCutoff
        );
    }
}
