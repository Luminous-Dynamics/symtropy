//! Axisymmetric vacuum poloidal-flux contribution from thin circular current loops.
//!
//! This is an analytic Green-function prior for circular PF-coil filaments.
//! It is not a Grad-Shafranov equilibrium solver, a finite-cross-section winding
//! model, or a complete machine-coil geometry adapter. Real coil packs must be
//! represented by a validated filament/volume integration or an upstream
//! facility-specific field calculation.
//!
//! The EFIT convention is psi(R,Z) = R*A_phi, in webers per radian (Wb/rad).

use crate::ModelError;
use std::f64::consts::PI;

/// Vacuum permeability in H/m (mu_0).
pub const MU0_H_PER_M: f64 = 4.0e-7 * PI;

/// One axisymmetric thin circular loop, centred at (R = radius_m, Z = z_m).
///
/// current_a is signed: its sign controls the poloidal-flux orientation.
/// turns multiplies the filament current. A real winding pack may need
/// multiple loops or a distributed-current representation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircularLoop {
    pub radius_m: f64,
    pub z_m: f64,
    pub current_a: f64,
    pub turns: u32,
}

impl CircularLoop {
    pub fn validate(&self) -> Result<(), ModelError> {
        if !self.radius_m.is_finite() || self.radius_m <= 0.0 {
            return Err(ModelError::InvalidValue("coil radius must be finite and > 0"));
        }
        if !self.z_m.is_finite() {
            return Err(ModelError::InvalidValue("coil z position must be finite"));
        }
        if !self.current_a.is_finite() {
            return Err(ModelError::InvalidValue("coil current must be finite"));
        }
        if self.turns == 0 {
            return Err(ModelError::InvalidValue("coil turns must be > 0"));
        }
        Ok(())
    }
}

/// Complete elliptic integrals K(m), E(m), using the arithmetic-geometric mean.
///
/// The parameter is m = k^2 (not the modulus k). The singular endpoint m=1
/// is excluded because it corresponds to evaluating a zero-thickness filament
/// exactly on its wire.
fn elliptic_k_e(m: f64) -> Result<(f64, f64), ModelError> {
    if !m.is_finite() || !(0.0..1.0).contains(&m) {
        return Err(ModelError::InvalidValue(
            "elliptic parameter must be finite and in [0, 1)",
        ));
    }
    if m == 0.0 {
        return Ok((PI / 2.0, PI / 2.0));
    }

    let mut a = 1.0_f64;
    let mut b = (1.0 - m).sqrt();
    // AGM expansion for E/K: the first contribution is m/2.
    let mut correction = 0.5 * m;
    let mut weight = 1.0_f64;
    let mut converged = false;

    for _ in 0..64 {
        let c = 0.5 * (a - b);
        if c.abs() <= 2.0 * f64::EPSILON * a {
            converged = true;
            break;
        }
        correction += weight * c * c;
        if !correction.is_finite() {
            return Err(ModelError::InvalidValue("elliptic-integral iteration overflowed"));
        }
        weight *= 2.0;
        let next_a = 0.5 * (a + b);
        let next_b = (a * b).sqrt();
        a = next_a;
        b = next_b;
    }

    if !converged {
        return Err(ModelError::InvalidValue("elliptic-integral AGM did not converge"));
    }

    let k = PI / (2.0 * a);
    let e = k * (1.0 - correction);
    if !k.is_finite() || !e.is_finite() || k <= 0.0 || e <= 0.0 {
        return Err(ModelError::InvalidValue("elliptic integral is non-finite or non-positive"));
    }
    Ok((k, e))
}

