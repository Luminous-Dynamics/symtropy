use std::io::{self, Read};

use symtropy_ev_cargo_mission_bench::cargo_layout::{
    MAX_CARGO_LAYOUT_AXLE_PROJECTION_INPUT_BYTES,
    evaluate_cargo_layout_axle_projection_json,
};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();
    let mut bounded_stdin =
        stdin.take(MAX_CARGO_LAYOUT_AXLE_PROJECTION_INPUT_BYTES as u64 + 1);
    if let Err(error) = bounded_stdin.read_to_string(&mut input) {
        eprintln!("failed to read cargo axle projection stdin: {error}");
        std::process::exit(2);
    }
    if input.len() > MAX_CARGO_LAYOUT_AXLE_PROJECTION_INPUT_BYTES {
        eprintln!(
            "cargo axle projection input exceeds {MAX_CARGO_LAYOUT_AXLE_PROJECTION_INPUT_BYTES} bytes"
        );
        std::process::exit(2);
    }

    match evaluate_cargo_layout_axle_projection_json(&input) {
        Ok(report) => match serde_json::to_string_pretty(&report) {
            Ok(output) => println!("{output}"),
            Err(error) => {
                eprintln!("failed to serialize cargo axle projection report: {error}");
                std::process::exit(2);
            }
        },
        Err(error) => {
            eprintln!("cargo axle projection rejected: {error}");
            std::process::exit(2);
        }
    }
}
