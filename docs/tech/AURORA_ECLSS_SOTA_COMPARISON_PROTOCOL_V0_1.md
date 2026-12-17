# AURORA ECLSS State-of-the-Art Comparison Protocol v0.1

**Canonical owner:** Symtropy #4298 / PR #4301  
**AURORA integration owner:** Symtropy #8188  
**Status:** benchmark protocol; no superiority claim

## Comparator set

| Comparator | What it already covers | AURORA comparison boundary |
|---|---|---|
| NASA EMAT | Mission-timeline maintainability analysis, stochastic failures, repair actions and spare demand | Reproduce matched failure/repair/spares trajectories and mission service loss where the executable tool and compatible inputs are available |
| ESA RELISSA / ELISSA | ECLSS reliability simulation, backup activation and ESM mass/volume/power/heat links | Compare on the same component graph, redundancy, failure assumptions, backup logic and resource boundary |
| SmartHab (2024 stochastic MILP) | Telemetry-informed joint maintenance and spare provisioning under chance constraints | Match telemetry, failure/RUL data, service floors, spares, crew resources, risk constraints and solver budget |
| Distributionally robust CBM/spares MILP (2026) | RUL distributions, ambiguity sets, robust chance constraints and joint spares/maintenance decisions | Test RUL bias, shift, ambiguity-set misspecification and multiple component classes; preserve the paper's declared assumptions |
| COMPASS (2026 PV fleet) | Stochastic maintenance, crew routing, spare inventory/lead time and production planning | Reuse the logistics/optimization comparison structure only; PV dynamics are not ECLSS physics |
| NASA ISS ECLSS supportability references | Operationally derived component mass, maintenance and crew-task data with published limitations | Use as source-bounded reference cases, not complete raw event data or a flight reliability distribution |
| ESA MELiSSA | Biological loop modelling, ground pilot integration and selected flight/remote-site process demonstrations | Compare matched compartments/process boundaries only; do not label pilot plant, ARTEMISS or Concordia as whole-habitat ECLSS closure |

Primary literature and sources:

- NASA EMAT: https://ntrs.nasa.gov/citations/20120015419
- ICES-2025-127: https://ntrs.nasa.gov/citations/20250003955
- SmartHab (2024): https://doi.org/10.1016/j.actaastro.2023.10.028
- Distributionally robust CBM/spares (2026): https://doi.org/10.1016/j.ejor.2025.06.025
- COMPASS (2026): https://doi.org/10.1016/j.renene.2026.125878
- NASA 2026 ISS exploration ECLSS testbed status: https://ntrs.nasa.gov/citations/20260003280
- MELiSSA pilot plant: https://webs.uab.cat/melissapilotplant/en/the-melissa-pilot-plant/

## Paradigm shift: from nominal recovery to accepted, sustainable service

The benchmark must model the full loop:

crew demand → process throughput → accepted product quality → storage/distribution → use → waste/byproduct → recovery/reprocessing → residual loss/disposal

and the sustainment loop:

fault → detection → diagnosis → safe degraded mode → maintenance → spares/consumables → repair → requalification → restored service.

A high oxygen or water recovery fraction is not enough if the product is out of specification, the service is unavailable during maintenance, the required replacement is unqualified, or waste/residuals cannot be handled.

## Matched comparison protocol

Freeze the same:
- component/configuration graph and functional dependencies;
- mission duration, crew demand and accepted-product service floors;
- operating environment and duty cycle;
- failure/condition timeline and common-cause events;
- telemetry, calibration, missingness and information budget;
- crew/robot availability, skill, access, tools and maintenance windows;
- spare catalog, qualification, shelf life, mass/volume and resupply assumptions;
- energy, thermal and consumable budgets;
- risk/ambiguity assumptions, solver time and compute budget.

Baselines: no repair/run-to-failure, interval preventive maintenance, threshold/reactive, rule-based reserve/service-floor policy, condition-based, hybrid, EMAT/RELISSA where reproducible, SmartHab reproduction, DRCC reproduction, finite-model robust policy, and perfect-information oracle bounds (diagnostic only).

If an external implementation cannot accept identical inputs or its raw data are not public, report feature/assumption coverage rather than a performance ranking.

## Metric vector

Report separately:
- accepted service by stream and time interval;
- unmet demand and critical-floor breach count/duration;
- product quality, rejected fraction and residuals;
- energy, heat by temperature grade and heat rejection;
- spare mass/volume, stockout and resupply;
- preventive replacements, failures, maintenance, diagnosis, access/gather/stow, hands-on R&R and requalification time;
- crew and robot hours;
- maintenance-induced failure/damage and recurrence;
- model calibration, uncertainty, out-of-domain rate and abstention;
- optimizer compute, memory, timeout and optimality gap.

Do not publish a scalar leaderboard that allows a critical service-floor failure to be compensated by a lower cost or spare mass.

## Research targets (not achieved)

- Reproduce source-bounded reference cases before introducing new policy claims.
- Zero false accepts across a frozen set of deterministic critical negative controls.
- At least 20% reduction in held-out worst-case service-loss regret versus the strongest transparent baseline, only after a reproducible baseline and uncertainty set exist.
- No service-floor regression in any claimed efficiency improvement.
- Demonstrate improved maintainability using matched task/access/skill conditions, not nominal MTTR alone.
- Test shift in sensor calibration, component duty cycle, replacement lead time, mission environment and crew/robot availability.

A claimed state-of-the-art improvement requires executable baselines, common frozen inputs, predeclared metrics, holdout cases, independent outcome recomputation and complete constraint/compute accounting. This protocol does not assert that AURORA or Symtropy currently outperforms NASA, ESA, EMAT, RELISSA, SmartHab, DRCC or COMPASS.