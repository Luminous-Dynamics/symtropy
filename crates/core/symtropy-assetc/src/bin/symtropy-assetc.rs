// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::env;
use std::fs;
use std::process::ExitCode;

use symtropy_assetc::{AssetBuildGraph, AssetManifest};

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
    if args.len() != 3 {
        return Err(usage());
    }

    match args[1].as_str() {
        "validate" => validate_manifest(&args[2]),
        "plan" => plan_build_graph(&args[2]),
        _ => Err(usage()),
    }
}

fn usage() -> String {
    concat!(
        "usage:\n",
        "  symtropy-assetc validate <manifest.json>\n",
        "  symtropy-assetc plan <build-graph.json>\n",
        "planning and validation do not execute Blender or export assets"
    )
    .to_owned()
}

fn validate_manifest(path: &str) -> Result<(), String> {
    let input = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let manifest: AssetManifest =
        serde_json::from_str(&input).map_err(|error| format!("invalid manifest JSON: {error}"))?;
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
    println!(
        "manifest_fingerprint_blake3={}",
        manifest_fingerprint.as_str()
    );
    println!("recipe_fingerprint_blake3={}", recipe_fingerprint.as_str());
    println!(
        "declared_representations={}",
        manifest.representations.len()
    );
    println!("release_qualification=NOT_RUN");
    println!("execution=NOT_RUN");
    println!("reason=manifest validation only; transformation adapters are not implemented");
    Ok(())
}

fn plan_build_graph(path: &str) -> Result<(), String> {
    let input = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let graph: AssetBuildGraph = serde_json::from_str(&input)
        .map_err(|error| format!("invalid build graph JSON: {error}"))?;
    let plan = graph
        .plan()
        .map_err(|error| format!("build graph blocked: {error}"))?;
    let fingerprint = plan.fingerprint().map_err(|error| error.to_string())?;

    println!("plan_validation=PASS");
    println!("planned_nodes={}", plan.nodes.len());
    println!("plan_fingerprint_blake3={}", fingerprint.as_str());
    for node in &plan.nodes {
        println!(
            "node={} fingerprint={} cacheable={} dependencies={}",
            node.node_id,
            node.fingerprint.as_str(),
            node.cacheable,
            node.dependencies.join(",")
        );
    }
    println!("execution=NOT_RUN");
    println!("reason=deterministic build plan only; no transformation tool was executed");
    Ok(())
}
