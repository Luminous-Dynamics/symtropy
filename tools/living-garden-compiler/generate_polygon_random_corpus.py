#!/usr/bin/env python3
"""Generate deterministic GEOS-labelled polygonal layout fixtures for LGC."""

from __future__ import annotations

import argparse
import json
import math
import random
from pathlib import Path
from typing import Any

from shapely.geometry import MultiPolygon, Point, Polygon

SEED = 20261218
CASE_COUNT = 256


def rounded_ring(coords: list[tuple[float, float]]) -> list[list[float]]:
    result = [[round(x, 6), round(y, 6)] for x, y in coords]
    if result[0] != result[-1]:
        result.append(result[0])
    return result


def radial_shell(
    rng: random.Random,
    center_x: float,
    center_y: float,
    radius_x: float,
    radius_y: float,
    vertex_count: int,
) -> list[list[float]]:
    angles = sorted(
        (2.0 * math.pi * index / vertex_count) + rng.uniform(-0.08, 0.08)
        for index in range(vertex_count)
    )
    points = []
    for angle in angles:
        radial = rng.uniform(0.78, 1.0)
        points.append(
            (
                center_x + radius_x * radial * math.cos(angle),
                center_y + radius_y * radial * math.sin(angle),
            )
        )
    ring = rounded_ring(points)
    if not Polygon(ring).is_valid:
        raise ValueError("generated radial shell was not simple")
    return ring


def make_component(
    rng: random.Random,
    center_x: float,
    center_y: float,
    scale: float,
    component_id: int,
) -> dict[str, Any]:
    radius_x = rng.uniform(12.0, 40.0) * scale
    radius_y = rng.uniform(10.0, 32.0) * scale
    shell = radial_shell(
        rng,
        center_x,
        center_y,
        radius_x,
        radius_y,
        rng.randint(7, 12),
    )
    holes: list[list[list[float]]] = []
    shell_polygon = Polygon(shell)

    if rng.random() < 0.28:
        sample = shell_polygon.representative_point()
        half_side = min(radius_x, radius_y) * 0.16
        for _ in range(8):
            candidate = Polygon(
                [
                    (sample.x - half_side, sample.y - half_side),
                    (sample.x + half_side, sample.y - half_side),
                    (sample.x + half_side, sample.y + half_side),
                    (sample.x - half_side, sample.y + half_side),
                ]
            )
            if shell_polygon.contains(candidate):
                holes.append(rounded_ring(list(candidate.exterior.coords)))
                break
            half_side *= 0.5

    component_polygon = Polygon(shell, holes)
    if not component_polygon.is_valid or component_polygon.is_empty:
        raise ValueError(f"invalid generated polygon component {component_id}")
    return {
        "exterior": shell,
        "holes": holes,
        "_polygon": component_polygon,
        "_radius_x": radius_x,
        "_radius_y": radius_y,
    }


def rectangle_envelope(
    center_x: float,
    center_y: float,
    width: float,
    depth: float,
    angle: float,
) -> list[list[float]]:
    cosine = math.cos(angle)
    sine = math.sin(angle)
    points = []
    for local_x, local_y in [
        (-width / 2, -depth / 2),
        (width / 2, -depth / 2),
        (width / 2, depth / 2),
        (-width / 2, depth / 2),
    ]:
        points.append(
            (
                center_x + local_x * cosine - local_y * sine,
                center_y + local_x * sine + local_y * cosine,
            )
        )
    ring = rounded_ring(points)
    if not Polygon(ring).is_valid:
        raise ValueError("generated feature envelope was invalid")
    return ring


def sample_inside(
    rng: random.Random,
    polygon: Polygon,
    scale: float,
) -> tuple[float, float]:
    min_x, min_y, max_x, max_y = polygon.bounds
    for _ in range(300):
        x = rng.uniform(min_x, max_x)
        y = rng.uniform(min_y, max_y)
        if polygon.contains(Point(x, y)):
            return x, y
    sample = polygon.representative_point()
    return sample.x, sample.y


