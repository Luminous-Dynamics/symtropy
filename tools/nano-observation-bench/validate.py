#!/usr/bin/env python3
"""Minimal executable conformance oracle for the nanomaterial observation contract."""
from __future__ import annotations

import hashlib
import json
from datetime import datetime
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs/research/nanomaterial-state"
TOOLS = ROOT / "tools/nano-observation-bench"


def load_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def validate_schema_instance(schema_path: Path, instance: Any) -> None:
    schema = load_json(schema_path)
    Draft202012Validator.check_schema(schema)
    Draft202012Validator(schema, format_checker=Draft202012Validator.FORMAT_CHECKER).validate(instance)


def classify_measurand_pair(a: dict, b: dict) -> str:
    """Instrument/method identity is intentionally not a measurand key."""
    keys = ("quantity_kind", "unit", "statistic", "population_scope", "sampling_frame")
    if all(a.get(k) == b.get(k) and a.get(k) not in (None, "") for k in keys):
        return "COMPARABLE_MEASURAND_METHOD_COMPARISON_REQUIRED"
    return "DISTINCT_MEASURANDS"


def dependency_relation(a: dict, b: dict) -> str:
    keys = ("sample_ancestry", "study_source", "calibration",
            "upstream_data", "preprocessing", "model_training")
    av, bv = [a.get(k) for k in keys], [b.get(k) for k in keys]
    if any(x not in (None, "") and x == y for x, y in zip(av, bv)):
        return "SHARED_DEPENDENCY"
    if any(x in (None, "") or y in (None, "") for x, y in zip(av, bv)):
        return "UNKNOWN_DEPENDENCY"
    return "DECLARED_DISTINCT_DEPENDENCY"


def verify_source_artifact_bytes(evidence: dict, raw_bytes: bytes) -> bool:
    """A declared digest is not verification; exact bytes must be supplied."""
    digest = evidence.get("artifact_sha256")
    byte_length = evidence.get("artifact_byte_length")
    if not isinstance(digest, str) or not isinstance(byte_length, int):
        return False
    return len(raw_bytes) == byte_length and hashlib.sha256(raw_bytes).hexdigest() == digest.lower()


def validate_observation_semantics(obs: dict) -> None:
    evidence_class = obs.get("evidence_class")
    evidence = obs.get("evidence", {})
    if evidence_class == "MEASURED":
        if not evidence.get("source_refs"):
            raise ValueError("MEASURED observation requires source_refs")
        if not evidence.get("artifact_sha256") or not isinstance(evidence.get("artifact_byte_length"), int):
            raise ValueError("MEASURED observation requires digest and byte length")
    elif evidence_class == "DERIVED":
        if not evidence.get("derivation_ref") or not evidence.get("input_observation_ids"):
            raise ValueError("DERIVED observation requires derivation_ref and input_observation_ids")
    if evidence_class not in {"MEASURED", "DERIVED", "SIMULATED", "SYNTHETIC_FIXTURE"}:
        raise ValueError("unknown evidence class")
    measurand, observation = obs.get("measurand", {}), obs.get("observation", {})
    if measurand.get("unit") != observation.get("unit"):
        raise ValueError("observation unit does not match declared measurand unit")
    expanded = observation.get("expanded_uncertainty")
    standard = observation.get("standard_uncertainty")
    factor = observation.get("coverage_factor")
    if expanded is not None:
        if factor is None or standard is None or abs(expanded - factor * standard) > 1e-9 * max(1.0, abs(expanded)):
            raise ValueError("expanded uncertainty inconsistent with stated coverage factor")
    roots = obs.get("dependency_roots", {})
    required = ("sample_ancestry", "study_source", "calibration",
                "upstream_data", "preprocessing", "model_training")
    if any(not roots.get(k) for k in required):
        raise ValueError("all technical dependency roots must be declared; use explicit UNKNOWN token")


def _time(text: str) -> datetime:
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def validate_preparation_graph(events: list[dict], observations: list[dict]) -> None:
    by_id, producer = {}, {}
    for event in events:
        eid, output_id = event["event_id"], event["output_sample_id"]
        if eid in by_id or output_id in producer:
            raise ValueError("duplicate event ID or multiple producers for one child sample")
        if event["input_lineage_root"] != event["output_lineage_root"]:
            raise ValueError("preparation event silently changes lineage root")
        by_id[eid] = event
        producer[output_id] = event
        if event["input_sample_id"] == output_id:
            raise ValueError("self-cycle in preparation graph")

    # Follow each observation's sample ancestry back to the root. Each event
    # must be on exactly one observed path; orphan/off-path events are rejected.
    used = set()
    for obs in observations:
        sample = obs["sample"]
        cursor = sample["observed_sample_id"]
        observed_at = _time(obs["state_at_measurement"]["timestamp_utc"])
        path_ids = []
        seen_samples = set()
        while cursor in producer:
            if cursor in seen_samples:
                raise ValueError("cycle in sample-preparation graph")
            seen_samples.add(cursor)
            event = producer[cursor]
            if _time(event["timestamp_utc"]) > observed_at:
                raise ValueError("preparation event occurs after observation")
            if event["output_lineage_root"] != sample["sample_lineage_root"]:
                raise ValueError("sample lineage root differs from preparation ancestry")
            path_ids.append(event["event_id"])
            used.add(event["event_id"])
            cursor = event["input_sample_id"]
        declared = set(sample.get("preparation_event_ids", []))
        if declared != set(path_ids):
            raise ValueError("declared preparation events do not equal observed ancestry path")
        if cursor != sample["parent_sample_id"]:
            raise ValueError("sample parent identity does not match preparation ancestry")
    if used != set(by_id):
        raise ValueError("orphan or unreferenced preparation event")


def run() -> dict:
    observation_schema = DOCS / "material_state_observation.schema.json"
    preparation_schema = DOCS / "sample_preparation_event.schema.json"
    registry_schema = DOCS / "metrino_dataset_register.schema.json"
    fixture = load_json(DOCS / "fixtures/feraspin-measurand-separation.synthetic.json")
    register = load_json(DOCS / "METRINO_DATASET_REGISTER_V0_1.json")

    for schema_path in (observation_schema, preparation_schema, registry_schema):
        schema = load_json(schema_path)
        Draft202012Validator.check_schema(schema)

    observations = fixture["observations"]
    events = fixture["preparation_events"]
    for obs in observations:
        validate_schema_instance(observation_schema, obs)
        validate_observation_semantics(obs)
    for event in events:
        validate_schema_instance(preparation_schema, event)
    validate_preparation_graph(events, observations)
    validate_schema_instance(registry_schema, register)

    if any(s["binary_status"] != "PUBLIC_RECORD_BYTES_NOT_RETRIEVED" for s in register["sources"]):
        raise ValueError("registry cannot claim local retrieval without byte verification")
    if classify_measurand_pair(observations[0]["measurand"], observations[1]["measurand"]) != "DISTINCT_MEASURANDS":
        raise ValueError("synthetic negative control failed: incompatible measurands were pooled")

    return {
        "status": "PASS",
        "evidence_class": "SYNTHETIC_CONFORMANCE_ONLY",
        "schemas_checked": 3,
        "observations_checked": len(observations),
        "preparation_events_checked": len(events),
        "metrino_records_registered": len(register["sources"]),
        "metrino_binary_count_locally_verified": 0,
        "pair_classification": "DISTINCT_MEASURANDS",
        "physical_independence_claim": "NOT_ESTABLISHED",
        "qualification": "NOT_ESTABLISHED"
    }


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True))
