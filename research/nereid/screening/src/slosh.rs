//! Single-mode equivalent ballonet slosh oscillator.
//!
//! This is a calibration-ready linear modal building block, not a CFD/VOF
//! model, full multi-ballonet model, or flight-dynamics controller.

use crate::ModelError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallonetSloshMode {
    /// Effective modal mass participating in this slosh mode (kg).
    pub effective_mass_kg: f64,
    /// Equivalent modal viscous damping (N s / m).
    pub damping_n_s_per_m: f64,
    /// Equivalent modal stiffness (N / m).
    pub stiffness_n_per_m: f64,
    /// Generalized displacement relative to equilibrium (m).
    pub displacement_m: f64,
    /// Generalized modal velocity (m/s).
    pub velocity_m_s: f64,
}

impl BallonetSloshMode {
    pub fn natural_frequency_rad_s(&self) -> Result<f64, ModelError> {
        validate_mode(self)?;
        let omega = (self.stiffness_n_per_m / self.effective_mass_kg).sqrt();
        if !omega.is_finite() || omega <= 0.0 {
            return Err(ModelError::NonPhysical("invalid slosh natural frequency"));
        }
        Ok(omega)
    }

    pub fn stored_energy_j(&self) -> Result<f64, ModelError> {
        validate_mode(self)?;
        let energy = 0.5 * self.effective_mass_kg * self.velocity_m_s.powi(2)
            + 0.5 * self.stiffness_n_per_m * self.displacement_m.powi(2);
        if !energy.is_finite() {
            return Err(ModelError::NonFinite("slosh modal energy"));
        }
        Ok(energy)
    }
}

fn validate_mode(mode: &BallonetSloshMode) -> Result<(), ModelError> {
    for (value, label) in [
        (mode.effective_mass_kg, "slosh effective mass"),
        (mode.stiffness_n_per_m, "slosh stiffness"),
    ] {
        if !value.is_finite() { return Err(ModelError::NonFinite(label)); }
        if value <= 0.0 { return Err(ModelError::NonPositive(label)); }
    }
    for (value, label) in [
        (mode.damping_n_s_per_m, "slosh damping"),
        (mode.displacement_m, "slosh displacement"),
        (mode.velocity_m_s, "slosh velocity"),
    ] {
        if !value.is_finite() { return Err(ModelError::NonFinite(label)); }
    }
    if mode.damping_n_s_per_m < 0.0 {
        return Err(ModelError::OutOfRange("negative slosh damping"));
    }
    Ok(())
}

fn derivative(
    x: f64, v: f64, mass: f64, damping: f64, stiffness: f64, base_accel: f64,
) -> (f64, f64) {
    (v, -(damping * v + stiffness * x) / mass - base_accel)
}

