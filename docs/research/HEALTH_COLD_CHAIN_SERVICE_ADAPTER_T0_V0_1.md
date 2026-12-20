# HEALTH-COLD-CHAIN-SERVICE-ADAPTER-001 — T0 v0.1

Parent facility integration: Symtropy #8134 / PR #8140
Tracked child issue: Symtropy #8298
Cold-chain measurement taxonomy: Mycelix #7126 (proposed, not admitted)
Branch: research/health-cold-chain-service-adapter-t0-v0-1

## Objective

Implement a synthetic-only adapter contract that makes cold-chain evidence dependencies explicit while refusing to claim a physical outcome. It consumes existing instrument, timebase, condition, uncertainty, invalidation, power and service-cascade owners rather than cloning them.

## Non-goals

No refrigeration solver, thermal predictor, temperature logger, instrument registry, calibration engine, timebase service, uncertainty engine, evidence store, vaccine stock-disposition authority or appliance control. No real sample, clinical stock, patient record or facility location is present in the T0 fixture.

## Key decisions

1. Mycelix passport v0.1 has a general air_temperature channel, but that is not automatically a vaccine storage-zone, product-simulant or actual product temperature. A separate exact measurand is being proposed in Mycelix #7126.
2. Mycelix #6034 owns instrument/calibration/installation/sample identity. #6054 owns stream/timebase. #6065 owns sample condition applicability. #6048 owns uncertainty. #6042/#6219 own invalidation.
3. Symtropy #3418 owns electrical service evidence. #3894 owns service consequence propagation, not refrigeration physics.
4. WHO E003/E006 references remain reference-only. Product catalogue values are not as-installed proof.
5. A power event is not an immediate thermal-failure conclusion.
6. T0 remains structurally valid but NOT_ASSESSABLE, with zero service credit and no clinical, stock, physical or device authority.

## Deliverables

- Strict JSON Schema and one generalized synthetic clinic fixture.
- Eight explicit owner bindings, all reference-only.
- Thirty frozen adversarial claim-promotion / owner-misbinding cases.
- Duplicate-key and non-finite-number rejection in JSON loading.
- A dedicated exact-head workflow that emits a deterministic T0 receipt.
- Industry baseline and T0/T1/T2 benchmark ladder in the tool README.

## Verification boundary

Passing T0 establishes only schema and owner-reference conformance for this synthetic profile. It does not establish a qualified refrigerator, logger, temperature mapping, power trace, vaccine exposure, cold-chain service or SOTA improvement.