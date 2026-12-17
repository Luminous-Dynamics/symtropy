# EV Cargo Spatial Load-State Contract v0.1

**Status:** executable geometry / manifest-state screen; not a securement or vehicle-safety qualification  
**Date:** 17 December 2026  
**Tracking:** #8008; longitudinal placement baseline #7987; package design #7892; body interface #7946; mission evaluator #7950

## 1. Purpose and paradigm shift

Cargo is not a scalar payload or one averaged longitudinal centroid. It is a **configuration-bound, event-indexed spatial state**.

The same customer manifest must be preserved across compared vehicles. Each candidate receives a candidate-specific loading map in its own vehicle/body datum. Each route segment has an explicit onboard item set, three-dimensional placements, exact mass and source references. The spatial record can then feed separate longitudinal axle, suspension, restraint and vehicle-dynamics qualification owners.

This separates four questions that must never be collapsed into one Boolean:
1. Does the exact cargo geometry fit in the declared cargo-bay envelope?
2. Does the item manifest and its mass reconcile across route load/unload events?
3. Are restraint declarations and source records present?
4. Has restraint adequacy, structural response, wheel loading and dynamic vehicle safety been independently assessed?

v0.1 only addresses the first three as data/geometry contracts. It does not answer question 4.

## 2. Research rationale and SOTA comparison

A recent *Computers & Operations Research* study (Volume 194, October 2026, article 107572) formulates integrated pallet selection and truck loading with multiple pallet sizes under axle-weight and stability constraints. It uses an integer-linear-programming formulation for pallet building/loading and evaluates real-world instances: https://doi.org/10.1016/j.cor.2026.107572.

Silva, Ramos and Moura's 2024 *Expert Systems with Applications* paper, "Pallets delivery: Two matheuristics for combined loading and routing," couples loading with delivery routing and axle-weight constraints: https://doi.org/10.1016/j.eswa.2023.122893.

These are optimization comparators, not proof that a static geometry checker is SOTA. The Luminous approach should compose:
- exact shared customer manifests;
- candidate-specific bay geometry and datum;
- route event/load-state replay;
- collision and aperture screening;
- exact mass/volume/CoM bookkeeping;
- qualified downstream axle, restraint, structural and dynamic models;
- matched mission optimization and field metrology.

**The opportunity beyond a conventional pallet-stacking solver is evidence continuity:** the same item and configuration identity can be traced from manifest through body geometry, route events, measured loads, restraint installation and downstream test receipts. That is a hypothesis to benchmark, not a claimed industry lead.

## 3. Coordinate contract

The vehicle datum is explicitly identified and bound to the exact candidate configuration.

- x: longitudinal, positive rearward; cargo-bay x=0 is the forward internal bulkhead. x0_from_front_axle_mm maps this bay origin to the front axle datum.
- y: lateral, positive to the vehicle's right; all lateral bounds are expressed relative to the vehicle centreline.
- z: vertical; floor_z_mm is the cargo floor's elevation in the declared vehicle datum. Placement z_min_from_floor_mm is measured upward from that floor.
- Units are integer millimetres and grams. No floating-point arithmetic is used for box bounds, mass, volume or first moments.
- Cargo item dimensions are already oriented in vehicle axes. v0.1 does not infer rotations or a pose transform.
- CoM offsets are explicit item-frame offsets from the geometric box centre. If the actual item's CoM is unknown, a centred box is only a synthetic or declared approximation and cannot be called a measured mass distribution.

The input binds configuration_sha256, cargo_geometry_sha256, route_manifest_sha256, datum_id and the datum evidence reference. A coordinate value without an exact datum and geometry revision is not admissible.

## 4. Input objects

### Vehicle/body

- One cargo-bay clear cuboid with length, lateral interval, floor elevation and clear height.
- Loading apertures with face (rear, left_side, right_side), clear width/height and source.
- Fixed cuboidal obstructions such as wheelhouses, evaporator housings and cabinets.
- Anchor-point IDs and coordinates with evidence references.
- Exact configuration, cargo geometry and route manifest digests.

### Cargo manifest item

Each item has:
- stable item_id;
- integer mass;
- oriented length/width/height;
- CoM offsets from box centre;
- evidence tier and source reference.

One manifest item represents a rigid cuboidal envelope. Irregular items need a conservative bounding box or a future qualified geometry adapter; they are not silently treated as exact cuboids.

### Route state and events

Each route segment has a unique contiguous sequence_index, segment ID, positive distance and evidence reference.

events_before is a strictly indexed sequence of load and unload events, each binding an item, loading aperture and evidence. Segment zero includes the depot load sequence. The evaluator starts with an empty manifest and replays events in order.

The segment's placements must exactly equal the event-derived onboard item set. A delivery cannot silently disappear between two route segments; a pickup cannot silently appear. Each segment placement gives the item's candidate-specific x/y/z location and placement evidence.

### Restraint declarations

Each loaded item must have at least one restraint declaration record for that segment. A declaration can identify:
- restraint ID and method;
- item and optional anchor point;
- optional rated capacity with its evidence reference;
- installation evidence;
- evidence tier and source.

