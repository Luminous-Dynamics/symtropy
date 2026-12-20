# LITHOS — Executable Grammar Contract v0.2

## 1. Scope

This document defines the minimum contract for an architectural grammar transformation. It is a semantic and provenance contract, not a geometric kernel or a professional engineering approval.

A valid application must answer:

- What typed design objects did the rule consume?
- Which named input port received each object?
- Which version of the rule was applied?
- Which typed parameters were used?
- What typed object was produced?
- Which input and output artifacts are content-addressed?
- Which constraints were evaluated, by which method, against which assumptions?
- What evidence supports each qualification claim?

## 2. Domain model

The intended design record is a linked graph of immutable, versioned records:

1. **Intent** — institution, users, purpose, programme requirements, design priorities and explicit exclusions.
2. **Context** — survey, site boundary, topography, geology, hydrology, ecology, climate, heritage, land rights, cultural jurisdiction and uncertainty.
3. **Spatial programme** — rooms, occupancy, adjacency, access, public/private zoning, circulation and operational flows.
4. **Grammar application** — rule, named typed inputs, parameters, version, output and provenance.
5. **Geometry** — representation and coordinate reference, tolerance, units, topology and geometry digest.
6. **Tectonic assembly** — element role, load-path intent, connection, tolerance, fabrication, installation and replacement logic.
7. **Material passport** — source, identity, quantity, condition, test reports, processing, transport, emissions, fixings, inspection and end-of-life pathways.
8. **Analysis run** — engine, version, model digest, assumptions, boundary conditions, input data, run status, output digest and uncertainty.
9. **Evidence and decision** — claim, requirement, method, scope, result, reviewer, dissent, waiver and authorization.
10. **As-built and operation** — installed state, commissioning, measurements, maintenance, repair, replacement, adaptation and post-occupancy evidence.

A record must never silently mutate in place. Corrections and design changes create new versions with explicit links to superseded records.

### Candidate provenance chain

The candidate-level record explicitly lists its external `source_artifacts`. Each transformation input must exactly match either one of those source artifacts or an output produced by an earlier transformation in the candidate's ordered transformation list. Artifact ID, kind and content digest must all match.

The last transformation output must exactly equal the candidate artifact. An externally authored/imported candidate with no grammar transformations must list the candidate artifact itself as a source artifact. This preserves architect-led baselines without permitting an ungrounded candidate origin.

Candidate-level evidence must bind to the exact candidate artifact (ID, kind and digest), and its claim ID must be required by at least one declared constraint. Evidence about another model, candidate or superseded revision cannot qualify the current candidate. Component-level evidence will require an explicit component/assembly scope in a later schema version; it must not be silently promoted to candidate-level evidence.

## 3. Typed grammar operator contract

Each operator declares:

- stable operator identifier and version;
- named input ports and accepted domain types;
- named parameters and parameter types;
- output domain type;
- preconditions and postconditions;
- hard constraints that must be checked separately;
- provenance links to all parent artifacts;
- deterministic behavior for frozen inputs and toolchain, or a documented source of nondeterminism.

The first operator catalogue:

| Operator | Required typed input ports | Typed parameters | Output kind |
|---|---|---|---|
| ENCLOSE_RING | `gathering_field: CivicGatheringField` | `inner_radius_m: Length`, `outer_radius_m: Length` | CivicEnclosure |
| TERRACE_STRATA | `buildable_envelope: BuildableEnvelope` | `terrace_height_m: Length`, `slope_ratio: Dimensionless` | TerracedPlates |
| CARVE_THRESHOLD | `approach_path: ApproachPath`, `spatial_program: SpatialProgram` | `clear_width_m: Length` | ThresholdSequence |
| FORM_HEARTH | `spatial_program: SpatialProgram` | `court_width_m: Length` | Courtyard |
| RISE_SPIRAL | `vertical_demand: VerticalCirculationDemand` | `rise_height_m: Length`, `route_width_m: Length` | SpiralRoute |
| TRACE_FLOW | `water_network: WaterNetwork` | `channel_width_m: Length` | WaterAndCirculationSpace |
| WEAVE_BAYS | `structural_grid: StructuralGrid` | `bay_span_m: Length` | StructuralBayComposition |
| SPAN_CANOPY | `gathering_field: CivicGatheringField` | `clear_span_m: Length`, `roof_pitch_rad: Angle` | Canopy |

