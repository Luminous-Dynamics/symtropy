# Symtropy water and fluids: composition map v0.1

**Tracking:** #8065 conservative exchange contracts; #8047 Oceans reference kernel; #8048 2-D mimetic/C-grid contracts.  
**Status:** architecture and repository audit. No cross-domain coupling implementation or physical qualification is claimed.

## Executive finding

Yes: Symtropy already has a substantial water-engineering programme and several water/ecology/fluid scaffolds. The important qualification is that these pieces belong to different physical and evidence domains, and many substantial implementation PRs remain open drafts rather than merged code.

We should compose the work through explicit domain boundaries, not collapse ocean circulation, catchment hydrology, pressurized pipe networks, water treatment and particle/free-surface fluid dynamics into one solver.

## 1. Existing work and its actual status

| Workstream | Repository evidence | Correct role and current limit |
|---|---|---|
| Ocean/coastal dynamics | #8047 (draft PR), #8046 (Agulhas evidence issue), #8048 (2-D/C-grid issue) | New scalar 1-D finite-volume reference only; not yet an ocean circulation solver. |
| Basin ecology and infrastructure | `crates/domains/symtropy-basin` on `main`; Old Waterworks scenario | Workspace crate modelling ecological/infrastructure state, agency and scenario outcomes. Current water/soil fields are normalized `f32` state variables, not dimensioned pressure, discharge, water level or constituent mass. |
| Terrain and seepage | `crates/domains/symtropy-terrain` on `main` | Volumetric terrain/weathering and geometry rebuild scaffold. The terrain plugin installs the current GPU fluid plugin, but that plugin is presently a no-op. No qualified seepage or groundwater solver is present in the inspected code. |
| SPH fluid mechanics | `crates/domains/symtropy-fluid` on `main` as an unconnected crate directory | N-dimensional SPH scaffold. Density uses a simplified kernel; pressure/viscosity gradients are explicit placeholders. The crate is not a root workspace member. Do not use it as an ocean or validated free-surface solver. |
| GPU fluid | `crates/domains/symtropy-physics-gpu/src/fluid.rs`; `docs/ledger/physics-fluid.md` | `HybridFluidPlugin::build` is empty; the manager only stores voxel position/density values. The ledger explicitly marks the fluid system as an archived placeholder. |
| Hydraulic energy recovery | #4395 draft PR; #4386 parent; #4397 and #4401 issues | The draft `symtropy-hydraulic-energy` crate is an analytical steady-state `rho*g*Q*H` / PAT-to-electric ledger with water-service gates. It explicitly does not solve CFD, transients, water hammer, hydrology or pipe networks. |
| Pressurized distribution hydraulics | #4398 EPANET-Rust differential-qualification issue | OWA-EPANET is the intended reference; Rust solver support and parity are still to be demonstrated feature by feature. This is a graph/network hydraulic model, not ocean PDE dynamics. |
| Leak diagnosis and repair | #4963, #5053, #5951 | Pressurized potable-water detection, localization, split integrity and independently verified intervention value. No duplicate hydraulic solver or asset registry. |
| Pump/service resilience | #4959, #5018, #5027, #5045, #5069 | Complete pump-system service, sparse-sensor control, community floors, observability and service-restoration evidence. |
| WaterLoop treatment/service | #5862, #5941, #5908/#5909 | Use-qualified recovered-water credit and matched physical service design. The evaluator and protocol PRs are open drafts; the physical protocol is design-only, not a built or approved test cell. |
| Matched comparison and interference | #5075/#5079 and #8033/#8035 | Paired deployment-input parity and DMA-level hydraulic/shared-crew interference design support. PRs are drafts; the latter is documentation-only, not a hydraulic graph solver or causal estimator. |
| Graph max-flow | `tools/single-commodity-flow-kernel/benchmarks/` | DIMACS max-flow benchmark planning is graph optimization, not fluid mechanics or pipe-network hydraulic simulation. |
| Marine telemetry evidence | `docs/research/marine/telemetry-evidence-gateway-state-of-practice-0001.md` | Sensor/provenance/clock/failure-domain qualification for marine telemetry. It is an evidence gateway, not an ocean model or transport-stack implementation. |

### Draft PRs are not merged capabilities

