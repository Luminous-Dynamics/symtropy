# Symtropy water-domain exchange contract v0.1

**Tracking:** #8065  
**Evidence class:** schema and synthetic known-answer fixtures only.

## Purpose

A domain exchange describes one physical transfer across a declared interface between two models. It is not a universal water state, an inter-domain solver, or a certification of the underlying physics.

The schema records one paired exchange: the producer loses inventory and the consumer gains the corresponding inventory. A future executable oracle must compare the magnitudes using the declared absolute tolerances and must check every transported constituent independently.

## Sign convention

The interface orientation is positive from producer to consumer. The producer inventory delta is therefore non-positive and the consumer inventory delta non-negative. For a positive transfer, the expected relation is:

- producer water inventory delta = negative integrated volume;
- consumer water inventory delta = positive integrated volume;
- the sum of paired inventory changes is zero within the declared tolerance.

The JSON Schema checks structure and basic value domains. It cannot itself assert numeric equality across fields. The deterministic evaluator must calculate the residual and reject it when it exceeds the declared tolerance.

## Water is not one untyped quantity

The medium distinguishes seawater, brackish water, freshwater, stormwater, wastewater, process water, reclaimed water, potable water and unknown. A transition between classes requires an explicit transformation description. A potable-water class additionally requires an exact quality-profile ID and release reference; merely naming water potable does not establish release.

Water volume, water mass, salinity/salt mass, suspended sediment, heat energy and contaminant species are separate transfers with distinct units and bases. A volume closure cannot substitute for constituent closure.

## Time and spatial support

Each exchange binds a start-inclusive/end-exclusive UTC or declared model-time interval, oriented geometry, CRS, vertical reference where relevant, and producer/consumer mesh or topology revision. Different solver time steps are acceptable only when the declared integration operator produces a common-interval integrated exchange. A state interpolation is not automatically a conservative flux integration.

## Evidence and uncertainty

Direct observations, derived observations, modelled exchanges, reanalysis and synthetic fixtures remain distinct. Unknown lineage or incomplete coverage cannot be reclassified as complete. Known correlated observations retain their dependence state; distinct source IDs do not prove independence.

Uncertainty is reported separately from numerical closure. The numerical equality of paired model inventories is not a claim that the underlying flow is physically correct.

## Required oracle behavior

1. Enforce unique exchange identity and replay protection at the receipt-bundle level.
2. Check producer/consumer sign convention and equal/opposite water inventory changes.
3. Check each constituent's equal/opposite inventory changes independently.
4. Reject or mark not-assessable when time windows do not overlap, geometry/topology is stale, boundary state is unknown, or required source lineage is incomplete.
5. Require a declared transformation for a water-medium class transition.
6. Require a current, profile-specific quality release for potable-water classification.
7. Never turn missing flux, unknown boundary state or missing constituents into zero.

## Known-answer example

The template describes a synthetic 100 m3 catchment-to-estuary transfer over one hour. Producer and consumer changes are -100 m3 and +100 m3. A 2.5 kg suspended-sediment transfer is also balanced. The 1000 kg/m3 reference density is fixture-only and must not be reused as an ocean/catchment equation of state.

## Nonclaims

No observation has been ingested. No field data, sensor calibration, source independence, river discharge, brine outfall, water quality, estuarine dynamics or ocean forecast has been validated. No operational or regulatory authority is created.
