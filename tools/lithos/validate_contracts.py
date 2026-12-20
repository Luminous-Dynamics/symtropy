#!/usr/bin/env python3
"""Validate frozen LITHOS schemas, fixtures and cross-file invariants.

This checks data contracts and synthetic reference geometry only. It does not
run CAD, structural, energy, daylight, code-compliance or physical validation.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator


ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs" / "research" / "lithos-form-002"
CRATE = ROOT / "crates" / "domains" / "symtropy-architecture"


def load_json(path: Path) -> Any:
    with path.open("r", encoding="utf-8") as handle:
        return json.load(handle)


def validate_schema(schema_path: Path, instance_path: Path) -> None:
    schema = load_json(schema_path)
    instance = load_json(instance_path)
    Draft202012Validator.check_schema(schema)
    errors = sorted(
        Draft202012Validator(schema).iter_errors(instance),
        key=lambda error: list(map(str, error.absolute_path)),
    )
    if errors:
        detail = "; ".join(
            f"{list(error.absolute_path)}: {error.message}" for error in errors[:8]
        )
        raise ValueError(
            f"{instance_path.relative_to(ROOT)} fails "
            f"{schema_path.relative_to(ROOT)}: {detail}"
        )


def rect_area(rect: dict[str, float]) -> float:
    return rect["width"] * rect["height"]


def clipped_rect(
    rect: dict[str, float],
    min_x: float,
    min_y: float,
    max_x: float,
    max_y: float,
) -> tuple[float, float, float, float] | None:
    left = max(rect["x"], min_x)
    bottom = max(rect["y"], min_y)
    right = min(rect["x"] + rect["width"], max_x)
    top = min(rect["y"] + rect["height"], max_y)
    if right <= left or top <= bottom:
        return None
    return left, bottom, right, top


def union_area(rectangles: list[tuple[float, float, float, float]]) -> float:
    """Exact sweep-line union area for axis-aligned rectangles."""
    if not rectangles:
        return 0.0
    x_edges = sorted({coordinate for rect in rectangles for coordinate in (rect[0], rect[2])})
    total = 0.0
    for left, right in zip(x_edges, x_edges[1:]):
        if right <= left:
            continue
        intervals = sorted(
            (bottom, top)
            for x0, bottom, x1, top in rectangles
            if x0 < right and x1 > left
        )
        covered = 0.0
        current: tuple[float, float] | None = None
        for bottom, top in intervals:
            if current is None:
                current = (bottom, top)
            elif bottom <= current[1]:
                current = (current[0], max(current[1], top))
            else:
                covered += current[1] - current[0]
                current = (bottom, top)
        if current is not None:
            covered += current[1] - current[0]
        total += (right - left) * covered
    return total


def placement_bounds(
    placement: dict[str, Any],
    part: dict[str, float],
) -> tuple[float, float, float, float]:
    width, height = part["width"], part["height"]
    if placement["rotation_deg"] == 90:
        width, height = height, width
    return (
        placement["x"],
        placement["y"],
        placement["x"] + width,
        placement["y"] + height,
    )


def intersects(
    left: tuple[float, float, float, float],
    right: tuple[float, float, float, float],
) -> bool:
    return left[0] < right[2] and left[2] > right[0] and left[1] < right[3] and left[3] > right[1]


def separated_with_kerf(
    left: tuple[float, float, float, float],
    right: tuple[float, float, float, float],
    kerf: float,
) -> bool:
    return (
        left[2] + kerf <= right[0]
        or right[2] + kerf <= left[0]
        or left[3] + kerf <= right[1]
        or right[3] + kerf <= left[1]
    )


def validate_nesting_fixture(fixture: dict[str, Any]) -> int:
    stock = fixture["stock"]
    margin = stock["perimeter_margin"]
    min_x = min_y = margin
    max_x = stock["width"] - margin
    max_y = stock["height"] - margin
    interior_area = (max_x - min_x) * (max_y - min_y)
    target = fixture["target_part"]
    target_area = rect_area(target)
    checked_cases = 0

    for case in fixture["cases"]:
        zones = case["no_cut_regions"]
        clipped = [
            result
            for zone in zones
            if (
                result := clipped_rect(
                    zone, min_x, min_y, max_x, max_y
                )
            )
            is not None
        ]
        usable_area = interior_area - union_area(clipped)
        if usable_area < -1e-7:
            raise ValueError(f"{case['id']}: no-cut union exceeds usable stock")

        placements = case.get("one_feasible_placement_mm")
        if placements is None:
            placements = case.get("placement_proof_mm")

        if case["id"] == "RNS-004":
            part = case["target_part_override"]
            fits_0 = (
                part["width"] <= max_x - min_x
                and part["height"] <= max_y - min_y
                and part["thickness"] <= stock["thickness"]
            )
            fits_90 = (
                part["height"] <= max_x - min_x
                and part["width"] <= max_y - min_y
                and part["thickness"] <= stock["thickness"]
            )
            if fits_0 or fits_90:
                raise ValueError("RNS-004 negative control unexpectedly fits")
            if case["expected_max_placed_count"] != 0:
                raise ValueError("RNS-004 must expect zero feasible parts")
            checked_cases += 1
            continue

        if not placements:
            raise ValueError(f"{case['id']}: missing feasible placement proof")
        if len(placements) != case["expected_max_placed_count"]:
            raise ValueError(f"{case['id']}: placement count differs from expected maximum")

        bounds: list[tuple[float, float, float, float]] = []
        ids: set[str] = set()
        for placement in placements:
            part = target
            current = placement_bounds(placement, part)
            if placement["part"] in ids:
                raise ValueError(f"{case['id']}: duplicate placement identifier")
            ids.add(placement["part"])

            if (
                current[0] < min_x - 1e-9
                or current[1] < min_y - 1e-9
                or current[2] > max_x + 1e-9
                or current[3] > max_y + 1e-9
            ):
                raise ValueError(f"{case['id']}: placement violates stock margin")

            if any(
                intersects(current, (zone["x"], zone["y"], zone["x"] + zone["width"], zone["y"] + zone["height"]))
                for zone in zones
            ):
                raise ValueError(f"{case['id']}: placement intersects a no-cut zone")

            if any(
                not separated_with_kerf(current, previous, stock["kerf"])
                for previous in bounds
            ):
                raise ValueError(f"{case['id']}: placement overlap or kerf violation")
            bounds.append(current)

        upper_bound = min(
            case["requested_parts"],
            math.floor((usable_area + 1e-7) / target_area),
        )
        if upper_bound != case["expected_max_placed_count"]:
            raise ValueError(
                f"{case['id']}: expected maximum {case['expected_max_placed_count']} "
                f"does not match area upper bound {upper_bound}"
            )
        checked_cases += 1

    return checked_cases


def main() -> int:
    schema_fixture_pairs = [
        (
            CRATE / "schema" / "candidate.schema.json",
            CRATE / "fixtures" / "great_archive_candidate_unknown.json",
        ),
        (
            CRATE / "schema" / "programme_graph.schema.json",
            CRATE / "fixtures" / "great_archive_programme_graph.json",
        ),
        (
            DOCS / "material_passport.schema.json",
            DOCS / "material_passport_fixture_unknown.json",
        ),
        (
            DOCS / "material_nesting_benchmark.schema.json",
            DOCS / "material_nesting_benchmark_v0.1.json",
        ),
        (
            DOCS / "geometry_adapter_manifest.schema.json",
            DOCS / "geometry_adapter_manifest_v0.1.json",
        ),
        (
            DOCS / "decision_evaluation_manifest.schema.json",
            DOCS / "decision_evaluation_manifest_v0.1.json",
        ),
        (
            CRATE / "schema" / "decision_query.schema.json",
            CRATE / "fixtures" / "decision_query_queue.json",
        ),
        (
            DOCS / "geometry_adapter_result.schema.json",
            DOCS / "geometry_adapter_result_pass_fixture.json",
        ),
        (
            DOCS / "geometry_adapter_result.schema.json",
            DOCS / "geometry_adapter_result_unsupported_fixture.json",
        ),
    ]
    for schema_path, fixture_path in schema_fixture_pairs:
        validate_schema(schema_path, fixture_path)

    candidate = load_json(schema_fixture_pairs[0][1])
    if candidate["evidence"][0]["status"] != "unknown":
        raise ValueError("unknown-evidence candidate fixture must remain UNKNOWN")
    if candidate["constraints"][0]["level"] != "hard":
        raise ValueError("candidate fixture must retain its hard constraint")

    programme = load_json(schema_fixture_pairs[1][1])
    space_ids = {space["id"] for space in programme["spaces"]}
    if len(space_ids) != len(programme["spaces"]):
        raise ValueError("programme graph contains duplicate space identifiers")
    for route in programme["circulation_systems"]:
        if any(space_id not in space_ids for space_id in route["sequence"]):
            raise ValueError(f"unknown space in route {route['id']}")
    forbidden = {
        (item["from"], item["to"], item["type"])
        for item in programme["forbidden_relationships"]
    }
    actual = {
        (item["from"], item["to"], item["type"])
        for item in programme["relationships"]
    }
    if forbidden & actual:
        raise ValueError("a forbidden programme relationship is present")

    material = load_json(schema_fixture_pairs[2][1])
    if material["evidence_state"] != "unknown" or material["tests"] or material["properties"]:
        raise ValueError("unknown material fixture must not imply measurements or tests")

    nesting = load_json(schema_fixture_pairs[3][1])
    nesting_case_count = validate_nesting_fixture(nesting)

    concepts = load_json(DOCS / "great_archive_concepts_v0.1.json")
    if len(concepts["factorial_design"]["cells"]) != 9:
        raise ValueError("Great Archive concept corpus must contain nine factorial cells")

    geometry_model_source = (CRATE / "src" / "geometry.rs").read_text(encoding="utf-8")
    if "pub struct GeometryAdapterResult" not in geometry_model_source:
        raise ValueError("typed Rust geometry result model is missing")
    if "pub fn validate(&self)" not in geometry_model_source:
        raise ValueError("typed Rust geometry result validation is missing")

    geometry_pass_example = load_json(DOCS / "geometry_adapter_result_pass_fixture.json")
    geometry_unsupported_example = load_json(
        DOCS / "geometry_adapter_result_unsupported_fixture.json"
    )
    for example in (geometry_pass_example, geometry_unsupported_example):
        if example["fixture_status"] != "schema_example_only":
            raise ValueError("geometry result examples must not imply measured backend results")
    if (
        geometry_pass_example["status"] != "pass"
        or geometry_pass_example["output_artifact"] is None
        or geometry_pass_example["topology_validity"] != "valid"
    ):
        raise ValueError("PASS geometry example must include output and valid topology")
    if (
        geometry_unsupported_example["status"] != "unsupported"
        or geometry_unsupported_example["output_artifact"] is not None
        or not geometry_unsupported_example["unsupported_feature_ids"]
    ):
        raise ValueError("UNSUPPORTED geometry example must have no output and name the unsupported feature")

    geometry_manifest = load_json(DOCS / "geometry_adapter_manifest_v0.1.json")
    if geometry_manifest["external_suite"]["case_count"] != 5217:
        raise ValueError("geometry benchmark snapshot must retain its declared case count")
    if geometry_manifest["measured_lithos_results"]["suite_run"]:
        raise ValueError("geometry manifest may not claim an unrecorded LITHOS suite run")

    decision_manifest = load_json(DOCS / "decision_evaluation_manifest_v0.1.json")
    if decision_manifest["acquisition_policy"]["single_weighted_scalar_verdict"]:
        raise ValueError("decision policy must not collapse safety and design into one weighted scalar")
    if decision_manifest["proposed_targets"]["false_acceptance_of_known_hard_failures"] != 0:
        raise ValueError("decision manifest must retain zero false-acceptance target")

    decision_queries = load_json(CRATE / "fixtures" / "decision_query_queue.json")
    if not decision_queries:
        raise ValueError("decision query fixture must not be empty")
    cost_bases = {query["cost"]["cost_basis"] for query in decision_queries}
    if len(cost_bases) != 1:
        raise ValueError("decision query fixture must use one comparable normalized cost basis")
    unresolved_hard = [
        query for query in decision_queries
        if query["claim_level"] == "hard"
        and query["current_status"] in {"unknown", "not_run"}
    ]
    if not unresolved_hard:
        raise ValueError("decision query fixture must exercise unresolved hard claims")
    for query in decision_queries:
        if query["current_status"] not in {"unknown", "not_run"}:
            raise ValueError(f"resolved claim appears in evaluation queue: {query['id']}")
        policy_ref = query["authorization_policy_ref"]
        if policy_ref is not None:
            fidelity_order = ["f0", "f1", "f2", "f3", "f4", "f5"]
            if (
                query["claim_level"] != "hard"
                or query["query_class"] != "qualification"
                or not policy_ref.strip()
                or fidelity_order.index(query["fidelity"])
                < fidelity_order.index(query["minimum_fidelity_to_close"])
            ):
                raise ValueError(
                    f"invalid hard-gate authorization metadata for query {query['id']}"
                )

    manifest = load_json(DOCS / "benchmark_manifest_v0.2.json")
    metric_count = sum(len(suite["metrics"]) for suite in manifest["suites"])
    suite_ids = {suite["id"] for suite in manifest["suites"]}
    required_suites = {
        "geometry_kernel_conformance",
        "decision_value_of_information",
    }
    if not required_suites.issubset(suite_ids):
        raise ValueError("cross-domain benchmark manifest is missing a new research suite")

    receipt = {
        "result": "pass",
        "receipt_kind": "lithos_static_contract_consistency",
        "schemas_validated": len(schema_fixture_pairs),
        "fixtures_validated": len(schema_fixture_pairs),
        "nesting_cases_checked": nesting_case_count,
        "programme_spaces": len(programme["spaces"]),
        "great_archive_concepts": len(concepts["factorial_design"]["cells"]),
        "benchmark_suites": len(manifest["suites"]),
        "benchmark_metrics": metric_count,
        "geometry_external_suite_cases": geometry_manifest["external_suite"]["case_count"],
        "geometry_result_status_examples_checked": 2,
        "geometry_result_model_source_present": True,
        "geometry_lithos_suite_run": geometry_manifest["measured_lithos_results"]["suite_run"],
        "decision_query_selector_implemented": True,
        "information_gain_model_implemented": False,
        "decision_queries_checked": len(decision_queries),
        "physical_runs": None,
        "solver_runs": None,
        "rust_tests": "separately executed by cargo test",
    }
    print(json.dumps(receipt, sort_keys=True))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:  # keep CI failure explicit and readable
        print(f"LITHOS contract validation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
