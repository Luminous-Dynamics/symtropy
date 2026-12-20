# LITHOS — Architectural Grammar v0.1

## 1. Design model

Represent a proposal as a typed composition:

`Design = Site + Programme + SpatialGraph + FormGrammar + TectonicSystem + ClimateModel + MaterialLedger + MeaningHypotheses + Evidence`

The grammar generates candidate configurations. It does not autonomously determine cultural meaning, approve construction, or replace professional design judgement.

## 2. Grammar layers

### A. Site and landscape grammar
- Preserve protected habitat, watercourses, floodways, heritage fabric and legally constrained land as explicit no-build or conditional-build regions.
- Derive building envelopes from surveyed topography, geology, hydrology, solar exposure, wind and access.
- Treat landscape voids, ecological corridors and public open space as primary geometry, not leftover space.
- Keep uncertainty bounds for early-stage site data.

### B. Programme and human-use grammar
- Model spaces as a graph: nodes are rooms/courts/public spaces; edges are accessible routes and operational relationships.
- Annotate each node with user groups, occupancy, opening hours, privacy, acoustic, daylight, security and environmental requirements.
- Model public, semi-public, controlled and protected zones explicitly.
- Require step-free routes and equivalent access to principal public functions; lifts alone do not constitute a resilient access strategy.

### C. Archetypal form grammar
Operators are compositional, typed and reversible where feasible:

| Operator | Input | Output | Guard |
|---|---|---|---|
| ENCLOSE_RING | civic gathering field | ring/crescent enclosure | sightlines, exits, access, ventilation |
| TERRACE_STRATA | sloped buildable envelope | stepped plates/walls | slope stability, runoff, retaining cost |
| CARVE_THRESHOLD | approach path + programme | portal/sequence | clear width, egress, legibility |
| FORM_HEARTH | shared-use programme | protected communal court | shade, weather, acoustics, surveillance |
| RISE_SPIRAL | vertical circulation demand | spiral/ramped sequence | gradient, landings, travel distance |
| TRACE_FLOW | water/circulation network | channels, arcades, linear spaces | water balance, maintenance, slip risk |
| WEAVE_BAYS | repeated structural modules | interlocking bays/courts | load path, tolerance, fabrication |
| SPAN_CANOPY | public gathering area | roof/canopy | wind, drainage, structure, shade |

A grammar operation must emit a provenance record: input geometry, parameters, rule version, constraints evaluated, and resulting geometry hash.

### D. Tectonic grammar
Every visible architectural element must have an explicit role:
- load-bearing structure;
- enclosure/weather protection;
- solar or acoustic control;
- circulation or access;
- water management;
- service integration;
- repair/replacement;
- symbolic or interpretive expression.

A component may serve multiple roles, but each claimed role must be testable. Decorative stone cladding must not be represented as load-bearing masonry.

### E. Light and climate grammar
- Orient occupied spaces using local climate data and programme-specific requirements.
- Model annual daylight, glare, solar gain, shading, natural ventilation and outdoor thermal exposure.
- Use deep reveals, arcades, courtyards, screens, roof monitors and clerestories only where simulation and subsequent measurement justify them.
- Protect archives, galleries, laboratories, astronomical spaces and healthcare environments from inappropriate daylight, heat, humidity and vibration.
- Do not assume natural ventilation is safe or effective during every outdoor air-quality or weather condition.

### F. Material and time grammar
Each component references a material passport: geology/species/product, source, extraction or recovery, dimensions, test evidence, processing, transport, installation, fixings, inspection, repair, disassembly and reuse pathways.

Prefer reversible dry joints where structurally and technically appropriate. Use mortars, adhesives, anchors and sealants only with compatibility, durability and repairability evidence.

## 3. Parameterization

Parameters should be dimensionless or unit-bearing and bounded by project-specific constraints. Examples:
- courtyard aspect ratio;
- enclosure porosity;
- arcade depth / clear height;
- wall thickness / unsupported height;
- opening-to-wall ratio;
- structural bay span;
- route gradient and travel distance;
- daylight aperture / floor area;
- shading projection / window height;
- component mass and handling envelope;
- disassembly access clearance.

Do not publish universal “ideal” values without climate, programme, code, structure and material context.

## 4. Candidate generation and selection

Use a staged process:
1. Generate a diverse candidate set from each style family.
2. Reject only explicit hard-constraint violations, preserving failure records.
3. Run low-cost geometric and programme checks.
4. Run higher-fidelity daylight, thermal, wind, structural, acoustic, cost and lifecycle assessments.
5. Perform sensitivity and uncertainty analysis.
6. Present Pareto-efficient alternatives with understandable trade-offs.
7. Conduct participatory interpretation and design review.
8. Freeze selected geometry and assumptions before detailed engineering.

A single weighted score may be shown as a stakeholder-specific view, but never as the sole decision rule. Publish the weight set, normalization, sensitivity and rank reversals.

## 5. Semantic and cultural safeguards

- Attach symbolic meanings as **hypotheses**, with source, author, intended audience and confidence—not as immutable labels.
- Distinguish regional, linguistic, spiritual, historical and community-specific traditions.
- Do not extract sacred or restricted motifs into a generic pattern library.
- Obtain consent and agree attribution/benefit-sharing where community knowledge or cultural expression is used.
- Test interpretation with diverse participants; record disagreement rather than forcing consensus.
- Allow users to experience and navigate a building without understanding its symbolism.

## 6. Design grammar acceptance criteria

A grammar release is not qualified until:
- every operator has typed inputs/outputs and explicit preconditions;
- invalid geometry is rejected or flagged;
- outputs are deterministic for frozen inputs and seeds, or nondeterminism is documented;
- all generated candidates retain provenance;
- hard constraints are checked independently of objective scores;
- at least one counterexample exists for each rule family;
- architectural and cultural reviewers can override or reject generated outputs with recorded rationale;
- the grammar can reproduce a known reference configuration within stated geometric tolerances.
