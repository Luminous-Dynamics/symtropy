use symtropy_fusion_assurance::rectangular_coil::{
    rectangular_coil_vacuum_flux_grid_wb, RectangularCoil,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Synthetic coils only: this is a numerical smoke example, not DIII-D or MAST data.
    let coils = [
        RectangularCoil {
            center_r_m: 1.55,
            center_z_m: 0.65,
            width_m: 0.42,
            height_m: 0.18,
            ampere_turns: 120_000.0,
            angle1_deg: 12.0,
            angle2_deg: 0.0,
        },
        RectangularCoil {
            center_r_m: 1.55,
            center_z_m: -0.65,
            width_m: 0.42,
            height_m: 0.18,
            ampere_turns: -120_000.0,
            angle1_deg: -12.0,
            angle2_deg: 0.0,
        },
    ];

    let radii_m: Vec<f64> = (0..33).map(|i| 0.6 + i as f64 * 0.05).collect();
    let heights_m: Vec<f64> = (0..33).map(|i| -0.8 + i as f64 * 0.05).collect();
    let psi_wb = rectangular_coil_vacuum_flux_grid_wb(
        &coils,
        &radii_m,
        &heights_m,
        8,
    )?;

    let center = psi_wb[16][16];
    let min = psi_wb
        .iter()
        .flatten()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let max = psi_wb
        .iter()
        .flatten()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);

    println!("grid: {} x {}", heights_m.len(), radii_m.len());
    println!("synthetic vacuum psi(R=1.4m, Z=0m): {center:.9e} Wb");
    println!("grid range: [{min:.9e}, {max:.9e}] Wb");
    Ok(())
}
