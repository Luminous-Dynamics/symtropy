use nereid_screening::{
    solve_coupled_6dof_accelerations, BallonetCoupledMode,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Illustrative body mass matrix. In a vehicle model, this matrix must be
    // built from the total locked vehicle mass/inertia, including ballonet
    // fluid at nominal stations, and independently sourced added-mass terms.
    let mut body_mass = [[0.0_f64; 6]; 6];
    body_mass[0][0] = 1_000.0;
    body_mass[1][1] = 1_000.0;
    body_mass[2][2] = 1_000.0;
    body_mass[3][3] = 2_000.0;
    body_mass[4][4] = 2_000.0;
    body_mass[5][5] = 2_000.0;

    let modes = [
        BallonetCoupledMode {
            effective_mass_kg: 100.0,
            damping_n_s_per_m: 0.0,
            stiffness_n_per_m: 1_000.0,
            displacement_m: 0.1,
            velocity_m_s: 0.0,
            station_body_m: [0.0, 1.0, 0.0],
            axis_body: [1.0, 0.0, 0.0],
        },
    ];

    let result = solve_coupled_6dof_accelerations(
        body_mass,
        [0.0; 6],
        &modes,
    )?;

    println!("NEREID coupled 6DOF / ballonet modal acceleration kernel");
    println!("Illustrative linearized values only; not a flight-dynamics prediction.");
    println!("body linear acceleration:  [{:.6}, {:.6}, {:.6}] m/s²",
        result.body_acceleration[0],
        result.body_acceleration[1],
        result.body_acceleration[2]);
    println!("body angular acceleration: [{:.6}, {:.6}, {:.6}] rad/s²",
        result.body_acceleration[3],
        result.body_acceleration[4],
        result.body_acceleration[5]);
    println!("modal acceleration:        {:.6} m/s²", result.modal_accelerations_m_s2[0]);
    println!("Cholesky pivot range:      {:.6} .. {:.6}",
        result.min_cholesky_pivot, result.max_cholesky_pivot);
    Ok(())
}
