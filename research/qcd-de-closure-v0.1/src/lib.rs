//! Independent background-equation oracle for the QCD-topological dark-energy model.
//!
//! This crate implements the published phenomenological FLRW closure:
//!   H^2 = H_std^2 + H_bar H beta(z)
//! and its logistic activation beta(z). It is a transparent equation-level
//! comparator, not a derivation of the QCD vacuum term, a Boltzmann solver,
//! an observational likelihood, or evidence that QCD causes dark energy.

use std::error::Error as StdError;
use std::fmt;

const MPC_METRES: f64 = 3.085_677_581_491_367e22;
const HBAR_GEV_SECONDS: f64 = 6.582_119_569e-25;
const REDUCED_PLANCK_GEV: f64 = 2.435_000_0e18;

pub mod topology;
pub mod wilson_u1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parameters {
    pub h0_km_s_mpc: f64,
    pub omega_m: f64,
    pub omega_r: f64,
    pub z_q: f64,
    pub delta_z_q: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackgroundPoint {
    pub redshift: f64,
    pub beta: f64,
    pub h_over_h0: f64,
    pub h_bar_over_h0: f64,
    /// rho_DE divided by today's critical density.
    pub rho_de_over_critical0: f64,
    /// rho_DE divided by the critical density at this redshift.
    pub omega_de: f64,
    /// Effective pressure/rho for the background component.
    pub w_de: f64,
    /// |dot(H)| / (H_bar H); the paper requires this to be much smaller than one
    /// for the unsuppressed rho_DE proportional to H approximation.
    pub adiabatic_ratio: f64,
    /// d beta / dz.
    pub beta_prime: f64,
    /// d(H/H0) / dz.
    pub e_prime: f64,
    /// Effective pressure divided by today's critical density.
    pub pressure_de_over_critical0: f64,
    /// Dimensionless continuity-equation residual.
    pub conservation_residual: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModelError {
    InvalidH0,
    InvalidMatterDensity,
    InvalidRadiationDensity,
    InvalidTransition,
    InvalidRedshift,
    NonFinite,
    InvalidQcdScale,
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidH0 => write!(f, "H0 must be positive and finite"),
            Self::InvalidMatterDensity => write!(f, "Omega_m must be positive and below one"),
            Self::InvalidRadiationDensity => write!(f, "Omega_r must be non-negative and finite"),
            Self::InvalidTransition => write!(f, "z_q and delta_z_q are outside the supported finite domain"),
            Self::InvalidRedshift => write!(f, "redshift must be finite and greater than -1"),
            Self::NonFinite => write!(f, "model evaluation produced a non-finite value"),
            Self::InvalidQcdScale => write!(f, "Lambda_QCD must be positive and finite"),
        }
    }
}

impl StdError for ModelError {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QcdDarkEnergyModel {
    parameters: Parameters,
    a_q: f64,
    beta0: f64,
    h_bar_over_h0: f64,
}

impl QcdDarkEnergyModel {
    pub fn new(parameters: Parameters) -> Result<Self, ModelError> {
        if !parameters.h0_km_s_mpc.is_finite() || parameters.h0_km_s_mpc <= 0.0 {
            return Err(ModelError::InvalidH0);
        }
        if !parameters.omega_m.is_finite()
            || parameters.omega_m <= 0.0
            || parameters.omega_m >= 1.0
        {
            return Err(ModelError::InvalidMatterDensity);
        }
        if !parameters.omega_r.is_finite()
            || parameters.omega_r < 0.0
            || parameters.omega_m + parameters.omega_r >= 1.0
        {
            return Err(ModelError::InvalidRadiationDensity);
        }
        if !parameters.z_q.is_finite()
            || !parameters.delta_z_q.is_finite()
            || parameters.delta_z_q <= 0.0
            || parameters.z_q < -0.99
            || parameters.z_q > 20.0
            || parameters.delta_z_q > 20.0
        {
            return Err(ModelError::InvalidTransition);
        }

        // Normalize the logistic switch so beta(z=-1) = 1 exactly.
        let exponent_at_ds = (-1.0 - parameters.z_q) / parameters.delta_z_q;
        let a_q = 1.0 + exponent_at_ds.exp();
        if !a_q.is_finite() || a_q <= 1.0 {
            return Err(ModelError::NonFinite);
        }

        let beta0 = Self::beta_for(parameters, a_q, 0.0)?;
        let h_bar_over_h0 =
            (1.0 - parameters.omega_m - parameters.omega_r) / beta0;
        if !beta0.is_finite() || beta0 <= 0.0
            || !h_bar_over_h0.is_finite() || h_bar_over_h0 <= 0.0
        {
            return Err(ModelError::NonFinite);
        }

        Ok(Self {
            parameters,
            a_q,
            beta0,
            h_bar_over_h0,
        })
    }

