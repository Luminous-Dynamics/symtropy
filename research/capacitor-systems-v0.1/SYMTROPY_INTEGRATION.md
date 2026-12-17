# Symtropy integration contract — CAP-001 R11

## Inspected baseline

Public repository: Luminous-Dynamics/symtropy. Base commit for this research branch: c7db32206eaab58ed2d1ae3c402323e63c343595.

The repository already has crates/domains/symtropy-energy-systems with explicit power traces, measurement boundaries, workload schedules, matched-service comparison, inference power flexibility and chronological adequacy. It also has a research-folder pattern, including research/wpt-asset-health-v0.

## Boundary

CAP-Q is a materials/process research and evidence contract. It does not add another grid scheduler, data-center trace engine, adequacy calculator, PDN controller or power dispatch mechanism.

## Data path

1. CAP-Q records sample/batch/lot lineage, ceramic/electrode/process metadata, calibration receipts, typed material/device observations and raw-data digests.
2. A future adapter may map only measured finished-device terminal voltage, signed current, temperature and timestamps into the existing energy-system trace boundary.
3. Existing DataCenterPowerTrace, measurement-boundary types, workload schedule and matched-service contracts remain authoritative for system-level comparisons.
4. Published literature, simulations, synthetic known-truth fixtures and inferred features must never be inserted as measured power-trace data.
5. Microstructure/electrostatic models remain research validity claims until calibrated against independent held-out measurements.

## Non-goals

- No core-physics or consciousness-coupling changes.
- No changes to the existing symtropy-energy-systems API in this PR.
- No automatic physical equipment actuation.
- No product lifetime, standards or BME-compatibility claim.

## Future adapter requirements

Immutable device/sample identity; boundary ID; explicit unit registry; UTC timestamp; signed-current convention; instrument and calibration validity; missingness semantics; evidence class; raw data SHA-256; protocol ID; and aggregation/conversion lineage. Reject missing, expired or inconsistent calibration. Paired comparisons must preserve the same device/service boundary and workload obligations.
