use symtropy_ev_depot_ac_screen::{Branch, Bus, RadialNetwork, SolverOptions, solve};

fn main() {
    let network = RadialNetwork {
        case_id: "synthetic-11kv-three-bus".to_owned(),
        base_mva: 1.0,
        base_kv_ll: 11.0,
        slack_bus: "source".to_owned(),
        slack_voltage_pu: 1.0,
        buses: vec![
            Bus {
                id: "source".to_owned(),
                p_mw: 0.0,
                q_mvar: 0.0,
            },
            Bus {
                id: "depot".to_owned(),
                p_mw: 0.2,
                q_mvar: 0.1,
            },
            Bus {
                id: "remote".to_owned(),
                p_mw: 0.2,
                q_mvar: 0.1,
            },
        ],
        branches: vec![
            Branch {
                from_bus: "source".to_owned(),
                to_bus: "depot".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 80.0,
            },
            Branch {
                from_bus: "depot".to_owned(),
                to_bus: "remote".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 60.0,
            },
        ],
        transformer_rating_mva: 0.75,
        voltage_min_pu: 0.95,
        voltage_max_pu: 1.05,
    };
    let result = solve(
        &network,
        SolverOptions {
            max_iterations: 500,
            tolerance_pu: 1.0e-10,
        },
    )
    .expect("synthetic reference case must solve");
    println!("{{");
    println!("  \"case_id\": \"{}\",", result.case_id);
    println!("  \"converged\": {},", result.converged);
    println!("  \"feasible\": {},", result.feasible);
    println!("  \"source_p_mw\": {:.12},", result.source_p_mw);
    println!("  \"source_q_mvar\": {:.12},", result.source_q_mvar);
    println!("  \"source_s_mva\": {:.12},", result.source_s_mva);
    println!("  \"network_losses_mw\": {:.12},", result.network_losses_mw);
    println!("  \"bus_voltage_pu\": {{");
    println!("    \"source\": {:.12},", result.bus_voltage_pu["source"]);
    println!("    \"depot\": {:.12},", result.bus_voltage_pu["depot"]);
    println!("    \"remote\": {:.12}", result.bus_voltage_pu["remote"]);
    println!("  }},");
    println!("  \"branch_current_a\": {{");
    println!("    \"depot\": {:.12},", result.branch_current_a["depot"]);
    println!("    \"remote\": {:.12}", result.branch_current_a["remote"]);
    println!("  }}");
    println!("}}");
}
