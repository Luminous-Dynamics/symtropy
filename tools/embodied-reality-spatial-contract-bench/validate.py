# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
#!/usr/bin/env python3
import argparse
import json
from spatial_contract import validate_file

def main() -> int:
    parser = argparse.ArgumentParser(description="Validate Symtropy spatial-observation contract fixtures")
    parser.add_argument("fixture", help="JSON file containing an observations array")
    parser.add_argument("--now-ns", type=int, default=10_000_000_000, help="runtime clock in the declared mapped domain")
    parser.add_argument("--output", help="optional receipt JSON path")
    args = parser.parse_args()
    result = validate_file(args.fixture, now_ns=args.now_ns)
    encoded = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output:
        with open(args.output, "w", encoding="utf-8") as handle:
            handle.write(encoded)
    else:
        print(encoded, end="")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
