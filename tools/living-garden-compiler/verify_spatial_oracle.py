#!/usr/bin/env python3
"""Independent GEOS/Shapely oracle for the frozen LGC rectangular-geometry corpus.

This is a development/CI oracle, not a production runtime dependency. Shapely
constructs actual polygons and uses GEOS topological predicates. The Rust
implementation uses the separating-axis theorem; the two implementations do
not share the same collision predicate.

Boundary-only contact is accepted. For pair conflicts, DE-9IM pattern
T******** means the interiors intersect; a shared edge/point alone is clear.
Fixtures intentionally avoid the Rust kernel's 1e-9 m roundoff threshold.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path
from typing import Any

from shapely import __version__ as SHAPELY_VERSION, geos_version_string as GEOS_VERSION
from shapely.geometry import Polygon, box

MIN_SHAPELY_VERSION = (2, 1, 2)


def polygon_for(feature: dict[str, Any]) -> Polygon:
    cx = feature["center_x_m"]
    cy = feature["center_y_m"]
    half_width = feature["width_m"] / 2.0 + feature["edge_clearance_m"]
    half_depth = feature["depth_m"] / 2.0 + feature["edge_clearance_m"]
    sine = math.sin(feature["heading_radians"])
    cosine = math.cos(feature["heading_radians"])

    ux, uy = cosine * half_width, sine * half_width
    vx, vy = -sine * half_depth, cosine * half_depth
    points = [
        (cx - ux - vx, cy - uy - vy),
        (cx + ux - vx, cy + uy - vy),
        (cx + ux + vx, cy + uy + vy),
        (cx - ux + vx, cy - uy + vy),
    ]
    polygon = Polygon(points)
    if not polygon.is_valid or polygon.area <= 0:
        raise ValueError(f"invalid footprint polygon: {feature['id']}")
    return polygon


def evaluate(case: dict[str, Any]) -> tuple[str, list[dict[str, str]]]:
    bounds = case["site_bounds"]
    clearance = case["site_boundary_clearance_m"]
    site = box(
        bounds["min_x_m"] + clearance,
        bounds["min_y_m"] + clearance,
        bounds["max_x_m"] - clearance,
        bounds["max_y_m"] - clearance,
    )
    if site.is_empty or not site.is_valid or site.area <= 0:
        raise ValueError(f"invalid inset site boundary: {case['id']}")

    footprints: list[tuple[str, Polygon]] = []
    issues: list[dict[str, str]] = []
    for feature in case["features"]:
        polygon = polygon_for(feature)
        footprints.append((feature["id"], polygon))
        if not site.covers(polygon):
            issues.append(
                {
                    "kind": "outside_site_clearance",
                    "feature_id": feature["id"],
                }
            )

    for index, (first_id, first) in enumerate(footprints):
        for second_id, second in footprints[index + 1 :]:
            if first.relate_pattern(second, "T********"):
                a, b = sorted((first_id, second_id))
                issues.append(
                    {
                        "kind": "insufficient_clearance",
                        "first_feature_id": a,
                        "second_feature_id": b,
                    }
                )

    issues.sort(
        key=lambda issue: (
            (0, issue["feature_id"])
            if issue["kind"] == "outside_site_clearance"
            else (
                1,
                issue["first_feature_id"],
                issue["second_feature_id"],
            )
        )
    )

    evidence = (
        case["boundary_survey_review"],
        case["obstacle_inventory_review"],
    )
    if "fail" in evidence or issues:
        state = "blocked"
    elif "unassessed" in evidence:
        state = "unassessed"
    else:
        state = "clear"
    return state, issues


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--fixtures",
        type=Path,
        action="append",
        help="Fixture JSON to verify (repeatable). Defaults to both checked-in corpora.",
    )
    args = parser.parse_args()

    version = tuple(int(part) for part in SHAPELY_VERSION.split(".")[:3])
    if version < MIN_SHAPELY_VERSION:
        print(
            f"Shapely >= 2.1.2 required; found {SHAPELY_VERSION}",
            file=sys.stderr,
        )
        return 2

    root = Path(__file__).resolve().parents[2]
    fixture_paths = args.fixtures or [
        root / "research/living-garden-compiler/fixtures/spatial_cases.v1.json",
        root / "research/living-garden-compiler/fixtures/spatial_random_cases.v1.json",
    ]
    failures: list[str] = []
    verified_cases = 0

    for fixture_path in fixture_paths:
        corpus = json.loads(fixture_path.read_text(encoding="utf-8"))
        if corpus.get("schema_version") != "1.0.0":
            raise ValueError(f"unsupported fixture schema in {fixture_path}")
        cases = corpus.get("cases", [])
        if not cases:
            raise ValueError(f"fixture corpus is empty: {fixture_path}")
        if "case_count" in corpus and corpus["case_count"] != len(cases):
            raise ValueError(
                f"fixture count mismatch in {fixture_path}: "
                f"metadata={corpus['case_count']} actual={len(cases)}"
            )

        for case in cases:
            actual_state, actual_issues = evaluate(case)
            if actual_state != case["expected_state"]:
                failures.append(
                    f"{fixture_path.name}/{case['id']}: "
                    f"state expected {case['expected_state']}, "
                    f"oracle returned {actual_state}"
                )
            if actual_issues != case["expected_issues"]:
                failures.append(
                    f"{fixture_path.name}/{case['id']}: "
                    f"issues expected {case['expected_issues']}, "
                    f"oracle returned {actual_issues}"
                )
        verified_cases += len(cases)

    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print(
        f"PASS: {verified_cases} cases across {len(fixture_paths)} corpora "
        f"verified with Shapely {SHAPELY_VERSION} / GEOS {GEOS_VERSION}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
