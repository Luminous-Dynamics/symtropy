use nereid_screening::{
    atmosphere, prolate_spheroid_from_gas_volume, required_helium_volume_m3,
    static_support_state, AtmosphereInput,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dry_mass_kg = 100_000.0;
    let target_support_fraction = 0.80;
    let volume_utilization = 0.90;
    let length_to_diameter = 5.0;

    let atmosphere = atmosphere(AtmosphereInput::default())?;
    let gas_volume = required_helium_volume_m3(
        dry_mass_kg,
        target_support_fraction,
        atmosphere.net_support_density_kg_m3,
    )?;
    let support = static_support_state(
        dry_mass_kg,
        gas_volume,
        atmosphere.ambient_moist_air_density_kg_m3,
        atmosphere.cell_gas_density_kg_m3,
    )?;
    let geometry = prolate_spheroid_from_gas_volume(
        gas_volume,
        volume_utilization,
        length_to_diameter,
    )?;

    println!("NEREID screening example — not a design or certification result");
    println!("ambient moist-air density: {:.6} kg/m³", atmosphere.ambient_moist_air_density_kg_m3);
    println!("cell-gas density:          {:.6} kg/m³", atmosphere.cell_gas_density_kg_m3);
    println!("net support density:       {:.6} kg/m³", atmosphere.net_support_density_kg_m3);
    println!("required helium volume:    {:.1} m³", gas_volume);
    println!("lifting-gas mass:          {:.2} t", support.gas_mass_kg / 1000.0);
    println!("gross mass incl. gas:      {:.2} t", support.gross_mass_kg / 1000.0);
    println!("support / dry mass:        {:.1}%", 100.0 * support.support_fraction_of_dry_mass);
    println!("residual dry heaviness:    {:.2} t", support.residual_heaviness_kg / 1000.0);
    println!("prolate-equivalent size:   {:.1} m × {:.1} m", geometry.length_m, geometry.diameter_m);
    Ok(())
}
