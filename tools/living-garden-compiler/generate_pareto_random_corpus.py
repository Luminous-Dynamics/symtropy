#!/usr/bin/env python3
"""Generate deterministic Pareto portfolios with an independent Python oracle."""

from __future__ import annotations

import argparse
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "research/living-garden-compiler/fixtures/pareto_random_cases.v1.json"


def dominates(left: list[dict], right: list[dict]) -> bool:
    strict = False
    for a, b in zip(left, right, strict=True):
        if a["direction"] == "minimize":
            no_worse = a["upper_bound"] <= b["lower_bound"]
            better = a["upper_bound"] < b["lower_bound"]
        else:
            no_worse = a["lower_bound"] >= b["upper_bound"]
            better = a["lower_bound"] > b["upper_bound"]
        if not no_worse:
            return False
        strict = strict or better
    return strict


def reference(candidates: list[dict]) -> dict:
    eligible = []
    excluded = []
    for candidate in candidates:
        status = candidate["eligibility"]
        if status == "eligible":
            eligible.append(candidate)
        elif status == "ineligible":
            excluded.append({
                "candidate_id": candidate["candidate_id"],
                "reason": "hard_constraint_failed",
            })
        else:
            excluded.append({
                "candidate_id": candidate["candidate_id"],
                "reason": "hard_constraint_unassessed",
            })

    normalized = {
        candidate["candidate_id"]: sorted(
            candidate["objectives"], key=lambda item: item["name"]
        )
        for candidate in eligible
    }
    dominated_ids = set()
    for target in eligible:
        target_values = normalized[target["candidate_id"]]
        if any(
            other["candidate_id"] != target["candidate_id"]
            and dominates(normalized[other["candidate_id"]], target_values)
            for other in eligible
        ):
            dominated_ids.add(target["candidate_id"])

    frontier = sorted(
        candidate["candidate_id"]
        for candidate in eligible
        if candidate["candidate_id"] not in dominated_ids
    )
    dominated = sorted(dominated_ids)
    excluded.sort(key=lambda item: item["candidate_id"])
    return {
        "frontier_ids": frontier,
        "dominated_ids": dominated,
        "excluded": excluded,
    }


def generate_case(rng: random.Random, index: int) -> dict:
    objective_count = rng.randint(2, 6)
    names = [f"objective_{j}" for j in range(objective_count)]
    directions = {
        name: rng.choice(["minimize", "maximize"])
        for name in names
    }
    units = {name: f"u_{j}" for j, name in enumerate(names)}
    candidates = []
    candidate_count = rng.randint(2, 12)

    # Inject a few known dominance structures into a subset of portfolios.
    base_centers = {
        name: rng.randint(10, 100) for name in names
    }
    for candidate_index in range(candidate_count):
        status_roll = rng.random()
        if status_roll < 0.12:
            eligibility = "ineligible"
        elif status_roll < 0.24:
            eligibility = "unassessed"
        else:
            eligibility = "eligible"

        objectives = []
        for name in names:
            direction = directions[name]
            center = base_centers[name] + rng.randint(-25, 25)
            # Width includes exact values, small uncertainty and wider overlap.
            width = rng.choice([0, 0, 1, 2, 5, 10])
            lower = float(max(-1000, center - width))
            upper = float(center + width)
            objectives.append({
                "name": name,
                "unit": units[name],
                "direction": direction,
                "lower_bound": lower,
                "upper_bound": upper,
            })

        # Make a designated eligible candidate clearly poor sometimes.
        if candidate_index == candidate_count - 1 and eligibility == "eligible" and rng.random() < 0.35:
            for objective in objectives:
                if objective["direction"] == "minimize":
                    objective["lower_bound"] = 500.0
                    objective["upper_bound"] = 510.0
                else:
                    objective["lower_bound"] = -510.0
                    objective["upper_bound"] = -500.0

        candidates.append({
            "candidate_id": f"case_{index:04}_candidate_{candidate_index:02}",
            "eligibility": eligibility,
            "objectives": objectives,
        })

    # Shuffle both candidates and each local objective order to test invariance.
    rng.shuffle(candidates)
    for candidate in candidates:
        rng.shuffle(candidate["objectives"])

    return {
        "id": f"pareto-random-{index:04}",
        "candidates": candidates,
        "expected": reference(candidates),
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--seed", type=int, default=20261218)
    parser.add_argument("--cases", type=int, default=512)
    args = parser.parse_args()
    if args.cases <= 0:
        raise SystemExit("--cases must be positive")

    rng = random.Random(args.seed)
    cases = [generate_case(rng, index) for index in range(args.cases)]
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "schema_version": "1.0.0",
        "seed": args.seed,
        "case_count": len(cases),
        "cases": cases,
    }
    OUTPUT.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(f"generated {len(cases)} Pareto cases with seed {args.seed}: {OUTPUT}")


if __name__ == "__main__":
    main()
