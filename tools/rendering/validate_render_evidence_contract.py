#!/usr/bin/env python3
"""Validate Symtropy render evidence schemas, bundles, and negative controls."""

from __future__ import annotations

import copy
import hashlib
import json
import math
import sys
from pathlib import Path, PurePosixPath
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
FRAME_PROVENANCE_SCHEMA_PATH = ROOT / "docs/schemas/render-frame-provenance-v1.schema.json"
FRAME_PROVENANCE_FIXTURE_PATH = (
    ROOT / "benchmarks/rendering/fixtures/render-frame-provenance-v1.example.json"
)
SYNTHETIC_BUNDLE_PATH = (
    ROOT / "benchmarks/rendering/fixtures/synthetic-measured-receipt"
)


def load_json(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as stream:
        value = json.load(stream)
    if not isinstance(value, dict):
        raise ValueError(f"{path} must contain a JSON object")
    return value


def receipt_semantic_errors(receipt: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    if receipt.get("qualification_state") == "qualified":
        errors.append(
            "qualified state is not accepted: this validator does not yet verify "
            "detached signatures against a trusted attestation key registry"
        )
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
        if (
            not isinstance(uri, str)
            or not uri
            or uri.startswith("/")
            or "\\" in uri
            or "://" in uri
            or (len(uri) > 2 and uri[1:3] == ":/")
            or ".." in PurePosixPath(uri).parts
        ):
            errors.append(f"artifact URI is not a portable relative path: {uri}")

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

    frame_clock = receipt.get("frame_clock", {})
    native_frames = frame_clock.get("native_rendered_frames", 0)
    generated_frames = frame_clock.get("generated_presentation_frames", 0)
    displayed_frames = frame_clock.get("displayed_frames", 0)
    if displayed_frames != native_frames + generated_frames:
        errors.append(
            "displayed_frames must equal native_rendered_frames plus "
            "generated_presentation_frames"
        )

    render_mode = receipt.get("render_mode")
    if generated_frames > 0 and render_mode != "frame_generation":
        errors.append("generated presentation frames require render_mode=frame_generation")
    if (
        receipt.get("run_state") == "completed"
        and render_mode == "frame_generation"
        and generated_frames == 0
    ):
        errors.append("completed frame-generation runs must record generated frames")

    frame_provenance = [
        artifact for artifact in artifacts if artifact.get("kind") == "frame_provenance"
    ]
    if generated_frames > 0 and len(frame_provenance) != 1:
        errors.append("frame-generation receipts require exactly one frame_provenance artifact")
    if len(frame_provenance) > 1:
        errors.append("a receipt must not contain multiple frame_provenance artifacts")

    latency = frame_clock.get("input_to_photon_latency_ms")
    if isinstance(latency, dict) and "raw_samples_artifact_id" in latency:
        require_artifact(
            latency["raw_samples_artifact_id"],
            "frame_samples",
            "frame_clock.input_to_photon_latency_ms.raw_samples_artifact_id",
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


def frame_provenance_semantic_errors(document: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    frames = document.get("frames", [])
    indices = [item.get("frame_index") for item in frames]
    if indices != sorted(indices) or len(indices) != len(set(indices)):
        errors.append("display frame indices must be strictly increasing and unique")

    roles = [item.get("role") for item in frames]
    for index, frame in enumerate(frames):
        if frame.get("role") == "generated_presentation_frame":
            if "simulation_tick_id" in frame:
                errors.append(
                    f"frames[{index}] generated presentation frame must not claim a new simulation tick"
                )
            if len(frame.get("source_simulation_tick_ids", [])) < 2:
                errors.append(
                    f"frames[{index}] generated presentation frame must identify at least two source ticks"
                )
        elif not frame.get("simulation_tick_id"):
            errors.append(
                f"frames[{index}] native/upscaled frame requires one simulation_tick_id"
            )
        elif "source_simulation_tick_ids" in frame:
            errors.append(
                f"frames[{index}] native/upscaled frame must not use generated-frame source tick references"
            )

    return errors


def nearest_rank(values: list[float], percentile: float) -> float:
    ordered = sorted(values)
    rank = max(1, math.ceil(percentile * len(ordered)))
    return ordered[rank - 1]


def distribution_errors(
    distribution: dict[str, Any],
    samples: list[float],
    measurement: dict[str, Any],
    metric_name: str,
) -> list[str]:
    errors: list[str] = []
    if measurement.get("percentile_method") != "nearest_rank":
        errors.append(f"{metric_name} requires nearest_rank percentile_method")
    if distribution.get("sample_count") != len(samples):
        errors.append(f"{metric_name} sample_count differs from raw sample count")
    if (
        measurement.get("sample_method") == "per_frame"
        and len(samples) != measurement.get("measured_frames")
    ):
        errors.append(f"{metric_name} per-frame samples differ from measured_frames")

    expected = {
        "p50": nearest_rank(samples, 0.50),
        "p95": nearest_rank(samples, 0.95),
        "p99": nearest_rank(samples, 0.99),
        "maximum": max(samples),
    }
    for field, value in expected.items():
        actual = distribution.get(field)
        if not isinstance(actual, (int, float)) or isinstance(actual, bool):
            errors.append(f"{metric_name}.{field} is not numeric")
        elif not math.isclose(float(actual), value, rel_tol=1e-9, abs_tol=1e-9):
            errors.append(
                f"{metric_name}.{field}={actual} does not match raw-sample value {value}"
            )
    return errors


def artifact_bytes(bundle_root: Path, artifact: dict[str, Any]) -> bytes:
    uri = artifact["uri"]
    relative = PurePosixPath(uri)
    if (
        relative.is_absolute()
        or "\\" in uri
        or "://" in uri
        or any(part in ("", ".", "..") for part in relative.parts)
    ):
        raise ValueError(f"artifact URI is not a safe relative path: {uri}")

    root = bundle_root.resolve(strict=True)
    candidate = root
    for part in relative.parts:
        candidate = candidate / part
        if candidate.is_symlink():
            raise ValueError(f"artifact path must not traverse a symlink: {uri}")
    path = candidate.resolve(strict=True)
    if not path.is_relative_to(root):
        raise ValueError(f"artifact path escapes the bundle root: {uri}")
    if not path.is_file():
        raise ValueError(f"artifact path is not a regular file: {uri}")

    raw = path.read_bytes()
    if len(raw) != artifact.get("size_bytes"):
        raise ValueError(f"artifact size mismatch for {uri}")

    digest = artifact.get("digest", {})
    algorithm = digest.get("algorithm")
    expected = digest.get("hex")
    if algorithm == "sha-256":
        actual = hashlib.sha256(raw).hexdigest()
    elif algorithm == "blake3-256":
        try:
            from blake3 import blake3
        except ImportError as error:
            raise RuntimeError(
                "BLAKE3 artifact encountered but the pinned blake3 package is unavailable"
            ) from error
        actual = blake3(raw).hexdigest()
    else:
        raise ValueError(f"unsupported artifact digest algorithm: {algorithm}")
    if actual != expected:
        raise ValueError(f"artifact digest mismatch for {uri}")
    return raw


def bundle_errors(bundle_root: Path) -> list[str]:
    errors: list[str] = []
    try:
        receipt = load_json(bundle_root / "receipt.json")
        receipt_validator.validate(receipt)
        errors.extend(receipt_semantic_errors(receipt))
        if errors:
            return errors

        artifacts = {item["id"]: item for item in receipt.get("artifacts", [])}
        artifact_content: dict[str, bytes] = {}
        for artifact_id, artifact in artifacts.items():
            try:
                artifact_content[artifact_id] = artifact_bytes(bundle_root, artifact)
            except (OSError, ValueError, RuntimeError) as error:
                errors.append(str(error))

        if errors:
            return errors

        frame_clock = receipt.get("frame_clock", {})
        for artifact_id, artifact in artifacts.items():
            if artifact.get("kind") != "frame_provenance":
                continue
            raw = artifact_content.get(artifact_id)
            if raw is None:
                errors.append("frame provenance artifact bytes were not verified")
                continue
            try:
                provenance = json.loads(raw)
            except json.JSONDecodeError as error:
                errors.append(f"frame provenance artifact is not valid JSON: {error}")
                continue
            if not isinstance(provenance, dict):
                errors.append("frame provenance artifact must be a JSON object")
                continue
            frame_provenance_validator.validate(provenance)
            errors.extend(frame_provenance_semantic_errors(provenance))
            roles = [item.get("role") for item in provenance.get("frames", [])]
            native_count = sum(
                role in ("native_render", "upscaled_native_render") for role in roles
            )
            generated_count = sum(
                role == "generated_presentation_frame" for role in roles
            )
            if len(roles) != frame_clock.get("displayed_frames"):
                errors.append("frame provenance entry count differs from displayed_frames")
            if native_count != frame_clock.get("native_rendered_frames"):
                errors.append("frame provenance native count differs from native_rendered_frames")
            if generated_count != frame_clock.get("generated_presentation_frames"):
                errors.append(
                    "frame provenance generated count differs from generated_presentation_frames"
                )

        measurement = receipt.get("measurement", {})
        for metric_name, distribution in receipt.get("metrics", {}).items():
            if not (
                isinstance(distribution, dict)
                and "raw_samples_artifact_id" in distribution
            ):
                continue
            artifact_id = distribution["raw_samples_artifact_id"]
            raw = artifact_content.get(artifact_id)
            if raw is None:
                errors.append(f"{metric_name} has no verified raw sample artifact")
                continue
            try:
                sample_document = json.loads(raw)
            except json.JSONDecodeError as error:
                errors.append(f"{metric_name} sample artifact is not valid JSON: {error}")
                continue
            if not isinstance(sample_document, dict):
                errors.append(f"{metric_name} sample artifact must be a JSON object")
                continue
            if sample_document.get("schema") != "symtropy.render-frame-samples/1":
                errors.append(f"{metric_name} sample artifact schema is unsupported")
                continue
            if sample_document.get("unit") != "ms":
                errors.append(f"{metric_name} sample artifact unit must be ms")
                continue
            if sample_document.get("method") != measurement.get("sample_method"):
                errors.append(f"{metric_name} sample artifact method differs from receipt")
                continue

            raw_samples = sample_document.get("samples")
            if not isinstance(raw_samples, list) or not raw_samples:
                errors.append(f"{metric_name} sample artifact contains no samples")
                continue
            if any(
                not isinstance(value, (int, float))
                or isinstance(value, bool)
                or not math.isfinite(float(value))
                or value < 0
                for value in raw_samples
            ):
                errors.append(f"{metric_name} samples must be finite non-negative numbers")
                continue
            errors.extend(
                distribution_errors(
                    distribution,
                    [float(value) for value in raw_samples],
                    measurement,
                    metric_name,
                )
            )
    except (OSError, ValueError, ValidationError) as error:
        errors.append(str(error))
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
    global receipt_validator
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

    frame_provenance_schema = load_json(FRAME_PROVENANCE_SCHEMA_PATH)
    Draft202012Validator.check_schema(frame_provenance_schema)
    global frame_provenance_validator
    frame_provenance_validator = Draft202012Validator(
        frame_provenance_schema, format_checker=FormatChecker()
    )
    frame_provenance_fixture = load_json(FRAME_PROVENANCE_FIXTURE_PATH)
    frame_provenance_validator.validate(frame_provenance_fixture)
    frame_provenance_errors = frame_provenance_semantic_errors(
        frame_provenance_fixture
    )
    if frame_provenance_errors:
        raise AssertionError(
            "frame provenance fixture failed semantic validation: "
            + "; ".join(frame_provenance_errors)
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

    synthetic_bundle_errors = bundle_errors(SYNTHETIC_BUNDLE_PATH)
    if synthetic_bundle_errors:
        raise AssertionError(
            "synthetic bundle failed validation: " + "; ".join(synthetic_bundle_errors)
        )

    synthetic_receipt = load_json(SYNTHETIC_BUNDLE_PATH / "receipt.json")
    bad_distribution = copy.deepcopy(
        synthetic_receipt["metrics"]["cpu_frame_time_ms"]
    )
    bad_distribution["p95"] += 1.0
    raw_samples = json.loads(
        (SYNTHETIC_BUNDLE_PATH / "artifacts/cpu-frame-samples.json").read_text(
            encoding="utf-8"
        )
    )["samples"]
    if not distribution_errors(
        bad_distribution,
        raw_samples,
        synthetic_receipt["measurement"],
        "cpu_frame_time_ms",
    ):
        raise AssertionError("negative control unexpectedly accepted a fabricated p95")

    bad_path_artifact = copy.deepcopy(synthetic_receipt["artifacts"][0])
    bad_path_artifact["uri"] = "../outside.json"
    try:
        artifact_bytes(SYNTHETIC_BUNDLE_PATH, bad_path_artifact)
    except (OSError, ValueError):
        pass
    else:
        raise AssertionError("negative control unexpectedly accepted path traversal")

    frame_generation_without_provenance = copy.deepcopy(synthetic_receipt)
    frame_generation_without_provenance["render_mode"] = "frame_generation"
    frame_generation_without_provenance["frame_clock"] = {
        "simulation_ticks": 100,
        "native_rendered_frames": 100,
        "displayed_frames": 101,
        "generated_presentation_frames": 1,
    }
    frame_generation_without_provenance["artifacts"] = [
        artifact
        for artifact in frame_generation_without_provenance["artifacts"]
        if artifact.get("kind") != "frame_provenance"
    ]
    expect_schema_rejection(
        receipt_validator,
        "frame generation without a frame provenance artifact",
        frame_generation_without_provenance,
    )

    bad_generated_provenance = copy.deepcopy(frame_provenance_fixture)
    bad_generated_provenance["frames"][1]["simulation_tick_id"] = "fabricated-new-tick"
    try:
        frame_provenance_validator.validate(bad_generated_provenance)
    except ValidationError:
        pass
    else:
        raise AssertionError(
            "frame provenance schema accepted a generated frame claiming a new tick"
        )

    forged_qualification = copy.deepcopy(synthetic_receipt)
    forged_qualification["qualification_state"] = "qualified"
    forged_qualification["validation"]["status"] = "validated"
    forged_qualification["validation"]["validator_id"] = "synthetic-untrusted-validator"
    forged_qualification["validation"]["validator_version"] = "0.0.0"
    forged_qualification["validation"]["attestation"] = {
        "algorithm": "ed25519",
        "key_id": "untrusted-example-key",
        "signed_digest": {"algorithm": "sha-256", "hex": "a" * 64},
        "signature": "synthetic-signature-not-cryptographically-verified",
    }
    expect_semantic_rejection(
        "qualified claim without trusted signature verification",
        forged_qualification,
        receipt_semantic_errors,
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
        "render evidence contract: both schemas valid; not-run receipt and ROOM-TWIN "
        "manifest valid; synthetic bundle byte/digest/sample/percentile checks valid; "
        "receipt, scenario and frame-provenance schemas validated; frame-generation provenance controls, semantic/bundle negative controls, and both artifact digest algorithms verified"
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"render evidence validation failed: {error}", file=sys.stderr)
        raise
