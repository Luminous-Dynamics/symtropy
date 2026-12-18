# Physical water-budget accounting in Symtropy Basin

**Status:** research primitive; not a calibrated hydrology or coastal model.  
**Module:** `symtropy_basin::physical_water`  
**License:** Apache-2.0 OR MIT

## Why this module is separate

The existing Living Basin OS `WaterState` contains normalized ecological / simulation variables. Those values are not cubic metres, flow rates, pressure in pascals or legally available water.

AMII needs a different layer for engineering-facing water accounting. The new `physical_water` module is deliberately separate so normalized ecosystem state cannot be mistaken for a physical water budget.

## Current capability

The module provides:
- `CubicMetres` for volume.
- `CubicMetresPerSecond` for volumetric rate.
- `TimeWindow` with explicit Unix-second boundaries.
- `integrate_constant_flow` for a constant flow rate over the full window.
- `WaterBalanceTerms` for initial storage, precipitation, surface inflow, groundwater inflow, reclaimed-water inflow, abstraction, evapotranspiration, environmental release, other outflow and observed final storage.
- `compute_water_balance` with absolute-plus-relative closure tolerance.
- `WaterBalanceReport` exposing total in/out, expected/observed final storage, residual, allowed residual and closed/not-closed status.

All accumulated volumes must refer to the same declared control volume and time window. Outflow and inflow are separate non-negative terms; negative values are rejected rather than used to encode reverse flow.

## Conservation equation

Expected final storage:

```text
S_end_expected = S_start
               + P + Q_surface + Q_groundwater + Q_reclaimed
               - A - ET - R_environmental - Q_other_out
```

Residual:

```text
residual = S_end_observed - S_end_expected
```

Closure tolerance:

```text
allowed = absolute_tolerance_m3
        + relative_tolerance × (S_start + total_inflow)
```

The function returns a report even when `closed == false`; it does not hide a failed closure check or automatically adjust the mass balance.

## Explicit limitations

This is volume accounting, not a hydrological or coastal-process solver. It does not calculate:
- rainfall-runoff transformation;
- infiltration or vadose-zone flow;
- groundwater transport or aquifer yield;
- open-channel hydraulics or routing;
- estuary / coastal circulation or salinity intrusion;
- storm surge, wave setup, run-up or overtopping;
- sediment transport, erosion or dredging;
- contaminant transport or treatment performance;
- water rights, permits or environmental-flow allocations.

Variable flow rates must be integrated from time-stamped samples or model steps by the caller. The constant-rate helper is not appropriate for an unsteady hydrograph without a documented approximation.

## Validation roadmap

1. Property tests for conservation invariance under partitioning a time window.
2. Unit conversion and dimensional-analysis tests.
3. Explicit uncertainty intervals for observed storage and each flux.
4. Time-series integration with missing-data and sensor calibration handling.
5. Closed synthetic catchment fixtures with analytical expected results.
6. Compare against independently validated hydrology software and field observations.
7. Only then consider routing, infiltration, groundwater, or coastal boundary models.

## AMII boundary

- Sol Atlas owns catchment geometry, elevation, land/water features and source provenance.
- Symtropy owns deterministic physical accounting and later validated physics.
- Mycelix owns water-right evidence, authorisation provenance and governance.
- Symthaea may explore scenarios but cannot authorize abstraction, override environmental flows or self-certify model validity.

This module must not be used as a design basis for a harbour, water supply, dam, diversion or city. Such use requires qualified hydrologists and engineers, site-specific measurements, independent validation and competent-authority approval.
