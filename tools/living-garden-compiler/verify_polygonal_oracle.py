#!/usr/bin/env python3
"""Independent Shapely/GEOS oracle for the LGC static polygon corpus.

The oracle uses GEOS polygon coverage and constructive intersection area.
It does not reuse the Rust ring-walking or orientation implementation.
Some cases are invalid because of the LGC input contract (open ring, duplicate
IDs, unsupported coordinate range); those are checked in the Rust integration
test and counted separately because Shapely normalizes or does not model them.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

from shapely import __version__ as SHAPELY_VERSION, geos_version_string as GEOS_VERSION
from shapely.geometry import MultiPolygon, Polygon

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "research/living-garden-compiler/fixtures/polygon_cases.v1.json"
RUST_CONTRACT_ONLY = {
    "RingNotClosed",
    'DuplicateFeatureId("same")',
    "CoordinateOutOfSupportedRange",
}


def polygon(component: dict[str, Any]) -> Polygon:
    return Polygon(component["exterior"], component.get("holes", []))


def issue_sort_key(issue: dict[str, str]) -> tuple[Any, ...]:
    order = {
        "feature_outside_site": 0,
        "feature_overlap": 1,
        "keep_out_intrusion": 2,
    }
    kind = issue["kind"]
    if kind == "feature_outside_site":
        return order[kind], issue["feature_id"]
    if kind == "feature_overlap":
        return order[kind], issue["first_feature_id"], issue["second_feature_id"]
    return order[kind], issue["feature_id"], issue["keep_out_id"]


def evaluate(case: dict[str, Any]) -> tuple[str, list[dict[str, str]]]:
    components = [polygon(component) for component in case["site"]]
    if not all(component.is_valid and not component.is_empty for component in components):
        raise ValueError(f"invalid site in valid fixture {case['id']}")
    site = components[0] if len(components) == 1 else MultiPolygon(components)
    if not site.is_valid:
        raise ValueError(f"invalid multipart site in valid fixture {case['id']}")

    features = [(raw["id"], Polygon(raw["envelope"])) for raw in case["features"]]
    keep_outs = [(raw["id"], Polygon(raw["envelope"])) for raw in case["keep_outs"]]
    if not all(geom.is_valid and not geom.is_empty for _, geom in features + keep_outs):
        raise ValueError(f"invalid feature ring in valid fixture {case['id']}")

    issues: list[dict[str, str]] = []
    for feature_id, geom in features:
        if not site.covers(geom):
            issues.append({
                "kind": "feature_outside_site",
                "feature_id": feature_id,
            })

    for index, (first_id, first) in enumerate(features):
        for second_id, second in features[index + 1 :]:
            if first.intersection(second).area > 0.0:
                a, b = sorted((first_id, second_id))
                issues.append({
                    "kind": "feature_overlap",
                    "first_feature_id": a,
                    "second_feature_id": b,
                })

    for feature_id, geom in features:
        for keep_out_id, keep_out in keep_outs:
            if geom.intersection(keep_out).area > 0.0:
                issues.append({
                    "kind": "keep_out_intrusion",
                    "feature_id": feature_id,
                    "keep_out_id": keep_out_id,
                })

    issues.sort(key=issue_sort_key)
    evidence = (case["boundary_survey_review"], case["obstacle_inventory_review"])
    if "fail" in evidence or issues:
        state = "blocked"
    elif "unassessed" in evidence:
        state = "unassessed"
    else:
        state = "clear"
    return state, issues


def main() -> int:
    fixture_paths = [
        ROOT / "research/living-garden-compiler/fixtures/polygon_cases.v1.json",
        ROOT / "research/living-garden-compiler/fixtures/polygon_random_cases.v1.json",
    ]
    verified = 0
    rust_contract_only = 0
    failures: list[str] = []

    for fixture_path in fixture_paths:
        corpus = json.loads(fixture_path.read_text(encoding="utf-8"))
        if corpus.get("schema_version") != "1.0.0":
            raise ValueError(f"unsupported polygon corpus in {fixture_path.name}")
        cases = corpus.get("cases", [])
        if not cases:
            raise ValueError(f"empty polygon corpus: {fixture_path.name}")
        if "case_count" in corpus and corpus["case_count"] != len(cases):
            raise ValueError(f"case_count mismatch in {fixture_path.name}")

        for case in cases:
            expected_error = case.get("expected_error")
            if expected_error:
                if expected_error in RUST_CONTRACT_ONLY:
                    rust_contract_only += 1
                    continue
                components = [polygon(component) for component in case["site"]]
                geometries_valid = all(component.is_valid for component in components)
                if len(components) > 1:
                    geometries_valid = geometries_valid and MultiPolygon(components).is_valid
                if geometries_valid:
                    failures.append(
                        f"{case['id']}: Rust expected {expected_error}, "
                        "but GEOS considers the polygon geometry valid"
                    )
                else:
                    verified += 1
                continue

            actual_state, actual_issues = evaluate(case)
            if actual_state != case["expected_state"]:
                failures.append(
                    f"{case['id']}: expected state {case['expected_state']}, "
                    f"GEOS returned {actual_state}"
                )
            if actual_issues != case["expected_issues"]:
                failures.append(
                    f"{case['id']}: expected issues {case['expected_issues']}, "
                    f"GEOS returned {actual_issues}"
                )
            verified += 1

    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1

    print(
        f"PASS: {verified} polygon topology cases and "
        f"{rust_contract_only} Rust input-contract cases; "
        f"Shapely {SHAPELY_VERSION} / GEOS {GEOS_VERSION}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
