// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

use serde_json::{Value, json};
use std::io::{self, Read};
use std::process::ExitCode;
use symtropy_water_exchange::{BundleDisposition, Outcome, evaluate_bundle, evaluate_receipt};

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(64)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let mut args = std::env::args().skip(1);
    let path = args.next();
    if args.next().is_some() {
        return Err(
            "usage: water-domain-exchange-oracle [receipt.json] (or pass JSON on stdin)".to_owned(),
        );
    }
    let input = if let Some(path) = path {
        std::fs::read_to_string(&path).map_err(|error| format!("cannot read {path:?}: {error}"))?
    } else {
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .map_err(|error| format!("cannot read standard input: {error}"))?;
        input
    };
    let value: Value = serde_json::from_str(&input)
        .map_err(|error| format!("input is not valid JSON: {error}"))?;

    if let Value::Array(receipts) = &value {
        let evaluation = evaluate_bundle(receipts);
        let output = json!({
            "bundle_outcome": evaluation.disposition,
            "receipt_count": evaluation.receipt_count,
            "reports": evaluation.reports
        });
        serde_json::to_writer_pretty(io::stdout().lock(), &output)
            .map_err(|error| format!("cannot serialize evaluation: {error}"))?;
        println!();
        Ok(match evaluation.disposition {
            BundleDisposition::Assessable => ExitCode::SUCCESS,
            BundleDisposition::NotAssessable => ExitCode::from(2),
            BundleDisposition::Invalid => ExitCode::from(1),
        })
    } else {
        let report = evaluate_receipt(&value);
        serde_json::to_writer_pretty(io::stdout().lock(), &report)
            .map_err(|error| format!("cannot serialize evaluation: {error}"))?;
        println!();
        Ok(match report.outcome {
            Outcome::AssessableSynthetic
            | Outcome::AssessableObserved
            | Outcome::AssessableModelled => ExitCode::SUCCESS,
            Outcome::NotAssessable => ExitCode::from(2),
            Outcome::Invalid => ExitCode::from(1),
        })
    }
}
