# AEROWEFT-VERTIPORT-FLOWFIELD-001

Parent issue: https://github.com/Luminous-Dynamics/symtropy/issues/8242
Status: research contract and synthetic scorer prototype.
Related owners: AeroWeft #5362 model credibility, #5394 experiment design, #5539 ground exposure, #5224 infrastructure recovery, #5261 airside blocking; Symtropy physics qualification #460/#3749; Sol-Atlas #189/#825.

## Research question

For an exact aircraft configuration and operating state, site topology, atmosphere, CFD/model build and measurement setup, what downwash/outwash claims are supported by independent measurements, where do models underpredict receptor exposure, and where should the tool abstain?

## Why a separate track is needed

The AeroWeft programme has detailed airspace/reachability, PNT, surveillance, conformance, resilience, airside blocking, model credibility, evidence custody and population/impact exposure tracks. These do not yet define a site-flowfield benchmark that binds rotor/propulsor physics to rooftops, building wakes, terrain and measured ground-level/vertical sensor arrays. This track supplies qualified flow-field evidence to existing ground-exposure and site-recovery work; it does not duplicate their population, site-selection, solver or scheduling functions.

## External evidence and research gap

- FAA DOT/FAA/TC-26/35 (2026), Helicopter and Electric Vertical Takeoff and Landing Aircraft Research 2020–2025, reports field assessment and quantification of helicopter/eVTOL downwash/outwash and landing accuracy. DOI: https://doi.org/10.21949/rqce-jf24. Public report access does not imply raw data are available for independent confirmatory scoring.
- Romander et al. (VFS Forum 82, 2026), Outwash Test Results for a Single Rotor in Hover, DOI: https://doi.org/10.4050/F-0082-2026-0334. The September 2025 NASA Ames outdoor campaign varied rotor height, speed, thrust and trim. It used hot-film anemometer instrumentation and Background Oriented Schlieren Velocimetry, with measurements at 0.6–4.0 rotor diameters. The proceedings identify the contribution as presentation-only; raw-data rights remain pending.
- UK CAA CAP 2576A (2023), Understanding the downwash/outwash, recommends broader dynamic and full-scale V&V and better consequence-relevant measurements for ground staff, passengers, luggage and ground equipment. It also notes limitations of the studied computational cases.
- NASA/AIAA rotorcraft groundwash work describes progression from single-rotor in-ground-effect to dual-rotor and building/terminal interactions, but older conceptual modelling is not contemporary physical validation.

The current frontier is not simply creating a CFD picture. It is the scarcity and heterogeneity of independently reusable full-scale data, multi-rotor interference, dynamic manoeuvres, built-environment effects, and the separation of solver verification from physical validation.

## Paradigm shifts

1. Replace universal stand-off circles with configuration-bound flow-field evidence.
2. Treat the site/building/terrain and the aircraft as a coupled aerodynamic system.
3. Separate physical flow (downwash, outwash, recirculation) from receptor vulnerability and consequence.
4. Treat uncertainty and missing measurements as explicit outcomes, never zeros.
5. Preserve the distinction between numerical verification, physical validation, model applicability and operational approval.
6. Use an aircraft-specific portfolio for wake physics. A composite critical aircraft assembled from maximum dimensions of several types may inform conservative facility geometry, but it is not a physically realizable rotor architecture and must not be simulated as an actual wake source.

## Frozen data and scoring contract

The initial contract is documented in benchmarks/aero/vertiport-flowfield/README.md, with a synthetic fixture and a pure-Python exact-grid scorer. The scorer requires exact context digest, sample ID, timestamp and XYZ match. It does not interpolate. It reports vector component RMSE, speed MAE and maximum underprediction, mean vector-direction error, measurement/prediction coverage, false-safe threshold classifications using uncertainty bounds, and unassessed measured exceedances.

The 34.5 mph / 15.42288 m/s criterion is a named FAA design-caution trigger where applicable, not an injury threshold or universal safe/unsafe boundary. A measured or predicted interval straddling the trigger is ambiguous and fails the hard gate. A missing prediction is unassessed, not safe.

## Benchmarks and targets

- Zero false-safe classifications on frozen synthetic/analytic and independently admitted measurement challenge sets.
- 100% rejection/abstention for mismatched aircraft/site/environment/model/measurement context, unknown coordinate frames/datums, non-SI velocity units, stale/missing/uncalibrated/rights-pending observations, and unqualified model regimes.
- 93–97% empirical coverage for nominal 95% prediction intervals on independent, rights-cleared confirmatory cases, reported by aircraft, rotor state, topology, wind, height and distance/D (research target, not regulation).
- Separate near-field/far-field, instantaneous peak, moving 3-second percentile and mean-window errors; no aggregate RMSE-only acceptance.
- Explicit mesh/time-step convergence and solver runtime/memory budgets, separate from physical validation.
- Deterministic replay and 100% manifest binding for exact inputs, code/toolchain and measurement lineage.

## First research campaign

1. Obtain and admit machine-readable FAA full-scale measurements and associated metadata if the agency or data owners permit reuse.
2. Request original NASA Ames single-rotor measurements from the authors; keep RIGHTS_PENDING until permission and raw bytes are obtained.
3. Digitized report plots may be used only for development checks with digitization uncertainty, not confirmatory accuracy claims.
4. Construct a single-rotor exact-grid case, then multi-rotor and site-geometry cases.
5. Compare actuator-disk, RANS, LES/hybrid and vortex-particle approaches only on matched conditions and identical measurement operators.
6. Use Track V (#5394) to select discriminating experiments; any physical test requires facility/operator/aviation authority approvals and competent instrumentation.
7. Hand off qualified receptor field results to #5539; do not implement another population or injury model.

## Limits

No CFD solver is implemented here. No measured aircraft/site dataset is admitted for confirmatory scoring. No facility is certified or approved. The Python scorer validates matching and metric semantics only. This work makes no operational flight, separation, injury-risk or site-safety claim.
