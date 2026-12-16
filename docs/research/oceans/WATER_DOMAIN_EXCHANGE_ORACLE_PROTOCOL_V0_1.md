# Water-domain exchange oracle v0.1

**Tracking:** Symtropy #8065 / #8066  
**Implementation:** `symtropy-water-exchange`  
**Evidence ceiling:** synthetic/adversarial semantic tests only until independent observed/modelled fixtures and external structural-schema validation are added.

## Two-stage validation

1. Validate input against `WATER_DOMAIN_EXCHANGE_SCHEMA_V0_1.json` using a Draft 2020-12 JSON Schema validator.
2. Run `cargo run --locked -p symtropy-water-exchange -- receipt.json`.

The Rust evaluator focuses on cross-field semantics. It is not a replacement for full JSON Schema validation and does not authenticate external references or check source permissions.

## Deterministic checks

- Integrated producer loss and consumer gain each match the declared transfer volume within the absolute volume tolerance.
- Paired producer/consumer inventory deltas close independently.
- Every named constituent has exactly one tolerance with matching units and its own equal/opposite closure check.
- Mean volume flux equals integrated volume divided by the parsed interval.
- Optional integrated water mass is consistent with declared density, volume and a non-empty conversion basis.
- An actually dry boundary cannot carry positive volume above tolerance.
- A change in medium class requires a meaningful transformation description; potable-water classification requires a profile ID and quality-release reference.
- Incomplete/unknown lineage, completeness, boundary state, uncertainty or representativeness state does not become a pass.
- Unknown correlation and assimilation overlap remain explicit warnings; the evaluator never treats them as evidence of independence.
- Duplicate exchange IDs in an input bundle invalidate every receipt carrying the duplicate ID.

The declared disposition is not trusted as an independent result. It is checked against evidence class and completeness; not_assessable cannot be upgraded by a consumer.

## Adversarial test programme

The unit suite exercises the synthetic known-answer receipt and controls for sign reversal, producer/consumer imbalance, tolerance boundaries, inconsistent flux integration, malformed/reversed times, constituent imbalance and missing tolerances, duplicate constituents, mass conversion mismatch, missing potable release, undescribed medium transformation, unknown wet/dry state, partial lineage/completeness, unknown uncertainty, dry-boundary flow, unknown correlation, duplicate exchange IDs, and evidence-class disposition mismatch.

## Limitations

This is not a physical hydrodynamics solver and does not validate the supplied flux profile, constitutive laws, spatial geometry, mesh quality, turbulence, mixing, chemical reactions, equation of state, source authenticity, calibration, legal rights, or operational decisions. Paired closure can be exact while the underlying transfer is physically wrong. Real-data qualification requires independent, matched observations, frozen fixtures, uncertainty/covariance accounting, and external challenger models.