/// EFIT poloidal psi from a single thin circular loop at one cylindrical point.
///
/// Returns psi = R*A_phi in Wb/rad, matching the FEC / Grad-Shafranov convention.
/// The axis value is exactly zero.
/// The result is signed and linear in current_a * turns.
pub fn circular_loop_psi_wb_per_rad(
    radius_r_m: f64,
    z_m: f64,
    coil: CircularLoop,
) -> Result<f64, ModelError> {
    coil.validate()?;
    if !radius_r_m.is_finite() || radius_r_m < 0.0 {
        return Err(ModelError::InvalidValue("evaluation R must be finite and >= 0"));
    }
    if !z_m.is_finite() {
        return Err(ModelError::InvalidValue("evaluation Z must be finite"));
    }
    if radius_r_m == 0.0 || coil.current_a == 0.0 {
        return Ok(0.0);
    }

    let a = coil.radius_m;
    let dz = z_m - coil.z_m;
    let ap = a + radius_r_m;
    let denominator = ap.mul_add(ap, dz * dz);
    if !denominator.is_finite() || denominator <= 0.0 {
        return Err(ModelError::InvalidValue("coil evaluation denominator is invalid"));
    }

    let m = 4.0 * a * radius_r_m / denominator;
    if !m.is_finite() || m < 0.0 || m >= 1.0 {
        return Err(ModelError::InvalidValue(
            "evaluation point is singular on the zero-thickness coil filament",
        ));
    }
    if m == 0.0 {
        return Ok(0.0);
    }

    // (2-m)K(m) - 2E(m) suffers cancellation near the magnetic axis.
    // Use its convergent small-m expansion there:
    // pi * [m^2/16 + 3m^3/64 + 75m^4/2048 + O(m^5)].
    let bracket = if m < 1.0e-5 {
        let m2 = m * m;
        PI * m2 * (1.0 / 16.0 + m * (3.0 / 64.0 + m * (75.0 / 2048.0)))
    } else {
        let (k, e) = elliptic_k_e(m)?;
        (2.0 - m) * k - 2.0 * e
    };

    let filament_current = coil.current_a * f64::from(coil.turns);
    // EFIT stores psi = R*A_phi in Wb/rad. The equivalent total linked
    // flux through the disk is 2*pi*psi, hence the required 1/(2*pi) factor.
    let psi = MU0_H_PER_M / (2.0 * PI) * filament_current
        * (a * radius_r_m).sqrt() * bracket / m.sqrt();
    if !psi.is_finite() {
        return Err(ModelError::InvalidValue("computed circular-loop psi overflowed"));
    }
    Ok(psi)
}

