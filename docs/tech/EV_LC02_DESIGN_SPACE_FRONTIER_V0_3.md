# LC-02 design-space frontier v0.3

**Status:** deterministic engineering research kernel; all included examples are synthetic  
**Tracking:** EV-CARGO-MISSION #7941 / implementation PR #7950; package owner #7892; matched mission #7986; segment cargo placement #7987  
**Input schema:** schemas/ev-design-space-v0.3.schema.json  
**Implementation:** crates/apps/symtropy-ev-cargo-mission-bench/src/design_space.rs

## 1. Objective and version boundary

v0.3 extends the deterministic LC-02 candidate sweep with **candidate-specific segment loading maps**. Each vehicle receives the same mission payload masses and route distances in fixed-mission mode, while its own cargo-bay geometry determines where the cargo sits relative to its front axle.

v0.2 remains supported for historical inputs. It uses one fixed cargo centroid per candidate for every route segment. v0.3 requires a cargo-bay interval and a load distribution for every route segment. Reports are emitted with the current design-space schema version; input version is pinned in the input digest and source contract.

## 2. Three distinct engineering objects

Do not conflate:

1. **Customer cargo manifest:** absolute payload mass by route segment and delivery/unload event, independent of the vehicle candidate.
2. **Candidate loading map:** one exact mapping of the same manifest into cargo-bay positions for each vehicle/body configuration.
3. **Vehicle load-state result:** resolved point masses applied to the static axle evaluator for each route segment.

This is the important improvement over a single average centroid. Cargo is removed and redistributed over multi-drop routes; the remaining payload does not necessarily remain at the same longitudinal centroid. Vehicle cargo-bay geometry and access constraints can also differ between competing vehicles.

## 3. Payload basis remains explicit

The payload_basis field distinguishes:

- candidate_relative: normalized fractions of each candidate's own maximum feasible payload; a capacity-envelope study, not a matched competitor mission.
- fixed_mission: absolute integer payload grams per route segment, identical for every candidate; the correct starting point for matched customer-service comparisons.

Candidate-specific loading maps never change the shared payload mass or route distance. A candidate with less capacity cannot be assigned a smaller mission to make it pass.

## 4. v0.3 candidate loading-map contract

Each v0.3 candidate declares:
- cargo_bay_start_x_mm and cargo_bay_end_x_mm, measured from that candidate's front-axle datum;
- exactly one route_load_distribution per route segment;
- unique placement IDs;
- each placement's mass_fraction_bps, longitudinal coordinate, evidence tier and evidence reference;
- for an empty route segment, an empty placement list and explicit empty_state_evidence_ref.

For non-empty segments:
- placement fractions must be positive and sum exactly to 10,000 basis points;
- every placement coordinate must fall inside the candidate cargo-bay interval;
- cargo bay interval itself must lie inside the declared wheelbase/overhang geometry;
- duplicate, missing, extra, unknown-segment or out-of-range distributions are rejected.

For zero-payload segments:
- placements must be empty;
- a non-empty empty-state evidence reference is mandatory.

The v0.3 fields are strict; the old candidate-level centroid remains only for v0.2 compatibility and is not used when v0.3 loading maps are present.

## 5. Exact integer mass allocation

Each segment's total payload grams are allocated across placement points using the largest-remainder method:

1. Compute payload_g × mass_fraction_bps with checked integer arithmetic.
2. Assign the integer floor after division by 10,000 to each placement.
3. Compute the unallocated residual grams.
4. Allocate one residual gram at a time in descending fractional-remainder order; ties are broken by placement ID ascending.
5. Verify the final placement mass sum equals the segment payload exactly.

No floating point is used. The ordered placements and exact gram allocations are retained in the report. A zero-gram allocation remains visible in the evidence record but is omitted from the physical point-load list passed to the static equilibrium calculation.

Every segment report also includes a SHA-256 digest of the resolved placement list. That digest binds the normalized placement evidence bytes; it does not prove that a CAD layout, weighbridge result or cargo distribution is physically true.

## 6. Evaluation and Pareto logic

For every candidate:
1. Exhaustively scan the declared integer payload capacity grid. Do not assume axle feasibility is monotonic.
2. Use the first route segment's candidate loading map for the payload-capacity screening curve.
3. Resolve the declared route payload state for each route segment.
4. Apply every resolved placement as an individual longitudinal point load and evaluate static GVM/front/rear axle reactions.
5. Reject a route mission if any segment state fails a static hard constraint, even when the maximum capacity point passes.
6. Evaluate the caller-supplied battery window and six battery-terminal energy upper-bound channels.
7. Calculate exact payload tonne-kilometres from resolved integer gram-metre work, denominator 1,000,000,000.
8. Report exact battery-terminal Wh/payload tonne-km.

