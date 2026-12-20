"""Validate an Aperture Motion Passport against its versioned JSON Schema."""
from __future__ import annotations

import json
import sys
from pathlib import Path

try:
    from jsonschema import Draft202012Validator
except ImportError:
    print("Missing optional validation dependency: python -m pip install jsonschema", file=sys.stderr)
    raise SystemExit(2)


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: python tools/validate_passport.py <passport.json>", file=sys.stderr)
        return 2

    root = Path(__file__).resolve().parents[1]
    schema_path = root / "motion-passport.schema.json"
    passport_path = Path(argv[1]).resolve()
    try:
        schema = json.loads(schema_path.read_text(encoding="utf-8"))
        passport = json.loads(passport_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"input error: {exc}", file=sys.stderr)
        return 2

    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)
    errors = sorted(validator.iter_errors(passport), key=lambda e: list(map(str, e.path)))
    if errors:
        for error in errors:
            location = "/" + "/".join(str(part) for part in error.path)
            print(f"{location}: {error.message}", file=sys.stderr)
        return 1

    evidence_class = passport["specimen"]["evidence_class"]
    if evidence_class in {"PROTOTYPE", "LAB", "FIELD"}:
        evidence = passport["evidence"]
        geometry = passport["geometry_si"]
        specimen = passport["specimen"]
        mass = passport["mass_properties"]
        numeric = (
            "width_m", "height_m", "thickness_m", "pivot_x_from_left_m",
            "pivot_y_from_front_m", "handle_radius_m", "opening_angle_deg"
        )
        for field in numeric:
            if geometry.get(field) is None:
                print(f"/geometry_si/{field}: required for physical evidence", file=sys.stderr)
                return 1
        if geometry["pivot_x_from_left_m"] > geometry["width_m"]:
            print("/geometry_si/pivot_x_from_left_m: pivot outside declared leaf width", file=sys.stderr)
            return 1
        if geometry["pivot_y_from_front_m"] > geometry["thickness_m"]:
            print("/geometry_si/pivot_y_from_front_m: pivot outside declared leaf thickness", file=sys.stderr)
            return 1
        if not specimen.get("specimen_id") or not specimen.get("configuration_id"):
            print("/specimen: physical evidence needs specimen_id and configuration_id", file=sys.stderr)
            return 1
        if mass.get("moving_mass_kg") is None or mass.get("centre_of_gravity_m") is None:
            print("/mass_properties: physical evidence needs measured mass and centre of gravity", file=sys.stderr)
            return 1
        if not passport["instrumentation"] or not passport["measurement_files"]:
            print("/instrumentation and /measurement_files: physical evidence needs instrument and raw-data records", file=sys.stderr)
            return 1
        for field in ("method_and_edition", "report_digest", "raw_data_digest"):
            if not evidence.get(field):
                print(f"/evidence/{field}: required for physical evidence", file=sys.stderr)
                return 1
        if evidence_class == "LAB" and not evidence.get("laboratory"):
            print("/evidence/laboratory: required for LAB evidence", file=sys.stderr)
            return 1
        if evidence_class == "FIELD" and not evidence.get("reviewer"):
            print("/evidence/reviewer: field record needs a named reviewer", file=sys.stderr)
            return 1

    print(f"PASS: {passport_path.name} conforms to Motion Passport schema v{schema['properties']['passport_version']['const']}")
    print(f"Evidence class: {evidence_class}; schema conformance does not prove performance or certification.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
