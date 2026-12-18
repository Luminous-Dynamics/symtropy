#!/usr/bin/env python3
"""Create a deterministic, GEOS-labelled adversarial layout corpus for LGC.

Seed and case count are part of the benchmark contract. Expected states and
issues are produced by Shapely/GEOS, not by the Rust SAT implementation.
The resulting JSON is consumed by both the Rust integration test and the
independent oracle verifier.
"""

from __future__ import annotations

import argparse
import json
import math
import random
from pathlib import Path
from typing import Any

from shapely.geometry import Polygon, box

DEFAULT_SEED = 20261218
DEFAULT_CASES = 256


def footprint_polygon(feature: dict[str, Any]) -> Polygon:
    half_width = feature["width_m"] / 2.0 + feature["edge_clearance_m"]
    half_depth = feature["depth_m"] / 2.0 + feature["edge_clearance_m"]
    sine = math.sin(feature["heading_radians"])
    cosine = math.cos(feature["heading_radians"])
    ux, uy = cosine * half_width, sine * half_width
    vx, vy = -sine * half_depth, cosine * half_depth
    cx, cy = feature["center_x_m"], feature["center_y_m"]
    polygon = Polygon(
        [
            (cx - ux - vx, cy - uy - vy),
            (cx + ux - vx, cy + uy - vy),
            (cx + ux + vx, cy + uy + vy),
            (cx - ux + vx, cy - uy + vy),
        ]
    )
    if not polygon.is_valid or polygon.area <= 0:
        raise ValueError(f"invalid generated footprint {feature['id']}")
    return polygon


def classify(
    case: dict[str, Any],
) -> tuple[str, list[dict[str, str]]]:
    bounds = case["site_bounds"]
    clearance = case["site_boundary_clearance_m"]
    site = box(
        bounds["min_x_m"] + clearance,
        bounds["min_y_m"] + clearance,
        bounds["max_x_m"] - clearance,
        bounds["max_y_m"] - clearance,
    )
    if site.is_empty or not site.is_valid or site.area <= 0:
        raise ValueError(f"invalid generated site bounds in {case['id']}")

    footprints: list[tuple[str, Polygon]] = []
    issues: list[dict[str, str]] = []
    for feature in case["features"]:
        polygon = footprint_polygon(feature)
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
                first_id, second_id = sorted((first_id, second_id))
                issues.append(
                    {
                        "kind": "insufficient_clearance",
                        "first_feature_id": first_id,
                        "second_feature_id": second_id,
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


def make_case(rng: random.Random, index: int, seed: int) -> dict[str, Any]:
    scale = rng.choice([1.0, 5.0, 25.0, 100.0])
    min_x = rng.uniform(-50.0, 50.0) * scale
    min_y = rng.uniform(-50.0, 50.0) * scale
    width = rng.uniform(8.0, 50.0) * scale
    depth = rng.uniform(8.0, 50.0) * scale
    max_x = min_x + width
    max_y = min_y + depth
    boundary_clearance = rng.uniform(0.0, min(width, depth) * 0.12)

    site = {
        "min_x_m": min_x,
        "min_y_m": min_y,
        "max_x_m": max_x,
        "max_y_m": max_y,
    }
    count = rng.randint(1, 5)
    features: list[dict[str, Any]] = []
    cluster_x = rng.uniform(min_x, max_x)
    cluster_y = rng.uniform(min_y, max_y)

    for feature_index in range(count):
        if feature_index and rng.random() < 0.7:
            center_x = cluster_x + rng.uniform(-6.0, 6.0) * scale
            center_y = cluster_y + rng.uniform(-6.0, 6.0) * scale
        else:
            center_x = rng.uniform(
                min_x - 2.0 * scale,
                max_x + 2.0 * scale,
            )
            center_y = rng.uniform(
                min_y - 2.0 * scale,
                max_y + 2.0 * scale,
            )

        max_feature_width = max(0.1, min(width * 0.35, 8.0 * scale))
        max_feature_depth = max(0.1, min(depth * 0.35, 8.0 * scale))
        features.append(
            {
                "id": f"feature-{feature_index:02d}",
                "center_x_m": center_x,
                "center_y_m": center_y,
                "width_m": rng.uniform(0.1 * scale, max_feature_width),
                "depth_m": rng.uniform(0.1 * scale, max_feature_depth),
                "heading_radians": rng.uniform(-math.pi, math.pi),
                "edge_clearance_m": rng.uniform(0.0, 0.35 * scale),
            }
        )

    evidence_states = ("pass", "pass", "pass", "pass", "unassessed", "fail")
    case = {
        "id": f"randomized-seed-{seed}-{index:04d}",
        "coordinate_frame_id": f"generated-local-{index:04d}",
        "site_bounds": site,
        "site_boundary_clearance_m": boundary_clearance,
        "boundary_survey_review": rng.choice(evidence_states),
        "obstacle_inventory_review": rng.choice(evidence_states),
        "features": features,
    }
    expected_state, expected_issues = classify(case)
    case["expected_state"] = expected_state
    case["expected_issues"] = expected_issues
    return case


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--seed", type=int, default=DEFAULT_SEED)
    parser.add_argument("--cases", type=int, default=DEFAULT_CASES)
    parser.add_argument(
        "--output",
        type=Path,
        default=Path(__file__).resolve().parents[2]
        / "research/living-garden-compiler/fixtures/spatial_random_cases.v1.json",
    )
    args = parser.parse_args()
    if args.cases < 1 or args.cases > 10000:
        parser.error("--cases must be between 1 and 10000")

    rng = random.Random(args.seed)
    cases = [make_case(rng, index, args.seed) for index in range(args.cases)]
    document = {
        "schema_version": "1.0.0",
        "seed": args.seed,
        "case_count": args.cases,
        "expected_result_source": "Shapely/GEOS topology; not the Rust SAT kernel",
        "description": (
            "Deterministically seeded randomized rectangular-site and "
            "oriented-footprint layouts. Units are metres."
        ),
        "cases": cases,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(
        json.dumps(document, indent=2, allow_nan=False) + "\n",
        encoding="utf-8",
    )
    print(
        f"Generated {len(cases)} frozen randomized cases "
        f"(seed={args.seed}) at {args.output}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
