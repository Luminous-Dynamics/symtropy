# Inhabitra: Residential Environment Engineering Integration

**Status:** Draft integration proposal; not an implementation commitment  
**Working product name:** Inhabitra (provisional; trademark and domain clearance not completed)  
**Repository context:** Symtropy is considered an optional physics/simulation dependency. Inhabitra remains a separate application and product.

## 1. Summary

Inhabitra is a proposed residential environment engineering platform. It treats a home or room as a versioned physical environment whose geometry, furniture, occupants' requirements, activities, environmental conditions, and lifecycle evidence must be considered together.

This proposal describes a narrow integration boundary with Symtropy. It does **not** propose turning Symtropy into an interior-design application, adding residential-specific concepts to its physics core, or making Symtropy a mandatory dependency.

The intended division is:

- **Inhabitra owns:** IFC ingestion and semantic mapping; room and furniture geometry; spatial requirements; accessibility requirements; layout generation; task-and-motion planning; household preference negotiation; environmental model orchestration; product lifecycle records; and evidence receipts.
- **Symtropy may provide:** optional rigid-body and collision/physics simulation primitives where their capabilities and licensing are suitable.
- **Independent verifiers remain authoritative for their domains:** geometric predicates, accessibility rules, building-code interpretation, environmental measurements, structural qualification, and human outcomes are not delegated to a physics engine.

## 2. Why this separation matters

A geometrically valid furniture pose is not necessarily reachable. A collision-free path is not necessarily ergonomically safe for a person to execute. A physically simulated object is not proof that a real sofa, caster, floor finish, or connector meets its design limits.

Therefore Inhabitra must preserve separate claims:

1. **Geometric feasibility:** the represented shapes satisfy explicit spatial predicates.
2. **Motion feasibility:** a planner found a path within stated model and resolution assumptions.
3. **Handling feasibility:** declared human-force, weight, reach, stability, pinch/crush, floor-damage, and assistance constraints are satisfied.
4. **Regulatory applicability:** a qualified reviewer has mapped the specific project to applicable requirements.
5. **Physical performance:** test evidence exists for the manufactured product and installed environment.
6. **Human outcome:** appropriately designed occupant studies support any claimed usability, comfort, or wellbeing result.

No result from Symtropy, Inhabitra, or a generative model may collapse these into a single “safe” or “compliant” label.

## 3. Proposed integration boundary

### 3.1 Data flow

```text
IFC / room survey / product records
              |
              v
     Inhabitra canonical model
              |
      +-------+--------+
      |                |
      v                v
Spatial constraints   Task / activity graph
      |                |
      +-------+--------+
              |
              v
      Planner interface
              |
       +------+------+
       |             |
       v             v
  Native planner   Optional Symtropy adapter
       |             |
       +------+------+
              |
              v
     Independent geometry oracle
              |
              v
     Evidence and provenance record
```

Symtropy is an optional adapter behind a capability boundary. Inhabitra must retain a native implementation or a documented fallback so that project correctness does not depend on a particular engine.

### 3.2 Candidate Symtropy capabilities

A future adapter spike may evaluate:

- 2D/3D rigid-body state representation and transforms.
- Convex shape collision queries and contact information.
- Continuous collision detection where applicable.
- Deterministic stepping/replay for dynamic experiments.
- Mass, inertia, friction, and contact simulation for handling studies.

The adapter must not assume that an engine's collision model covers arbitrary concave room boundaries, narrow passage requirements, accessibility turning geometry, furniture articulation, or task-level planning. Those remain Inhabitra concerns unless an exact capability is demonstrated and independently tested.

### 3.3 Geometry representation

The canonical room representation should preserve:

- IFC GlobalIds and source model digest.
- Model units and normalized units.
- Coordinate reference and room-local transform.
- Polygonal room boundaries and holes.
- Door/opening segments, clear widths, thresholds, and swing geometry where available.
- Fixed obstacles and movable objects.
- Object geometry provenance and approximation error.
- Shape decomposition records where non-convex geometry is approximated by convex parts.

A convex decomposition or simplified collider is an analysis representation, not a replacement for source geometry. The approximation tolerance must be recorded and checked against task-specific clearances.

## 4. Integration rules

