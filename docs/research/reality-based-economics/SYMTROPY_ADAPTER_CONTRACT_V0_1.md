# RBE ↔ Symtropy adapter contract v0.1

**Status:** proposed boundary; documentation only. No Rust/runtime changes are part of this proposal.

## 1. Existing Symtropy interfaces and contracts

This proposal builds on:
- `docs/canon/ECONOMY_INTEGRITY_MARKETS_LABOR_AND_ANTI_EXPLOIT_CONTRACT_V0_1.md`, which treats economic activity as matter, energy, time, skill, care, risk, information, access and obligation; price is one coordination mechanism, not the definition of value.
- `docs/SYMTROPY_RESOURCE_CHAINS_GAME_DOC_V0_1.md`, which defines physical resource chains, custody, provenance and consequences.
- `crates/domains/symtropy-basin`, a deterministic CPU reference model for coupled ecological and infrastructure state.
- `crates/domains/symtropy-world`, a macro/micro bridge with simulation snapshots and game-thread actions.

The public standalone `symtropy-world` workspace currently references a sibling `mycelix-multiworld-sim` path dependency that is absent from this standalone repository and is excluded from the workspace. It is not treated as a build-ready integration target.

The current `EconomySummary` exposes Gini, total production and currency supply. These are compact simulation summaries, not a full stock-flow-consistent financial account or physical resource ledger. `SimSnapshot::to_macro_modifiers` normalizes production into a [0,1] modifier; it is a simulation/visualization interface, not GDP or a conservation identity.

## 2. Boundary principle

RBE is an offline analytical evidence and scenario sidecar. Symtropy remains the deterministic simulation and playable-world substrate. Mycelix remains the identity/provenance/authority layer.

- Observed data is not game state.
- A simulation record is not real-world measurement.
- A model estimate is not an observation.
- A scenario is not a forecast.
- An AI hypothesis has no authority to modify data or authorize policy.

## 3. Future Symtropy-to-RBE evidence record

An export should be versioned and carry:

| Field | Meaning |
|---|---|
| record_id | Stable evidence record ID |
| simulation_id | Simulation and worldline identity |
| model_revision | Exact code revision |
| scenario_id | Configuration and policy identity |
| seed | Deterministic seed where applicable |
| tick_start / tick_end | Interval and explicit time unit |
| geography_id | Body, cell, settlement or region key |
| indicator_id | Typed physical/productive/financial/institutional/human indicator |
| quantity / unit | Numeric value and unit |
| uncertainty_ref | Interval, distribution or covariance reference, else explicit unknown |
| state_hash | Hash of relevant input/output state |
| evidence_class | simulated, observed, estimated, elicited or derived |
| provenance | Source, event lineage and authority references |

A real/observational record requires a source ID, publication/reference vintage where relevant, rights status and source hash. Simulation outputs require model revision, config, seed and state hash.

## 4. RBE-to-Symtropy read-only scenario bundle

A scenario bundle may contain:
- resource/capacity envelopes;
- typed production requirements;
- distributional floors and ceilings;
- scenario parameter alternatives;
- uncertainty references;
- method, source and model hashes.

It must not contain an unrestricted command to mutate game or civic state. Existing authority, consent, governance and safety checks remain authoritative.

## 5. Spatial and temporal interoperability

Do not silently join annual statistical accounts to monthly game ticks. Preserve the original period and apply an explicit aggregation/disaggregation method.

Do not silently map Earth H3 cells to non-Earth body-local grids. Every spatial transformation must name the source and target ontology, method and conservation/coverage check.

## 6. Non-goals

- No player currency or real-money integration.
- No changes to markets, labor, property, commons or anti-exploit semantics.
- No policy actuation or governance authority.
- No Stats SA source data embedded in game runtime.
- No interpretation of compact economy summaries as complete financial or physical accounts.
- No workspace-membership change for the legacy world bridge.

## 7. Acceptance gates before runtime code

1. Confirm dependency topology and target crate ownership.
2. Define typed quantity, unit, time and spatial contracts.
3. Verify source rights, provenance and privacy.
4. Preserve observed/modelled/simulated evidence classes.
5. Prove deterministic replay from frozen state, config and seed.
6. Test conservation and no duplicate custody on resource transfers.
7. Test aggregation across cell, settlement and regional scopes without double counting.
8. Build independent consumer tests.
9. Keep imported scenario bundles read-only until explicitly authorized through existing governance.

Until these gates pass, this document is an interface proposal only.
