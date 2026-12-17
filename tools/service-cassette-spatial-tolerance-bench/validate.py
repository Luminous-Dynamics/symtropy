#!/usr/bin/env python3
# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Run the service-cassette tolerance chain using the parent spatial contract."""
from __future__ import annotations
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[1]
PARENT_TOOL = REPO_ROOT / "tools" / "embodied-reality-spatial-contract-bench"
sys.path.insert(0, str(PARENT_TOOL))
sys.path.insert(0, str(HERE))

from tolerance_chain import evaluate_chain  # noqa: E402


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--fixture", type=Path, default=HERE / "fixtures" / "service-cassette-chain-v0.1.json")
    args = parser.parse_args()
    try:
        payload = json.loads(args.fixture.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(json.dumps({"disposition": "REJECT", "reason_codes": ["FIXTURE_READ_FAILED"], "detail": type(exc).__name__}, indent=2))
        return 2
    result = evaluate_chain(payload.get("manifest"), payload.get("observations"), now_ns=payload.get("now_ns"))
    print(json.dumps(result.to_dict(), indent=2, sort_keys=True, allow_nan=False))
    return 0 if result.disposition == "ACCEPT" else 1

if __name__ == "__main__":
    raise SystemExit(main())