/// Superpose circular-loop vacuum psi over a grid.
///
/// radii_m and heights_m are cylindrical coordinates in metres.
/// The returned layout is [z_index][r_index], equivalent to a dense
/// (n_z, n_r) array. All coils are validated before any point is evaluated.
pub fn circular_coil_vacuum_psi_grid_wb_per_rad(
    coils: &[CircularLoop],
    radii_m: &[f64],
    heights_m: &[f64],
) -> Result<Vec<Vec<f64>>, ModelError> {
    for coil in coils {
        coil.validate()?;
    }
    for radius in radii_m {
        if !radius.is_finite() || *radius < 0.0 {
            return Err(ModelError::InvalidValue("grid R values must be finite and >= 0"));
        }
    }
    for height in heights_m {
        if !height.is_finite() {
            return Err(ModelError::InvalidValue("grid Z values must be finite"));
        }
    }

    let mut grid = Vec::with_capacity(heights_m.len());
    for &z in heights_m {
        let mut row = Vec::with_capacity(radii_m.len());
        for &r in radii_m {
            let mut total = 0.0;
            for &coil in coils {
                total += circular_loop_psi_wb_per_rad(r, z, coil)?;
            }
            if !total.is_finite() {
                return Err(ModelError::InvalidValue("vacuum-flux superposition overflowed"));
            }
            row.push(total);
        }
        grid.push(row);
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_coil() -> CircularLoop {
        CircularLoop {
            radius_m: 1.0,
            z_m: 0.0,
            current_a: 100_000.0,
            turns: 1,
        }
    }

    #[test]
    fn elliptic_agm_matches_reference_values() {
        let (k, e) = elliptic_k_e(0.5).unwrap();
        assert!((k - 1.854_074_677_301_371_7).abs() < 2.0e-14);
        assert!((e - 1.350_643_881_047_675_3).abs() < 2.0e-14);
    }

    #[test]
    fn small_radius_flux_matches_on_axis_field_limit() {
        let coil = unit_coil();
        let r = 1.0e-5;
        let z = 0.2;
        let flux = circular_loop_psi_wb_per_rad(r, z, coil).unwrap();
        // For psi = R*A_phi (Wb/rad), Bz = (1/R) dpsi/dR.
        let inferred_bz = 2.0 * flux / (r * r);
        let exact_axis_bz = MU0_H_PER_M * coil.current_a * coil.radius_m.powi(2)
            / (2.0 * (coil.radius_m.powi(2) + z.powi(2)).powf(1.5));
        let relative_error = (inferred_bz - exact_axis_bz).abs() / exact_axis_bz;
        assert!(relative_error < 2.0e-5, "relative error={relative_error}");
    }

    #[test]
    fn flux_is_linear_in_current_and_turns() {
        let coil = unit_coil();
        let base = circular_loop_psi_wb_per_rad(0.7, 0.3, coil).unwrap();
        let doubled_current = CircularLoop { current_a: 2.0 * coil.current_a, ..coil };
        let doubled_turns = CircularLoop { turns: 2, ..coil };
        let reversed = CircularLoop { current_a: -coil.current_a, ..coil };
        assert!(
            (circular_loop_psi_wb_per_rad(0.7, 0.3, doubled_current).unwrap() / base - 2.0)
                .abs()
                < 1e-12
        );
        assert!(
            (circular_loop_psi_wb_per_rad(0.7, 0.3, doubled_turns).unwrap() / base - 2.0)
                .abs()
                < 1e-12
        );
        assert!(
            (circular_loop_psi_wb_per_rad(0.7, 0.3, reversed).unwrap() / base + 1.0).abs()
                < 1e-12
        );
    }

    #[test]
    fn coil_superposition_matches_single_coil_sum() {
        let first = unit_coil();
        let second = CircularLoop { radius_m: 0.6, z_m: 0.4, current_a: -40_000.0, turns: 3 };
        let grid = circular_coil_vacuum_psi_grid_wb_per_rad(
            &[first, second],
            &[0.2, 0.5],
            &[-0.1, 0.4],
        )
        .unwrap();
        let expected = circular_loop_psi_wb_per_rad(0.5, 0.4, first).unwrap()
            + circular_loop_psi_wb_per_rad(0.5, 0.4, second).unwrap();
        assert!((grid[1][1] - expected).abs() < 1e-12 * expected.abs().max(1.0));
        assert_eq!(grid.len(), 2);
        assert_eq!(grid[0].len(), 2);
    }

    #[test]
    fn axis_flux_is_exactly_zero() {
        assert_eq!(circular_loop_psi_wb_per_rad(0.0, 0.25, unit_coil()).unwrap(), 0.0);
    }

    #[test]
    fn evaluation_on_ideal_filament_is_rejected() {
        assert!(circular_loop_psi_wb_per_rad(1.0, 0.0, unit_coil()).is_err());
    }

    #[test]
    fn invalid_geometry_and_turn_count_fail_closed() {
        let invalid_radius = CircularLoop { radius_m: 0.0, ..unit_coil() };
        let zero_turns = CircularLoop { turns: 0, ..unit_coil() };
        assert!(circular_loop_psi_wb_per_rad(0.5, 0.2, invalid_radius).is_err());
        assert!(circular_loop_psi_wb_per_rad(0.5, 0.2, zero_turns).is_err());
        assert!(circular_loop_psi_wb_per_rad(-0.5, 0.2, unit_coil()).is_err());
    }
}
