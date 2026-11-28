use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    if let Err(error) = io::stdin().read_to_string(&mut input) {
        eprintln!("failed to read stdin: {error}");
        std::process::exit(2);
    }

    match symtropy_ev_cargo_mission_bench::design_space::evaluate_design_space_json(&input) {
        Ok(report) => match serde_json::to_string_pretty(&report) {
            Ok(output) => println!("{output}"),
            Err(error) => {
                eprintln!("failed to serialize design-space report: {error}");
                std::process::exit(2);
            }
        },
        Err(error) => {
            eprintln!("design-space evaluation rejected: {error}");
            std::process::exit(2);
        }
    }
}
