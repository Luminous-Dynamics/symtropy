//! Independent Grad-Shafranov equation residual diagnostics.
//!
//! This module evaluates the axisymmetric Grad-Shafranov operator on a supplied
//! psi(R,Z) field and caller-supplied p'(psi), FF'(psi) source maps. It does not
//! solve the equilibrium, estimate the profiles, or establish that the supplied
//! profiles are physically correct.
//!
//! EFIT/FEC convention: psi = R*A_phi in Wb/rad (radians are dimensionless).
//! The SI equation is:
//!
//! Delta-star psi = d2psi/dR2 - (1/R)*dpsi/dR + d2psi/dZ2
//!                = -mu0*R^2*p'(psi) - FF'(psi)
//!
//! Residual is reported as Delta-star psi + mu0*R^2*p' + FF'.
//! Derivatives use second-order centered finite differences on a uniform grid.

use crate::ModelError;

/// Vacuum permeability in H/m.
pub const MU0_H_PER_M: f64 = 4.0e-7 * std::f64::consts::PI;

/// Summary of the interior Grad-Shafranov equation residual.
///
/// All residual fields retain the physical units of Delta-star psi (Wb/m^2).
/// normalized_rms is dimensionless: RMS residual divided by the sum of the
/// RMS magnitudes of the differential and source terms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradShafranovResidual {
    pub interior_points: usize,
    pub rms_residual: f64,
    pub mean_absolute_residual: f64,
    pub max_absolute_residual: f64,
    pub normalized_rms: f64,
}