    fn beta_for(
        parameters: Parameters,
        a_q: f64,
        redshift: f64,
    ) -> Result<f64, ModelError> {
        let x = (redshift - parameters.z_q) / parameters.delta_z_q;

        // Stable logistic evaluation avoids overflowing exp(x) at early times.
        let logistic = if x >= 0.0 {
            let e = (-x).exp();
            e / (1.0 + e)
        } else {
            1.0 / (1.0 + x.exp())
        };
        let beta = a_q * logistic;
        if beta.is_finite() && (0.0..=1.0 + 1.0e-12).contains(&beta) {
            Ok(beta.min(1.0))
        } else {
            Err(ModelError::NonFinite)
        }
    }

    pub fn parameters(&self) -> Parameters {
        self.parameters
    }

    pub fn normalization_a_q(&self) -> f64 {
        self.a_q
    }

    pub fn beta_today(&self) -> f64 {
        self.beta0
    }

    pub fn h_bar_km_s_mpc(&self) -> f64 {
        self.h_bar_over_h0 * self.parameters.h0_km_s_mpc
    }

    pub fn beta(&self, redshift: f64) -> Result<f64, ModelError> {
        if !redshift.is_finite() || redshift <= -1.0 {
            return Err(ModelError::InvalidRedshift);
        }
        Self::beta_for(self.parameters, self.a_q, redshift)
    }

    pub fn beta_prime(&self, redshift: f64) -> Result<f64, ModelError> {
        let beta = self.beta(redshift)?;
        let derivative =
            -beta * (1.0 - beta / self.a_q) / self.parameters.delta_z_q;
        if derivative.is_finite() {
            Ok(derivative)
        } else {
            Err(ModelError::NonFinite)
        }
    }

    pub fn evaluate(&self, redshift: f64) -> Result<BackgroundPoint, ModelError> {
        if !redshift.is_finite() || redshift <= -1.0 {
            return Err(ModelError::InvalidRedshift);
        }

        let one_plus_z = 1.0 + redshift;
        let beta = self.beta(redshift)?;
        let beta_prime = self.beta_prime(redshift)?;
        let q = self.h_bar_over_h0;

        let matter = self.parameters.omega_m * one_plus_z.powi(3);
        let radiation = self.parameters.omega_r * one_plus_z.powi(4);
        let standard_e2 = matter + radiation;
        let standard_e2_prime =
            3.0 * self.parameters.omega_m * one_plus_z.powi(2)
                + 4.0 * self.parameters.omega_r * one_plus_z.powi(3);

        // Positive root of E^2 = E_std^2 + q E beta.
        let s = 0.5 * q * beta;
        let root = (s * s + standard_e2).sqrt();
        let e = s + root;
        let s_prime = 0.5 * q * beta_prime;
        let e_prime = s_prime
            + (s * s_prime + 0.5 * standard_e2_prime) / root;

        // rho_DE/rho_crit,0 = q E beta.
        let rho_de = q * e * beta;
        let omega_de = q * beta / e;

        // dot(H)/H0^2 = -(1+z) E E'.
        let dot_h_norm = -one_plus_z * e * e_prime;

        // From 2 dot(H) + 3 H^2 = -8 pi G (P_matter + P_radiation + P_DE).
        let pressure_de =
            -(2.0 * dot_h_norm + 3.0 * e * e) / 3.0 - radiation / 3.0;
        let w_de = pressure_de / rho_de;

        let adiabatic_ratio = dot_h_norm.abs() / (q * e);

        // For a separately conserved effective component:
        // d(rho_DE)/dz = 3 (rho_DE + p_DE)/(1+z).
        let rho_de_prime = q * (e_prime * beta + e * beta_prime);
        let expected_rho_de_prime =
            3.0 * (rho_de + pressure_de) / one_plus_z;
        let conservation_residual =
            rho_de_prime - expected_rho_de_prime;

        let values = [
            beta,
            e,
            e_prime,
            rho_de,
            omega_de,
            w_de,
            adiabatic_ratio,
            pressure_de,
            conservation_residual,
        ];
        if values.iter().any(|value| !value.is_finite()) {
            return Err(ModelError::NonFinite);
        }

        Ok(BackgroundPoint {
            redshift,
            beta,
            h_over_h0: e,
            h_bar_over_h0: q,
            rho_de_over_critical0: rho_de,
            omega_de,
            w_de,
            adiabatic_ratio,
            beta_prime,
            e_prime,
            pressure_de_over_critical0: pressure_de,
            conservation_residual,
        })
    }

