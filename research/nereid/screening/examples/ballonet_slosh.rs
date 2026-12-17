use nereid_screening::{step_ballonet_slosh_mode, BallonetSloshMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut mode = BallonetSloshMode {
        effective_mass_kg: 100.0,
        damping_n_s_per_m: 30.0,
        stiffness_n_per_m: 400.0,
        displacement_m: 0.1,
        velocity_m_s: 0.0,
    };
    let omega = mode.natural_frequency_rad_s()?;
    let period = std::f64::consts::TAU / omega;
    let initial_energy = mode.stored_energy_j()?;
    let final_energy = step_ballonet_slosh_mode(&mut mode, 0.35, 2.0)?;

    println!("NEREID equivalent ballonet slosh mode — illustrative calibration values only");
    println!("natural frequency: {:.6} rad/s", omega);
    println!("natural period:    {:.6} s", period);
    println!("initial energy:    {:.6} J", initial_energy);
    println!("final energy:      {:.6} J", final_energy);
    println!("final displacement:{:>12.6} m", mode.displacement_m);
    println!("final velocity:    {:>12.6} m/s", mode.velocity_m_s);
    Ok(())
}
