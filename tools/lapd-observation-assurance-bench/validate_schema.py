#!/usr/bin/env python3
"""Validate LAPD-001 JSON Schema contracts and their frozen synthetic corpus."""
from __future__ import annotations

import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs" / "research" / "space"
EVIDENCE_SCHEMA_PATH = DOCS / "LAPD_001_OBSERVATION_EVIDENCE_SCHEMA_V0_1.json"
CORPUS_SCHEMA_PATH = DOCS / "LAPD_001_OBSERVATION_EVIDENCE_CORPUS_SCHEMA_V0_1.json"
CORPUS_PATH = DOCS / "LAPD_001_OBSERVATION_EVIDENCE_CORPUS_V0_1.json"


def load_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"cannot load {path}: {error}") from error


def report_errors(validator: Draft202012Validator, instance, label: str) -> None:
    errors = sorted(validator.iter_errors(instance), key=lambda error: list(map(str, error.absolute_path)))
    if not errors:
        print(f"PASS {label}")
        return
    for error in errors:
        location = "/" + "/".join(str(part) for part in error.absolute_path)
        print(f"FAIL {label} at {location}: {error.message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> int:
    evidence_schema = load_json(EVIDENCE_SCHEMA_PATH)
    corpus_schema = load_json(CORPUS_SCHEMA_PATH)
    corpus = load_json(CORPUS_PATH)

    Draft202012Validator.check_schema(evidence_schema)
    Draft202012Validator.check_schema(corpus_schema)
    print("PASS both JSON Schemas are valid Draft 2020-12 schemas")

    registry = Registry().with_resource(
        evidence_schema["$id"],
        Resource.from_contents(evidence_schema),
    )
    report_errors(Draft202012Validator(evidence_schema), corpus["base_fixtures"]["BASE-VALID-001"], "base fixture")
    report_errors(Draft202012Validator(corpus_schema, registry=registry), corpus, "corpus envelope and all fixtures")

    cases = corpus.get("cases", [])
    ids = [case.get("case_id") for case in cases]
    positive = sum(case.get("kind") == "POSITIVE_CONTROL" for case in cases)
    negative = sum(case.get("kind") == "NEGATIVE_CONTROL" for case in cases)
    if len(cases) != 30 or positive != 6 or negative != 24 or len(set(ids)) != len(ids):
        raise SystemExit(
            f"FAIL frozen corpus cardinality: cases={len(cases)}, positive={positive}, "
            f"negative={negative}, unique_ids={len(set(ids))}"
        )
    print("PASS frozen corpus cardinality: 30 cases, 6 positive controls, 24 negative controls")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
