// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Read-only, local Observatory view for the ROOM-TWIN-01 development fixture.
//!
//! This viewer never loads the evaluator truth crosswalk. It verifies the
//! ROOM-TWIN development audit report against exact fixture/profile bytes and
//! report-bound raw RGBA exports. An optional world-experiment pair report is
//! rendered per metric as supplied; this UI does not rerun comparator validation
//! or claim authority over the comparator's dispositions.

use bevy::prelude::*;
use image::{ImageFormat, ImageReader};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Cursor,
    path::{Component, Path, PathBuf},
};

const FIXTURE_PATH: &str = "benchmarks/render/ROOM-TWIN-01.json";
const CAMERA_PROFILE_PATH: &str = "benchmarks/render/ROOM-TWIN-01.camera-profile.json";
const DEFAULT_REPORT_PATH: &str = "target/room-twin/pair-audit.json";

#[derive(Clone)]
struct MetricReportSection {
    heading: String,
    details: String,
}

#[derive(Resource)]
struct ObservatoryView {
    fixture_id: String,
    title: String,
    renderer: String,
    camera_id: String,
    width_px: u32,
    height_px: u32,
    capture_times: String,
    shared_cutoff: String,
    first_distinguishing: String,
    calibration: String,
    audit_status: String,
    audit_detail: String,
    prefix_detail: String,
    artifact_detail: String,
    fixture_digest: String,
    camera_digest: String,
    claim_ceiling: String,
    comparator_report_header: String,
    comparator_metric_sections: Vec<MetricReportSection>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_json(path: &Path) -> Result<(Vec<u8>, Value), String> {
    const MAX_JSON_BYTES: u64 = 8 * 1024 * 1024;
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() || metadata.len() > MAX_JSON_BYTES {
        return Err(format!(
            "{} is not a bounded regular JSON file",
            path.display()
        ));
    }
    let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if u64::try_from(bytes.len()).ok() != Some(metadata.len()) {
        return Err(format!("{} changed while being read", path.display()));
    }
    let value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("{}: invalid JSON: {error}", path.display()))?;
    Ok((bytes, value))
}

fn value_string(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("manifest field {key} is missing or not a string"))
}

fn value_u32(value: &Value, key: &str) -> Result<u32, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|number| u32::try_from(number).ok())
        .ok_or_else(|| format!("manifest field {key} is missing or not a u32"))
}

fn value_f64(value: &Value, key: &str) -> Result<f64, String> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("manifest field {key} is missing or not numeric"))
}

fn require_safe_relative_path(value: &str) -> Result<PathBuf, String> {
    let path = Path::new(value);
    if path.as_os_str().is_empty() || path.is_absolute() {
        return Err("artifact path must be a non-empty relative path".to_owned());
    }
    for component in path.components() {
        if !matches!(component, Component::Normal(_)) {
            return Err(format!("unsafe artifact path: {value}"));
        }
    }
    Ok(path.to_path_buf())
}

fn true_pair(value: &Value) -> bool {
    value.as_array().is_some_and(|items| {
        items.len() == 2 && items.iter().all(|item| item.as_bool() == Some(true))
    })
}

fn verify_export_set(
    run_root: &Path,
    world_directory: &str,
    exports: &Value,
    decoded_digests: &Value,
    width_px: u32,
    height_px: u32,
) -> Result<Vec<Vec<u8>>, String> {
    let exports = exports
        .as_array()
        .ok_or_else(|| format!("{world_directory} raw RGBA exports are missing"))?;
    let decoded_digests = decoded_digests
        .as_array()
        .ok_or_else(|| format!("{world_directory} decoded digest list is missing"))?;
    if exports.len() != 3 || decoded_digests.len() != 3 {
        return Err(format!(
            "{world_directory} must contain exactly three decoded captures"
        ));
    }

    let world_path = run_root.join(world_directory);
    let world_meta = fs::symlink_metadata(&world_path)
        .map_err(|error| format!("{}: {error}", world_path.display()))?;
    if world_meta.file_type().is_symlink() || !world_meta.is_dir() {
        return Err(format!("{world_directory} is not a regular directory"));
    }

    let expected_len = u64::from(width_px)
        .checked_mul(u64::from(height_px))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "RGBA dimensions overflow".to_owned())?;

    let mut verified_frames = Vec::with_capacity(3);
    for (index, (export, decoded_digest)) in exports.iter().zip(decoded_digests.iter()).enumerate()
    {
        let relative = export
            .get("relative_path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{world_directory} export {index} has no relative path"))?;
        let relative = require_safe_relative_path(relative)?;
        let path = world_path.join(relative);
        if let Some(parent) = path.parent() {
            let parent_meta = fs::symlink_metadata(parent)
                .map_err(|error| format!("{}: {error}", parent.display()))?;
            if parent_meta.file_type().is_symlink() || !parent_meta.is_dir() {
                return Err(format!(
                    "{} is not a regular export directory",
                    parent.display()
                ));
            }
        }
        let metadata =
            fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(format!("{} is not a regular export file", path.display()));
        }
        if metadata.len() != expected_len
            || export.get("byte_len").and_then(Value::as_u64) != Some(expected_len)
        {
            return Err(format!(
                "{world_directory} export {index} has an unexpected RGBA byte length"
            ));
        }

        if export.get("width_px").and_then(Value::as_u64) != Some(u64::from(width_px))
            || export.get("height_px").and_then(Value::as_u64) != Some(u64::from(height_px))
            || export.get("pixel_format").and_then(Value::as_str) != Some("rgba8")
            || export.get("color_space").and_then(Value::as_str) != Some("srgb")
            || export.get("color_range").and_then(Value::as_str) != Some("full")
        {
            return Err(format!(
                "{world_directory} export {index} has incompatible pixel semantics"
            ));
        }

        let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let actual_digest = sha256_hex(&bytes);
        let expected_digest = export
            .get("sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{world_directory} export {index} lacks SHA-256"))?;
        if actual_digest != expected_digest || decoded_digest.as_str() != Some(expected_digest) {
            return Err(format!(
                "{world_directory} export {index} digest does not match the audit report"
            ));
        }
        verified_frames.push(bytes);
    }
    Ok(verified_frames)
}

struct ReceiptVerificationContext<'a> {
    run_root: &'a Path,
    expected_digest: &'a str,
    expected_settings_digest: &'a str,
    fixture_digest: &'a str,
    camera_digest: &'a str,
    camera_id: &'a str,
    width_px: u32,
    height_px: u32,
}