1. **Optional dependency:** Symtropy must not be required to parse IFC, validate a spatial contract, or evaluate accessibility requirements.
2. **No authority escalation:** a successful simulation is not a legal, safety, accessibility, or human-factors approval.
3. **Version pinning:** any adapter must record the exact Symtropy crate versions, feature flags, source revision, and build configuration.
4. **License review:** the exact crate and transitive dependency licenses must be checked before distribution. Do not infer a workspace-wide license from a top-level README.
5. **Determinism:** where deterministic replay is claimed, inputs, floating-point policy, planner seed, solver version, and resolution must be captured.
6. **Independent oracle:** collision and containment outcomes must be cross-checked against an independent geometry implementation on frozen and randomized fixtures.
7. **Fail closed:** unsupported shapes, coordinate ambiguity, missing dimensions, stale transforms, non-finite values, or unavailable capabilities produce an explicit unknown/rejected status—not a guessed pass.
8. **No private coupling:** the proposed application must remain buildable from its own public source and published dependencies. It must not require private monorepo paths or unpublished workspace crates.

## 5. Benchmark plan

Before adopting a Symtropy adapter, run a matched comparison against:

- Inhabitra's native geometry and planning implementation.
- OMPL in an explicitly configured SE(2) state space.
- RVG where its code, dependencies, and license permit reproducible use.
- An independent geometry oracle such as GEOS/Shapely for static geometry checks.

All planners receive identical geometry, start/goal poses, obstacle models, collision margins, timeouts, machine resources, and seeds where applicable. Report setup/preprocessing time separately from query time.

Required measures:

- Success rate and false collision acceptance.
- False rejection and resolution sensitivity.
- Path translation length and angular travel.
- Minimum clearance and continuous-sweep validity.
- p50/p95 planning time, memory, and preprocessing cost.
- Deterministic replay and independent-oracle agreement.
- Results stratified by room topology, object concavity, obstacle density, and doorway constraints.

A custom algorithm is retained only where matched evidence demonstrates a material advantage or a requirement not met by existing libraries.

## 6. Privacy, consent, and physical authority

The initial platform does not require cameras, microphones, occupant identity inference, or cloud services for basic spatial planning. Room surveys and occupant preferences should be processed locally where practical.

Any physical furniture movement is out of scope for the initial integration. A software plan must never actuate furniture. Future actuation would require a separate safety case, force/torque limits, presence detection, manual stop, emergency stop, fault handling, and human authorization.

## 7. Non-goals

This integration does not:

- Replace IFC, IDS, BIM authoring tools, CAD, or building-code professionals.
- Claim that a synthetic model establishes legal accessibility.
- Turn Symtropy into a residential CAD or interior-design product.
- Make Mycelix a source of geometric truth or a dependency for local spatial verification.
- Infer occupant health, identity, emotion, or preferences from covert monitoring.
- Claim superiority over OMPL, RVG, Autodesk Forma, InStruct, or other products without matched independent benchmarks.

## 8. Proposed implementation sequence

### Phase A — API and license audit

Inspect published Symtropy crates only. Record exact crate versions, supported shape types, coordinate conventions, numeric types, deterministic guarantees, feature flags, and license compatibility.

### Phase B — Adapter prototype

Implement a small optional adapter for a narrowly defined set of convex rigid bodies. Keep the canonical Inhabitra model independent of Symtropy data types.

### Phase C — Differential validation

Use frozen fixtures plus randomized and metamorphic tests. Compare static collision results against an independent geometry oracle. Compare motion plans against configured OMPL/RVG baselines.

### Phase D — Handling simulation

Only after a qualified physical furniture model exists, investigate mass, inertia, friction, caster behavior, pushing forces, and dynamic stability. Validate simulation against instrumented physical tests.

### Phase E — Adoption decision

Publish an architecture decision record from the benchmark results. Keep, replace, or reject the adapter based on measured value and maintenance cost.

## 9. Open questions

- Which published Symtropy crate provides the best stable, permissively licensed integration surface?
- Are the existing convex colliders sufficient for the initial furniture corpus, or is a separately qualified polygonal geometry kernel preferable?
- Which numeric and determinism guarantees can be maintained across supported platforms?
- Can planner performance improve without coupling canonical product data to physics-engine internals?
- What physical measurements are required before using dynamic simulation to make any handling claim?

## 10. References

- buildingSMART IFC: https://www.buildingsmart.org/standards/bsi-standards/industry-foundation-classes/
- buildingSMART IDS: https://www.buildingsmart.org/standards/bsi-standards/information-delivery-specification-ids/
- IfcOpenShell: https://docs.ifcopenshell.org/
- OMPL: https://ompl.kavrakilab.org/
- RVG research and repository: https://github.com/ (verify exact upstream and license before use)

---

**Review request:** This is a boundary proposal only. No Symtropy runtime dependency, API, crate, or product scope is changed by this document.
