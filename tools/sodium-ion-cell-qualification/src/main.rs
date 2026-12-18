use std::env;
use std::fs;
use std::process::ExitCode;

use sodium_ion_cell_qualification::evaluate_run_json;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 || args[1] != "--run" {
        eprintln!("usage: sodium-ion-cell-qualification --run <run-manifest.json>");
        return ExitCode::from(2);
    }
    let input = match fs::read(&args[2]) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("input_read_failed:{error}");
            return ExitCode::FAILURE;
        }
    };
    match evaluate_run_json(&input) {
        Ok(report) => match serde_json::to_string_pretty(&report) {
            Ok(output) => {
                println!("{output}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("report_serialization_failed:{error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("run_rejected:{error}");
            ExitCode::FAILURE
        }
    }
}