/// Advance one equivalent linear slosh mode under constant base acceleration.
/// RK4 uses 50 substeps per undamped natural period. Modal parameters need calibration.
/// This does not model nonlinear free-surface motion, compartment coupling, gas flow,
/// moving interfaces or coupling into an airship 6-DOF model.
pub fn step_ballonet_slosh_mode(
    mode: &mut BallonetSloshMode,
    base_acceleration_m_s2: f64,
    duration_s: f64,
) -> Result<f64, ModelError> {
    validate_mode(mode)?;
    if !base_acceleration_m_s2.is_finite() {
        return Err(ModelError::NonFinite("base_acceleration_m_s2"));
    }
    if !duration_s.is_finite() || duration_s <= 0.0 {
        return Err(ModelError::OutOfRange("duration_s must be finite and positive"));
    }

    let mass = mode.effective_mass_kg;
    let damping = mode.damping_n_s_per_m;
    let stiffness = mode.stiffness_n_per_m;
    let omega_n = mode.natural_frequency_rad_s()?;
    let natural_period = std::f64::consts::TAU / omega_n;
    if !natural_period.is_finite() || natural_period <= 0.0 {
        return Err(ModelError::NonPhysical("slosh natural period is invalid"));
    }
    let period_step = natural_period / 50.0;
    let damping_step = if damping > 0.0 { mass / (50.0 * damping) } else { f64::INFINITY };
    let max_step = period_step.min(damping_step);
    if !max_step.is_finite() || max_step <= 0.0 {
        return Err(ModelError::NonPhysical("slosh maximum integration step is invalid"));
    }
    let raw_steps = (duration_s / max_step).ceil();
    if !raw_steps.is_finite() || raw_steps > 1_000_000.0 {
        return Err(ModelError::OutOfRange("slosh integration requires too many substeps"));
    }
    let steps = (raw_steps as usize).max(1);
    let h = duration_s / steps as f64;
    let (mut x, mut v) = (mode.displacement_m, mode.velocity_m_s);

    for _ in 0..steps {
        let (k1x, k1v) = derivative(x, v, mass, damping, stiffness, base_acceleration_m_s2);
        let (k2x, k2v) = derivative(x + 0.5*h*k1x, v + 0.5*h*k1v, mass, damping, stiffness, base_acceleration_m_s2);
        let (k3x, k3v) = derivative(x + 0.5*h*k2x, v + 0.5*h*k2v, mass, damping, stiffness, base_acceleration_m_s2);
        let (k4x, k4v) = derivative(x + h*k3x, v + h*k3v, mass, damping, stiffness, base_acceleration_m_s2);
        x += h * (k1x + 2.0*k2x + 2.0*k3x + k4x) / 6.0;
        v += h * (k1v + 2.0*k2v + 2.0*k3v + k4v) / 6.0;
        if !x.is_finite() || !v.is_finite() {
            return Err(ModelError::NonFinite("slosh state during integration"));
        }
    }
    let energy = 0.5 * mass * v.powi(2) + 0.5 * stiffness * x.powi(2);
    if !energy.is_finite() { return Err(ModelError::NonFinite("slosh modal energy")); }
    mode.displacement_m = x;
    mode.velocity_m_s = v;
    Ok(energy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode() -> BallonetSloshMode {
        BallonetSloshMode {
            effective_mass_kg: 100.0,
            damping_n_s_per_m: 30.0,
            stiffness_n_per_m: 400.0,
            displacement_m: 0.1,
            velocity_m_s: 0.0,
        }
    }

    #[test]
    fn zero_state_remains_zero_without_excitation() {
        let mut m = BallonetSloshMode { displacement_m: 0.0, velocity_m_s: 0.0, ..mode() };
        let energy = step_ballonet_slosh_mode(&mut m, 0.0, 1.0).unwrap();
        assert!(m.displacement_m.abs() < 1.0e-14);
        assert!(m.velocity_m_s.abs() < 1.0e-14);
        assert!(energy < 1.0e-24);
    }

    #[test]
    fn damped_free_mode_loses_stored_energy() {
        let mut m = mode();
        let initial = m.stored_energy_j().unwrap();
        let final_energy = step_ballonet_slosh_mode(&mut m, 0.0, 4.0).unwrap();
        assert!(final_energy < initial);
    }

    #[test]
    fn base_acceleration_initially_deflects_mode_opposite_to_acceleration() {
        let mut m = BallonetSloshMode { displacement_m: 0.0, velocity_m_s: 0.0, ..mode() };
        step_ballonet_slosh_mode(&mut m, 1.0, 0.05).unwrap();
        assert!(m.displacement_m < 0.0);
    }

    #[test]
    fn integration_is_deterministic_for_identical_inputs() {
        let mut a = mode();
        let mut b = mode();
        let ea = step_ballonet_slosh_mode(&mut a, 0.35, 2.0).unwrap();
        let eb = step_ballonet_slosh_mode(&mut b, 0.35, 2.0).unwrap();
        assert_eq!(a, b);
        assert_eq!(ea, eb);
    }

    #[test]
    fn undamped_mode_returns_close_to_initial_state_after_one_period() {
        let mut m = BallonetSloshMode {
            effective_mass_kg: 10.0,
            damping_n_s_per_m: 0.0,
            stiffness_n_per_m: 40.0,
            displacement_m: 0.1,
            velocity_m_s: 0.0,
        };
        let period = std::f64::consts::TAU / 2.0;
        step_ballonet_slosh_mode(&mut m, 0.0, period).unwrap();
        assert!((m.displacement_m - 0.1).abs() < 1.0e-5);
        assert!(m.velocity_m_s.abs() < 1.0e-5);
    }

    #[test]
    fn invalid_mode_or_input_fails_closed() {
        let mut bad = BallonetSloshMode { damping_n_s_per_m: -1.0, ..mode() };
        assert!(step_ballonet_slosh_mode(&mut bad, 0.0, 1.0).is_err());
        let mut good = mode();
        assert!(step_ballonet_slosh_mode(&mut good, f64::NAN, 1.0).is_err());
        assert!(step_ballonet_slosh_mode(&mut good, 0.0, 0.0).is_err());
    }
    #[test]
    fn high_damping_uses_finer_steps_and_remains_finite() {
        let mut m = BallonetSloshMode {
            effective_mass_kg: 1.0,
            damping_n_s_per_m: 1_000.0,
            stiffness_n_per_m: 10.0,
            displacement_m: 0.1,
            velocity_m_s: 0.0,
        };
        let energy = step_ballonet_slosh_mode(&mut m, 0.0, 0.5).unwrap();
        assert!(m.displacement_m.is_finite());
        assert!(m.velocity_m_s.is_finite());
        assert!(energy.is_finite());
        assert!(energy < 0.5 * 10.0 * 0.1_f64.powi(2));
    }

}
