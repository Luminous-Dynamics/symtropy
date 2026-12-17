# Luminous FieldWorks 1.2 — Humanitarian Facility Composition

This is a composition-layer contribution to Symtropy #8134. It builds on existing energy, water, sanitation, temporal resilience, federation, metrology and provenance owners rather than adding duplicate domain solvers or registries.

## Contents

- `docs/research/HUMANITARIAN_FACILITY_SERVICE_COMPOSITION_001.md` — research specification and ownership map.
- `docs/research/schemas/humanitarian_facility_service_profile_v0.1.schema.json` — JSON Schema Draft 2020-12 contract.
- `docs/research/fixtures/humanitarian_clinic_synthetic_v0.1.json` — privacy-minimized synthetic clinic fixture.
- `tools/humanitarian-facility/` — schema/semantic validator and tests.

## Local validation

```bash
python3 -m pip install -r tools/humanitarian-facility/requirements.txt
python3 tools/humanitarian-facility/validate_profile.py docs/research/fixtures/humanitarian_clinic_synthetic_v0.1.json
python3 -m unittest discover -s tools/humanitarian-facility -p 'test_*.py' -v
```

The frozen synthetic fixture should be structurally valid but remain incomplete because owner-native output receipts are not attached. Potable water receives zero credit because its intended-use quality admission is unknown.

## Evidence boundary

The fixture is synthetic. Validation establishes only profile structure and semantic claim ceilings. It does not run domain models, qualify hardware, assess drinking-water safety, approve a facility, or authorize physical work.
