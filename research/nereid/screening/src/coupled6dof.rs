//! Linearized 6-DOF / ballonet-modal acceleration coupling.
//!
//! The caller supplies a symmetric positive-definite 6x6 generalized mass
//! matrix about a declared body reference point. It includes the full vehicle
//! mass/inertia with ballonet modal masses locked at nominal compartment stations.
//! Each modal coordinate is a small relative displacement along a body-fixed
//! unit axis. The augmented Lagrangian mass matrix couples modal and body motion.
//!
//! This is an instantaneous linearized acceleration kernel, not a complete
//! nonlinear flight-dynamics model, fluid solver, flight controller, or
//! certification result. It omits velocity-dependent Coriolis/gyroscopic terms,
//! aerodynamic/hydrodynamic derivatives, gas-flow dynamics and structural flex.

use crate::ModelError;

pub const MAX_BALLONET_MODES: usize = 12;

#[derive(Debug, Clone, Copy)]
pub struct BallonetCoupledMode {
    pub effective_mass_kg: f64,
    pub damping_n_s_per_m: f64,
    pub stiffness_n_per_m: f64,
    pub displacement_m: f64,
    pub velocity_m_s: f64,
    /// Compartment station relative to body reference point, in body axes (m).
    pub station_body_m: [f64; 3],
    /// Unit vector for modal displacement, in body axes.
    pub axis_body: [f64; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoupledAcceleration {
    /// [ax, ay, az, alpha_x, alpha_y, alpha_z].
    pub body_acceleration: [f64; 6],
    pub modal_accelerations_m_s2: Vec<f64>,
    pub min_cholesky_pivot: f64,
    pub max_cholesky_pivot: f64,
}

fn finite(value: f64, label: &'static str) -> Result<(), ModelError> {
    if value.is_finite() { Ok(()) } else { Err(ModelError::NonFinite(label)) }
}

fn validate_mode(mode: &BallonetCoupledMode) -> Result<(), ModelError> {
    for (value, label) in [
        (mode.effective_mass_kg, "effective modal mass"),
        (mode.stiffness_n_per_m, "modal stiffness"),
    ] {
        finite(value, label)?;
        if value <= 0.0 { return Err(ModelError::NonPositive(label)); }
    }
    for (value, label) in [
        (mode.damping_n_s_per_m, "modal damping"),
        (mode.displacement_m, "modal displacement"),
        (mode.velocity_m_s, "modal velocity"),
    ] {
        finite(value, label)?;
    }
    if mode.damping_n_s_per_m < 0.0 {
        return Err(ModelError::OutOfRange("negative modal damping"));
    }
    for value in mode.station_body_m { finite(value, "modal station")?; }
    for value in mode.axis_body { finite(value, "modal axis")?; }
    let norm = mode.axis_body.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !norm.is_finite() || (norm - 1.0).abs() > 1.0e-6 {
        return Err(ModelError::OutOfRange("modal axis must be a unit vector"));
    }
    Ok(())
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn coupling_vector(mode: &BallonetCoupledMode) -> [f64; 6] {
    let rotational = cross(mode.station_body_m, mode.axis_body);
    [
        mode.axis_body[0], mode.axis_body[1], mode.axis_body[2],
        rotational[0], rotational[1], rotational[2],
    ]
}

fn cholesky_solve(matrix: &[Vec<f64>], rhs: &[f64])
    -> Result<(Vec<f64>, f64, f64), ModelError>
{
    let n = rhs.len();
    if n == 0 || matrix.len() != n {
        return Err(ModelError::OutOfRange("invalid augmented matrix dimensions"));
    }

    // Diagonal equilibration reduces the conditioning penalty from mixed
    // translational / rotational generalized-coordinate units.
    let mut scale = vec![0.0_f64; n];
    for i in 0..n {
        if matrix[i].len() != n {
            return Err(ModelError::OutOfRange("augmented matrix must be square"));
        }
        finite(rhs[i], "augmented right-hand side")?;
        for j in 0..n {
            finite(matrix[i][j], "augmented mass matrix")?;
            let tolerance = 1.0e-10 * matrix[i][j].abs().max(matrix[j][i].abs()).max(1.0);
            if (matrix[i][j] - matrix[j][i]).abs() > tolerance {
                return Err(ModelError::NonPhysical("augmented mass matrix is not symmetric"));
            }
        }
        if matrix[i][i] <= 0.0 {
            return Err(ModelError::NonPhysical("augmented mass matrix has non-positive diagonal"));
        }
        scale[i] = matrix[i][i].sqrt();
        finite(scale[i], "mass matrix diagonal scale")?;
    }

    let mut normalized = vec![vec![0.0_f64; n]; n];
    let mut normalized_rhs = vec![0.0_f64; n];
    for i in 0..n {
        normalized_rhs[i] = rhs[i] / scale[i];
        finite(normalized_rhs[i], "normalized right-hand side")?;
        for j in 0..n {
            normalized[i][j] = matrix[i][j] / (scale[i] * scale[j]);
            finite(normalized[i][j], "normalized mass matrix")?;
        }
    }

    let mut lower = vec![vec![0.0_f64; n]; n];
    let mut min_pivot = f64::INFINITY;
    let mut max_pivot = 0.0_f64;
    for i in 0..n {
        for j in 0..=i {
            let mut sum = normalized[i][j];
            for k in 0..j { sum -= lower[i][k] * lower[j][k]; }
            if i == j {
                if !sum.is_finite() || sum <= 1.0e-12 {
                    return Err(ModelError::NonPhysical("augmented mass matrix is not positive definite"));
                }
                let pivot = sum.sqrt();
                lower[i][j] = pivot;
                min_pivot = min_pivot.min(pivot);
                max_pivot = max_pivot.max(pivot);
            } else {
                lower[i][j] = sum / lower[j][j];
                finite(lower[i][j], "Cholesky factor")?;
            }
        }
    }

    let mut y = vec![0.0_f64; n];
    for i in 0..n {
        let mut sum = normalized_rhs[i];
        for j in 0..i { sum -= lower[i][j] * y[j]; }
        y[i] = sum / lower[i][i];
        finite(y[i], "forward substitution")?;
    }
    let mut z = vec![0.0_f64; n];
    for i in (0..n).rev() {
        let mut sum = y[i];
        for j in (i + 1)..n { sum -= lower[j][i] * z[j]; }
        z[i] = sum / lower[i][i];
        finite(z[i], "back substitution")?;
    }
    let mut x = vec![0.0_f64; n];
    for i in 0..n {
        x[i] = z[i] / scale[i];
        finite(x[i], "unscaled acceleration")?;
    }
    Ok((x, min_pivot, max_pivot))
}

/// Solve an instantaneous coupled generalized-acceleration system.
///
/// body_mass_matrix is [kg / kg·m / kg·m²] about the selected reference point.
/// It must include all mass/inertia with ballonet fluid treated as locked at each
/// nominal station, plus independently sourced added mass if available.
/// external_wrench_body is [Fx,Fy,Fz,Mx,My,Mz] in body axes and includes the
/// caller's applied weight, buoyancy, aero/hydro, propulsion and trim loads.
///
/// Augmented equations:
/// [ M_body       m_j B_j ] [ nu_dot ] = [ external_wrench ]
/// [ m_j B_j^T    m_j     ] [ qddot  ]   [ -c_j qdot - k_j q ]
///
/// B_j = [axis_j, station_j cross axis_j]. The body acceleration therefore
/// includes first-order translational and rotational reaction from each mode.
/// This function returns accelerations only; the caller owns time integration.
pub fn solve_coupled_6dof_accelerations(
    body_mass_matrix: [[f64; 6]; 6],
    external_wrench_body: [f64; 6],
    modes: &[BallonetCoupledMode],
) -> Result<CoupledAcceleration, ModelError> {
    if modes.len() > MAX_BALONET_MODES {
        return Err(ModelError::OutOfRange("too many ballonet modes"));
    }
    for value in external_wrench_body { finite(value, "external body wrench")?; }
    for mode in modes { validate_mode(mode)?; }

    let n = 6 + modes.len();
    let mut augmented = vec![vec![0.0_f64; n]; n];
    let mut rhs = vec![0.0_f64; n];
    for i in 0..6 {
        rhs[i] = external_wrench_body[i];
        for j in 0..6 { augmented[i][j] = body_mass_matrix[i][j]; }
    }
    for (j, mode) in modes.iter().enumerate() {
        let modal_index = 6 + j;
        let b = coupling_vector(mode);
        for i in 0..6 {
            let coupling_mass = mode.effective_mass_kg * b[i];
            finite(coupling_mass, "modal mass coupling")?;
            augmented[i][modal_index] = coupling_mass;
            augmented[modal_index][i] = coupling_mass;
        }
        augmented[modal_index][modal_index] = mode.effective_mass_kg;
        rhs[modal_index] = -mode.damping_n_s_per_m * mode.velocity_m_s
            - mode.stiffness_n_per_m * mode.displacement_m;
        finite(rhs[modal_index], "modal generalized force")?;
    }

    let (solution, min_pivot, max_pivot) = cholesky_solve(&augmented, &rhs)?;
    let mut body_acceleration = [0.0_f64; 6];
    body_acceleration.copy_from_slice(&solution[..6]);
    Ok(CoupledAcceleration {
        body_acceleration,
        modal_accelerations_m_s2: solution[6..].to_vec(),
        min_cholesky_pivot: min_pivot,
        max_cholesky_pivot: max_pivot,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diagonal_mass(mass: f64, inertia: f64) -> [[f64; 6]; 6] {
        let mut matrix = [[0.0; 6]; 6];
        matrix[0][0] = mass;
        matrix[1][1] = mass;
        matrix[2][2] = mass;
        matrix[3][3] = inertia;
        matrix[4][4] = inertia;
        matrix[5][5] = inertia;
        matrix
    }

    fn mode() -> BallonetCoupledMode {
        BallonetCoupledMode {
            effective_mass_kg: 100.0,
            damping_n_s_per_m: 0.0,
            stiffness_n_per_m: 1_000.0,
            displacement_m: 0.1,
            velocity_m_s: 0.0,
            station_body_m: [0.0; 3],
            axis_body: [1.0, 0.0, 0.0],
        }
    }

    #[test]
    fn six_dof_diagonal_mass_solves_external_wrench() {
        let result = solve_coupled_6dof_accelerations(
            diagonal_mass(100.0, 1_000.0),
            [1_000.0, 0.0, 0.0, 0.0, 0.0, 2_000.0], &[],
        ).unwrap();
        assert!((result.body_acceleration[0] - 10.0).abs() < 1.0e-12);
        assert!((result.body_acceleration[5] - 2.0).abs() < 1.0e-12);
        assert!(result.modal_accelerations_m_s2.is_empty());
    }

    #[test]
    fn modal_spring_reaction_couples_into_body_translation() {
        let result = solve_coupled_6dof_accelerations(
            diagonal_mass(1_000.0, 2_000.0), [0.0; 6], &[mode()],
        ).unwrap();
        assert!((result.modal_accelerations_m_s2[0] + 1.111_111_111_111_111_2).abs() < 1.0e-10);
        assert!((result.body_acceleration[0] - 0.111_111_111_111_111_12).abs() < 1.0e-10);
    }

    #[test]
    fn compartment_lever_arm_couples_modal_motion_into_yaw_acceleration() {
        let m = BallonetCoupledMode { station_body_m: [0.0, 1.0, 0.0], ..mode() };
        let result = solve_coupled_6dof_accelerations(
            diagonal_mass(1_000.0, 500.0), [0.0; 6], &[m],
        ).unwrap();
        assert!((result.modal_accelerations_m_s2[0] + 1.428_571_428_571_428_6).abs() < 1.0e-10);
        assert!((result.body_acceleration[0] - 0.142_857_142_857_142_85).abs() < 1.0e-10);
        assert!((result.body_acceleration[5] + 0.285_714_285_714_285_7).abs() < 1.0e-10);
    }

    #[test]
    fn symmetric_added_mass_cross_terms_are_supported() {
        let mut matrix = diagonal_mass(1_000.0, 2_000.0);
        matrix[0][4] = 15.0;
        matrix[4][0] = 15.0;
        let result = solve_coupled_6dof_accelerations(
            matrix, [1_000.0, 0.0, 0.0, 0.0, 0.0, 0.0], &[],
        ).unwrap();
        assert!(result.body_acceleration[0].is_finite());
        assert!(result.body_acceleration[4].is_finite());
        assert!(result.body_acceleration[4].abs() > 0.0);
    }

    #[test]
    fn multiple_compartments_are_solved_simultaneously() {
        let modes = [
            BallonetCoupledMode { station_body_m: [0.0, 1.0, 0.0], ..mode() },
            BallonetCoupledMode { station_body_m: [0.0, -1.0, 0.0], displacement_m: -0.1, ..mode() },
        ];
        let result = solve_coupled_6dof_accelerations(
            diagonal_mass(1_000.0, 2_000.0), [0.0; 6], &modes,
        ).unwrap();
        assert_eq!(result.modal_accelerations_m_s2.len(), 2);
        assert!(result.body_acceleration.iter().all(|v| v.is_finite()));
        assert!(result.modal_accelerations_m_s2.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn nonsymmetric_or_indefinite_mass_matrix_fails_closed() {
        let mut nonsymmetric = diagonal_mass(100.0, 1_000.0);
        nonsymmetric[0][1] = 10.0;
        assert!(solve_coupled_6dof_accelerations(nonsymmetric, [0.0; 6], &[]).is_err());
        let mut indefinite = diagonal_mass(100.0, 1_000.0);
        indefinite[0][0] = -1.0;
        assert!(solve_coupled_6dof_accelerations(indefinite, [0.0; 6], &[]).is_err());
    }

    #[test]
    fn invalid_modal_parameters_or_axis_fail_closed() {
        let bad_mass = BallonetCoupledMode { effective_mass_kg: 0.0, ..mode() };
        let bad_axis = BallonetCoupledMode { axis_body: [2.0, 0.0, 0.0], ..mode() };
        assert!(solve_coupled_6dof_accelerations(diagonal_mass(100.0, 1_000.0), [0.0; 6], &[bad_mass]).is_err());
        assert!(solve_coupled_6dof_accelerations(diagonal_mass(100.0, 1_000.0), [0.0; 6], &[bad_axis]).is_err());
    }

    #[test]
    fn excessive_mode_count_and_non_finite_wrench_fail_closed() {
        let modes = vec![mode(); MAX_BALONET_MODES + 1];
        assert!(solve_coupled_6dof_accelerations(diagonal_mass(100.0, 1_000.0), [0.0; 6], &modes).is_err());
        assert!(solve_coupled_6dof_accelerations(diagonal_mass(100.0, 1_000.0), [f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0], &[]).is_err());
    }
}
