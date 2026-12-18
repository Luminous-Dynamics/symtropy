// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

use gro_decision_evaluator::objective_regime::validate_objective_regime_json;
use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(disposition) if disposition == "semantic_pass" => ExitCode::SUCCESS,
        Ok(disposition) if disposition == "help" => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("gro-objective-regime-validator: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn Error>> {
    let mut input_path: Option<PathBuf> = None;
    let mut output_path: Option<PathBuf> = None;
    let mut args = env::args().skip(1);

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--input" => {
                let value = args.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "--input requires a path")
                })?;
                input_path = Some(PathBuf::from(value));
            }
            "--output" => {
                let value = args.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "--output requires a path")
                })?;
                output_path = Some(PathBuf::from(value));
            }
            "--help" | "-h" => {
                println!(
                    "Usage: gro-objective-regime-validator --input REGIME.json [--output RECEIPT.json]\n\
                     Validates cross-field chronology, protected-invariant and historical-scoring rules only.\n\
                     It does not authenticate signatures, establish legal authority or run JSON Schema validation."
                );
                return Ok("help".to_string());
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

    let input_path = input_path.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "--input REGIME.json is required")
    })?;
    let input = fs::read(&input_path)?;
    let receipt = validate_objective_regime_json(&input)?;
    let disposition = receipt.disposition.clone();
    let mut output = serde_json::to_vec_pretty(&receipt)?;
    output.push(b'\n');

    match output_path {
        Some(path) => {
            fs::write(&path, output)?;
            eprintln!(
                "wrote GRO objective-regime receipt to {} (sha256 {}, disposition {})",
                path.display(),
                receipt.input_sha256,
                disposition
            );
        }
        None => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            handle.write_all(&output)?;
        }
    }
    Ok(disposition)
}