The evaluator checks referential integrity and preserves the declarations. It does not compare a capacity rating against acceleration/load cases, calculate restraint forces, evaluate friction, or certify securement. A populated rating field is not proof of adequate restraint.

## 5. Executable v0.1 checks

The Rust evaluator currently:
1. Parses strict JSON and rejects unknown fields.
2. Checks exact schema version, SHA-256 identity fields, input-size and collection bounds.
3. Checks cargo-bay, aperture, obstruction, item, anchor and route IDs for uniqueness and validity.
4. Checks fixed obstructions are within the bay and do not overlap one another.
5. Replays load/unload events in explicit event-index order, validating every referenced item and aperture.
6. Checks loading aperture cross-section dimensions. Rear apertures use item width × height; side apertures use item length × height.
7. Checks each cargo item is inside the cargo-bay cuboid.
8. Rejects cargo/item overlap and cargo/obstruction overlap. Touching faces are allowed; positive-volume intersection is not.
9. Requires placements to equal the current manifest exactly after every stop.
10. Requires at least one restraint declaration record for each loaded item, verifies referenced anchor IDs and validates optional capacity/evidence pairs.
11. Calculates exact segment cargo mass, occupied volume, usable bay volume, volume utilization basis points and payload tonne-kilometres.
12. Calculates exact x/y/z cargo CoM first moments using half-millimetre coordinates. Integer floor/ceiling x coordinates are also emitted for tools that cannot consume rational coordinates.
13. Canonicalizes set-like arrays, preserves semantic event ordering, and emits input/report SHA-256 digests.

## 6. Outputs and downstream integration

For each candidate × route segment, the report includes:
- exact loaded item IDs and cargo mass;
- ordered load/unload event records and full restraint declarations with anchor IDs, method, capacity/evidence references and installation references;
- each placed item's box origin and oriented dimensions, exact CoM point, mass and source references;
- occupied and obstruction-adjusted usable volume;
- volume utilization;
- exact payload work numerator in gram-metres;
- x/y/z CoM moment ratios;
- per-item mass and exact centre coordinates;
- restraint declaration counts and the number without rated-capacity evidence;
- geometry disposition and claim ceiling.

The report also retains the whole route's payload tonne-kilometre numerator.

The mass_points are intended as a handoff to #7987/#7950's longitudinal load-state evaluator. The exact half-mm coordinate must be preserved. When a downstream tool accepts only integer millimetres, it should evaluate floor/ceiling alternatives or otherwise carry the rounding bound; it must not silently discard the rational coordinate.

The new module does not calculate wheel loads. A real suspension system has contact/compliance behaviour not determined by a static centroid alone. It does not compute dynamic load transfer, restraint forces, structural stresses, braking/handling or rollover.

## 7. Deterministic tests and target ladder

The synthetic fixture uses two boxes and two route segments. It is a known-answer software test, not a real vehicle geometry or cargo mission.

Authored tests cover:
- exact segment mass, volume, payload work and x/y/z first moments;
- item overlap, out-of-bay and obstruction collisions;
- rear/side aperture cross-section fit;
- explicit event-to-manifest transitions;
- duplicate load events and invalid unloads;
- missing restraint declarations, unknown anchors and rating/evidence mismatch;
- CoM offset bounds;
- empty-state handling;
- 100 input-array permutations with identical canonical digests;
- strict unknown-field rejection.

Proposed acceptance targets:
- 100% exact item mass conservation across all route states;
- 100% event-to-placement manifest agreement;
- 100% detection of frozen geometry, collision, aperture, datum and provenance controls;
- 100/100 semantically equivalent array permutations produce identical output digests;
- zero false geometry-valid results in the frozen adversarial corpus;
- no restraint, wheel-load, dynamic or safety claim from geometry-only evidence.

## 8. Known limitations and next stages

v0.1 uses axis-aligned cuboids and a simple aperture cross-section check. It does not model:
- rotated/irregular geometry or swept loading paths;
- package deformation, floor pressure, stack stability, support contacts or pallet interlocks;
- lashing/anchor force vectors, friction, acceleration design cases or restraint adequacy;
- cargo movement under braking, cornering, potholes or rollover;
- individual wheel loads, tyre/suspension compliance or dynamic load transfer;
- structural body/floor/anchor strength or homologation.

Recommended future stages:
1. Exact 3D CAD mesh/solid adapter with datum-transform receipts and collision-clearance tolerances.
2. Orientation and swept-path checking through rear/side apertures.
3. Stack/support and floor pressure checks with qualified support data.
4. Restraint load-case analysis using applicable sourced standards, anchor ratings and installation measurements.
5. Candidate-specific integration with the static mass/axle and the separately validated dynamic/structural owners.
6. Optimizer tournament against exact 2026 loading-and-axle MILP work on matched manifests, compute budgets and real instances.

## 9. Claim ceiling

