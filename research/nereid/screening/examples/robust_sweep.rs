use nereid_screening::{evaluate_corner_envelope, RobustInputBounds, ScalarBounds};

fn range(min: f64, max: f64) -> ScalarBounds {
    ScalarBounds { min, max }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bounds = RobustInputBounds {
        dry_mass_kg: range(95_000.0, 105_000.0),
        ambient_pressure_pa: range(95_000.0, 103_000.0),
        ambient_temperature_k: range(278.15, 308.15),
        relative_humidity: range(0.10, 0.95),
        cell_overpressure_pa: range(100.0, 300.0),
        cell_temperature_k: range(278.15, 308.15),
        helium_mole_fraction: range(0.98, 0.999),
        target_support_fraction: 0.80,
    };
    let result = evaluate_corner_envelope(bounds)?;
    println!("NEREID robust corner screen — not reliability or design substantiation");
    println!("corner cases:              {}", result.corner_cases_evaluated);
    println!("fixed design helium volume:{:>12.1} m³", result.design_helium_volume_m3);
    println!("minimum net support density:{:>11.4} kg/m³", result.min_net_support_density_kg_m3);
    println!("maximum gross mass:         {:>11.2} t", result.max_gross_mass_at_design_volume_kg / 1000.0);
    println!("minimum residual heaviness: {:>11.2} t", result.min_residual_heaviness_at_design_volume_kg / 1000.0);
    println!("maximum free-lift tendency: {:>11.2} kN", result.max_free_lift_at_design_volume_n / 1000.0);
    println!("achieved support fraction:  {:.3} .. {:.3}",
        result.min_achieved_support_fraction, result.max_achieved_support_fraction);
    Ok(())
}
