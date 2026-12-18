#!/usr/bin/env python3
"""Fail-closed metric-specific run-comparability validator for Symtropy.

The v0.1 implementation verifies local artifact bytes and declared experiment
preconditions. It does not score task outcomes, establish causal identification,
physical truth, actual candidate process isolation, or decoded-pixel equality.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import stat
import sys
from functools import lru_cache
from pathlib import Path, PurePosixPath, PureWindowsPath
from typing import Any, Iterable
from urllib.parse import urlsplit

from jsonschema import Draft202012Validator, FormatChecker, ValidationError

ROOT = Path(__file__).resolve().parents[2]
CONTRACT = ROOT / "benchmarks" / "experiment-contracts"
MANIFEST_SCHEMA = CONTRACT / "schemas" / "world-experiment-manifest.v0.1.schema.json"
PAIR_SCHEMA = CONTRACT / "schemas" / "world-experiment-pair-comparison.v0.1.schema.json"
ACTION_PREDICTION_SCHEMA = ROOT / "benchmarks" / "action-utility" / "schemas" / "candidate-action-prediction.v0.1.schema.json"
MAX_ACTION_PREDICTION_BYTES = 16 * 1024 * 1024
MAX_MANIFEST_BYTES = 16 * 1024 * 1024
MAX_EVIDENCE_BYTES = 1024 * 1024 * 1024
MAX_TOTAL_EVIDENCE_BYTES = 2 * 1024 * 1024 * 1024
MAX_EVIDENCE_REFS = 20_000
SHA256_RE = re.compile(r"^[a-f0-9]{64}$")

METRICS = {
    "task-success": {
        "default_scope": "same_platform",
        "claim_ceiling": "Run comparability for a declared synthetic/simulator task-success evaluation only; does not calculate task success or establish physical-world validity.",
        "fields": [
            "scenario.scenario_id", "scenario.revision", "scenario.content_digest",
            "initial_state.mode", "initial_state.identity", "initial_state.state_digest",
            "build.source_commit", "build.build_digest", "build.target",
            "build.engine.name", "build.engine.version", "build.physics.name",
            "build.physics.version", "build.physics.settings_digest",
            "build.toolchain.compiler", "build.toolchain.version", "build.toolchain.lockfile_digest",
            "policy.kind", "policy.revision", "policy.recurrent_state_digest",
            "policy.candidate_input_privileges", "policy.policy_artifact_ref.sha256",
            "observation.profile_ref.sha256", "observation.schedule_digest",
            "budget.profile_ref.sha256",
        ],
    },
    "render-context": {
        "default_scope": "same_build_cross_process",
        "claim_ceiling": "Build and observation-profile comparability for a declared render-input setup only. This comparator does not attest runtime GPU/driver state and does not decode images or establish pixel equality; use the independent capture/pixel auditor.",
        "fields": [
            "build.build_digest", "build.target", "build.engine.name", "build.engine.version",
            "build.physics.settings_digest", "observation.profile_ref.sha256",
            "observation.schedule_digest",
        ],
    },
    "action-utility": {
        "default_scope": "same_platform",
        "claim_ceiling": "Run comparability for a declared candidate-visible action-utility evaluation only; does not calculate regret or utility. Model/policy variants may differ by design; no sim-to-real or deployment-safety claim.",
        "fields": [
            "scenario.scenario_id", "scenario.revision", "scenario.content_digest",
            "initial_state.mode", "initial_state.identity", "initial_state.state_digest",
            "build.target", "build.engine.name", "build.engine.version",
            "build.physics.name", "build.physics.version", "build.physics.settings_digest",
            "policy.candidate_input_privileges",
            "observation.profile_ref.sha256", "observation.schedule_digest",
            "budget.profile_ref.sha256", "intervention.action_space_ref.sha256",
        ],
    },
    "physical-fidelity": {
        "default_scope": "matched_physical_reference",
        "claim_ceiling": "Run comparability for a declared physical-fidelity evaluation using matched held-out measurement artifacts only; does not calculate physical error or establish general physical validity or safety.",
        "fields": [
            "scenario.scenario_id", "scenario.revision", "scenario.content_digest",
            "initial_state.mode", "initial_state.identity", "initial_state.state_digest",
            "budget.profile_ref.sha256", "fidelity.validity_domain_ref.sha256",
        ],
    },
    "replay-equivalence": {
        "default_scope": "same_build_cross_process",
        "claim_ceiling": "Byte-identical execution-trace and declared replay-profile comparison only; does not prove complete checkpoint restoration or cross-platform determinism.",
        "fields": [
            "scenario.scenario_id", "scenario.revision", "scenario.content_digest",
            "initial_state.mode", "initial_state.identity", "initial_state.state_digest",
            "initial_state.qualification_ref.sha256",
            "intervention.action_space_ref.sha256",
            "build.source_commit", "build.build_digest", "build.target",
            "build.engine.name", "build.engine.version", "build.physics.settings_digest",
            "policy.kind", "policy.revision", "policy.recurrent_state_digest",
            "policy.candidate_input_privileges", "policy.policy_artifact_ref.sha256",
            "observation.profile_ref.sha256", "observation.schedule_digest",
            "budget.profile_ref.sha256", "randomness.mode", "randomness.namespace",
            "randomness.coupling_status",
        ],
    },
}

FORBIDDEN_POLICY_PRIVILEGES = {
    "simulator_state", "hidden_topology", "evaluator_truth", "future_observations",
    "post_intervention_outcomes", "training_labels",
}


class ComparatorError(Exception):
    """Input, schema, path, or integrity failure that prevents comparison."""


def canonical_json(value: Any) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def _stat_identity(info: os.stat_result) -> tuple[int, int]:
    return info.st_dev, info.st_ino


def _stat_snapshot(info: os.stat_result) -> tuple[int, int, int, int, int]:
    return (
        info.st_dev,
        info.st_ino,
        info.st_size,
        getattr(info, "st_mtime_ns", int(info.st_mtime * 1_000_000_000)),
        getattr(info, "st_ctime_ns", int(info.st_ctime * 1_000_000_000)),
    )


def _verify_open_path(path: Path, root: Path, opened: os.stat_result) -> None:
    """Re-check containment and path identity after opening, not just before it."""
    try:
        resolved = path.resolve(strict=True)
        resolved.relative_to(root)
        relative = path.relative_to(root)
        current = root
        for component in relative.parts:
            current = current / component
            if current.is_symlink():
                raise ComparatorError(f"symlinked evidence path is rejected: {path}")
        current_info = path.stat()
    except FileNotFoundError as exc:
        raise ComparatorError(f"evidence path changed while being read: {path}") from exc
    except ValueError as exc:
        raise ComparatorError(f"artifact escapes evidence root: {path}") from exc
    if resolved != path or not stat.S_ISREG(current_info.st_mode):
        raise ComparatorError(f"evidence path is no longer a regular file beneath the evidence root: {path}")
    if _stat_identity(current_info) != _stat_identity(opened):
        raise ComparatorError(f"evidence path was replaced while being read: {path}")


def _open_verified_file(path: Path, root: Path, limit: int) -> tuple[int, os.stat_result]:
    flags = os.O_RDONLY | getattr(os, "O_BINARY", 0)
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    try:
        descriptor = os.open(path, flags)
    except OSError as exc:
        raise ComparatorError(f"cannot safely open evidence file {path}: {exc}") from exc
    try:
        opened = os.fstat(descriptor)
        if not stat.S_ISREG(opened.st_mode):
            raise ComparatorError(f"evidence path is not a regular file: {path}")
        if opened.st_size > limit:
            raise ComparatorError(f"file exceeds configured verification limit ({limit} bytes): {path}")
        _verify_open_path(path, root, opened)
        return descriptor, opened
    except Exception:
        os.close(descriptor)
        raise


def sha256_file(path: Path, limit: int, root: Path) -> tuple[str, int]:
    descriptor, before = _open_verified_file(path, root, limit)
    digest = hashlib.sha256()
    total = 0
    try:
        with os.fdopen(descriptor, "rb") as stream:
            descriptor = -1
            while True:
                block = stream.read(1024 * 1024)
                if not block:
                    break
                total += len(block)
                if total > limit:
                    raise ComparatorError(f"file exceeds configured verification limit ({limit} bytes): {path}")
                digest.update(block)
            after = os.fstat(stream.fileno())
            if _stat_snapshot(before) != _stat_snapshot(after) or total != before.st_size:
                raise ComparatorError(f"evidence file changed while being hashed: {path}")
            _verify_open_path(path, root, after)
        return digest.hexdigest(), total
    finally:
        if descriptor >= 0:
            os.close(descriptor)


def read_verified_file(path: Path, root: Path, limit: int) -> bytes:
    descriptor, before = _open_verified_file(path, root, limit)
    try:
        with os.fdopen(descriptor, "rb") as stream:
            descriptor = -1
            raw = stream.read(limit + 1)
            if len(raw) > limit:
                raise ComparatorError(f"file exceeds configured verification limit ({limit} bytes): {path}")
            after = os.fstat(stream.fileno())
            if _stat_snapshot(before) != _stat_snapshot(after) or len(raw) != before.st_size:
                raise ComparatorError(f"evidence file changed while being read: {path}")
            _verify_open_path(path, root, after)
            return raw
    finally:
        if descriptor >= 0:
            os.close(descriptor)


def safe_relative_file(root: Path, raw_uri: str, *, limit: int) -> Path:
    """Resolve a local, root-relative regular file without traversing symlinks."""
    if not isinstance(raw_uri, str) or not raw_uri:
        raise ComparatorError("artifact URI is empty or not a string")
    parsed = urlsplit(raw_uri)
    if parsed.scheme or parsed.netloc or parsed.query or parsed.fragment:
        raise NotImplementedError(f"non-local artifact URI is not supported by this offline comparator: {raw_uri}")
    if "\\" in raw_uri or PureWindowsPath(raw_uri).drive:
        raise ComparatorError(f"non-portable artifact path is rejected: {raw_uri}")
    rel = PurePosixPath(raw_uri)
    raw_parts = raw_uri.split("/")
    if rel.is_absolute() or any(part in ("", ".", "..") for part in raw_parts):
        raise ComparatorError(f"unsafe artifact path is rejected: {raw_uri}")
    candidate = root.joinpath(*rel.parts)
    current = root
    for part in rel.parts:
        current = current / part
        if current.is_symlink():
            raise ComparatorError(f"symlinked evidence path is rejected: {raw_uri}")
    try:
        resolved = candidate.resolve(strict=True)
        resolved.relative_to(root)
    except FileNotFoundError as exc:
        raise ComparatorError(f"referenced artifact is missing: {raw_uri}") from exc
    except ValueError as exc:
        raise ComparatorError(f"artifact escapes evidence root: {raw_uri}") from exc
    if not resolved.is_file():
        raise ComparatorError(f"referenced artifact is not a regular file: {raw_uri}")
    # The limit is enforced while hashing; this early stat also rejects giant files.
    if resolved.stat().st_size > limit:
        raise ComparatorError(f"file exceeds configured verification limit ({limit} bytes): {raw_uri}")
    return resolved


def _unique_json_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise ComparatorError(f"duplicate JSON object key is rejected: {key!r}")
        result[key] = value
    return result


def _reject_non_json_constant(value: str) -> None:
    raise ComparatorError(f"non-standard JSON numeric constant is rejected: {value}")


def load_json_file(path: Path, limit: int, root: Path) -> tuple[dict[str, Any], bytes]:
    raw = read_verified_file(path, root, limit)
    try:
        value = json.loads(
            raw.decode("utf-8"),
            object_pairs_hook=_unique_json_object,
            parse_constant=_reject_non_json_constant,
        )
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ComparatorError(f"invalid UTF-8 JSON manifest {path}: {exc}") from exc
    if not isinstance(value, dict):
        raise ComparatorError(f"manifest root must be an object: {path}")
    return value, raw


def get_path(value: dict[str, Any], dotted: str) -> tuple[bool, Any]:
    current: Any = value
    for component in dotted.split("."):
        if current is None:
            return True, None
        if not isinstance(current, dict) or component not in current:
            return False, None
        current = current[component]
    return True, current


def reference_hash(value: Any) -> Any:
    if isinstance(value, dict):
        return value.get("sha256")
    return None


def collect_evidence_refs(value: Any) -> list[dict[str, Any]]:
    found: list[dict[str, Any]] = []
    def visit(node: Any) -> None:
        if isinstance(node, dict):
            if {"artifact_id", "kind", "uri", "sha256", "media_type", "visibility"}.issubset(node):
                found.append(node)
                return
            for child in node.values():
                visit(child)
        elif isinstance(node, list):
            for child in node:
                visit(child)
    visit(value)
    return found


def verify_manifest_evidence(manifest: dict[str, Any], root: Path) -> tuple[list[str], list[str]]:
    invalid: list[str] = []
    unsupported: list[str] = []
    seen: dict[str, tuple[str, str, str, str, str]] = {}
    total_bytes = 0
    refs = collect_evidence_refs(manifest)
    if len(refs) > MAX_EVIDENCE_REFS:
        return [f"manifest exceeds maximum evidence reference count ({MAX_EVIDENCE_REFS})"], unsupported
    for ref in refs:
        artifact_id = ref["artifact_id"]
        identity = (ref["uri"], ref["sha256"], ref["kind"], ref["media_type"], ref["visibility"])
        previous = seen.get(artifact_id)
        if previous is not None:
            if previous != identity:
                invalid.append(f"artifact_id {artifact_id!r} resolves to conflicting URI/digest declarations")
            # Repeated references to the same artifact identity are one byte
            # stream, not additional evidence and not additional budget usage.
            continue
        seen[artifact_id] = identity
        if not SHA256_RE.fullmatch(str(ref["sha256"])):
            invalid.append(f"artifact {artifact_id!r} has a malformed SHA-256 declaration")
            continue
        try:
            path = safe_relative_file(root, ref["uri"], limit=MAX_EVIDENCE_BYTES)
            remaining_bytes = MAX_TOTAL_EVIDENCE_BYTES - total_bytes
            if remaining_bytes < 0:
                raise ComparatorError(f"manifest evidence exceeds total byte budget ({MAX_TOTAL_EVIDENCE_BYTES})")
            if ref.get("kind") == "action_prediction":
                raw = read_verified_file(path, root, min(MAX_ACTION_PREDICTION_BYTES, remaining_bytes))
                actual, verified_bytes = hashlib.sha256(raw).hexdigest(), len(raw)
            else:
                raw = None
                actual, verified_bytes = sha256_file(path, min(MAX_EVIDENCE_BYTES, remaining_bytes), root)
            total_bytes += verified_bytes
        except NotImplementedError as exc:
            unsupported.append(str(exc))
            continue
        except ComparatorError as exc:
            invalid.append(str(exc))
            continue
        if actual != ref["sha256"]:
            invalid.append(f"SHA-256 mismatch for artifact {artifact_id!r}: expected {ref['sha256']}, got {actual}")
            continue
        if ref.get("kind") == "action_prediction":
            try:
                if ref.get("media_type") != "application/json":
                    raise ComparatorError(f"action_prediction artifact {artifact_id!r} must use application/json")
                payload = json.loads(
                    raw.decode("utf-8"),
                    object_pairs_hook=_unique_json_object,
                    parse_constant=_reject_non_json_constant,
                )
                validate_document(
                    load_action_prediction_validator(),
                    payload,
                    f"action_prediction artifact {artifact_id!r}",
                )
                validate_action_prediction_semantics(payload, artifact_id)
                if payload.get("run_id") != manifest.get("run_id"):
                    raise ComparatorError(f"action_prediction artifact {artifact_id!r} is bound to a different run_id")
                action_space = manifest.get("intervention", {}).get("action_space_ref")
                if not isinstance(action_space, dict) or payload.get("action_space_digest") != action_space.get("sha256"):
                    raise ComparatorError(f"action_prediction artifact {artifact_id!r} does not bind the manifest action-space digest")
            except (UnicodeDecodeError, json.JSONDecodeError, ComparatorError) as exc:
                invalid.append(str(exc))
                continue
    # Bind key identity fields to the exact bytes of one typed evidence artifact.
    # Matching caller-declared digests alone is insufficient: both manifests
    # could repeat the same stale or fabricated value.
    digest_bindings = [
        ("scenario.content_digest", "scenario"),
        ("initial_state.state_digest", "initial_state"),
        ("build.build_digest", "build"),
        ("build.physics.settings_digest", "physics_profile"),
        ("build.toolchain.lockfile_digest", "toolchain_lock"),
        ("observation.schedule_digest", "observation_schedule"),
    ]
    for field, expected_kind in digest_bindings:
        present, declared = get_path(manifest, field)
        typed_refs = [ref for ref in refs if ref.get("kind") == expected_kind]
        if not present:
            unsupported.append(f"manifest has no declared identity field {field}")
        elif not typed_refs:
            unsupported.append(f"manifest has no {expected_kind} evidence reference binding {field}")
        elif len(typed_refs) != 1:
            invalid.append(f"manifest must contain exactly one {expected_kind} evidence reference for {field}")
        elif typed_refs[0].get("sha256") != declared:
            invalid.append(
                f"{field} does not match its {expected_kind} evidence SHA-256 "
                f"(declared {declared}, artifact {typed_refs[0].get('sha256')})"
            )

    intervention_kind = manifest.get("intervention", {}).get("kind")
    fidelity_status = manifest.get("fidelity", {}).get("status")
    randomness = manifest.get("randomness", {})
    typed_reference_fields = [
        ("observation.profile_ref", {"observation_profile"}, True),
        ("budget.profile_ref", {"budget_profile"}, True),
        ("initial_state.qualification_ref", {"checkpoint", "initial_state"},
         manifest.get("initial_state", {}).get("qualification_status") == "qualified"),
        ("policy.policy_artifact_ref", {"policy"}, manifest.get("policy", {}).get("kind") not in ("none", None)),
        ("intervention.declaration_ref", {"intervention"}, intervention_kind not in ("none", None)),
        ("intervention.causal_contract_ref", {"causal_contract"}, intervention_kind not in ("none", None)),
        ("intervention.action_space_ref", {"action_schema"}, intervention_kind == "action"),
        ("randomness.coupling_profile_ref", {"randomness_coupling"}, randomness.get("coupling_status") == "qualified_shared"),
        ("randomness.draw_ledger_ref", {"randomness_draw_ledger"}, randomness.get("coupling_status") == "qualified_shared"),
        ("fidelity.profile_ref", {"fidelity_profile"}, fidelity_status == "qualified"),
        ("fidelity.validity_domain_ref", {"fidelity_domain"}, fidelity_status == "qualified"),
        ("budget.training_data_ref", {"training_data"}, False),
        ("budget.resource_receipt_ref", {"resource_receipt"}, False),
    ]
    for field, allowed_kinds, required in typed_reference_fields:
        present, value = get_path(manifest, field)
        if not present:
            if required:
                unsupported.append(f"manifest is missing required typed reference {field}")
            continue
        if value is None:
            if required:
                unsupported.append(f"manifest has no required typed reference {field}")
            continue
        if not isinstance(value, dict) or value.get("kind") not in allowed_kinds:
            actual_kind = value.get("kind") if isinstance(value, dict) else None
            invalid.append(
                f"{field} has evidence kind {actual_kind!r}; expected one of {sorted(allowed_kinds)}"
            )
    return invalid, unsupported


def comparator_build_digest() -> str:
    """Digest every executable comparator module and both normative schemas."""
    paths = [
        Path(__file__).with_name("core.py").resolve(),
        Path(__file__).with_name("metrics.py").resolve(),
        Path(__file__).with_name("compare.py").resolve(),
        MANIFEST_SCHEMA.resolve(),
        PAIR_SCHEMA.resolve(),
        ACTION_PREDICTION_SCHEMA.resolve(),
    ]
    digest = hashlib.sha256()
    for path in sorted(paths, key=lambda item: item.relative_to(ROOT).as_posix()):
        if not path.is_file() or path.is_symlink():
            raise ComparatorError(f"comparator build input is missing or unsafe: {path}")
        relative_name = path.relative_to(ROOT).as_posix()
        digest.update(relative_name.encode("utf-8"))
        digest.update(b"\\0")
        digest.update(path.read_bytes())
        digest.update(b"\\0")
    return digest.hexdigest()


def validate_action_prediction_semantics(payload: dict[str, Any], artifact_id: str) -> None:
    """Reject prediction documents with duplicate identities or non-finite/invalid intervals."""
    def finite_json_number(value: Any) -> bool:
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            return False
        try:
            return math.isfinite(float(value))
        except OverflowError:
            return False

    decisions = payload.get("decisions")
    decision_ids: set[str] = set()
    for decision in decisions:
        decision_id = decision["decision_id"]
        if decision_id in decision_ids:
            raise ComparatorError(f"action_prediction artifact {artifact_id!r} has duplicate decision_id {decision_id!r}")
        decision_ids.add(decision_id)

        action_ids: set[str] = set()
        for action in decision["actions"]:
            action_id = action["action_id"]
            if action_id in action_ids:
                raise ComparatorError(f"action_prediction artifact {artifact_id!r} has duplicate action_id {action_id!r}")
            action_ids.add(action_id)

            utility = action["predicted_utility"]
            if not finite_json_number(utility):
                raise ComparatorError(f"action_prediction artifact {artifact_id!r} has non-finite predicted utility")
            utility_interval = action.get("utility_interval")
            if utility_interval is not None:
                lower, upper = utility_interval
                if not finite_json_number(lower) or not finite_json_number(upper) or lower > upper:
                    raise ComparatorError(f"action_prediction artifact {artifact_id!r} has invalid utility interval")
            outcome_ids: set[str] = set()
            for outcome in action.get("predicted_outcomes", []):
                outcome_id = outcome["outcome_id"]
                if outcome_id in outcome_ids:
                    raise ComparatorError(f"action_prediction artifact {artifact_id!r} has duplicate outcome_id {outcome_id!r}")
                outcome_ids.add(outcome_id)
                value = outcome["predicted_value"]
                if not finite_json_number(value):
                    raise ComparatorError(f"action_prediction artifact {artifact_id!r} has non-finite predicted outcome")
                interval = outcome.get("prediction_interval")
                if interval is not None:
                    lower, upper = interval
                    if not math.isfinite(float(lower)) or not math.isfinite(float(upper)) or lower > upper:
                        raise ComparatorError(f"action_prediction artifact {artifact_id!r} has invalid outcome interval")


@lru_cache(maxsize=1)
def load_action_prediction_validator() -> Draft202012Validator:
    try:
        schema = json.loads(
            ACTION_PREDICTION_SCHEMA.read_text(encoding="utf-8"),
            object_pairs_hook=_unique_json_object,
            parse_constant=_reject_non_json_constant,
        )
    except (OSError, json.JSONDecodeError, ComparatorError) as exc:
        raise ComparatorError(f"cannot load action-prediction schema: {exc}") from exc
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema, format_checker=FormatChecker())


def load_validators() -> tuple[Draft202012Validator, Draft202012Validator]:
    try:
        manifest_schema = json.loads(MANIFEST_SCHEMA.read_text(encoding="utf-8"))
        pair_schema = json.loads(PAIR_SCHEMA.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ComparatorError(f"cannot load contract schemas: {exc}") from exc
    Draft202012Validator.check_schema(manifest_schema)
    Draft202012Validator.check_schema(pair_schema)
    return (
        Draft202012Validator(manifest_schema, format_checker=FormatChecker()),
        Draft202012Validator(pair_schema, format_checker=FormatChecker()),
    )


def validate_document(validator: Draft202012Validator, value: Any, label: str) -> None:
    errors = sorted(validator.iter_errors(value), key=lambda err: list(map(str, err.absolute_path)))
    if errors:
        detail = "; ".join(
            f"{'/'.join(map(str, err.absolute_path)) or '<root>'}: {err.message}" for err in errors[:8]
        )
        raise ComparatorError(f"{label} failed schema validation: {detail}")


def add_invariant(
    rows: list[dict[str, Any]], left: dict[str, Any], right: dict[str, Any], path: str,
    left_id: str, right_id: str,
) -> str:
    left_present, lv = get_path(left, path)
    right_present, rv = get_path(right, path)
    if not left_present or not right_present:
        status = "unknown"
        reason = "One or both manifests omit a required comparison field."
    elif canonical_json(lv) == canonical_json(rv):
        status = "match"
        reason = "Declared values match exactly."
    else:
        status = "mismatch"
        reason = "Declared values differ; the pair is not matched for this metric."
    rows.append({
        "path": path,
        "status": status,
        "reason": reason,
        "left_ref": f"{left_id}#/{path.replace('.', '/')}",
        "right_ref": f"{right_id}#/{path.replace('.', '/')}",
    })
    return status



def find_refs(manifest: dict[str, Any], *, kind: str | None = None) -> list[dict[str, Any]]:
    refs = collect_evidence_refs(manifest)
    return [ref for ref in refs if kind is None or ref.get("kind") == kind]