def classify(case: dict[str, Any]) -> tuple[str, list[dict[str, str]]]:
    components = [
        Polygon(item["exterior"], item["holes"])
        for item in case["site"]
    ]
    site = components[0] if len(components) == 1 else MultiPolygon(components)
    if not site.is_valid:
        raise ValueError(f"invalid multipolygon in {case['id']}")

    features = [(item["id"], Polygon(item["envelope"])) for item in case["features"]]
    keep_outs = [(item["id"], Polygon(item["envelope"])) for item in case["keep_outs"]]
    if not all(geom.is_valid and not geom.is_empty for _, geom in features + keep_outs):
        raise ValueError(f"invalid feature or keep-out in {case['id']}")
    if not all(site.covers(geom) for _, geom in keep_outs):
        raise ValueError(f"generated keep-out is not inside the parcel: {case['id']}")

    issues: list[dict[str, str]] = []
    for feature_id, geom in features:
        if not site.covers(geom):
            issues.append(
                {"kind": "feature_outside_site", "feature_id": feature_id}
            )

    for index, (first_id, first) in enumerate(features):
        for second_id, second in features[index + 1 :]:
            if first.intersection(second).area > 0.0:
                a, b = sorted((first_id, second_id))
                issues.append(
                    {
                        "kind": "feature_overlap",
                        "first_feature_id": a,
                        "second_feature_id": b,
                    }
                )

    for feature_id, geom in features:
        for keep_out_id, keep_out in keep_outs:
            if geom.intersection(keep_out).area > 0.0:
                issues.append(
                    {
                        "kind": "keep_out_intrusion",
                        "feature_id": feature_id,
                        "keep_out_id": keep_out_id,
                    }
                )

    order = {
        "feature_outside_site": 0,
        "feature_overlap": 1,
        "keep_out_intrusion": 2,
    }
    issues.sort(
        key=lambda item: (
            order[item["kind"]],
            item.get("feature_id", ""),
            item.get("first_feature_id", ""),
            item.get("second_feature_id", ""),
            item.get("keep_out_id", ""),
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
    scale = rng.choice([1.0, 3.0, 10.0, 25.0])
    component_count = 2 if rng.random() < 0.18 else 1
    center_x = rng.uniform(-500.0, 500.0) * scale
    center_y = rng.uniform(-500.0, 500.0) * scale

    raw_components = []
    for component_index in range(component_count):
        offset = component_index * 100.0 * scale
        raw_components.append(
            make_component(
                rng,
                center_x + offset,
                center_y,
                scale,
                component_index,
            )
        )

    polygons = [component["_polygon"] for component in raw_components]
    site = polygons[0] if len(polygons) == 1 else MultiPolygon(polygons)
    if not site.is_valid:
        raise ValueError(f"generated site not valid: seed={seed}, case={index}")

    features = []
    for feature_index in range(rng.randint(1, 5)):
        component = rng.choice(raw_components)
        x, y = sample_inside(rng, component["_polygon"], scale)
        envelope = rectangle_envelope(
            x,
            y,
            rng.uniform(0.2, 6.0) * scale,
            rng.uniform(0.2, 5.0) * scale,
            rng.uniform(-math.pi, math.pi),
        )
        features.append(
            {"id": f"feature-{feature_index:02d}", "envelope": envelope}
        )

    keep_outs = []
    if rng.random() < 0.45:
        component = rng.choice(raw_components)
        x, y = sample_inside(rng, component["_polygon"], scale)
        for attempt in range(8):
            envelope = rectangle_envelope(
                x,
                y,
                rng.uniform(0.15, 1.8) * scale,
                rng.uniform(0.15, 1.8) * scale,
                rng.uniform(-math.pi, math.pi),
            )
            if component["_polygon"].covers(Polygon(envelope)):
                keep_outs.append(
                    {"id": "keepout-00", "envelope": envelope}
                )
                break

    case: dict[str, Any] = {
        "id": f"polygon-random-seed-{seed}-{index:04d}",
        "coordinate_frame_id": f"polygon-local-{index:04d}",
        "site": [
            {
                "exterior": component["exterior"],
                "holes": component["holes"],
            }
            for component in raw_components
        ],
        "boundary_survey_review": rng.choice(
            ["pass", "pass", "pass", "pass", "unassessed", "fail"]
        ),
        "obstacle_inventory_review": rng.choice(
            ["pass", "pass", "pass", "unassessed", "fail"]
        ),
        "features": features,
        "keep_outs": keep_outs,
    }
    state, issues = classify(case)
    case["expected_state"] = state
    case["expected_issues"] = issues
    return case


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--seed", type=int, default=SEED)
    parser.add_argument("--cases", type=int, default=CASE_COUNT)
    parser.add_argument(
        "--output",
        type=Path,
        default=Path(__file__).resolve().parents[2]
        / "research/living-garden-compiler/fixtures/polygon_random_cases.v1.json",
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
        "expected_result_source": "Shapely/GEOS topology, independent of Rust",
        "description": "Deterministic randomized simple polygon parcel and layout cases; metric site-local coordinates.",
        "cases": cases,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(
        json.dumps(document, indent=2, allow_nan=False) + "\n",
        encoding="utf-8",
    )
    print(f"Generated {args.cases} polygon cases with seed {args.seed}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