The listed values are required parameter names and types, not universal dimensional recommendations. Project-specific range checks belong to the applicable brief, jurisdiction, engineering analysis and material system. The grammar must not embed a supposedly universal accessible ramp gradient, structural span, wall thickness, or daylight ratio.

### Type rules

- All geometry-related quantities declare units.
- No implicit conversion between length, area, volume, angle, ratio, count and force is allowed.
- Non-finite values are rejected.
- Positive lengths are required for the parameters listed above.
- Every required input port must be supplied exactly once.
- Unknown ports, unknown parameters, type mismatches and unsupported operator versions are rejected.
- Inputs and outputs reference immutable artifacts by stable ID and content digest.
- A failed transformation is retained as a failed record; it is not silently discarded.

## 4. Preconditions, postconditions and independent constraints

A rule's local validation checks whether its typed inputs and parameters are well-formed. It does **not** prove that the produced geometry is structurally safe, accessible, code-compliant, weatherproof, culturally appropriate or buildable.

Qualification is a separate process.

Every requirement is explicitly classified as:

- **Hard** — violation blocks qualification.
- **Soft** — trade-off may be considered, with the trade-off visible and documented.

Every evidence-backed claim has one status:

- **PASS** — method completed and scoped evidence supports the declared claim.
- **FAIL** — method completed and evidence contradicts the claim.
- **UNKNOWN** — evidence is incomplete, uncertain or inconclusive.
- **NOT_RUN** — no qualifying evaluation has been performed.

Only PASS satisfies a hard requirement. FAIL rejects the candidate. UNKNOWN and NOT_RUN leave it unqualified. A high objective score cannot override this state machine.

Contradictory evidence is not averaged away: any scoped FAIL makes the claim fail pending a documented investigation and new evidence.

## 5. Provenance graph

A transformation record includes:

- application ID;
- operator ID and version;
- ordered/named input references;
- typed parameter values;
- output reference;
- generator/tool name and version;
- generator build or executable digest;
- relevant configuration and input-data digests;
- timestamp and author/agent identity where appropriate;
- validation records and diagnostics.

For every output, the provenance graph must support backward traversal to design intent, site/context data, source geometry, material identity and prior transformations.

Hashes establish byte-level identity, not truth. A digest does not prove that a survey is accurate, a stone is sound, a model is safe, or a cultural interpretation is legitimate.

## 6. Material and tectonic contract

Every principal component should be represented as an assembly, not merely a surface material label.

A material record should distinguish:

- geological/material identity and source;
- original, reclaimed or secondary status;
- dimensions, mass, orientation and condition;
- defects, discontinuities, grain/vein direction and test results;
- cut history and remaining usable geometry;
- structural, enclosure, thermal, acoustic, drainage or solar-control roles;
- connectors, mortar, anchors, sealants and compatibility;
- fabrication and transport;
- inspection, repair, replacement and disassembly sequence;
- end-of-life scenario and uncertainty.

A material passport is an information record. It is not, by itself, evidence of ethical extraction, structural suitability, low embodied carbon, or guaranteed future resale.

## 7. Interoperability strategy

Use explicit adapters:

- **IFC 4.3** for open exchange of building and infrastructure information.
- **IDS 1.0** for machine-readable IFC information-delivery requirements.
- **BCF or equivalent issue exchange** for review and coordination findings.
- **glTF** for lightweight visualization where appropriate.
- Specialist formats and APIs for structural, energy, daylight, acoustic, cost and lifecycle analysis.

Do not make IFC the internal grammar representation. IFC is an exchange model with established object and relationship semantics; LITHOS needs additional rule execution, provenance, geometric tests, uncertainty and evidence states.

IDS is useful for information requirements but is not a substitute for geometric or dynamic checks. buildingSMART's IDS documentation explicitly identifies geometry checks, externally referenced data and calculated/dynamic values as outside the first version's scope. LITHOS must therefore distinguish IDS validation from its own geometric, spatial and analytical checks.

## 8. Qualification output

Each candidate produces a report with:

- overall state: QUALIFIED, REJECTED or NOT_QUALIFIED;
- each hard and soft requirement;
- the supporting claim IDs and evidence IDs;
- missing, failed, unknown or stale evidence;
- waivers and their authorizations;
- model, rule, toolchain and dataset digests;
- unresolved risks and responsible reviewers.

A qualification report is a scoped decision record, not a legal certificate, engineering seal, construction permit or guarantee of future building performance.
