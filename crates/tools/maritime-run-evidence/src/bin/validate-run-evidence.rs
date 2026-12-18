// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Read-only validator for a pinned maritime run-evidence JSON artifact.

use maritime_run_evidence::RunEvidenceV1;
use serde::Serialize;
use std::env;
use std::fs;
use std::process::ExitCode;

#[derive(Serialize)]
struct ValidationReceipt<'a> {
    schema_id: &'static str,
    schema_version: u16,
    run_id: &'a str,
    disposition: &'static str,
    run_evidence_sha256: String,
    claim_ceiling: &'static str,
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .ok_or_else(|| "usage: validate-run-evidence <path-to-run-evidence.json>".to_string())?;
    if args.next().is_some() {
        return Err("expected exactly one input path".to_string());
    }

    let bytes = fs::read(&path)
        .map_err(|error| format!("could not read input artifact: {error}"))?;
    let run: RunEvidenceV1 = serde_json::from_slice(&bytes)
        .map_err(|error| format!("input is not a valid run-evidence record: {error}"))?;
    run.validate()
        .map_err(|error| format!("run-evidence validation failed: {error}"))?;

    let receipt = ValidationReceipt {
        schema_id: maritime_run_evidence::SCHEMA_ID,
        schema_version: maritime_run_evidence::SCHEMA_VERSION,
        run_id: &run.run_id,
        disposition: run.disposition().as_str(),
        run_evidence_sha256: run
            .digest_sha256()
            .map_err(|error| format!("could not digest validated record: {error}"))?,
        claim_ceiling: maritime_run_evidence::CLAIM_CEILING,
    };

    let output = serde_json::to_string(&receipt)
        .map_err(|error| format!("could not encode validation receipt: {error}"))?;
    println!("{output}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
