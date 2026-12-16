// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::env;
use std::fs;
use std::process::ExitCode;

use symtropy_assetc::AssetManifest;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("symtropy-assetc: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 || args[1] != "validate" {
        return Err(
            concat!(
                "usage: symtropy-assetc validate <manifest.json>\\n",
                "this initial slice validates manifests and fingerprints; ",
                "it does not yet run Blender or export assets"
            )
            .to_owned(),
        );
    }

    let input = fs::read_to_string(&args[2])
        .map_err(|error| format!("cannot read {}: {error}", args[2]))?;
    let manifest: AssetManifest = serde_json::from_str(&input)
        .map_err(|error| format!("invalid manifest JSON: {error}"))?;
    manifest
        .validate()
        .map_err(|error| format!("manifest blocked: {error}"))?;

    let manifest_fingerprint = manifest
        .manifest_fingerprint()
        .map_err(|error| error.to_string())?;
    let recipe_fingerprint = manifest
        .recipe_fingerprint()
        .map_err(|error| error.to_string())?;

    println!("manifest_validation=PASS");
    println!("asset_id={}", manifest.asset_id);
    println!("manifest_fingerprint_blake3={}", manifest_fingerprint.as_str());
    println!("recipe_fingerprint_blake3={}", recipe_fingerprint.as_str());
    println!("declared_representations={}", manifest.representations.len());
    println!("release_qualification=NOT_RUN");
    println!("execution=NOT_RUN");
    println!("reason=manifest validation only; transformation adapters are not implemented");
    Ok(())
}