fn verify_receipt_metadata(
    context: ReceiptVerificationContext<'_>,
) -> Result<(Value, Value), String> {
    let ReceiptVerificationContext {
        run_root,
        expected_digest,
        expected_settings_digest,
        fixture_digest,
        camera_digest,
        camera_id,
        width_px,
        height_px,
    } = context;
    let receipt_path = "room-twin.capture-receipt.json";
    let (_, receipt_a) = read_json(&run_root.join("world-a").join(receipt_path))?;
    let (_, receipt_b) = read_json(&run_root.join("world-b").join(receipt_path))?;

    for (name, receipt) in [("world A", &receipt_a), ("world B", &receipt_b)] {
        if receipt.get("schema_version").and_then(Value::as_u64) != Some(1)
            || receipt.get("capture_status").and_then(Value::as_str) != Some("complete")
            || receipt.get("capture_complete").and_then(Value::as_bool) != Some(true)
            || receipt.get("qualification_status").and_then(Value::as_str)
                != Some("qualified_metadata")
            || receipt.get("expected_image_count").and_then(Value::as_u64) != Some(3)
            || receipt.get("crate_name").and_then(Value::as_str) != Some("symtropy-demo-capture")
            || receipt
                .get("claim_ceiling")
                .and_then(Value::as_str)
                .is_none_or(|claim| !claim.contains("not-visual-quality-or-physical-validation"))
            || receipt
                .get("qualification_issues")
                .and_then(Value::as_array)
                .is_none_or(|issues| !issues.is_empty())
        {
            return Err(format!(
                "{name} capture receipt is incomplete or lacks qualified metadata"
            ));
        }
        let metadata = &receipt["metadata"];
        if metadata["fixture_id"].as_str() != Some("ROOM-TWIN-01")
            || metadata["fixture_sha256"].as_str() != Some(fixture_digest)
            || metadata["camera_id"].as_str() != Some(camera_id)
            || metadata["renderer_version"].as_str() != Some("bevy-0.19.0")
            || metadata["render_settings_sha256"].as_str() != Some(expected_settings_digest)
            || metadata["width_px"].as_u64() != Some(u64::from(width_px))
            || metadata["height_px"].as_u64() != Some(u64::from(height_px))
            || metadata["simulation_seed"].as_str() != Some("room-twin-no-rng-v1")
            || metadata["simulation_tick"].as_str() != Some("camera-rail-v1")
            || metadata["quality_profile"].as_str() != Some("low-power-720p")
        {
            return Err(format!(
                "{name} capture receipt metadata differs from the frozen ROOM-TWIN contract"
            ));
        }
        for field in [
            "source_commit",
            "gpu_adapter",
            "gpu_driver",
            "render_backend",
            "operating_system",
            "rustc_version",
        ] {
            if metadata[field]
                .as_str()
                .is_none_or(|value| value.trim().is_empty())
            {
                return Err(format!("{name} capture receipt lacks {field}"));
            }
        }
        let source_commit = metadata["source_commit"].as_str().unwrap_or_default();
        if !matches!(source_commit.len(), 40 | 64)
            || !source_commit.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(format!(
                "{name} capture receipt has an invalid source commit"
            ));
        }
    }

    if receipt_a.get("metadata") != receipt_b.get("metadata") {
        return Err("candidate-visible A/B receipt metadata differs".to_owned());
    }
    if receipt_a["metadata"]["render_settings_sha256"].as_str() != Some(expected_settings_digest) {
        return Err("receipt metadata does not bind the report's render settings".to_owned());
    }
    let settings_path = run_root.join("render-settings.json");
    let settings_meta = fs::symlink_metadata(&settings_path)
        .map_err(|error| format!("could not inspect render settings: {error}"))?;
    if settings_meta.file_type().is_symlink()
        || !settings_meta.is_file()
        || settings_meta.len() > 1024 * 1024
    {
        return Err("render-settings.json is not a bounded regular file".to_owned());
    }
    let settings_bytes = fs::read(&settings_path)
        .map_err(|error| format!("could not read render settings: {error}"))?;
    if sha256_hex(&settings_bytes) != expected_settings_digest {
        return Err("render-settings.json digest differs from the audit report".to_owned());
    }
    let settings: Value = serde_json::from_slice(&settings_bytes)
        .map_err(|error| format!("render-settings.json is invalid: {error}"))?;
    if settings["camera_id"].as_str() != Some(camera_id)
        || settings["camera_profile_sha256"].as_str() != Some(camera_digest)
        || settings["renderer"].as_str() != Some("bevy-0.19.0")
        || settings["width_px"].as_u64() != Some(u64::from(width_px))
        || settings["height_px"].as_u64() != Some(u64::from(height_px))
        || settings["capture_times_secs"] != serde_json::json!([1.5, 4.0, 7.0])
        || settings["shadows_enabled"].as_bool() != Some(false)
    {
        return Err("render-settings.json violates the frozen camera/render contract".to_owned());
    }
    let metadata_bytes = serde_json::to_vec(&receipt_a["metadata"])
        .map_err(|error| format!("could not canonicalize receipt metadata: {error}"))?;
    let metadata_digest = sha256_hex(&metadata_bytes);
    if metadata_digest != expected_digest {
        return Err("receipt metadata digest differs from the audit report".to_owned());
    }

    Ok((receipt_a, receipt_b))
}

