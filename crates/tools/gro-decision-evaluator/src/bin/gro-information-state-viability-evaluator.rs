// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

use gro_decision_evaluator::information_state::evaluate_information_state_viability_json;
use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const DEFAULT_INPUT: &str =
    "docs/research/global-resilience-observatory/GRO_PARTIAL_OBSERVABILITY_VIABILITY_ORACLE_SYNTHETIC_V0_1.json";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("gro-information-state-viability-evaluator: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut input_path = PathBuf::from(DEFAULT_INPUT);
    let mut output_path: Option<PathBuf> = None;
    let mut args = env::args().skip(1);

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--input" => {
                let value = args.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "--input requires a path")
                })?;
                input_path = PathBuf::from(value);
            }
            "--output" => {
                let value = args.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "--output requires a path")
                })?;
                output_path = Some(PathBuf::from(value));
            }
            "--help" | "-h" => {
                println!(
                    "Usage: gro-information-state-viability-evaluator [--input PATH] [--output PATH]\n\
                     Defaults to the checked-in partial-observation synthetic fixture.\n\
                     Evaluates set-valued belief-state viability; no probabilities or real-world authority are implied."
                );
                return Ok(());
            }
            other => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("unknown argument {other}; use --help"),
                )
                .into());
            }
        }
    }

    let input = fs::read(&input_path)?;
    let receipt = evaluate_information_state_viability_json(&input)?;
    let mut output = serde_json::to_vec_pretty(&receipt)?;
    output.push(b'\n');

    match output_path {
        Some(path) => {
            fs::write(&path, output)?;
            eprintln!(
                "wrote GRO information-state viability receipt to {} (sha256 {})",
                path.display(),
                receipt.input_sha256
            );
        }
        None => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            handle.write_all(&output)?;
        }
    }
    Ok(())
}
