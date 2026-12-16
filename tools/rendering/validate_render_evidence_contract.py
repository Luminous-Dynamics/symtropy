#!/usr/bin/env python3
"""Validate Symtropy render evidence and scenario contracts."""

from __future__ import annotations

import copy
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker
from jsonschema.exceptions import ValidationError

ROOT = Path(__file__).resolve().parents[2]
RECEIPT_SCHEMA_PATH = ROOT / "docs/schemas/render-evidence-receipt-v1.schema.json"
RECEIPT_FIXTURE_PATH = (
    ROOT / "benchmarks/rendering/fixtures/room-twin-not-run.example.json"
)
SCENARIO_SCHEMA_PATH = ROOT / "docs/schemas/render-scenario-v1.schema.json"
SCENARIO_PATH = ROOT / "benchmarks/rendering/scenarios/room-twin-01-v0.1.json"


def load_json(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as stream:
        value = json.load(stream)
    if not isinstance(value, dict):
        raise ValueError(f"{path} must contain a JSON object")
    return value


def receipt_semantic_errors(receipt: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    artifacts = receipt.get("artifacts", [])
    artifact_by_id: dict[str, dict[str, Any]] = {}

    for artifact in artifacts:
        artifact_id = artifact.get("id")
        if not artifact_id:
            continue
        if artifact_id in artifact_by_id:
            errors.append(f"duplicate artifact ID: {artifact_id}")
        artifact_by_id[artifact_id] = artifact

        uri = artifact.get("uri", "")
        if uri.startswith("/") or (len(uri) > 2 and uri[1:3] == ":/"):
            errors.append(f"artifact URI must not be an absolute local path: {uri}")

    def require_artifact(artifact_id: str, expected_kind: str, field: str) -> None:
        artifact = artifact_by_id.get(artifact_id)
        if artifact is None:
            errors.append(f"{field} refers to missing artifact: {artifact_id}")
        elif artifact.get("kind") != expected_kind:
            errors.append(
                f"{field} must refer to {expected_kind}, got {artifact.get('kind')}"
            )

    for metric_name, metric in receipt.get("metrics", {}).items():
        if isinstance(metric, dict) and "raw_samples_artifact_id" in metric:
            require_artifact(
                metric["raw_samples_artifact_id"],
                "frame_samples",
                f"metrics.{metric_name}.raw_samples_artifact_id",
            )
            if (
                receipt.get("measurement", {}).get("sample_method") == "per_frame"
                and metric.get("sample_count")
                != receipt.get("measurement", {}).get("measured_frames")
            ):
                errors.append(
                    f"{metric_name} sample_count must equal measured_frames "
                    "when sample_method is per_frame"
                )

    quality = receipt.get("quality")
    if isinstance(quality, dict) and "reference_artifact_id" in quality:
        require_artifact(
            quality["reference_artifact_id"],
            "reference_frame",
            "quality.reference_artifact_id",
        )

    for index, check in enumerate(receipt.get("validation", {}).get("checks", [])):
        for artifact_id in check.get("evidence_artifact_ids", []):
            if artifact_id not in artifact_by_id:
                errors.append(
                    f"validation.checks[{index}] refers to missing artifact: "
                    f"{artifact_id}"
                )

    if receipt.get("run_state") == "completed":
        if receipt.get("build", {}).get("dirty_tree") is True:
            errors.append("completed qualification evidence cannot use a dirty source tree")
        required_digests = [
            ("scenario.manifest_digest", receipt.get("scenario", {}).get("manifest_digest", {})),
            ("scenario.scene_digest", receipt.get("scenario", {}).get("scene_digest", {})),
            (
                "scenario.asset_manifest_digest",
                receipt.get("scenario", {}).get("asset_manifest_digest", {}),
            ),
            (
                "scenario.camera_path_digest",
                receipt.get("scenario", {}).get("camera_path_digest", {}),
            ),
            (
                "build.shader_manifest_digest",
                receipt.get("build", {}).get("shader_manifest_digest", {}),
            ),
        ]
        for field, digest in required_digests:
            if digest.get("hex") == "0" * 64:
                errors.append(f"{field} uses a zero placeholder digest")

    return errors


def scenario_semantic_errors(scenario: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    capture_schedule = scenario.get("capture_schedule", {})
    captures = capture_schedule.get("captures", [])
    capture_times = [item.get("at_seconds") for item in captures]
    source_times = capture_schedule.get("source_default_times_seconds", [])

    if any(left >= right for left, right in zip(capture_times, capture_times[1:])):
        errors.append("capture times must be strictly increasing")
    if capture_times != source_times:
        errors.append("capture entries must match the source default capture times")

    capture_ids = [item.get("id") for item in captures]
    if len(capture_ids) != len(set(capture_ids)):
        errors.append("capture IDs must be unique")

    waypoint_times = [
        item.get("at_seconds")
        for item in scenario.get("camera_path", {}).get("waypoints", [])
    ]
    if any(left >= right for left, right in zip(waypoint_times, waypoint_times[1:])):
        errors.append("camera waypoint times must be strictly increasing")

    observations = scenario.get("observability", {})
    shared = observations.get("shared_prefix_capture_ids", [])
    reveal = observations.get("reveal_capture_id")
    if reveal in shared:
        errors.append("reveal capture must not be part of the shared prefix")
    if len(shared) != len(set(shared)):
        errors.append("shared-prefix capture IDs must be unique")
    if not set(shared + [reveal]).issubset(set(capture_ids)):
        errors.append("observability contract refers to an unknown capture ID")

    variant_ids = [item.get("id") for item in scenario.get("variants", [])]
    if len(variant_ids) != len(set(variant_ids)):
        errors.append("variant IDs must be unique")
    for delta in scenario.get("variant_delta", []):
        if delta.get("variant") not in variant_ids:
            errors.append("variant delta refers to an undeclared world variant")

    return errors


def expect_schema_rejection(
    validator: Draft202012Validator, label: str, candidate: dict[str, Any]
) -> None:
    try:
        validator.validate(candidate)
    except ValidationError:
        return
    raise AssertionError(f"negative control unexpectedly passed schema validation: {label}")


def expect_semantic_rejection(
    label: str, candidate: dict[str, Any], checker: Any
) -> None:
    if checker(candidate):
        return
    raise AssertionError(f"negative control unexpectedly passed semantic validation: {label}")


def main() -> int:
    receipt_schema = load_json(RECEIPT_SCHEMA_PATH)
    Draft202012Validator.check_schema(receipt_schema)
    receipt_validator = Draft202012Validator(
        receipt_schema, format_checker=FormatChecker()
    )

    receipt_fixture = load_json(RECEIPT_FIXTURE_PATH)
    receipt_validator.validate(receipt_fixture)
    receipt_errors = receipt_semantic_errors(receipt_fixture)
    if receipt_errors:
        raise AssertionError(
            "example receipt failed semantic validation: " + "; ".join(receipt_errors)
        )

    scenario_schema = load_json(SCENARIO_SCHEMA_PATH)
    Draft202012Validator.check_schema(scenario_schema)
    scenario_validator = Draft202012Validator(
        scenario_schema, format_checker=FormatChecker()
    )
    scenario_fixture = load_json(SCENARIO_PATH)
    scenario_validator.validate(scenario_fixture)
    scenario_errors = scenario_semantic_errors(scenario_fixture)
    if scenario_errors:
        raise AssertionError(
            "ROOM-TWIN scenario failed semantic validation: "
            + "; ".join(scenario_errors)
        )

    # Negative controls prove that schemas and semantic checks fail closed.
    completed_without_measurement = copy.deepcopy(receipt_fixture)
    completed_without_measurement["run_state"] = "completed"
    expect_schema_rejection(
        receipt_validator, "completed without measurements", completed_without_measurement
    )

    measured_without_execution = copy.deepcopy(receipt_fixture)
    measured_without_execution["measurement_state"] = "measured"
    expect_schema_rejection(
        receipt_validator, "measured without completed execution", measured_without_execution
    )

    qualified_without_attestation = copy.deepcopy(receipt_fixture)
    qualified_without_attestation["qualification_state"] = "qualified"
    qualified_without_attestation["validation"]["status"] = "validated"
    expect_schema_rejection(
        receipt_validator, "qualified without attestation", qualified_without_attestation
    )

    duplicate_artifact = copy.deepcopy(receipt_fixture)
    duplicate_artifact["artifacts"] = [
        {
            "id": "same-id",
            "kind": "frame_samples",
            "uri": "samples/run-1.json",
            "media_type": "application/json",
            "size_bytes": 10,
            "digest": {"algorithm": "blake3-256", "hex": "1" * 64},
        },
        {
            "id": "same-id",
            "kind": "frame_samples",
            "uri": "samples/run-2.json",
            "media_type": "application/json",
            "size_bytes": 11,
            "digest": {"algorithm": "blake3-256", "hex": "2" * 64},
        },
    ]
    expect_semantic_rejection(
        "duplicate artifact identifiers", duplicate_artifact, receipt_semantic_errors
    )

    absolute_artifact_path = copy.deepcopy(receipt_fixture)
    absolute_artifact_path["artifacts"] = [
        {
            "id": "absolute-sample",
            "kind": "frame_samples",
            "uri": "/tmp/frame-samples.json",
            "media_type": "application/json",
            "size_bytes": 10,
            "digest": {"algorithm": "blake3-256", "hex": "1" * 64},
        }
    ]
    expect_semantic_rejection(
        "machine-local absolute artifact URI",
        absolute_artifact_path,
        receipt_semantic_errors,
    )

    duplicate_capture_time = copy.deepcopy(scenario_fixture)
    duplicate_capture_time["capture_schedule"]["captures"][1]["at_seconds"] = 1.5
    expect_semantic_rejection(
        "duplicate capture time", duplicate_capture_time, scenario_semantic_errors
    )

    missing_reveal = copy.deepcopy(scenario_fixture)
    missing_reveal["observability"]["reveal_capture_id"] = "not-a-capture"
    expect_semantic_rejection(
        "unknown reveal capture", missing_reveal, scenario_semantic_errors
    )

    print(
        "render evidence contract: both schemas valid; example receipt and ROOM-TWIN "
        "manifest valid; 3 receipt schema controls, 2 receipt semantic controls, "
        "and 2 scenario semantic controls rejected"
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"render evidence validation failed: {error}", file=sys.stderr)
        raise
