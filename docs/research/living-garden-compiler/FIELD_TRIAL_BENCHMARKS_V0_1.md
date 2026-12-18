---
title: Living Landscape Field Trial Benchmarks
version: 0.1
status: proposed-targets
date: 2026-12-18
---

# Living Landscape Field Trial Benchmarks v0.1

All values below are proposed acceptance targets for pilot validation, not measured LGC performance or universal ecological thresholds. The trial protocol must be powered for the smallest worthwhile effect and adjusted to the site, crop and season.

## Primary outcome

For an edible garden intervention, use measured supplemental irrigation per kilogram of edible harvest:

\[
W_p = \frac{\text{metered supplemental irrigation (L)}}{\text{measured edible harvest (kg)}}
\]

Do not use modeled ETc as the numerator. Do not credit rainfall capture unless the captured water was measured and used within the declared boundary. Report the absolute irrigation volume, edible yield and their uncertainties alongside the ratio.

A candidate pilot objective is at least 20% lower Wp than the matched baseline/control, with edible harvest not more than 5% below the control. These are trial hypotheses, not a promise that any design will achieve them. If the pilot is underpowered, report the uncertainty and continue measurement rather than declaring success from point estimates.

## Benchmark matrix

| Domain | Reference measurement | Proposed target | Anti-gaming guardrail |
|---|---|---|---|
| Water ledger | Calibrated zone meter, rain gauge and storage ledger | 100% reconciliation of all recorded inflows/outflows within declared meter uncertainty | No conversion of modeled ETc into measured irrigation |
| Water productivity | Metered irrigation and weighed edible harvest over same crop-cycle boundary | >=20% lower L/kg with harvest non-inferiority margin of -5% in a powered comparison | Report L, kg, area, crop cycle and uncertainty separately |
| Irrigation estimate | Independent metered volume and declared weather/soil inputs | Median absolute percentage error <=10% on the declared validation set | Keep estimation and observation labels separate |
| Plant survival | Tagged plants, dated status and cause categories | >=95% of expected plant records complete; outcome compared by species and treatment | Replacements do not erase original mortality |
| Yield | Weighed harvested plant part per bed/area/time | Report kg/m2/crop-cycle with interval estimates; no universal yield threshold | Do not pool unlike crops or growing durations without normalization |
| Pollinator survey | Fixed transect, effort, observer and taxonomic confidence | Inter-observer agreement target >=0.80 on a blinded calibration subset | Raw counts are effort-normalized; confidence categories retained |
| Soil carbon | Laboratory carbon, depth, bulk density and equivalent soil mass | Complete baseline protocol and repeat on a multi-year horizon before sequestration claims | No short-term concentration-only sequestration claim |
| Thermal effect | Paired calibrated sensors at matched height/exposure | 90% prediction interval empirical coverage between 85% and 95% on held-out periods | Weather and sensor siting are documented |
| Evidence lineage | Independently labeled graph fixtures | Zero false SUPPORTED results in 10,000 adversarial graph cases | False SUPPORTED is a release blocker |
| Sampling geometry | Independent polygon engine and frozen survey fixtures | Zero invalid point placements in 10,000 generated layouts | Planned samples never count as observed support |

## Experimental design

- Pre-register one primary outcome and a smallest worthwhile effect.
- Use randomized blocks or matched treatment/control beds where possible.
- Use the bed/plot as the experimental unit; repeated plant or sensor measurements are nested observations, not independent replicates.
- Determine replicate count using pilot variance and a power calculation, not a hard-coded universal number.
- Record weather, cultivar, planting date, soil/compost amendments, irrigation, pest intervention and operator effort.
- Preserve intention-to-treat assignment and record deviations, failures, removals and replacements.
- Report absolute outcomes, confidence/prediction intervals, missingness and sensitivity analyses.
- Repeat across more than one growing cycle before claiming generality.

## Release gates

**Gate A — computational conformance:** exact units, fail-closed states, geometry fixtures, provenance graph tests, no false-supported adversarial cases.

**Gate B — measurement integrity:** calibrated instruments, verified source files, complete site frame, repeatable sampling design and chain of custody.

**Gate C — external validity:** powered comparison against a baseline/control, independent measurement, uncertainty calibration and a replication cycle.

No result at Gate A implies Gate B or C. A passing kernel test does not validate plant suitability, food safety, hydrology, climate adaptation, ecological improvement or household food security.

## Benchmark discipline

Publish dataset licence, site and crop context, split strategy, seed, instrument metadata, measurement protocols, code SHA, analysis environment and raw-versus-derived field definitions. Keep a sealed test set for performance claims. Do not tune and report on the same garden-season dataset.

Avoid an opaque sustainability score. Water use, food output, habitat value, biodiversity, soil condition, thermal comfort, labour and cost are separate dimensions; trade-offs should be visible rather than hidden inside one scalar.