fn verify_png_set(
    run_root: &Path,
    world_directory: &str,
    receipt: &Value,
    decoded_exports: &[Vec<u8>],
    width_px: u32,
    height_px: u32,
) -> Result<(), String> {
    const MAX_PNG_BYTES: u64 = 256 * 1024 * 1024;
    const MAX_PIXELS: u64 = 20_000_000;
    const CAPTURE_TIMES: [f64; 3] = [1.5, 4.0, 7.0];

    let images = receipt
        .get("images")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{world_directory} receipt has no image records"))?;
    if images.len() != CAPTURE_TIMES.len() || decoded_exports.len() != CAPTURE_TIMES.len() {
        return Err(format!(
            "{world_directory} must contain exactly three PNG/export pairs"
        ));
    }

    let directory = run_root.join(world_directory);
    let directory_meta = fs::symlink_metadata(&directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    if directory_meta.file_type().is_symlink() || !directory_meta.is_dir() {
        return Err(format!(
            "{world_directory} capture directory is not a regular directory"
        ));
    }

    for (index, ((image_record, expected_time), decoded_export)) in images
        .iter()
        .zip(CAPTURE_TIMES)
        .zip(decoded_exports)
        .enumerate()
    {
        if image_record.get("status").and_then(Value::as_str) != Some("verified_png") {
            return Err(format!(
                "{world_directory} PNG {index} was not receipt-verified"
            ));
        }
        let scheduled_time = image_record
            .get("scheduled_time_secs")
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("{world_directory} PNG {index} has no scheduled time"))?;
        if (scheduled_time - expected_time).abs() > 0.01 {
            return Err(format!(
                "{world_directory} PNG {index} has the wrong scheduled time"
            ));
        }

        let expected_name = format!("room-twin_t{expected_time:.1}.png");
        let receipt_path = image_record
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{world_directory} PNG {index} has no receipt path"))?;
        if Path::new(receipt_path)
            .file_name()
            .and_then(|name| name.to_str())
            != Some(expected_name.as_str())
        {
            return Err(format!(
                "{world_directory} PNG {index} receipt path is unexpected"
            ));
        }

        let path = directory.join(expected_name);
        let metadata =
            fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(format!("{} is not a regular PNG file", path.display()));
        }
        if metadata.len() == 0 || metadata.len() > MAX_PNG_BYTES {
            return Err(format!("{} has an invalid PNG byte length", path.display()));
        }

        let png_bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        if u64::try_from(png_bytes.len()).ok() != Some(metadata.len()) {
            return Err(format!("{} changed while being read", path.display()));
        }
        if image_record.get("byte_len").and_then(Value::as_u64) != Some(metadata.len()) {
            return Err(format!(
                "{world_directory} PNG {index} length differs from its receipt"
            ));
        }
        let png_digest = sha256_hex(&png_bytes);
        if image_record.get("sha256").and_then(Value::as_str) != Some(png_digest.as_str()) {
            return Err(format!(
                "{world_directory} PNG {index} digest differs from its receipt"
            ));
        }

        let dimensions =
            ImageReader::with_format(Cursor::new(png_bytes.as_slice()), ImageFormat::Png)
                .into_dimensions()
                .map_err(|error| format!("{world_directory} PNG {index} dimensions: {error}"))?;
        let pixel_count = u64::from(dimensions.0)
            .checked_mul(u64::from(dimensions.1))
            .ok_or_else(|| format!("{world_directory} PNG {index} pixel count overflow"))?;
        if pixel_count == 0
            || pixel_count > MAX_PIXELS
            || dimensions != (width_px, height_px)
            || image_record.get("width_px").and_then(Value::as_u64) != Some(u64::from(width_px))
            || image_record.get("height_px").and_then(Value::as_u64) != Some(u64::from(height_px))
        {
            return Err(format!(
                "{world_directory} PNG {index} dimensions differ from the fixture"
            ));
        }

        let decoded = image::load_from_memory_with_format(&png_bytes, ImageFormat::Png)
            .map_err(|error| format!("{world_directory} PNG {index} decode failed: {error}"))?
            .to_rgba8()
            .into_raw();
        if &decoded != decoded_export {
            return Err(format!(
                "{world_directory} PNG {index} decoded bytes differ from the raw RGBA8 export"
            ));
        }
    }
    Ok(())
}

fn verify_report(
    report: &Value,
    run_root: &Path,
    fixture_digest: &str,
    camera_digest: &str,
    width_px: u32,
    height_px: u32,
    camera_id: &str,
) -> Result<(), String> {
    if report.get("schema_version").and_then(Value::as_u64) != Some(1)
        || report.get("fixture_id").and_then(Value::as_str) != Some("ROOM-TWIN-01")
        || report.get("camera_id").and_then(Value::as_str) != Some(camera_id)
        || report.get("result").and_then(Value::as_str) != Some("DEVELOPMENT_PIXEL_AUDIT_PASS")
    {
        return Err("audit report identity, schema or result is not qualified".to_owned());
    }

    if report.get("fixture_sha256").and_then(Value::as_str) != Some(fixture_digest)
        || report.get("camera_profile_sha256").and_then(Value::as_str) != Some(camera_digest)
    {
        return Err("audit report does not bind the current fixture and camera profile".to_owned());
    }

    let dimensions = report
        .get("dimensions_px")
        .and_then(Value::as_array)
        .ok_or_else(|| "audit report has no dimensions".to_owned())?;
    if dimensions.len() != 2
        || dimensions[0].as_u64() != Some(u64::from(width_px))
        || dimensions[1].as_u64() != Some(u64::from(height_px))
    {
        return Err("audit report dimensions differ from the frozen fixture".to_owned());
    }

    if !true_pair(&report["prefix_byte_equivalence"])
        || !true_pair(&report["within_world_prefix_stability"])
        || report
            .get("final_observation_distinguishes_worlds")
            .and_then(Value::as_bool)
            != Some(true)
    {
        return Err("audit report failed the prefix/reveal assertions".to_owned());
    }

    let metadata_digest = report
        .get("candidate_visible_metadata_sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| "audit report has no candidate-visible metadata digest".to_owned())?;
    let settings_digest = report
        .get("render_settings_sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| "audit report has no render-settings digest".to_owned())?;
    let (receipt_a, receipt_b) = verify_receipt_metadata(ReceiptVerificationContext {
        run_root,
        expected_digest: metadata_digest,
        expected_settings_digest: settings_digest,
        fixture_digest,
        camera_digest,
        camera_id,
        width_px,
        height_px,
    })?;

    let world_a_frames = verify_export_set(
        run_root,
        "world-a",
        &report["world_a_raw_rgba_exports"],
        &report["world_a_decoded_rgba_sha256"],
        width_px,
        height_px,
    )?;
    let world_b_frames = verify_export_set(
        run_root,
        "world-b",
        &report["world_b_raw_rgba_exports"],
        &report["world_b_decoded_rgba_sha256"],
        width_px,
        height_px,
    )?;
    if world_a_frames[0] != world_a_frames[1]
        || world_b_frames[0] != world_b_frames[1]
        || world_a_frames[0] != world_b_frames[0]
        || world_a_frames[1] != world_b_frames[1]
        || world_a_frames[2] == world_b_frames[2]
    {
        return Err(
            "raw RGBA bytes do not independently reproduce the reported pair assertions".to_owned(),
        );
    }
    verify_png_set(
        run_root,
        "world-a",
        &receipt_a,
        &world_a_frames,
        width_px,
        height_px,
    )?;
    verify_png_set(
        run_root,
        "world-b",
        &receipt_b,
        &world_b_frames,
        width_px,
        height_px,
    )?;
    Ok(())
}

const MAX_DISPLAY_TEXT_CHARS: usize = 512;
const MAX_DISPLAY_METRICS: usize = 64;

fn bounded_display_text(value: &str) -> String {
    let mut chars = value.chars();
    let prefix = chars
        .by_ref()
        .take(MAX_DISPLAY_TEXT_CHARS)
        .collect::<String>();
    if chars.next().is_some() {
        format!("{prefix}… [truncated]")
    } else {
        prefix
    }
}

fn display_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .map(bounded_display_text)
        .unwrap_or_else(|| "unspecified".to_owned())
}

fn required_display_string(
    value: &Value,
    key: &str,
    label: &str,
    max_chars: usize,
) -> Result<String, String> {
    let field = value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .ok_or_else(|| format!("{label}.{key} is missing or is not a non-empty string"))?;
    if field.chars().count() > max_chars {
        return Err(format!("{label}.{key} exceeds the display contract limit"));
    }
    Ok(field.to_owned())
}

fn validate_display_evidence_ref(value: &Value, label: &str) -> Result<(), String> {
    let artifact_id = required_display_string(value, "artifact_id", label, 128)?;
    let kind = required_display_string(value, "kind", label, 128)?;
    let uri = required_display_string(value, "uri", label, 2048)?;
    let digest = required_display_string(value, "sha256", label, 64)?;
    let media_type = required_display_string(value, "media_type", label, 128)?;
    let visibility = required_display_string(value, "visibility", label, 32)?;
    if artifact_id.trim().is_empty() || uri.trim().is_empty() || media_type.trim().is_empty() {
        return Err(format!("{label} has an empty required evidence field"));
    }
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return Err(format!("{label} has a malformed SHA-256 display field"));
    }
    if !matches!(
        visibility.as_str(),
        "evaluator_only" | "owner_internal" | "candidate_visible" | "public_metadata"
    ) {
        return Err(format!("{label} has an unsupported display visibility"));
    }
    if !matches!(
        kind.as_str(),
        "scenario"
            | "initial_state"
            | "checkpoint"
            | "build"
            | "physics_profile"
            | "policy"
            | "observation_profile"
            | "action_prediction"
            | "action_schema"
            | "intervention"
            | "causal_contract"
            | "randomness_coupling"
            | "randomness_draw_ledger"
            | "fidelity_profile"
            | "fidelity_domain"
            | "budget_profile"
            | "training_data"
            | "resource_receipt"
            | "execution_trace"
            | "render_capture"
            | "simulation_output"
            | "measurement"
            | "evaluation_report"
            | "uncertainty"
            | "other"
            | "run_manifest"
            | "toolchain_lock"
            | "observation_schedule"
    ) {
        return Err(format!("{label} has an unsupported display evidence kind"));
    }
    Ok(())
}

