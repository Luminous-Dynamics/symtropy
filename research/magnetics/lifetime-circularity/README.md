# Magnetic lifetime circularity evaluator

Programme: MAG-LIFETIME-CIRCULARITY-001  
Issue: #7940  
Revision: 0.1-draft

## Purpose

Compare candidates by accepted useful shaft service, not magnet mass or recycled-content percentage alone. The evaluator normalizes greenhouse-gas impact, primary energy, and virgin element intensity by delivered shaft MWh. It reports end-of-life recovery yield separately.

## Paradigm shift

The functional unit is useful shaft energy delivered under a frozen application contract. Architecture, materials, process routes, transport, operation, repair, and end-of-life recovery belong to one declared system boundary. No single weighted score can conceal a tradeoff.



## Recovery-passport integration

Route eligibility, source/process/modification history, detailed stage mass closure, recovered product-form quality, and closed-loop manufacturing genealogy remain owned by the existing recovery passport evaluator (#7791). Each lifecycle recovery row references a qualified passport and digest-bound elemental-composition record; a non-qualified, missing, or non-comparable upstream passport cannot qualify the lifecycle record. This evaluator performs only a bounded cross-check of the summarized element input/output intervals and aggregates service-normalized outcomes. It does not reimplement route qualification or stage mass-balance logic.
The v0.1 evaluator checks submitted records and performs interval arithmetic. It does not perform electromagnetic analysis, thermal simulation, life-cycle inventory modelling, impact characterization, issuer authentication, or physical measurements. Its environmental screen is deliberately limited to two indicators—kg CO2e and MJ primary energy—across six stages. It is not a complete life-cycle impact assessment: water use, mineral/resource depletion, toxicity, land use, human health, ecosystem damage, and social/economic indicators are not assessed and must not be inferred.

## Registered dimensions

- kg CO2e per delivered shaft MWh;
- MJ primary energy per delivered shaft MWh;
- virgin Nd, Pr, Dy and Tb in g per delivered shaft MWh;
- total registered virgin critical-material mass in g per delivered shaft MWh;
- end-of-life recovered mass divided by declared input mass, separately reported.

**Explicit v0.1 exclusions:** cost/TEA, supply-risk scoring, water use, mineral/resource depletion, toxicity, land use, human-health/ecosystem impacts, and social indicators are not yet evaluated. Cost and supply risk must be added as separately scoped dimensions in a future revision; they must not be inferred from material intensity or recovery yield.

Source classes remain distinct: virgin, external post-industrial secondary, external post-consumer secondary, internally recycled, and direct reuse. Each of the four registered elements must have all five source-class rows and each of the six impact stages is mandatory. Explicit `[0,0]` element/source mass is allowed and is not confused with an omitted row. An absent row is unknown, not zero. External secondary, internal-recycled, and direct-reuse streams with nonzero mass require unique source provenance identifiers. Internal recycle must point to its originating scrap event/lot. An explicitly zero-input and zero-output recovery stream is not applicable (N/A), not a failed recovery rate; a missing recovery event remains indeterminate. Recovery yield is reported per element and in aggregate, and all applicable yields enter Pareto comparison.

## v0.1 allocation and credit policy

- Every comparison freezes the application contract, system boundary, allocation method, geography, electricity scenario, and optimization budget.
- One aggregate impact record is required for each declared lifecycle stage: materials, manufacturing, transport, use, repair, and end of life.
- Stage impacts must be nonnegative in v0.1. Avoided-burden credits, offsets, and substitution credits are not netted against impacts. This prevents circularity credit from being counted twice.
- End-of-life recovery yield is a separate physical outcome. It is not subtracted from virgin material intensity of the current product.
- Service requires physical measurement evidence. Synthetic controls can test software behavior but cannot qualify physical service. Rust unit-test helper values exercise admissible evidence-class branches only; they are not measurements or production records. The external JSON fixture is explicitly `SyntheticControl` and is expected to remain indeterminate.
- Impact datasets may be published or modelled, but method and dataset identity remain explicit. This is not a critically reviewed ISO-conformant LCA.

## Evidence states

- PhysicalMeasurement: measured service or physical recovery evidence.
- ProductionRecord: mass flows, build, lot, and manufacturing records.
- PublishedDataset / ModelledImpact: declared impact factors and calculated stage impacts.
- SupplierDeclaration, Simulation, and SyntheticControl cannot independently promote physical qualification.

## Benchmark protocol

1. Freeze the functional unit, system boundary, allocation method, grid scenario, lifetime/duty assumptions, and application contract.
2. Require matched candidate/baseline application contracts and equal optimization-budget digests.
3. Require a complete element-by-source-class inventory matrix, including explicit zero quantities.
4. Require all lifecycle impact stages; missing end-of-life data is not interpreted as zero burden.
5. Require a recovery record for every registered element. Recovered mass cannot exceed input mass; uncertainty overlap is indeterminate.
6. Compare service-normalized intervals using robust Pareto relations. A candidate dominates only when it is no worse on every registered dimension and strictly better on at least one with non-overlapping evidence intervals.
7. Retain unresolved dimensions and tradeoffs; do not collapse them into one score.
8. Report geography/grid/duty/service-life sensitivity as a scenario matrix. Do not extrapolate a single grid case to all regions.

## Claim ceiling

A successful evaluator result means only that submitted, scope-matched records satisfy v0.1 rules. It does not prove a real-world LCA, market superiority, cost advantage, standards conformity, or a physical motor's lifetime performance.
