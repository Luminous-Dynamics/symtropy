#!/usr/bin/env python3
"""Validate the Symtropy Render Evidence Contract schema and fixtures."""

from __future__ import annotations

import copy
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker
from jsonschema.exceptions import ValidationError

ROOT = Path(__file__).resolve().parents[2]
SCHEMA_PATH = ROOT / "docs/schemas/render-evidence-receipt-v1.schema.json"
FIXTURE_PATH = (
    ROOT / "benchmarks/rendering/fixtures/room-twin-not-run.example.json"
)


def load_json(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as stream:
        value = json.load(stream)
    if not isinstance(value, dict):
        raise ValueError(f"{path} must contain a JSON object")
    return value


def semantic_errors(receipt: dict[str, Any]) -> list[str]:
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

    metrics = receipt.get("metrics", {})
    for metric_name, metric in metrics.items():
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

    validation = receipt.get("validation", {})
    for index, check in enumerate(validation.get("checks", [])):
        for artifact_id in check.get("evidence_artifact_ids", []):
            if artifact_id not in artifact_by_id:
                errors.append(
                    f"validation.checks[{index}] refers to missing artifact: "
                    f"{artifact_id}"
                )

    if receipt.get("run_state") == "completed":
        if receipt.get("build", {}).get("dirty_tree") is True:
            errors.append("completed qualification evidence cannot use a dirty source tree")
        for path, digest in (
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
        ):
            if digest.get("hex") == "0" * 64:
                errors.append(f"{path} uses a zero placeholder digest")

    return errors


def expect_schema_rejection(
    validator: Draft202012Validator, label: str, candidate: dict[str, Any]
) -> None:
    try:
        validator.validate(candidate)
    except ValidationError:
        return
    raise AssertionError(f"negative control unexpectedly passed schema validation: {label}")


def expect_semantic_rejection(label: str, candidate: dict[str, Any]) -> None:
    errors = semantic_errors(candidate)
    if errors:
        return
    raise AssertionError(f"negative control unexpectedly passed semantic validation: {label}")


def main() -> int:
    schema = load_json(SCHEMA_PATH)
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())

    fixture = load_json(FIXTURE_PATH)
    validator.validate(fixture)
    semantic = semantic_errors(fixture)
    if semantic:
        raise AssertionError("example fixture failed semantic validation: " + "; ".join(semantic))

    # Negative controls prove that the schema fails closed on impossible states.
    completed_without_measurement = copy.deepcopy(fixture)
    completed_without_measurement["run_state"] = "completed"
    expect_schema_rejection(validator, "completed without measurements", completed_without_measurement)

    measured_without_execution = copy.deepcopy(fixture)
    measured_without_execution["measurement_state"] = "measured"
    expect_schema_rejection(validator, "measured without completed execution", measured_without_execution)

    qualified_without_attestation = copy.deepcopy(fixture)
    qualified_without_attestation["qualification_state"] = "qualified"
    qualified_without_attestation["validation"]["status"] = "validated"
    expect_schema_rejection(validator, "qualified without attestation", qualified_without_attestation)

    duplicate_artifact = copy.deepcopy(fixture)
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
    expect_semantic_rejection("duplicate artifact identifiers", duplicate_artifact)

    absolute_artifact_path = copy.deepcopy(fixture)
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
    expect_semantic_rejection("machine-local absolute artifact URI", absolute_artifact_path)

    print(
        "render evidence contract: schema valid; example fixture valid; "
        "3 schema negative controls and 2 semantic negative controls rejected"
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:  # Report a useful, single-line CI failure.
        print(f"render evidence validation failed: {error}", file=sys.stderr)
        raise