/// Evaluate the Grad-Shafranov residual on a uniform R-Z grid.
///
/// Input maps use layout [z_index][r_index]. pprime_map is dp/dpsi in Pa/Wb.
/// ffprime_map is F*dF/dpsi in T^2*m^2/Wb. Both must already be evaluated
/// at the corresponding psi value; this function does not interpolate profiles.
///
/// At least a 3x3 grid is required. R must be strictly positive. Grid spacing
/// must be uniform to 1e-4 relative tolerance, accommodating single-precision
/// coordinate storage while rejecting genuinely graded grids. The outermost
/// grid row/column is excluded because centered derivatives require neighbors.
///
/// This is a diagnostic only. It is not a safety criterion, equilibrium solver,
/// or independent measurement of force balance.
pub fn evaluate_grad_shafranov_residual(
    psi: &[Vec<f64>],
    r_grid_m: &[f64],
    z_grid_m: &[f64],
    pprime_map_pa_per_wb: &[Vec<f64>],
    ffprime_map_t2_m2_per_wb: &[Vec<f64>],
) -> Result<GradShafranovResidual, ModelError> {
    if r_grid_m.len() < 3 || z_grid_m.len() < 3 {
        return Err(ModelError::InvalidValue("Grad-Shafranov grid must be at least 3x3"));
    }
    let nz = z_grid_m.len();
    let nr = r_grid_m.len();
    validate_map_shape("psi", psi, nz, nr)?;
    validate_map_shape("pprime map", pprime_map_pa_per_wb, nz, nr)?;
    validate_map_shape("FFprime map", ffprime_map_t2_m2_per_wb, nz, nr)?;

    let dr = uniform_spacing("R", r_grid_m)?;
    let dz = uniform_spacing("Z", z_grid_m)?;

    if r_grid_m.iter().any(|r| !r.is_finite() || *r <= 0.0) {
        return Err(ModelError::InvalidValue("Grad-Shafranov R grid must be finite and > 0"));
    }
    if z_grid_m.iter().any(|z| !z.is_finite()) {
        return Err(ModelError::InvalidValue("Grad-Shafranov Z grid must be finite"));
    }

    let mut sum_squared_residual = 0.0;
    let mut sum_absolute_residual = 0.0;
    let mut sum_squared_operator = 0.0;
    let mut sum_squared_source = 0.0;
    let mut max_absolute_residual: f64 = 0.0;
    let mut interior_points = 0usize;

    for j in 1..(nz - 1) {
        for i in 1..(nr - 1) {
            let center = psi[j][i];
            let dpsi_dr = (psi[j][i + 1] - psi[j][i - 1]) / (2.0 * dr);
            let d2psi_dr2 =
                (psi[j][i + 1] - 2.0 * center + psi[j][i - 1]) / (dr * dr);
            let d2psi_dz2 =
                (psi[j + 1][i] - 2.0 * center + psi[j - 1][i]) / (dz * dz);

            let r = r_grid_m[i];
            let delta_star = d2psi_dr2 - dpsi_dr / r + d2psi_dz2;
            let source = MU0_H_PER_M * r * r * pprime_map_pa_per_wb[j][i]
                + ffprime_map_t2_m2_per_wb[j][i];
            let residual = delta_star + source;

            if !delta_star.is_finite() || !source.is_finite() || !residual.is_finite() {
                return Err(ModelError::InvalidValue(
                    "Grad-Shafranov residual arithmetic overflowed",
                ));
            }

            sum_squared_residual += residual * residual;
            sum_absolute_residual += residual.abs();
            sum_squared_operator += delta_star * delta_star;
            sum_squared_source += source * source;
            max_absolute_residual = max_absolute_residual.max(residual.abs());
            interior_points += 1;

            if !sum_squared_residual.is_finite()
                || !sum_absolute_residual.is_finite()
                || !sum_squared_operator.is_finite()
                || !sum_squared_source.is_finite()
            {
                return Err(ModelError::InvalidValue(
                    "Grad-Shafranov residual accumulation overflowed",
                ));
            }
        }
    }

    let count = interior_points as f64;
    let rms_residual = (sum_squared_residual / count).sqrt();
    let mean_absolute_residual = sum_absolute_residual / count;
    let rms_operator = (sum_squared_operator / count).sqrt();
    let rms_source = (sum_squared_source / count).sqrt();
    let scale = rms_operator + rms_source;
    let normalized_rms = if scale == 0.0 { 0.0 } else { rms_residual / scale };

    if !rms_residual.is_finite()
        || !mean_absolute_residual.is_finite()
        || !max_absolute_residual.is_finite()
        || !normalized_rms.is_finite()
    {
        return Err(ModelError::InvalidValue("Grad-Shafranov summary is non-finite"));
    }

    Ok(GradShafranovResidual {
        interior_points,
        rms_residual,
        mean_absolute_residual,
        max_absolute_residual,
        normalized_rms,
    })
}

fn validate_map_shape(
    name: &'static str,
    map: &[Vec<f64>],
    expected_z: usize,
    expected_r: usize,
) -> Result<(), ModelError> {
    if map.len() != expected_z || map.iter().any(|row| row.len() != expected_r) {
        return Err(ModelError::DimensionMismatch(name));
    }
    if map.iter().flatten().any(|value| !value.is_finite()) {
        return Err(ModelError::InvalidValue(name));
    }
    Ok(())
}