fn evidence_summary(value: &Value) -> String {
    let kind = display_field(value, "kind");
    let artifact_id = display_field(value, "artifact_id");
    let digest = value
        .get("sha256")
        .and_then(Value::as_str)
        .map(|digest| digest.chars().take(16).collect::<String>())
        .unwrap_or_else(|| "no digest".to_owned());
    let visibility = display_field(value, "visibility");
    format!("{kind} · {artifact_id} · sha256:{digest} · {visibility}")
}

fn parse_comparator_report(
    report_bytes: &[u8],
    source_label: &str,
) -> Result<(String, Vec<MetricReportSection>), String> {
    let report: Value = serde_json::from_slice(report_bytes).map_err(|error| {
        format!("{source_label}: comparator report JSON could not be parsed: {error}")
    })?;
    if report.get("schema_version").and_then(Value::as_str) != Some("0.1") {
        return Err(format!(
            "{source_label}: unsupported comparator report schema version"
        ));
    }

    let comparison_id = required_display_string(&report, "comparison_id", "report", 128)?;
    let left_run_id = required_display_string(&report, "left_run_id", "report", 128)?;
    let right_run_id = required_display_string(&report, "right_run_id", "report", 128)?;
    let auditor = report
        .get("auditor")
        .filter(|value| value.is_object())
        .ok_or_else(|| format!("{source_label}: comparator auditor metadata is missing"))?;
    let auditor_name = required_display_string(auditor, "name", "auditor", 128)?;
    let auditor_version = required_display_string(auditor, "version", "auditor", 128)?;
    let build_digest = required_display_string(auditor, "build_digest", "auditor", 64)?;
    if build_digest.len() != 64
        || !build_digest
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return Err(format!("{source_label}: auditor build_digest is malformed"));
    }

    let left_manifest = report
        .get("left_manifest_ref")
        .filter(|value| value.is_object())
        .ok_or_else(|| format!("{source_label}: left manifest reference is missing"))?;
    validate_display_evidence_ref(left_manifest, "left_manifest_ref")?;
    if left_manifest.get("kind").and_then(Value::as_str) != Some("run_manifest")
        || !matches!(
            left_manifest.get("visibility").and_then(Value::as_str),
            Some("evaluator_only" | "owner_internal")
        )
    {
        return Err(format!(
            "{source_label}: left manifest reference has an invalid display access plane"
        ));
    }

    let right_manifest = report
        .get("right_manifest_ref")
        .filter(|value| value.is_object())
        .ok_or_else(|| format!("{source_label}: right manifest reference is missing"))?;
    validate_display_evidence_ref(right_manifest, "right_manifest_ref")?;
    if right_manifest.get("kind").and_then(Value::as_str) != Some("run_manifest")
        || !matches!(
            right_manifest.get("visibility").and_then(Value::as_str),
            Some("evaluator_only" | "owner_internal")
        )
    {
        return Err(format!(
            "{source_label}: right manifest reference has an invalid display access plane"
        ));
    }

    let header = format!(
        "PRESENTATION ONLY · no comparator validation is rerun here\nComparison: {}\nRuns: {} ↔ {}\nAuditor: {} {} · build sha256:{}\nLeft: {}\nRight: {}",
        bounded_display_text(&comparison_id),
        bounded_display_text(&left_run_id),
        bounded_display_text(&right_run_id),
        bounded_display_text(&auditor_name),
        bounded_display_text(&auditor_version),
        &build_digest[..16],
        evidence_summary(left_manifest),
        evidence_summary(right_manifest),
    );

    let metrics = report
        .get("metrics")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{source_label}: metrics is missing or not an array"))?;
    if metrics.is_empty() {
        return Err(format!(
            "{source_label}: metrics contains no metric records"
        ));
    }

    let mut sections = Vec::new();
    let mut seen_metric_ids = std::collections::BTreeSet::new();
    for metric in metrics.iter().take(MAX_DISPLAY_METRICS) {
        if !metric.is_object() {
            return Err(format!(
                "{source_label}: each metric display record must be an object"
            ));
        }
        let metric_id = required_display_string(metric, "metric_id", "metric", 128)?;
        let disposition = required_display_string(metric, "disposition", "metric", 32)?;
        if !matches!(
            disposition.as_str(),
            "COMPARABLE" | "NON_COMPARABLE" | "INVALID" | "UNSUPPORTED"
        ) {
            return Err(format!(
                "{source_label}: metric {metric_id} has an unknown display disposition"
            ));
        }
        let scope = required_display_string(metric, "scope", "metric", 64)?;
        if !matches!(
            scope.as_str(),
            "same_process"
                | "same_build_cross_process"
                | "same_platform"
                | "cross_platform"
                | "matched_physical_reference"
                | "real_world_deployment"
        ) {
            return Err(format!(
                "{source_label}: metric {metric_id} has an unknown display scope"
            ));
        }
        if !seen_metric_ids.insert(metric_id.clone()) {
            return Err(format!("{source_label}: duplicate metric_id {metric_id}"));
        }
        let invariants = metric
            .get("invariants")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                format!("{source_label}: metric {metric_id} invariants is not an array")
            })?;
        let deltas = metric
            .get("causal_delta")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                format!("{source_label}: metric {metric_id} causal_delta is not an array")
            })?;
        let reasons = metric
            .get("reasons")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{source_label}: metric {metric_id} reasons is not an array"))?;
        if reasons.iter().any(|reason| !reason.is_string()) {
            return Err(format!(
                "{source_label}: metric {metric_id} contains a non-string reason"
            ));
        }

        for invariant in invariants {
            if !invariant.is_object() {
                return Err(format!(
                    "{source_label}: metric {metric_id} contains a malformed invariant display record"
                ));
            }
            required_display_string(invariant, "path", "invariant", 512)?;
            required_display_string(invariant, "reason", "invariant", 2048)?;
            let status = required_display_string(invariant, "status", "invariant", 32)?;
            if !matches!(
                status.as_str(),
                "match" | "mismatch" | "unknown" | "not_applicable"
            ) {
                return Err(format!(
                    "{source_label}: metric {metric_id} has an unknown invariant display status"
                ));
            }
        }

        for delta in deltas {
            if !delta.is_object() {
                return Err(format!(
                    "{source_label}: metric {metric_id} contains a malformed causal_delta display record"
                ));
            }
            let category = required_display_string(delta, "category", "causal_delta", 128)?;
            required_display_string(delta, "description", "causal_delta", 2048)?;
            if !matches!(
                category.as_str(),
                "declared_intervention"
                    | "recomputed_descendant"
                    | "qualified_shared_exogenous"
                    | "branch_local_exogenous"
                    | "numerical_or_scheduling_variation"
                    | "unknown"
            ) {
                return Err(format!(
                    "{source_label}: metric {metric_id} has an unknown causal-delta display category"
                ));
            }
            if let Some(reference) = delta.get("evidence_ref").filter(|value| !value.is_null()) {
                validate_display_evidence_ref(reference, "causal_delta.evidence_ref")?;
            }
        }

        let claim_ceiling = metric
            .get("claim_ceiling")
            .and_then(Value::as_str)
            .map(bounded_display_text)
            .unwrap_or_else(|| "not supplied".to_owned());
        let mut detail_lines = vec![format!("Scope: {}", bounded_display_text(&scope))];

        detail_lines.push("Reasons:".to_owned());
        if reasons.is_empty() {
            detail_lines.push("  None recorded.".to_owned());
        } else {
            for reason in reasons.iter().take(12).filter_map(Value::as_str) {
                detail_lines.push(format!("  • {}", bounded_display_text(reason)));
            }
            if reasons.len() > 12 {
                detail_lines.push(format!("  … and {} more", reasons.len() - 12));
            }
        }

        detail_lines.push("Field invariants:".to_owned());
        if invariants.is_empty() {
            detail_lines.push("  None recorded.".to_owned());
        } else {
            for invariant in invariants.iter().take(16) {
                detail_lines.push(format!(
                    "  {} · {} — {}",
                    display_field(invariant, "status"),
                    display_field(invariant, "path"),
                    display_field(invariant, "reason"),
                ));
            }
            if invariants.len() > 16 {
                detail_lines.push(format!("  … and {} more", invariants.len() - 16));
            }
        }

        detail_lines.push("Declared causal-delta record:".to_owned());
        if deltas.is_empty() {
            detail_lines.push("  None recorded.".to_owned());
        } else {
            for delta in deltas.iter().take(8) {
                detail_lines.push(format!(
                    "  {} — {}",
                    display_field(delta, "category"),
                    display_field(delta, "description"),
                ));
                if let Some(reference) = delta.get("evidence_ref").filter(|value| !value.is_null())
                {
                    detail_lines.push(format!("    Evidence: {}", evidence_summary(reference)));
                }
            }
            if deltas.len() > 8 {
                detail_lines.push(format!("  … and {} more", deltas.len() - 8));
            }
        }

        detail_lines.push(format!("Claim ceiling: {claim_ceiling}"));
        sections.push(MetricReportSection {
            heading: format!("{} · {}", bounded_display_text(&metric_id), disposition),
            details: detail_lines.join("\n"),
        });
    }

    if metrics.len() > MAX_DISPLAY_METRICS {
        sections.push(MetricReportSection {
            heading: "Additional metrics omitted from display".to_owned(),
            details: format!(
                "{} more metric records were omitted by the Observatory display limit. The source comparator report remains unchanged.",
                metrics.len() - MAX_DISPLAY_METRICS
            ),
        });
    }
    Ok((header, sections))
}

