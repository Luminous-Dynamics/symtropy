# Cycle Structural Qualification v0.1

A structural qualification programme for cargo-cycle frame architectures, starting with a reproducible public FEA reference and extending to weld-aware, measurement-correlated fatigue and impact evidence.

**Status:** specification and machine-readable evidence contract only. No Luminous frame CAD, finite-element result, coupon test or physical frame has been qualified by this package.

## Why this work exists

The 2026 study by Sousa et al. compared Urban, Long John and Long Tail 6061-T6 frame typologies under EN 15194:2020 / EN 17860-2:2024-inspired fatigue and impact cases. Its Long Tail example failed the simulated vertical cargo-area fatigue case at 52,200 cycles versus a 200,000-cycle requirement. The paper explicitly notes that its homogeneous post-weld 6061-T6 assumption omits weld toe/root effects, heat-affected zones and residual stresses, which may overestimate absolute fatigue life.

This makes it a useful baseline for reproduction and methodological improvement, not a certified product ranking or physical ground truth.

## Included

- Machine-readable structural qualification record schema.
- Synthetic example structural record and public-study anchor record.
- Standard-library Python semantic validator for the example records.
- Reproduction and improved-validation protocol.
- Explicit separation between public reported, synthetic, assumed, measured and independent-test evidence.

## Existing Symtropy owners to reuse

- Structural graph, member/connection capacity, load propagation and degradation: docs/tech/STRUCTURAL_INTEGRITY_CONSTRUCTION_AND_DESTRUCTION_RUNTIME_V0_1.md.
- Weld process/NDT evidence and point-in-time provenance: WELD-EVIDENCE-TEMPORAL-001 (#4705), docs/tech/WELD_EVIDENCE_TEMPORAL_V0_1.md.
- Cargo-cycle dynamic/mission load chronology: CYCLE-DYNAMIC-ENVELOPE-001 (#8277), EV-CARGO-MISSION-001 (#7941).
- Canonical bicycle handling model: CYCLE-WHIPPLE-REFERENCE-001 (#8290 / PR #8291).

## Run

~~~sh
python3 research/cycle-structural-qualification-v0.1/tools/validate_fixtures.py
~~~

The validator uses only the Python standard library. It checks semantic boundaries, units and evidence labels. It does not validate an FEA solver, physical frame or standards conformity.

## Claim ceiling

This package is a reproducible programme and evidence contract. It does not contain a validated Luminous frame model, certified test setup, physical test result or product superiority claim.


## Evidence-contract checks

The JSON Schema uses Draft 2020-12. The CI workflow installs the pinned `jsonschema` version and validates both the schema itself and the synthetic example record. The public-paper anchor is checked separately because its record structure is intentionally distinct from a Luminous test record.