    /// Inferred c_H from H_bar = c_H Lambda_QCD^3 / (3 Mbar_Pl^2).
    ///
    /// This is a dimensional matching of the phenomenological background
    /// parameter, not a first-principles prediction of c_H.
    pub fn inferred_c_h(&self, lambda_qcd_gev: f64) -> Result<f64, ModelError> {
        if !lambda_qcd_gev.is_finite() || lambda_qcd_gev <= 0.0 {
            return Err(ModelError::InvalidQcdScale);
        }
        let h_bar_per_second =
            self.h_bar_km_s_mpc() * 1_000.0 / MPC_METRES;
        let h_bar_gev = h_bar_per_second * HBAR_GEV_SECONDS;
        let coefficient =
            3.0 * REDUCED_PLANCK_GEV.powi(2) * h_bar_gev
                / lambda_qcd_gev.powi(3);
        if coefficient.is_finite() && coefficient > 0.0 {
            Ok(coefficient)
        } else {
            Err(ModelError::NonFinite)
        }
    }

    /// Returns the dimensionless closure residual at z=0.
    pub fn present_hubble_closure_residual(&self) -> Result<f64, ModelError> {
        let point = self.evaluate(0.0)?;
        Ok(point.h_over_h0 - 1.0)
    }

    /// Analytic derivative of the background Hubble function is checked
    /// against a symmetric finite difference, independently of the pressure.
    pub fn finite_difference_e_prime(
        &self,
        redshift: f64,
        step: f64,
    ) -> Result<f64, ModelError> {
        if !step.is_finite() || step <= 0.0 || redshift - step <= -1.0 {
            return Err(ModelError::InvalidRedshift);
        }
        let plus = self.evaluate(redshift + step)?.h_over_h0;
        let minus = self.evaluate(redshift - step)?.h_over_h0;
        Ok((plus - minus) / (2.0 * step))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fiducial() -> QcdDarkEnergyModel {
        QcdDarkEnergyModel::new(Parameters {
            h0_km_s_mpc: 67.75,
            omega_m: 0.30,
            omega_r: 9.0e-5,
            z_q: 1.0,
            delta_z_q: 1.0,
        })
        .unwrap()
    }


    #[test]
    fn fiducial_background_values_are_reproducible() {
        let model = fiducial();
        let point = model.evaluate(0.0).unwrap();
        assert!((model.beta_today() - 0.829_996_598_4).abs() < 1.0e-10);
        assert!((model.h_bar_over_h0 - 0.843_268_516_2).abs() < 1.0e-10);
        assert!((model.h_bar_km_s_mpc() - 57.131_441_97).abs() < 1.0e-7);
        assert!((point.w_de - (-0.907_063_573_2)).abs() < 1.0e-9);
        assert!((point.adiabatic_ratio - 0.649_556_684_7).abs() < 1.0e-9);
    }

    #[test]
    fn normalization_is_exact_at_the_de_sitter_boundary() {
        let model = fiducial();
        assert!((QcdDarkEnergyModel::beta_for(model.parameters, model.a_q, -1.0).unwrap() - 1.0).abs() < 1.0e-14);
    }

    #[test]
    fn present_hubble_closure_recovers_h0() {
        let model = fiducial();
        assert!(model.present_hubble_closure_residual().unwrap().abs() < 2.0e-14);
    }

    #[test]
    fn de_sitter_limit_recovers_h_bar() {
        let model = fiducial();
        let point = model.evaluate(-1.0 + 1.0e-9).unwrap();
        assert!((point.h_over_h0 - model.h_bar_over_h0).abs() < 1.0e-6);
        assert!((point.w_de + 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn activation_is_monotone_and_bounded() {
        let model = fiducial();
        let values: Vec<f64> = [-0.9, -0.5, 0.0, 0.5, 1.0, 2.0, 10.0]
            .into_iter()
            .map(|z| model.beta(z).unwrap())
            .collect();
        assert!(values.iter().all(|x| *x > 0.0 && *x <= 1.0));
        assert!(values.windows(2).all(|w| w[0] > w[1]));
    }

    #[test]
    fn activation_is_suppressed_in_the_early_universe() {
        let model = fiducial();
        assert!(model.beta(100.0).unwrap() < 1.0e-40);
    }

    #[test]
    fn analytic_hubble_derivative_matches_finite_difference() {
        let model = fiducial();
        for z in [-0.5, 0.0, 0.3, 1.0, 3.0] {
            let point = model.evaluate(z).unwrap();
            let finite_difference = model.finite_difference_e_prime(z, 1.0e-5).unwrap();
            assert!(
                (point.e_prime - finite_difference).abs() < 2.0e-8,
                "z={z}, analytic={}, finite_difference={finite_difference}",
                point.e_prime
            );
        }
    }

    #[test]
    fn first_friedmann_equation_is_closed_at_every_sampled_redshift() {
        let model = fiducial();
        for z in [-0.9, -0.5, 0.0, 0.5, 1.0, 3.0, 10.0] {
            let p = model.evaluate(z).unwrap();
            let one_plus_z = 1.0 + z;
            let standard = model.parameters.omega_m * one_plus_z.powi(3)
                + model.parameters.omega_r * one_plus_z.powi(4);
            let rhs = standard + p.h_bar_over_h0 * p.h_over_h0 * p.beta;
            assert!((p.h_over_h0.powi(2) - rhs).abs() < 2.0e-12);
        }
    }

    #[test]
    fn effective_dark_energy_satisfies_its_continuity_identity() {
        let model = fiducial();
        for z in [-0.9, -0.5, 0.0, 0.5, 1.0, 3.0, 10.0] {
            let p = model.evaluate(z).unwrap();
            assert!(
                p.conservation_residual.abs() < 2.0e-11,
                "z={z}, residual={}",
                p.conservation_residual
            );
        }
    }

    #[test]
    fn adiabatic_criterion_is_reported_not_assumed() {
        let model = fiducial();
        let today = model.evaluate(0.0).unwrap();
        let early = model.evaluate(3.0).unwrap();
        let future = model.evaluate(-0.9).unwrap();
        assert!(today.adiabatic_ratio.is_finite());
        assert!(early.adiabatic_ratio > today.adiabatic_ratio);
        assert!(future.adiabatic_ratio < today.adiabatic_ratio);
    }

    #[test]
    fn qcd_coefficient_matching_is_finite_and_scale_sensitive() {
        let model = fiducial();
        let at_100_mev = model.inferred_c_h(0.100).unwrap();
        let at_170_mev = model.inferred_c_h(0.170).unwrap();
        assert!(at_100_mev.is_finite() && at_100_mev > 0.0);
        assert!(at_170_mev < at_100_mev);
        let expected_ratio = (0.100_f64 / 0.170).powi(3);
        assert!((at_170_mev / at_100_mev - expected_ratio).abs() < 1.0e-14);
    }

    #[test]
    fn invalid_parameters_fail_closed() {
        let mut p = fiducial().parameters;
        p.delta_z_q = 0.0;
        assert_eq!(QcdDarkEnergyModel::new(p).unwrap_err(), ModelError::InvalidTransition);

        p = fiducial().parameters;
        p.omega_m = 1.2;
        assert_eq!(QcdDarkEnergyModel::new(p).unwrap_err(), ModelError::InvalidMatterDensity);
    }

    #[test]
    fn invalid_redshift_and_qcd_scale_fail_closed() {
        let model = fiducial();
        assert_eq!(model.evaluate(-1.0).unwrap_err(), ModelError::InvalidRedshift);
        assert_eq!(model.inferred_c_h(0.0).unwrap_err(), ModelError::InvalidQcdScale);
    }

    #[test]
    fn density_and_pressure_are_finite_on_the_test_grid() {
        let model = fiducial();
        for i in 0..200 {
            let z = -0.99 + i as f64 * 0.08;
            let p = model.evaluate(z).unwrap();
            assert!(p.rho_de_over_critical0.is_finite());
            assert!(p.pressure_de_over_critical0.is_finite());
            assert!(p.w_de.is_finite());
        }
    }
}