fn load_comparator_report(
    repository_root: &Path,
    report_override: Option<PathBuf>,
) -> (String, Vec<MetricReportSection>) {
    let Some(path) = report_override else {
        return (
            "No comparator pair report supplied. Pass it as the second command-line argument. This panel is presentation-only.".to_owned(),
            Vec::new(),
        );
    };
    let path = if path.is_absolute() {
        path
    } else {
        repository_root.join(path)
    };
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) => {
            return (
                format!("Comparator report unavailable: {}: {error}", path.display()),
                Vec::new(),
            );
        }
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() || metadata.len() > 8 * 1024 * 1024
    {
        return (
            format!(
                "Comparator report not displayed: {} is not a bounded regular file",
                path.display()
            ),
            Vec::new(),
        );
    }
    match fs::read(&path) {
        Ok(bytes) => match parse_comparator_report(&bytes, &path.display().to_string()) {
            Ok((header, sections)) => (header, sections),
            Err(error) => (
                format!("Comparator report not displayed: {error}"),
                Vec::new(),
            ),
        },
        Err(error) => (
            format!("Comparator report unavailable: {}: {error}", path.display()),
            Vec::new(),
        ),
    }
}

fn load_view(
    report_override: Option<PathBuf>,
    comparator_report_override: Option<PathBuf>,
) -> Result<ObservatoryView, String> {
    let repository_root = env::current_dir().map_err(|error| error.to_string())?;
    let fixture_path = repository_root.join(FIXTURE_PATH);
    let camera_path = repository_root.join(CAMERA_PROFILE_PATH);

    let (fixture_bytes, fixture) = read_json(&fixture_path)?;
    let (camera_bytes, camera) = read_json(&camera_path)?;
    let fixture_digest = sha256_hex(&fixture_bytes);
    let camera_digest = sha256_hex(&camera_bytes);

    let fixture_id = value_string(&fixture, "fixture_id")?;
    if fixture_id != "ROOM-TWIN-01" {
        return Err(format!("unsupported fixture id: {fixture_id}"));
    }
    if value_u32(&fixture, "schema_version")? != 1
        || value_u32(&camera, "schema_version")? != 1
        || value_string(&camera, "fixture_id")? != fixture_id
    {
        return Err("fixture/camera profile schema or identity mismatch".to_owned());
    }

    let title = value_string(&fixture, "title")?;
    let renderer = value_string(&fixture["render"], "engine")?;
    let camera_id = value_string(&fixture["camera"], "camera_id")?;
    let width_px = value_u32(&fixture["render"], "width_px")?;
    let height_px = value_u32(&fixture["render"], "height_px")?;
    let capture_times = fixture["capture"]["schedule_secs"]
        .as_array()
        .ok_or_else(|| "fixture capture schedule is missing".to_owned())?
        .iter()
        .map(|value| {
            value
                .as_f64()
                .map(|number| format!("{number:.1}s"))
                .ok_or_else(|| "fixture capture schedule contains a non-number".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?
        .join("  ·  ");
    let shared_cutoff = value_f64(&fixture["capture"], "shared_prefix_cutoff_secs")?;
    let first_distinguishing =
        value_f64(&fixture["capture"], "first_distinguishing_observation_secs")?;
    let calibration = camera["calibration"]["status"]
        .as_str()
        .unwrap_or("unknown")
        .to_owned();

    if camera["pose_delivery"]["status"] != "not_agent_visible"
        || camera["image"]["pixel_format"] != "rgba8"
        || camera["image"]["width_px"] != width_px
        || camera["image"]["height_px"] != height_px
    {
        return Err("camera profile violates the candidate-visible RGB contract".to_owned());
    }

    let default_report = repository_root.join(DEFAULT_REPORT_PATH);
    let report_path = report_override
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                repository_root.join(path)
            }
        })
        .unwrap_or(default_report);

    let (audit_status, audit_detail, prefix_detail, artifact_detail) = match fs::read(&report_path)
    {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (
            "FIXTURE LOADED · AUDIT NOT RUN".to_owned(),
            format!(
                "No audit report found at {}. Run the pair capture first.",
                report_path.display()
            ),
            concat!(
                "Expected observations: two identical prefix captures, ",
                "followed by one distinguishing capture.",
            )
            .to_owned(),
            "No captured artifacts have been verified by this viewer.".to_owned(),
        ),
        Err(error) => (
            "AUDIT REPORT UNREADABLE".to_owned(),
            format!("{}: {error}", report_path.display()),
            "No pixel-equivalence claim is available.".to_owned(),
            "Raw artifacts remain unverified.".to_owned(),
        ),
        Ok(report_bytes) => match serde_json::from_slice::<Value>(&report_bytes) {
            Err(error) => (
                "AUDIT REPORT INVALID".to_owned(),
                format!("{}: invalid JSON: {error}", report_path.display()),
                "No pixel-equivalence claim is available.".to_owned(),
                "Raw artifacts remain unverified.".to_owned(),
            ),
            Ok(report) => {
                let run_root = report_path
                    .parent()
                    .filter(|parent| !parent.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                match verify_report(
                    &report,
                    run_root,
                    &fixture_digest,
                    &camera_digest,
                    width_px,
                    height_px,
                    &camera_id,
                ) {
                    Err(error) => (
                        "AUDIT INVALID · NOT QUALIFIED".to_owned(),
                        error,
                        "The report failed fixture, receipt, or export checks.".to_owned(),
                        "A source receipt or raw RGBA artifact failed verification.".to_owned(),
                    ),
                    Ok(()) => {
                        let (_, verified_receipt) = read_json(
                            &run_root
                                .join("world-a")
                                .join("room-twin.capture-receipt.json"),
                        )?;
                        let metadata = &verified_receipt["metadata"];
                        let capture_context = format!(
                            "Source commit: {}\nGPU: {} / {}\nBackend: {}\nOS: {}\nToolchain: {}",
                            metadata["source_commit"].as_str().unwrap_or("unknown"),
                            metadata["gpu_adapter"].as_str().unwrap_or("unknown"),
                            metadata["gpu_driver"].as_str().unwrap_or("unknown"),
                            metadata["render_backend"].as_str().unwrap_or("unknown"),
                            metadata["operating_system"].as_str().unwrap_or("unknown"),
                            metadata["rustc_version"].as_str().unwrap_or("unknown"),
                        );
                        (
                            "DEVELOPMENT PIXEL AUDIT VERIFIED".to_owned(),
                            format!(
                                "Verified against {}. Prefix frames match; final frame differs.\n{}",
                                report_path.display(),
                                capture_context
                            ),
                            concat!(
                                "Prefix equality: 2 / 2. Within-world stability: 2 / 2. ",
                                "Final observation distinguishes the pair: yes.",
                            )
                            .to_owned(),
                            concat!(
                                "All six raw RGBA8 exports and original PNG decodes match ",
                                "their receipt/report-bound digests and byte lengths.",
                            )
                            .to_owned(),
                        )
                    }
                }
            }
        },
    };

    let (comparator_report_header, comparator_metric_sections) =
        load_comparator_report(&repository_root, comparator_report_override);

    Ok(ObservatoryView {
        fixture_id,
        title,
        renderer,
        camera_id,
        width_px,
        height_px,
        capture_times,
        shared_cutoff: format!("{shared_cutoff:.1}s"),
        first_distinguishing: format!("{first_distinguishing:.1}s"),
        calibration,
        audit_status,
        audit_detail,
        prefix_detail,
        artifact_detail,
        fixture_digest,
        camera_digest,
        claim_ceiling: concat!(
            "Synthetic topology-identifiability fixture only. ",
            "Not blind custody, physical camera calibration, real-world SLAM, ",
            "map accuracy, or model-performance evidence. GPU metadata is caller-declared, ",
            "not hardware-attested.",
        )
        .to_owned(),
        comparator_report_header,
        comparator_metric_sections,
    })
}

fn setup_ui(mut commands: Commands, view: Res<ObservatoryView>) {
    commands.spawn(Camera2d);
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(14.0),
                padding: UiRect::all(Val::Px(28.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.025, 0.035, 0.05)),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("SYMTROPY  /  OBSERVATORY"),
                TextFont {
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(Color::srgb(0.35, 0.90, 0.82)),
            ));
            root.spawn((
                Text::new("READ-ONLY RUN INSPECTOR  ·  DEVELOPMENT FIXTURE"),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.58, 0.70, 0.75)),
            ));

            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.10, 0.14)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new(format!(
                        "{}  /  {}\nRenderer: {}    Camera: {}    Image: {} × {}\nCapture schedule: {}",
                        view.fixture_id,
                        view.title,
                        view.renderer,
                        view.camera_id,
                        view.width_px,
                        view.height_px,
                        view.capture_times
                    )),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.87, 0.91, 0.94)),
                ));
            });

            root.spawn((
                Text::new("WORLD-EXPERIMENT COMPARATOR  ·  READ-ONLY PRESENTATION"),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(0.68, 0.82, 0.89)),
            ));
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.10, 0.14)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new(view.comparator_report_header.clone()),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.76, 0.84, 0.88)),
                ));
            });
            for metric in &view.comparator_metric_sections {
                root.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.065, 0.085, 0.12)),
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new(metric.heading.clone()),
                        TextFont {
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 0.91, 0.93)),
                    ));
                    card.spawn((
                        Text::new(metric.details.clone()),
                        TextFont {
                            font_size: FontSize::Px(11.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.72, 0.79, 0.83)),
                    ));
                });
            }

            let status_color = if view.audit_status.starts_with("DEVELOPMENT PIXEL") {
                Color::srgb(0.35, 0.88, 0.63)
            } else if view.audit_status.starts_with("FIXTURE LOADED") {
                Color::srgb(0.88, 0.74, 0.39)
            } else {
                Color::srgb(0.92, 0.48, 0.43)
            };
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.10, 0.14)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new(format!("{}\n{}", view.audit_status, view.audit_detail)),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(status_color),
                ));
            });

            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.10, 0.14)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new(format!(
                        "OBSERVATION TIMELINE\nShared-prefix cutoff: {}    First distinguishing observation: {}\n{}\n{}",
                        view.shared_cutoff,
                        view.first_distinguishing,
                        view.prefix_detail,
                        view.artifact_detail
                    )),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.82, 0.88, 0.91)),
                ));
            });

            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.10, 0.14)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new(format!(
                        "SOURCE IDENTITY\nFixture SHA-256: {}\nCamera-profile SHA-256: {}\nCamera calibration: {}",
                        view.fixture_digest,
                        view.camera_digest,
                        view.calibration
                    )),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.68, 0.78, 0.83)),
                ));
            });

            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.07, 0.08)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new(format!(
                        "CLAIM CEILING\n{}\nEvaluator-only A/B metadata is not loaded by this viewer.",
                        view.claim_ceiling
                    )),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.90, 0.75, 0.72)),
                ));
            });
        });
}

