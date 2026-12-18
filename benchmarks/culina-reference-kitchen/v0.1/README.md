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


## Whole-life meal-service functional unit

The lifecycle functional-unit bridge is tracked by [KITCHEN-LIFECYCLE-SERVICE-FU-001 #8197](https://github.com/Luminous-Dynamics/symtropy/issues/8197). It composes the existing kitchen resource/repair owner #5890, exact outcome accounting #5919/#5922, affordability #6031, general lifecycle semantics Symthaea #5705, appliance repairability #10358 and Sol-Atlas functional-equivalence #612 / household service #694. It does not create another LCA, repair, product-passport or resource-ledger engine.

Files:
- `lifecycle-service-fu.json` — nested meal-service, accepted-serving and service-window functional units, lifecycle boundary, allocation rules, separate impact vector, uncertainty and source-owner bindings.
- `lifecycle-service-fu.schema.json` — JSON Schema draft 2020-12 contract.
- `lifecycle-service-fu-fixtures.json` — twelve synthetic contract/adversarial cases; no physical measurements.
- `LIFECYCLE_SERVICE_FUNCTIONAL_UNIT_RESEARCH_2026-12-17.md` — current research and methods note.

From repository root:
```bash
python3 tools/validate_culina_lifecycle_fu.py --test
python3 tools/validate_culina_lifecycle_fu.py --validate benchmarks/culina-reference-kitchen/v0.1/lifecycle-service-fu.json
```

A passing validator proves protocol structure and fail-closed semantics only. It does not compute an LCA, assert service life, supply missing inventory data, demonstrate repairability or support an environmental superiority claim. The PR workflow now parses these artifacts and executes the lifecycle validator alongside the profile validator on the exact head.
Food-loss and waste records are separated into directly weighed, assay-derived, self-reported, modelled and unknown classes. Confirmatory mass-loss comparisons require balance identity, tare, range/resolution, calibration or check-weight evidence, and stage/disposition identity. Quick-entry diary quantities are not directly measured mass unless a validated conversion method is supplied. This responds to the 2026 DiFo 2.0 finding that interface-provided quantity options can affect reported household food-waste quantities; it does not define a universal correction factor.

