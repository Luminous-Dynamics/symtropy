use std::io::{self, Read};

use symtropy_ev_cargo_mission_bench::design_space::{
    evaluate_design_space_json, MAX_DESIGN_SPACE_INPUT_BYTES,
};

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    let mut bounded_stdin = stdin.take(MAX_DESIGN_SPACE_INPUT_BYTES as u64 + 1);
    if let Err(error) = bounded_stdin.read_to_string(&mut input) {
        eprintln!("failed to read stdin: {error}");
        std::process::exit(2);
    }
    if input.len() > MAX_DESIGN_SPACE_INPUT_BYTES {
        eprintln!(
            "design-space input exceeds {} bytes",
            MAX_DESIGN_SPACE_INPUT_BYTES
        );
        std::process::exit(2);
    }

    match evaluate_design_space_json(&input) {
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
