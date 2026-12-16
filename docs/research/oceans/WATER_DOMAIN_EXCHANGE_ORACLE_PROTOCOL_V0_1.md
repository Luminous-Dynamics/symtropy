# Water-domain exchange oracle v0.1

**Tracking:** Symtropy #8065 / #8066  
**Implementation:** `symtropy-water-exchange`  
**Evidence ceiling:** synthetic/adversarial semantic tests only until independent observed/modelled fixtures and external structural-schema validation are added.

## Two-stage validation

1. Validate the schema, template and structural negative controls with `python3 tools/validate_water_domain_exchange_schema.py`. This uses the pinned Draft 2020-12 validator dependency `jsonschema[format]==4.26.0 (including an RFC3339 date-time format implementation)`.
2. Validate an individual receipt against `WATER_DOMAIN_EXCHANGE_SCHEMA_V0_1.json` using a Draft 2020-12 validator.
3. Run `cargo run --locked -p symtropy-water-exchange -- receipt.json`.

The Rust evaluator focuses on cross-field semantics. The standalone script checks the checked-in schema/template and structural negative controls; consumers must still apply the schema to each incoming receipt. Neither layer authenticates external references or checks source permissions.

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


## v0.1 implementation clarifications

The mean-flux check evaluates the integrated residual: `abs(mean_flux * interval_duration - integrated_volume)` must remain within the receipt's declared absolute volume tolerance. This permits ordinary decimal rounding while keeping the volume budget as the governing tolerance.

Recognized unit families are currently deliberately narrow: mass (`kg`, `g`, `mg`, `ug`, `t`), amount (`mol`, `kmol`, `mmol`, `umol`), energy (`J`, `kJ`, `MJ`, `GJ`, `Wh`, `kWh`, `MWh`) and volume (`m3`, `L`, `mL`). Other domain-specific quantities must use `other_declared` with an explicit basis until a versioned unit registry and conversion policy exist. Matching a tolerance string alone is not dimensional validation.

The v0.1 interface uses a canonical sign convention positive from producer to consumer. The role-swap metamorphic test checks symmetric equal-and-opposite bookkeeping after swapping producer/consumer roles. It does not establish invariance under a geographic face-normal reversal, because v0.1 does not yet carry an independent oriented normal vector / signed global flux. A physical orientation-covariance test remains an explicit v0.2 extension, not a claimed pass.

The optional water-mass cross-check uses the declared absolute volume tolerance scaled by the declared density (`density * volume_tolerance`) as its mass tolerance. This accounts for rounding in the integrated volume field; it does not include a density uncertainty model. The declared mass-conversion basis must therefore state whether the density is constant/reference/averaged. Density uncertainty and state-dependent equations of state remain outside v0.1.


## Model temporal-support windows

Each receipt now carries separate producer and consumer support windows in addition to the common integrated exchange interval. The oracle requires each support window to have positive duration, requires an actual overlap, and requires the declared exchange interval to be contained in that overlap. Unequal model step sizes remain valid when the common integrated interval is supported by both runs. This checks declared temporal coverage; it does not authenticate the model outputs or prove that the producer used a conservative integration operator.

The validator explicitly self-tests that the RFC3339 date-time format checker rejects an impossible calendar date before validating the fixtures. JSON Schema implementations may treat `format` as annotation only or omit optional format checkers; this stage fails closed instead of silently accepting an unchecked `date-time` format.


## Time-scale and empty-bundle disposition

The semantic timestamp parser in v0.1 supports RFC3339 UTC instants only. Receipts declaring TAI, GPS, model_time or other time standards are structurally valid where allowed by the schema, but return `not_assessable` until a versioned, explicit time-scale conversion is supplied. The evaluator does not silently treat an RFC3339 `Z` timestamp as TAI/GPS/model time. A submitted empty receipt bundle also returns `not_assessable`; zero receipts cannot be a successful exchange result.