As inspected on 16 December 2026, the following related PRs are open and marked draft:
- [#4395 hydraulic energy reference](https://github.com/Luminous-Dynamics/symtropy/pull/4395)
- [#5079 matched water experiment contract](https://github.com/Luminous-Dynamics/symtropy/pull/5079)
- [#5072 water service recovery evaluator](https://github.com/Luminous-Dynamics/symtropy/pull/5072)
- [#5909 WaterLoop physical T1 design protocol](https://github.com/Luminous-Dynamics/symtropy/pull/5909)
- [#5862 WaterLoop useful-service / net-displacement T0](https://github.com/Luminous-Dynamics/symtropy/pull/5862)
- [#5941 WaterLoop paired matched-service T1 evaluator](https://github.com/Luminous-Dynamics/symtropy/pull/5941)
- [#8035 time-varying hydraulic/shared-crew interference design support](https://github.com/Luminous-Dynamics/symtropy/pull/8035)

Some are deliberately stacked on research branches rather than directly on `main`. Their implementation and validation status must be tracked by exact head SHA; the existence of a PR or authored test source is not a test pass.

## 2. Do not conflate the physical domains

We should retain at least four distinct physical model families:

1. **Ocean and coastal hydrodynamics** — rotating, stratified, free-surface or Boussinesq ocean dynamics; coastal fronts, eddies, tides, waves and estuarine boundary conditions.
2. **Catchment and basin hydrology/ecology** — precipitation, runoff, infiltration, groundwater exchange, soil storage, river/wetland state, erosion, contaminants and ecological response.
3. **Engineered water networks and treatment** — pressurized pipe graphs, pumps, tanks, valves, demand, leakage, source/treatment barriers and delivered-service constraints.
4. **Local fluid mechanics** — free-surface, multiphase, particulate or equipment-scale CFD/SPH where a justified physical use case exists.

These domains share conservation principles and evidence requirements, but not one state vector, mesh, equation set, solver or time step. EPANET-style graph hydraulics is not a substitute for finite-volume ocean dynamics. The current SPH scaffold is not a substitute for either.

## 3. The shared layer should be a typed exchange contract

The common abstraction should be an **integrated boundary-exchange receipt**, not a universal `WaterState` and not a universal fluid solver.

A future receipt should bind:

- producer/consumer domain, model revision, run ID and exact interface ID;
- oriented boundary geometry, CRS/datum and mesh/topology revision;
- interval start/end, calendar/time basis, aggregation operator and any temporal subcycling;
- spatial support, wet/dry disposition and boundary-condition class;
- medium/use identity: seawater, brackish water, freshwater, stormwater, wastewater, process water, reclaimed water, or potable water with a current profile-specific quality release;
- volumetric flux and integrated volume with explicit units/sign convention;
- density and reference conditions whenever volume is converted to water mass;
- each constituent transfer separately (salt, suspended sediment, heat energy, dissolved oxygen, named contaminant species, etc.) with its own units and physical basis;
- uncertainty, including known covariance and representativeness error;
- evidence class and lineage: directly observed, derived, modelled, reanalysis, or synthetic;
- source digests, quality flags, calibration/observation support and rights state;
- expected conservation identity, observed exchange residual and disposition.

Do not equate a temperature with heat flux, salinity with salt mass, an instrument value with a quality release, or a numerical zero with a missing observation.

## 4. Cross-domain coupling identities

For a shared interface, the same physical transfer must appear as equal-and-opposite integrated exchange on the adjacent domains, within declared numerical and measurement tolerances.

For water inventory:

`Delta V_A + Delta V_B = V_external + residual`

For a transported constituent, use its own inventory and flux:

`Delta M_{k,A} + Delta M_{k,B} = M_{k,external} + residual_k`

A closed water-volume budget does not prove salt, heat, sediment or contaminant closure. A balanced interface can still have a physically incorrect local flux; local profile error, constitutive physics, stability and observations require independent tests.

Different model time steps must integrate the exchange over the overlapping interval or use a declared and qualified coupling operator. Never silently interpolate state values as conserved fluxes. Missing, stale, incompatible or unknown boundary evidence must remain indeterminate rather than being coerced to zero.

## 5. First useful coupling cases

A staged programme should start with manufactured problems, not an immediate global coupled model:

1. River/catchment inflow into an estuary with unequal model time steps; verify integrated volume equality.
2. Reverse interface orientation and signed flux together; the physical exchange must remain invariant.
3. Exchange fresh/brackish/seawater while tracking water and salt inventories separately.
4. Wastewater or desalination-brine outfall; account for water volume and constituent mass independently.
5. Couple a pressurized water-network source boundary only after the EPANET feature/parity matrix is qualified.
6. Reject a `symtropy-basin` normalized `flow` or `pressure` score as a dimensional hydraulic measurement until an explicit mapping and evidence basis exist.
7. Reject unknown/stale boundary state, duplicate boundary accounting and incomplete source lineage.

## 6. Recommended ownership and implementation order

- **#8047:** keep the current 1-D scalar conservative remap/flux accounting small and independent.
- **#8048:** implement 2-D Cartesian oriented-cell-complex and C-grid identities: telescoping, divergence theorem, orientation/permutation invariance and remap/divergence defect.
- **#8065:** define the boundary-exchange receipt and the water/constituent/unit/time/provenance contract.
- **#8046:** qualify the Agulhas observation cohort and retain direct vs derived vs model evidence classes.
- **#4398:** qualify pressurized distribution solver semantics against OWA-EPANET before any water-network coupling.
- **Basin adapter (later):** consume explicit physical boundary receipts; do not reinterpret existing normalized ecological variables as pressure or discharge.
- **SPH/GPU reactivation (separate later decision):** first choose a concrete local-fluid use case, complete governing equations and units, implement pressure/viscosity terms, and establish manufactured/physical validation. Do not attach it to the ocean core merely because both contain water.

## 7. Claim ceiling

This document is a repository architecture audit and integration proposal. It does not claim that an ocean model, catchment hydrology solver, pressure-network solver, SPH solver, GPU fluid pipeline, physical test cell or fully coupled water-cycle model is qualified.

A passing synthetic exchange oracle will prove only that the declared discrete transfer contract was applied to the given fixtures. It will not prove real-world hydrological, oceanographic, hydraulic, water-quality, service or safety performance.


## 8. Cross-repository evidence and site integration

The water programme also depends on source and measurement owners outside Symtropy:

- **Sol-Atlas #675 / #662:** South African conduit-hydropower / water-infrastructure opportunities and source-qualified site/resource evidence. The stated rule is to reuse the Water Research Commission South African Hydropower Atlas and existing Sol-Atlas GIS/resource/portfolio owners rather than create a second hydropower atlas.
- **Sol-Atlas #293:** resource → converter → storage → network → useful-service portfolio accounting. It keeps generation and useful service distinct.
- **Mycelix #6025:** purpose-specific admission for building/habitat instruments, including water quantity and quality.
- **Mycelix #6029:** exact pressure, water-temperature and tank-level measurands; level is not volume without a verified geometry/calibration relation.
- **Mycelix #6034 / #6057:** numerical instrument capability, calibration/sample evidence and proof that capability claims apply under observed field conditions.
- **Mycelix #5431:** provenance-first Johannesburg water-service source/event ledger. Published interruption notices are not themselves operator telemetry or independently corroborated service outcomes.

These are evidence, measurement and portfolio boundaries—not ocean or pipe-flow solvers. Their records should feed the exchange and observation contracts with exact source identity, rights, time/space coverage, units, calibration, uncertainty and lineage. Open issues and draft schemas do not mean the underlying physical observations have been acquired or qualified.

## 9. Mycelix Water hApp: community water evidence and stewardship

A further important cross-repository owner exists in [Luminous-Dynamics/mycelix](https://github.com/Luminous-Dynamics/mycelix), under `mycelix-workspace/mycelix-water`. This is a dedicated Holochain water hApp with six zome roles: FLOW, PURITY, CAPTURE, STEWARD, WISDOM and BRIDGE. It should be treated as a community evidence, allocation, stewardship and knowledge layer—not as a physical hydrodynamic solver.

| Mycelix zome | Existing records / functions | Appropriate composition boundary |
|---|---|---|
| FLOW | Water sources (municipal, well, spring, rainwater, aquifer, river, lake, recycled, desalinated), status, allocations/shares in litres per period, H2O credits, usage records | Source and allocation claims, usage ledger and demand/service context. A credit or allocation is not a measured flow. A `meter_reference` string is not by itself instrument/calibration/raw-data evidence. |
| PURITY | Sample readings for temperature, turbidity, pH, TDS, dissolved oxygen, nitrate, arsenic, lead, coliform, E. coli and chlorine; alerts and remediation records | Candidate water-quality evidence and contamination/remediation history. The current `QualityReading` stores caller-provided potability score and WHO/EPA booleans; the integrity validator bounds the score and binds sampler to author, but does not establish laboratory accreditation, complete analyte coverage, calibration validity or a regulatory release. |
| CAPTURE | Harvest systems, catchment area, storage tanks with litre capacity/current level, harvest records and aquifer recharge project records | Rainwater/fog/dew/snowmelt capture, stored-volume history and recharge project context. Tank-level/volume and catchment yield still need measured geometry, calibration, weather and hydrological model evidence. |
| STEWARD | Watershed polygons, area, stewardship model, water rights, transfers and disputes | Rights, watershed governance, stewardship and consent boundaries. A watershed polygon is not a hydraulic mesh or a validated catchment boundary condition. The dedicated zome's own comment states that water-right creation currently lacks a watershed-authority check; the integrity validator only binds holder to the committing agent. |
| WISDOM | Traditional practices, conservation methods, climate-water patterns and access tiers | Community-held practice and knowledge with explicit authorship and access/rights. Do not silently turn qualitative knowledge into numeric flux observations or publish restricted knowledge. |
| BRIDGE | Cross-hApp queries/events and property-rights/steward-identity checks | Cross-system discovery and evidence references. It does not turn a referenced claim into an independently verified physical observation. |

### Maturity and integration limits

The Mycelix repository README explicitly describes the ecosystem as pre-alpha and says most clusters have not been verified with real multi-agent integration tests; Commons' multi-agent test status is listed as not verified. The dedicated Mycelix Water Sweettest file contains five `#[tokio::test]` tests, all marked `#[ignore]`, and documents a prerequisite to build/pack the DNA before running them. The integration tests therefore exist as test source but have not been demonstrated as executed by this audit. The repo also states that most hApps have no deployed UI and are not deployment-ready.

One concrete issue to qualify before consuming PURITY output: `check_potability` selects the last record after sorting by DHT action timestamp, then returns the entry's reported sample timestamp, score and two standards booleans. A delayed-upload sample can therefore be newer in DHT commit order than another sample while having an older sample time. A future evidence adapter must compare event/sample time, freshness, actual measurand coverage and Mycelix metrology applicability, and retain the original report fields; it must not interpret the booleans or scalar score as an independent quality release.

FLOW's `record_usage` creates a usage ledger record with a caller-provided litre value, system time, use category and optional free-text meter reference. It does not itself validate a meter trace, calibration, physical measurement boundary or raw-record digest. This is a useful stewardship/accounting record, not proof of metered physical delivery.

### Correct system composition

- **Symtropy** owns physical model execution, conservative numerical operators, hydraulic/flow calculations and solver qualification.
- **Mycelix Water** owns community water-source, allocation, capture, quality-claim, watershed-rights, stewardship and knowledge records under Holochain provenance/integrity rules.
- **Mycelix metrology** (#6025, #6029, #6034, #6057) owns instrument identities, measurands, calibration/capability and condition applicability. PURITY and FLOW should consume those contracts rather than create a duplicate instrument registry.
- **Sol-Atlas** owns source-qualified site/resource evidence, geographic context, rights and portfolio-to-useful-service comparison; reuse SAHA and existing GIS/portfolio owners.

The shared seam is the #8065 typed exchange / evidence reference: a Mycelix action hash can identify the allocation, sample, harvest, rights or remediation record associated with a model boundary, but only a qualified observation or model exchange with matching time, geometry, units, uncertainty and metrology scope can become physical input evidence.


### Qualification follow-up

Source inspection identified a concrete evidence-boundary follow-up, now tracked in [Mycelix #6927](https://github.com/Luminous-Dynamics/mycelix/issues/6927): `check_potability` currently chooses the last quality record after sorting by DHT action timestamp rather than choosing by physical sample time; caller-populated WHO/EPA flags and a scalar score are not by themselves a profile-specific, independent release; and `record_usage` accepts a litre value plus optional free-text meter reference without binding it to a calibrated measurement interval, boundary or raw-record digest.

Mycelix #6927 composes with #6025/#6029/#6034/#6057 for instrument identity, measurands, calibration and condition applicability. Symtropy must consume qualified references, not implement a second calibration registry. Until the Mycelix evidence contract is qualified, FLOW allocations/credits and PURITY quality booleans remain community ledger claims/assessments, not independently verified hydraulic inputs or regulatory release.


### Current correction proposal

The focused chronology and CI repair is now proposed in [Mycelix PR #6928](https://github.com/Luminous-Dynamics/mycelix/pull/6928). It orders PURITY quality readings by physical sample time, with DHT commit time only as a tie-breaker, and wires the separate Water workspace plus ignored Sweettest suite into Mycelix CI. This does not yet add freshness, calibration or regulatory release qualification; those remain in #6927.