The non-dominated frontier keeps separate objectives: maximum feasible payload, maximum declared energy surplus and minimum exact Wh/payload tonne-km. It uses no weighted composite score.

In fixed-mission mode all candidates share the same absolute mass sequence and tonne-kilometre numerator. Candidate loading geometry changes the axle reactions, not the mission work. Energy upper bounds remain candidate-specific and must be supported for the same cargo manifest, vehicle configuration and route conditions.

## 7. v0.3 synthetic fixtures and known controls

Two v0.3 fixtures are included:
- lc02_design_space_synthetic_v0_3.json — candidate-relative capacity frontier;
- lc02_design_space_fixed_mission_synthetic_v0_3.json — fixed 1,100 kg / 550 kg / 0 kg route payload mission.

The four candidate packages (3,150/3,500 kg GVM and 50/55/70 kWh) remain synthetic arithmetic controls. Each candidate has a distinct cargo-bay interval and candidate-specific placements for loaded, post-delivery and empty-return segments. Placements split mass into three bins with fractions 3333/3333/3334 basis points.

The test corpus includes:
- largest-remainder allocation of 1,001 g into exact 334/333/334 g placements;
- exact per-segment cargo-mass reconciliation;
- different candidate loading layouts producing different front/rear axle reactions for the same fixed mission;
- a rear-heavy load map that crosses a declared rear-axle limit;
- missing distribution, bad fraction sum, duplicate placement ID and out-of-bay coordinate negative controls;
- explicit empty-return state and deterministic distribution digest.

All candidate values and layouts are synthetic. They are not CAD-derived, measured, OEM specifications or physical vehicle results.

## 8. Execution

From the repository root:

    cargo test -p symtropy-ev-cargo-mission-bench
    cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_synthetic_v0_3.json
    cargo run -p symtropy-ev-cargo-mission-bench --bin design_space < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/lc02_design_space_fixed_mission_synthetic_v0_3.json

The CLI still accepts the v0.2 legacy single-centroid schema for prior fixtures.

## 9. Resource limits

The existing evaluator limits remain:
- at most 64 candidates;
- at most 10,001 payload points per candidate;
- at most 100,000 total payload grid points;
- at most 10,000 route segments;
- at most 256 fixed point loads per candidate;
- at most 256 cargo placements per segment;
- at most 16 MiB input and 512 UTF-8 bytes per validated identifier/evidence field.

These are resource safety limits, not engineering limits.

## 10. Deliberate limitations

v0.3 remains a **static longitudinal two-axle point-load screen**. It does not compute individual wheel loads, tyre load indices, lateral or vertical CG, dynamic load transfer, suspension, braking, handling, chassis/body fatigue, crashworthiness, rollover, battery protection, structural integrity, range, battery degradation, charging behavior, thermal/refrigeration state, TCO, homologation or field validation.

Cargo placement points are caller-supplied. The model does not itself derive loading locations from CAD, pack geometry, cargo dimensions, pallet restraints, access openings or handling operations. It also does not model cargo movement under braking/cornering, load shifting, restraint loads or distribution uncertainty. Those require separate evidence and qualified models. Robust uncertainty remains owned by #7985 and the existing metrology/covariance owners.

Candidate-specific six-channel energy upper bounds remain caller-supplied; this kernel does not predict payload-dependent energy use. A fixed mission is only as defensible as the mission manifest, candidate loading maps, mass/axle limits, meter boundaries and energy inputs.

## 11. Reuse and ownership

- #7950 owns the Rust deterministic mission and design-space evaluator.
- #7986 owns candidate-relative capacity versus fixed-mission comparison semantics.
- #7987 owns segment-specific cargo placement and axle reaction evidence.
- #7892 owns LC-02 CAD/cargo-bay hard points and mass ledger.
- #7970/#7971 own South African operational data admission and provenance.
- #5062/#3987/#5894/#7985 own uncertainty, metrology and robust evidence.
- #7955 owns refrigerated cargo thermal behavior.
- #2164/#7983 own industry and T3CO comparison methodology.

No second CAD system, vehicle dynamics solver, generic uncertainty engine, TCO engine, fleet optimizer or telemetry store is created.

## 12. Claim ceiling

All included candidates, cargo manifests, loading maps and energy inputs are synthetic. No LC-02 design, payload, axle, range, energy, cost, competitor superiority, structural safety, homologation or field performance is claimed. The evaluator produces only candidate-specific static mass/axle screening results and must not be promoted into dynamic, wheel/tyre, braking, handling, structural or road-use authority.