A valid report means only that the declared axis-aligned cuboids fit the declared geometry, do not collide under the v0.1 AABB model, route manifest transitions reconcile, declared restraint records exist, and mass/volume/moments are arithmetically consistent. It does not mean cargo is safely restrained, the body is structurally capable, the vehicle's wheels/axles are safe, the vehicle is dynamically stable, the load is road-legal, or the vehicle has been physically tested or homologated.


## 10. Fixed-manifest multi-candidate tournament v0.1

A single candidate report is not sufficient for a fair product comparison. The tournament wrapper accepts two or more candidate-specific CargoLayoutInput objects and refuses to compare them unless they share:
- the exact route_manifest_sha256;
- the identical vehicle-independent cargo item manifest (IDs, mass, dimensions, CoM offsets, evidence tier and references);
- the same ordered route segments, distances, load/unload item events and event evidence.

Candidate-specific details may legitimately differ:
- cargo-bay geometry and datum;
- door/aperture identities and clear dimensions;
- obstructions and anchor points;
- item placement coordinates;
- restraint declarations and their source records.

Loading-aperture choice is deliberately excluded from the shared route-state signature because each body may load the same item through a different door. The candidate evaluator then validates that its chosen aperture actually fits the item.

The wrapper computes a shared cargo-item-manifest digest and route-state digest in addition to the externally supplied route-manifest digest. This protects against two candidate inputs accidentally reusing the same claimed route digest while changing actual item mass or route event order.

Candidate outcomes are retained individually:
- geometry_valid: the v0.1 declared cuboids, apertures, events, placements and records pass this evaluator;
- rejected: the candidate-specific geometry/state evaluator returned a reason.

A rejected candidate is not silently dropped. Other candidates can still be reported, with geometry_valid_candidate_count and rejected_candidate_count. This is not a statement of total vehicle feasibility or safety. A layout may be geometry-valid while axle, tyre, restraint, dynamic, structural, thermal or regulatory qualification remains unknown or fails elsewhere.

Run the two-candidate synthetic fixture:

    cargo run -p symtropy-ev-cargo-mission-bench --bin cargo_layout_tournament < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/cargo_layout_tournament_3d_synthetic_v0_1.json

Schema: schemas/ev-cargo-spatial-tournament-v0.1.schema.json.

The fixture intentionally uses two different candidate datums and placements and different aperture choices, but an identical item manifest and route/load/unload sequence. Its common payload work is 6.5 tonne-km. It is wholly synthetic.

Additional tests reject:
- altered mass/dimensions in one candidate's customer manifest;
- route distance or event-sequence drift across candidates;
- duplicate candidate IDs and one-candidate tournaments;
- a geometrically rejected candidate silently disappearing from output.

They also run 100 candidate/nested-array order permutations and require identical tournament input/report digests.

## 11. Conservative static longitudinal axle projection

The first handoff from the 3D spatial state to the existing #7987/#7950 longitudinal two-axle evaluator is now implemented as `evaluate_cargo_layout_axle_projection_json`.

Input binds:
- one exact cargo-layout input and candidate configuration;
- a non-cargo base-vehicle mass ledger (cab/chassis, pack, body conversion, occupants, options and equipment);
- base mass and front/rear axle reactions, GVM/axle limits, wheelbase and declared overhang limits;
- route segment sequence to project.

The projection rejects a base mass ledger that already contains cargo, requires the base front/rear axle loads to reconcile to base mass, checks load IDs/evidence and configuration digest, and verifies that spatial cargo mass-point IDs/mass reconcile to the selected route segment.

The 3D evaluator represents each longitudinal cargo CoM in half-millimetre units. If the exact centre falls between two integer millimetres, the projection evaluates two endpoint scenarios:
- all item x coordinates at their integer floor, which maximizes the calculated front axle reaction;
- all item x coordinates at their integer ceiling, which maximizes the calculated rear axle reaction.

The report retains both endpoint `MassReport` objects, uses the front axle result from the floor scenario and rear axle result from the ceiling scenario as the upper-load extrema, and checks both axle reactions in both endpoints. This also catches a negative static reaction (wheel-lift indication) at the opposite endpoint. The final disposition is the conjunction of GVM and all four front/rear endpoint checks. It binds input, layout and base-mass digests.

This is conservative only for the half-millimetre integer-coordinate enclosure. It is not a measurement uncertainty interval and does not include cargo movement, body flex, suspension compliance, dynamic load transfer, braking or cornering, lateral wheel distribution, individual tyre ratings, cargo restraint force, structural capacity or vehicle safety.

Run:

```sh
cargo run -p symtropy-ev-cargo-mission-bench --bin cargo_layout_axle_projection < crates/apps/symtropy-ev-cargo-mission-bench/fixtures/cargo_layout_axle_projection_synthetic_v0_1.json
```

Input schema: `schemas/ev-cargo-spatial-axle-projection-v0.1.schema.json`.

The synthetic fixture has a 2,600 kg base vehicle with 1,300 kg static front and rear loads, and 500 kg of cargo. One item has a half-millimetre CoM coordinate, so the endpoint scenarios differ slightly. The expected conservative reactions are 1,563,334 g front and 1,536,667 g rear, with 3,100,000 g total mass. These are arithmetic test values, not vehicle data.