fn main() {
    let mut arguments = env::args_os().skip(1);
    let report_override = arguments.next().map(PathBuf::from);
    let comparator_report_override = arguments.next().map(PathBuf::from);
    let view = match load_view(report_override, comparator_report_override) {
        Ok(view) => view,
        Err(error) => {
            eprintln!("room-twin-observatory: {error}");
            std::process::exit(1);
        }
    };

    App::new()
        .insert_resource(view)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Symtropy Observatory — ROOM-TWIN-01".to_owned(),
                resolution: (1280, 820).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup_ui)
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artifact_paths_reject_parent_traversal_and_absolute_paths() {
        assert!(require_safe_relative_path("decoded-rgba8/frame-0001.rgba8").is_ok());
        assert!(require_safe_relative_path("../secret.json").is_err());
        assert!(require_safe_relative_path("/tmp/secret.json").is_err());
    }

    #[test]
    fn byte_equivalence_requires_both_prefix_frames() {
        assert!(true_pair(&serde_json::json!([true, true])));
        assert!(!true_pair(&serde_json::json!([true, false])));
        assert!(!true_pair(&serde_json::json!([true])));
        assert!(!true_pair(&serde_json::json!([true, true, true])));
    }

    #[test]
    fn comparator_report_is_rendered_per_metric_without_global_disposition() {
        let report = serde_json::json!({
            "schema_version": "0.1",
            "comparison_id": "comparison-001",
            "left_run_id": "baseline-001",
            "right_run_id": "intervention-001",
            "auditor": {
                "name": "symtropy-world-experiment-comparator",
                "version": "0.1",
                "build_digest": "a".repeat(64)
            },
            "left_manifest_ref": {
                "artifact_id": "left-manifest",
                "kind": "run_manifest",
                "uri": "runs/left.json",
                "sha256": "b".repeat(64),
                "media_type": "application/json",
                "visibility": "owner_internal"
            },
            "right_manifest_ref": {
                "artifact_id": "right-manifest",
                "kind": "run_manifest",
                "uri": "runs/right.json",
                "sha256": "c".repeat(64),
                "media_type": "application/json",
                "visibility": "owner_internal"
            },
            "metrics": [
                {
                    "metric_id": "task-success",
                    "disposition": "COMPARABLE",
                    "scope": "same_platform",
                    "invariants": [{
                        "path": "scenario.content_digest",
                        "status": "match",
                        "reason": "Exact scenario bytes match."
                    }],
                    "causal_delta": [{
                        "category": "declared_intervention",
                        "description": "The intervention branch opens door-main.",
                        "evidence_ref": {
                            "artifact_id": "intervention-001",
                            "kind": "intervention",
                            "uri": "evidence/intervention.json",
                            "sha256": "d".repeat(64),
                            "media_type": "application/json",
                            "visibility": "owner_internal"
                        }
                    }],
                    "reasons": [],
                    "claim_ceiling": "Input comparability only."
                },
                {
                    "metric_id": "action-utility",
                    "disposition": "UNSUPPORTED",
                    "scope": "same_platform",
                    "invariants": [],
                    "causal_delta": [],
                    "reasons": ["No candidate-visible action_prediction artifact."],
                    "claim_ceiling": "No action-utility comparison is qualified."
                }
            ]
        });
        let bytes = serde_json::to_vec(&report).expect("report fixture should serialize");
        let (header, sections) =
            parse_comparator_report(&bytes, "fixture.json").expect("report should be displayable");

        assert!(header.contains("PRESENTATION ONLY"));
        assert!(header.contains("baseline-001"));
        assert_eq!(sections.len(), 2);
        assert!(sections[0].heading.contains("task-success"));
        assert!(sections[0].heading.contains("COMPARABLE"));
        assert!(sections[0].details.contains("scenario.content_digest"));
        assert!(sections[0].details.contains("declared_intervention"));
        assert!(sections[0].details.contains("intervention-001"));
        assert!(sections[1].heading.contains("action-utility"));
        assert!(sections[1].heading.contains("UNSUPPORTED"));
        assert!(
            sections[1]
                .details
                .contains("No candidate-visible action_prediction")
        );
    }

    #[test]
    fn comparator_report_rejects_unknown_schema_version_for_display() {
        let report = serde_json::json!({
            "schema_version": "2.0",
            "metrics": []
        });
        let bytes = serde_json::to_vec(&report).expect("report fixture should serialize");
        assert!(parse_comparator_report(&bytes, "future-report.json").is_err());
    }

    #[test]
    fn comparator_report_rejects_unknown_metric_disposition() {
        let mut report = serde_json::json!({
            "schema_version": "0.1",
            "comparison_id": "comparison-001",
            "left_run_id": "left",
            "right_run_id": "right",
            "auditor": {
                "name": "comparator",
                "version": "0.1",
                "build_digest": "a".repeat(64)
            },
            "left_manifest_ref": {
                "artifact_id": "left-manifest", "kind": "run_manifest",
                "uri": "left.json", "sha256": "b".repeat(64),
                "media_type": "application/json", "visibility": "owner_internal"
            },
            "right_manifest_ref": {
                "artifact_id": "right-manifest", "kind": "run_manifest",
                "uri": "right.json", "sha256": "c".repeat(64),
                "media_type": "application/json", "visibility": "owner_internal"
            },
            "metrics": [{
                "metric_id": "task-success", "disposition": "PASS",
                "scope": "same_platform", "invariants": [],
                "causal_delta": [], "reasons": [], "claim_ceiling": "inputs only"
            }]
        });
        let bytes = serde_json::to_vec(&report).expect("report should serialize");
        assert!(parse_comparator_report(&bytes, "invalid-disposition.json").is_err());

        report["metrics"][0]["disposition"] = Value::String("COMPARABLE".to_owned());
        report["metrics"][0]["invariants"] = serde_json::json!([{
            "path": "scenario.digest",
            "status": "pass",
            "reason": "This status is not part of the comparator contract."
        }]);
        let bytes = serde_json::to_vec(&report).expect("report should serialize");
        assert!(parse_comparator_report(&bytes, "invalid-invariant.json").is_err());
    }

    #[test]
    fn comparator_report_rejects_duplicate_metric_ids_and_unknown_scopes() {
        let base = serde_json::json!({
            "schema_version": "0.1",
            "comparison_id": "comparison-001",
            "left_run_id": "left",
            "right_run_id": "right",
            "auditor": {
                "name": "comparator",
                "version": "0.1",
                "build_digest": "a".repeat(64)
            },
            "left_manifest_ref": {
                "artifact_id": "left-manifest", "kind": "run_manifest",
                "uri": "left.json", "sha256": "b".repeat(64),
                "media_type": "application/json", "visibility": "owner_internal"
            },
            "right_manifest_ref": {
                "artifact_id": "right-manifest", "kind": "run_manifest",
                "uri": "right.json", "sha256": "c".repeat(64),
                "media_type": "application/json", "visibility": "owner_internal"
            },
            "metrics": [{
                "metric_id": "task-success", "disposition": "COMPARABLE",
                "scope": "same_platform", "invariants": [],
                "causal_delta": [], "reasons": [], "claim_ceiling": "inputs only"
            }]
        });
        let mut duplicate = base.clone();
        let repeated_metric = duplicate["metrics"][0].clone();
        duplicate["metrics"]
            .as_array_mut()
            .expect("metrics array")
            .push(repeated_metric);
        let bytes = serde_json::to_vec(&duplicate).expect("report should serialize");
        assert!(parse_comparator_report(&bytes, "duplicate-metric.json").is_err());

        let mut unknown_scope = base;
        unknown_scope["metrics"][0]["scope"] = Value::String("everything_passes".to_owned());
        let bytes = serde_json::to_vec(&unknown_scope).expect("report should serialize");
        assert!(parse_comparator_report(&bytes, "unknown-scope.json").is_err());
    }

    #[test]
    fn comparator_report_truncates_untrusted_display_text() {
        let long_reason = "x".repeat(MAX_DISPLAY_TEXT_CHARS + 100);
        let report = serde_json::json!({
            "schema_version": "0.1",
            "comparison_id": "comparison-001",
            "left_run_id": "left",
            "right_run_id": "right",
            "auditor": {
                "name": "comparator",
                "version": "0.1",
                "build_digest": "a".repeat(64)
            },
            "left_manifest_ref": {
                "artifact_id": "left-manifest", "kind": "run_manifest",
                "uri": "left.json", "sha256": "b".repeat(64),
                "media_type": "application/json", "visibility": "owner_internal"
            },
            "right_manifest_ref": {
                "artifact_id": "right-manifest", "kind": "run_manifest",
                "uri": "right.json", "sha256": "c".repeat(64),
                "media_type": "application/json", "visibility": "owner_internal"
            },
            "metrics": [{
                "metric_id": "task-success", "disposition": "UNSUPPORTED",
                "scope": "same_platform", "invariants": [],
                "causal_delta": [], "reasons": [long_reason], "claim_ceiling": long_reason
            }]
        });
        let bytes = serde_json::to_vec(&report).expect("report should serialize");
        let (_, sections) = parse_comparator_report(&bytes, "long-text.json")
            .expect("display contract should parse");
        assert!(sections[0].details.contains("[truncated]"));
        assert!(sections[0].details.len() < (2 * MAX_DISPLAY_TEXT_CHARS) + 200);
    }

    #[test]
    fn comparator_report_requires_metric_records_for_display() {
        let report = serde_json::json!({
            "schema_version": "0.1",
            "comparison_id": "empty-comparison",
            "metrics": []
        });
        let bytes = serde_json::to_vec(&report).expect("report fixture should serialize");
        assert!(parse_comparator_report(&bytes, "empty-report.json").is_err());
    }

    #[test]
    fn png_receipts_and_raw_exports_must_match_decoded_png_bytes() {
        use image::ImageEncoder;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "room-twin-observatory-{}-{nonce}",
            std::process::id()
        ));
        let world = root.join("world-a");
        fs::create_dir_all(&world).expect("fixture directory should be created");

        let mut image_records = Vec::new();
        let mut decoded_exports = Vec::new();
        for (index, scheduled_time) in [1.5_f64, 4.0, 7.0].into_iter().enumerate() {
            let rgba = [index as u8, 20, 30, 255];
            let mut png_bytes = Vec::new();
            image::codecs::png::PngEncoder::new(&mut png_bytes)
                .write_image(&rgba, 1, 1, image::ExtendedColorType::Rgba8)
                .expect("tiny PNG should encode");

            let file_name = format!("room-twin_t{scheduled_time:.1}.png");
            fs::write(world.join(&file_name), &png_bytes).expect("PNG should be written");
            image_records.push(serde_json::json!({
                "scheduled_time_secs": scheduled_time,
                "path": format!("target/room-twin/world-a/{file_name}"),
                "status": "verified_png",
                "byte_len": png_bytes.len(),
                "sha256": sha256_hex(&png_bytes),
                "width_px": 1,
                "height_px": 1
            }));
            decoded_exports.push(
                image::load_from_memory_with_format(&png_bytes, ImageFormat::Png)
                    .expect("tiny PNG should decode")
                    .to_rgba8()
                    .into_raw(),
            );
        }

        let receipt = serde_json::json!({ "images": image_records });
        assert!(verify_png_set(&root, "world-a", &receipt, &decoded_exports, 1, 1).is_ok());

        let final_png = world.join("room-twin_t7.0.png");
        let mut corrupted = fs::read(&final_png).expect("PNG should be readable");
        let final_index = corrupted.len().saturating_sub(1);
        corrupted[final_index] ^= 1;
        fs::write(&final_png, corrupted).expect("tampered PNG should be written");
        assert!(verify_png_set(&root, "world-a", &receipt, &decoded_exports, 1, 1).is_err());

        let _ = fs::remove_dir_all(root);
    }
}
