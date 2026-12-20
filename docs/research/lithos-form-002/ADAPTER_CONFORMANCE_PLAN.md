# LITHOS — Geometry and Open-BIM Adapter Conformance Plan

**Programme:** ADAPTER-001  
**Status:** research and qualification plan  
**Version:** 0.1.0

## 1. Purpose

LITHOS must be able to use specialist geometry, BIM and analysis systems without making their internal representations the source of architectural meaning or qualification policy.

The core domain model owns requirements, grammar applications, provenance, materials, evidence states and candidate decisions. Specialist adapters own translating to and from their supported engineering representations.

## 2. Proposed boundaries

### GeometryKernelAdapter

Responsibilities:
- receive a typed generation request and explicit units/tolerances;
- generate or transform geometric representations;
- report topology and geometric validity separately;
- preserve source artifact references and transformation parameters;
- return an immutable artifact reference, backend/version/build identity and diagnostics.

It must not claim structural adequacy, code compliance, buildability or environmental performance.

### OpenBimAdapter

Responsibilities:
- import and export the supported IFC schema subset;
- preserve stable element identities and relationships where the format permits;
- map LITHOS semantic references to IFC entities/properties/classifications;
- run supported IDS checks;
- report unsupported entities, properties, geometry and lossy conversions explicitly.

It must not silently discard information or equate an IDS pass with geometric or code compliance.

### AnalysisAdapter

Responsibilities:
- bind a frozen candidate and external assumptions to a specific solver/version;
- record weather, schedules, boundary conditions, material properties, model fidelity and calibration;
- return scoped claims, result digests, uncertainty and diagnostics;
- distinguish completed, failed, inconclusive and not-run analyses.

A solver output is a model result, not a measured physical outcome.

### MaterialCatalogAdapter

Responsibilities:
- query available geological or reclaimed components;
- return source, geometry, condition, testing, quantity, location, processing and environmental evidence;
- record stock freshness and reservation state;
- distinguish verified records from supplier assertions and inferred values.

A material record does not establish ethical sourcing or structural suitability without relevant evidence.

### FabricationAdapter

Responsibilities:
- translate qualified component geometry into a fabrication package;
- check machine/process envelope, cut feasibility, stock utilization and tolerances;
- record machine, tool, operator, file digest, calibration and job output;
- capture actual as-fabricated dimensions and deviations.

A successfully generated toolpath is not proof of acceptable finished work.

## 3. Shared adapter result envelope

Every adapter result should carry:

- stable result ID;
- adapter name, version and build digest;
- input artifact IDs and content digests;
- rule/model/configuration versions;
- explicit units and coordinate reference;
- assumptions and exclusions;
- method and software settings;
- result artifact digest(s);
- diagnostics and unsupported-feature list;
- status: PASS, FAIL, UNKNOWN or NOT_RUN as applicable;
- timestamp and provenance links.

Adapters must be deterministic for frozen inputs where technically feasible. If a solver is stochastic or parallel numerical variation is expected, record the seed, execution environment and declared numerical tolerance rather than manufacturing byte-identical claims.

## 4. Conformance layers

| Layer | Test | Failure behavior |
|---|---|---|
| Contract | Required fields, schema versions, units, IDs and digests | Reject malformed result |
| Round trip | Import/export and identity/relationship preservation | Report loss explicitly; never silently pass |
| Geometry | Topology, tolerance, degeneracy, unit and coordinate tests | Reject or mark unqualified |
| Information | IFC entities, property sets, classifications and IDS requirements | Report unsupported requirements |
| Analysis | Frozen inputs, solver settings, reproducibility and sensitivity | Mark unknown or not-run when incomplete |
| Materials | Provenance, condition, tests, quantities and stock freshness | Exclude or downgrade unsupported claims |
| Fabrication | Machine limits, toolpath, tolerance and as-built measurement | No fabrication qualification without measured verification |
| Lifecycle | Inspectability, repair, disassembly and destination | Record unresolved end-of-life paths |

## 4A. Independent B-rep conformance

Use B-rep Conformance 3.1.0 (5,217 shared cases; strict 1e-7 mm kernel tolerance) as an external baseline. The full suite and LITHOS application fixtures must be reported separately. Each backend adapter declares its support surface and returns UNSUPPORTED for capabilities it does not implement; unsupported cases are not passes.

The external leaderboard snapshot dated 2026-12-20 is recorded in [GEOMETRY_ADAPTER_CONFORMANCE_v0.2.md](GEOMETRY_ADAPTER_CONFORMANCE_v0.2.md). It includes `cadr` 0.6.5 as an untested Rust-native candidate, but the suite's `cadrs` 0.2.12 result belongs to a different project. Do not transfer that score to `cadr`.

The suite's strict tolerance is a kernel numerical comparison only. Scan registration, source uncertainty, cutting, connection and installation tolerances remain independent and use-specific.

## 5. Minimum Great Archive integration spike

Do not begin with a complete building. Use one controlled fragment with:
- one simple room or courtyard volume;
- one curved or vaulted surface;
- one stone component with scanned geometry;
- one mechanical joint and one mortar-based joint as distinct assemblies;
- one IFC exchange model with spaces, components, materials and classifications;
- one IDS information requirement set;
- one daylight aperture and shading geometry;
- one evidence record for each import, export, geometry and analysis operation.

Compare the round-trip against an independent reference implementation. Record all differences, not only those that pass.

## 5A. Independent B-rep benchmark requirement

The detailed LITHOS requirements and current external comparison are recorded in [GEOMETRY_ADAPTER_CONFORMANCE_v0.2.md](GEOMETRY_ADAPTER_CONFORMANCE_v0.2.md). The initial external baseline is B-rep Conformance 3.1.0 (5,217 cases, 1e-7 mm strict kernel tolerance). Do not report a LITHOS backend as conformant until the adapter has been run against the pinned suite version and its support declaration/review is complete.

## 6. Adoption gates

A backend is eligible for experimental use only when:

1. its license and dependency tree have been reviewed;
2. its supported feature set and known limitations are documented;
3. a fixed version is pinned;
4. the conformance corpus is available in the public repository;
5. positive and negative fixtures are tested;
6. failures and unsupported capabilities are explicit;
7. performance and numerical behavior are measured;
8. an independent comparison backend is used for high-consequence geometry or exchange claims.

A backend is not promoted into a qualified workflow merely because it compiles or imports a demonstration model.

## 7. Integration priority

1. Freeze LITHOS core domain semantics and evidence envelope.
2. Implement pure-data fixture adapters and round-trip tests.
3. Evaluate IFCR against IFC/IDS official and real-world files.
4. Evaluate CADR against architecture-specific B-rep fixtures and a mature reference kernel.
5. Evaluate analysis adapters to existing EnergyPlus/OpenStudio and Radiance/Honeybee workflows.
6. Add material scanning and reclaimed-stock adapters after record quality and measurement provenance are defined.
7. Add fabrication only after a real process and operator are available.

## 8. Explicit non-goals

- Replacing all of IFC or BIM.
- Building an unqualified general-purpose CAD kernel.
- Treating one geometry representation as authoritative for every discipline.
- Making a single optimizer responsible for engineering approvals.
- Treating a vendor's feature checklist as independent validation.
- Allowing analysis adapters to self-authorize a candidate.

The system is successful when independently maintained tools can contribute evidence to the same architectural candidate without erasing meaning, provenance, uncertainty or professional responsibility.
