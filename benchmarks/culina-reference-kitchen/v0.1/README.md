# Culina Reference Kitchen Profile V0.1

**Status:** draft, not run. This profile composes existing Luminous owners; it does not authorize a physical test cell, equipment purchase, construction, energization or an occupied pilot.

## Run the contract validator

From the repository root:

```bash
python3 tools/validate_culina_reference_profile.py --test
python3 tools/validate_culina_reference_profile.py --validate benchmarks/culina-reference-kitchen/v0.1/profile.json
```

The validator uses only the Python standard library. A passing result establishes internal profile consistency only.

## Ownership

- The unoccupied room-scale test cell belongs to Symtropy #4531.
- Existing kitchen workcell tasks/metrics belong to #5618 and draft PR #5621. This profile binds the exact branch commit and Git blob identity recorded in profile.json; those sources remain draft/unmerged.
- Exact spatial geometry/provider claims belong to #1766.
- Instrument selection/calibration belongs to #5894.
- Kitchen air exposure accounting belongs to #8177 and draft PR #8178.
- Hygiene, planner and human culinary experience remain with #6032, #2227 and #2374.

## Design principle

A reference kitchen is a versioned environment plus tasks and evidence—not a single appliance or a rendering. The first profile contains four room archetypes and twelve scenarios. Room dimensions and geometry are intentionally unselected. Archetype labels do not imply dimensions, clearances, air volumes or comfort.

Domestic and commercial food-service contexts are separated. ASTM E3087-18R26 is not a universal capture method; it only applies within its published wall-mounted, externally exhausting domestic hood scope.

## Evidence and safety

The profile records zero physical runs, zero real measurements, no selected geometry and no selected instruments. M1 and M2 are blocking owner gates before any physical trial. Human task and comfort studies are a later, consented M4 activity. No synthetic fixture result can establish accessibility, comfort, air quality, hygiene, food safety, conformity or superiority.
