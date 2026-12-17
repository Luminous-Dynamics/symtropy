use std::env;
use std::path::Path;

use symtropy_ev_cargo_mission_bench::truck_loading_source_audit::audit_external_truck_loading_dataset;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 3 {
        eprintln!(
            "usage: truck_loading_source_audit <light-directory> <heavy-directory> <upstream-git-commit>"
        );
        std::process::exit(2);
    }

    let report = match audit_external_truck_loading_dataset(
        Path::new(&args[0]),
        Path::new(&args[1]),
        &args[2],
    ) {
        Ok(report) => report,
        Err(error) => {
            eprintln!("dataset audit could not start: {error}");
            std::process::exit(2);
        }
    };

    let clean = report.structural_audit_clean;
    match serde_json::to_string_pretty(&report) {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("could not serialize dataset audit report: {error}");
            std::process::exit(2);
        }
    }

    if !clean {
        std::process::exit(1);
    }
}
