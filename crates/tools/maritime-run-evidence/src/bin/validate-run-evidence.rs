// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Read-only validator for a pinned maritime run-evidence JSON artifact.

use maritime_run_evidence::RunEvidenceV1;
use serde::Serialize;
use std::env;
use std::fs::File;
use std::io::Read;
use std::process::ExitCode;

#[derive(Serialize)]
struct ValidationReceipt<'a> {
    receipt_schema_id: &'static str,
    receipt_schema_version: u16,
    run_evidence_schema_id: &'static str,
    run_evidence_schema_version: u16,
    canonicalization_profile: &'static str,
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

    const MAX_INPUT_BYTES: u64 = 16 * 1024 * 1024;
    let file = File::open(&path)
        .map_err(|error| format!("could not open input artifact: {error}"))?;
    let file_len = file
        .metadata()
        .map_err(|error| format!("could not inspect input artifact: {error}"))?
        .len();
    if file_len > MAX_INPUT_BYTES {
        return Err("input artifact exceeds the 16 MiB limit".to_string());
    }
    let mut bytes = Vec::with_capacity(file_len as usize);
    file.take(MAX_INPUT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("could not read input artifact: {error}"))?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err("input artifact exceeds the 16 MiB limit".to_string());
    }
    let run: RunEvidenceV1 = serde_json::from_slice(&bytes)
        .map_err(|error| format!("input is not a valid run-evidence record: {error}"))?;
    run.validate()
        .map_err(|error| format!("run-evidence validation failed: {error}"))?;

    let receipt = ValidationReceipt {
        receipt_schema_id: maritime_run_evidence::RECEIPT_SCHEMA_ID,
        receipt_schema_version: maritime_run_evidence::RECEIPT_SCHEMA_VERSION,
        run_evidence_schema_id: maritime_run_evidence::SCHEMA_ID,
        run_evidence_schema_version: maritime_run_evidence::SCHEMA_VERSION,
        canonicalization_profile: maritime_run_evidence::CANONICALIZATION_PROFILE,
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