fn uniform_spacing(axis: &'static str, values: &[f64]) -> Result<f64, ModelError> {
    let spacing: Vec<f64> = values.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let first = spacing[0];
    if !first.is_finite() || first <= 0.0 {
        return Err(ModelError::InvalidValue("Grad-Shafranov grid must be strictly increasing"));
    }
    let tolerance = 1.0e-4 * first.abs();
    if spacing
        .iter()
        .any(|step| !step.is_finite() || *step <= 0.0 || (*step - first).abs() > tolerance)
    {
        return Err(match axis {
            "R" => ModelError::InvalidValue("Grad-Shafranov R grid is not uniform"),
            _ => ModelError::InvalidValue("Grad-Shafranov Z grid is not uniform"),
        });
    }
    Ok(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grids() -> (Vec<f64>, Vec<f64>) {
        (
            vec![1.0, 1.5, 2.0, 2.5, 3.0],
            vec![-1.0, -0.5, 0.0, 0.5, 1.0],
        )
    }

    #[test]
    fn harmonic_psi_r_squared_z_has_zero_gs_residual() {
        let (r, z) = grids();
        let psi: Vec<Vec<f64>> = z
            .iter()
            .map(|zv| r.iter().map(|rv| rv * rv * zv).collect())
            .collect();
        let zeros = vec![vec![0.0; r.len()]; z.len()];
        let summary = evaluate_grad_shafranov_residual(&psi, &r, &z, &zeros, &zeros).unwrap();
        assert_eq!(summary.interior_points, 9);
        assert!(summary.max_absolute_residual < 1.0e-10);
        assert!(summary.normalized_rms < 1.0e-12);
    }

    #[test]
    fn manufactured_nonzero_source_is_recovered_with_correct_sign() {
        // psi = R^2 * Z^2 gives Delta-star(psi) = 2*R^2 exactly.
        // Setting p'=0 and FF'=-2*R^2 makes the GS residual zero.
        let (r, z) = grids();
        let psi: Vec<Vec<f64>> = z
            .iter()
            .map(|zv| r.iter().map(|rv| rv * rv * zv * zv).collect())
            .collect();
        let pprime = vec![vec![0.0; r.len()]; z.len()];
        let ffprime: Vec<Vec<f64>> = z
            .iter()
            .map(|_| r.iter().map(|rv| -2.0 * rv * rv).collect())
            .collect();
        let summary =
            evaluate_grad_shafranov_residual(&psi, &r, &z, &pprime, &ffprime).unwrap();
        assert!(summary.max_absolute_residual < 1.0e-10);
        assert!(summary.rms_residual < 1.0e-10);
    }

    #[test]
    fn reversed_source_sign_is_detected() {
        let (r, z) = grids();
        let psi: Vec<Vec<f64>> = z
            .iter()
            .map(|zv| r.iter().map(|rv| rv * rv * zv * zv).collect())
            .collect();
        let pprime = vec![vec![0.0; r.len()]; z.len()];
        let wrong_sign: Vec<Vec<f64>> = z
            .iter()
            .map(|_| r.iter().map(|rv| 2.0 * rv * rv).collect())
            .collect();
        let summary =
            evaluate_grad_shafranov_residual(&psi, &r, &z, &pprime, &wrong_sign).unwrap();
        assert!(summary.rms_residual > 1.0);
        assert!(summary.normalized_rms > 0.9);
    }

    #[test]
    fn nonuniform_grid_and_shape_mismatch_fail_closed() {
        let (r, z) = grids();
        let psi = vec![vec![0.0; r.len()]; z.len()];
        let pprime = psi.clone();
        let ffprime = psi.clone();
        let nonuniform_r = vec![1.0, 1.4, 2.0, 2.5, 3.0];
        assert!(evaluate_grad_shafranov_residual(
            &psi, &nonuniform_r, &z, &pprime, &ffprime,
        ).is_err());
        assert!(evaluate_grad_shafranov_residual(
            &psi, &r, &z, &pprime[..4], &ffprime,
        ).is_err());
    }

    #[test]
    fn non_finite_profiles_and_nonpositive_r_fail_closed() {
        let (r, z) = grids();
        let psi = vec![vec![0.0; r.len()]; z.len()];
        let mut pprime = vec![vec![0.0; r.len()]; z.len()];
        let ffprime = pprime.clone();
        pprime[2][2] = f64::NAN;
        assert!(evaluate_grad_shafranov_residual(&psi, &r, &z, &pprime, &ffprime).is_err());
        let invalid_r = vec![0.0, 0.5, 1.0, 1.5, 2.0];
        let clean = vec![vec![0.0; r.len()]; z.len()];
        assert!(evaluate_grad_shafranov_residual(&psi, &invalid_r, &z, &clean, &clean).is_err());
    }
}
