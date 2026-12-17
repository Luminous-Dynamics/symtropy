# Symtropy Asset Foundry v0.3

**Status:** Proposed engineering specification; implementation is partial and separately tracked.  
**Date:** 2026-12-16  
**Repository baseline:** the public main branch currently pins Bevy 0.19 in the root workspace.  
**Supersedes:** Symtropy_Public_Asset_Automation_Foundry_v0.2.md as the forward design.  
**Scope:** public Symtropy repository only. No claim is made about private workspace code.

## 1. Executive decision

Symtropy should build and own an asset-production system, but should not attempt to replace Blender, OpenUSD, glTF, MaterialX, meshoptimizer, or established renderers.

The owned product is the **asset compiler and its evidence model**:

- stable asset identity and typed representation relationships;
- immutable source custody, rights decisions, and transformation provenance;
- deterministic build planning and content-addressed caching;
- explicit visual, geometric, physical, runtime, and cinematic output profiles;
- independent qualification with hard failures and explicit abstention;
- reproducible packages and machine-readable build receipts.

The governing change is from *model export* to *evidence-qualified object compilation*.

A renderable mesh is not automatically a collision shape. A collision shape is not automatically a structurally valid finite-element mesh. A density field is not a mass. A source URL is not proof of redistribution rights. A successful export is not a quality qualification.

The system must preserve these distinctions.

## 2. Paradigm shift: one object, many qualified projections

An asset is a versioned logical object with a stable identity. It can have multiple representations, each with its own purpose, source, build recipe, validation results, and limitations.

| Representation | Primary consumer | Qualification required |
|---|---|---|
| Visual surface | Real-time renderer / cinematic renderer | normals, tangents, UVs, materials, silhouette, texture and shader budgets |
| LOD family | Runtime renderer | geometric error, silhouette error, transition stability, bounds |
| Collision | Physics runtime | watertightness where required, convexity or decomposition limits, contact fidelity |
| Mass properties | Rigid-body simulation | closed-volume validity, density source, volume, mass, COM, full inertia tensor |
| Structural model | FEM / structural simulation | element quality, units, material model, boundary-condition provenance |
| Thermal model | Thermal simulation | material conductivity/capacity, contact assumptions, mesh resolution |
| Electrical model | Circuit / field simulation | topology, units, conductor/material identity, connection semantics |
| Acoustic model | Acoustic simulation | frequency domain, material impedance, boundary and absorption assumptions |
| Kinematic / rig model | Animation / robotics | joint axes, limits, hierarchy, units, coordinate-frame contract |
| Semantic behavior | Game / world simulation | typed capability contract and explicit authority boundary |
| Cinematic package | Render farm / video pipeline | scene dependencies, color transforms, camera, frame range, render settings |
| Provenance package | Review / release / audit | source digests, license evidence, creators, transformations, review decisions |

**Important:** representations are related by identity, not by assuming they share topology or numerical fidelity. LOD simplification may alter visual geometry without changing the physical source. Collision decomposition may produce a different mesh. A structural discretization may be generated from CAD or dedicated simulation geometry rather than the final beauty mesh.

The asset identity links these objects; it does not erase their differences.

### 2.1 Representation graph

Representations form a directed, typed graph:

    source -> normalized scene -> visual mesh -> LOD family
    source -> qualified solid -> mass properties
    source -> collision derivation -> collision package
    source -> USD stage -> shot assembly -> EXR sequence -> editorial package

Every edge records:
- transform name and semantic version;
- exact toolchain fingerprint;
- normalized parameters and deterministic seed, if applicable;
- input and output digests;
- declared coordinate system and unit conversion;
- qualification profile and result;
- warnings, unsupported features, and human review decisions.

A representation must never inherit a stronger qualification than its inputs and transformation rules justify.

## 3. Asset identity and manifest contract

Use a human-readable manifest as the source-level contract, with strict typed parsing in Rust. JSON is the initial interchange format because it is widely supported and deterministic under the pinned serializer. YAML may be used for hand-authored drafts, but must normalize to the canonical typed form before hashing.

The initial manifest schema is symtropy.asset-manifest/1.

### 3.1 Required fields

- schema: exact schema identifier.
- asset_id: stable, lowercase namespaced identity; never derived from a mutable display name.
- display_name: human-readable name.
- source: source kind, media type, source digest, and origin reference.
- rights: license identifier, rights status, commercial-use, redistribution and modification permissions, attribution, and evidence digest.
- ai_provenance: explicit not_ai, known, or unknown state.
- recipe: compiler version, target profile, sorted parameters, sorted tool versions, input digests, and seed where relevant.
- representations: typed output intents and dependencies.
- review: qualification and human-review state. Missing review is not approval.

### 3.2 Example manifest

This is a schema illustration, not an approved real asset. Digest values below are illustrative only.

    {
      "schema": "symtropy.asset-manifest/1",
      "asset_id": "seedworks.infrastructure.water-pump.v001",
      "display_name": "Seedworks Water Pump",
      "source": {
        "kind": "procedural",
        "media_type": "application/vnd.blender",
        "digest_blake3": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "origin": "repo://symtropy/assets/source/seedworks/water-pump.blend"
      },
      "rights": {
        "status": "owned",
        "license_id": "Apache-2.0 OR MIT",
        "license_url": null,
        "redistribution_allowed": true,
        "modification_allowed": true,
        "commercial_use_allowed": true,
        "attribution": "Luminous Dynamics",
        "evidence_digest_blake3": "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"
      },
      "ai_provenance": {
        "state": "not_ai"
      },
      "recipe": {
        "compiler": "symtropy-assetc/0.1.0",
        "profile": "desktop-simulation",
        "seed": 184467,
        "inputs": {
          "source": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        },
        "parameters": {
          "meters_per_unit": "1",
          "lod_policy": "hero-prop-v1"
        },
        "tools": {
          "blender": "5.2.6",
          "gltfpack": "pinned-build-digest"
        }
      },
      "representations": [
        { "kind": "visual", "target": "gltf2-glb" },
        { "kind": "collision", "target": "convex-decomposition" },
        { "kind": "mass-properties", "target": "closed-solid-uniform-density" },
        { "kind": "cinematic", "target": "openusd-stage" }
      ],
      "review": {
        "rights": "approved",
        "art_direction": "pending",
        "technical": "pending",
        "physical": "pending"
      }
    }

A real manifest must use valid content digests produced by the tool, not hand-written placeholders. A pending review state cannot ship.

### 3.3 Identity rules

1. asset_id survives file renames and display-name changes.
2. Source content is immutable once ingested; corrections create a new source revision.
3. An output digest identifies bytes, not meaning. Semantic equivalence must be established separately.
4. Representation IDs include the asset ID, representation kind, and recipe fingerprint.
5. Two files with identical bytes may share a content-addressed blob while retaining distinct asset identities and rights.
6. License evidence is versioned and retained with the exact source revision; a webpage changing later must not rewrite historical evidence.

## 4. Rights, provenance and source custody

The existing CC0-first principle remains useful for third-party intake, but it must not be mistaken for a universal rights clearance.

### 4.1 Rights states

- OWNED: authored or commissioned with documented rights sufficient for the intended use.
- APPROVED_CC0: source is explicitly CC0, with evidence retained.
- APPROVED_ATTRIBUTION: allowed under a compatible license and attribution obligations are fully recorded.
- QUARANTINE_REVIEW: ambiguous, incomplete, or context-sensitive rights.
- REJECTED: prohibited or incompatible.

Only OWNED, APPROVED_CC0, and reviewed APPROVED_ATTRIBUTION assets may enter a production package. Commercial use, modification, and redistribution must each be explicitly permitted for the intended release. A status value is not itself evidence.

### 4.2 Minimum source evidence

Record:
- original source URL or internal authoring source;
- creator / publisher;
- license identifier and license URL;
- a local evidence snapshot and its digest;
- acquisition method and timestamp;
- original byte digest and byte length;
- source tool and version when known;
- explicit commercial-use, modification, redistribution, and attribution permissions/obligations;
- human reviewer and review date for ambiguous or restricted cases.

Do not scrape at scale where source terms, rate limits, or APIs do not allow it. “Free download” is not a rights category.

### 4.3 AI-assisted content

The asset record must distinguish:
- not_ai;
- known: generator/service, model/version where disclosed, output terms, source-input digests, prompt or job reference where lawful to retain, and human review;
- unknown: quarantined from production.

An AI tool's output terms do not clear rights in input images, scans, likenesses, trademarks, or cultural material. Preserve the generator's terms snapshot and the actual terms version used. Keep player-facing platform disclosure requirements as a release-time check, not a claim that a generated file is automatically rights-clear.

## 5. Rust-first compiler architecture

The authoritative orchestration, manifest model, dependency graph, build fingerprints, receipts, and policy gates live in Rust.

Blender's Python API is permitted as a bounded adapter for operations that require Blender data structures. It must receive a fully specified job and emit a structured result. It must not become a second authoritative registry or make unrecorded network calls.

### 5.1 Components

| Component | Responsibility | First implementation |
|---|---|---|
| Manifest model | Typed schema and validation | symtropy-assetc |
| Source vault | Immutable source blobs keyed by digest | local content-addressed store |
| Rights gate | License state and evidence checks | manifest validation + review state |
| Dependency planner | DAG, cache keys, invalidation | deterministic graph planner |
| Adapters | Blender, USD, glTF, texture and audio tools | subprocess contracts |
| Normalizer | units, axes, naming, transforms, material conventions | explicitly versioned adapters |
| Optimizer | geometry, texture, animation, instances, LOD | established tools first |
| Physics qualification | closed volume and mass properties | Rust symtropy-mesh kernel |
| Validator | independent technical and visual checks | fixture-driven gates |
| Receipt writer | outputs, hashes, toolchain, checks | deterministic receipt format |
| Runtime bridge | Bevy registry and typed load results | separate integration phase |

### 5.2 Build dependency graph

Build nodes are pure functions of:
- declared input digests;
- toolchain identities and executable digests;
- normalized parameters;
- target profile;
- explicit target/platform/render environment (including target triple and renderer where relevant);
- deterministic random seed;
- schema and transform versions.

The planner requires an explicit `target` environment value and fingerprints every declared environment entry. An adapter must run with a sanitized environment and declare every additional variable or host property that can affect its output. Until that isolation contract is implemented, a plan is not proof of runtime hermeticity.

A node is cacheable only when every dependency is known. A missing dependency, mutable URL, floating tool version, or unknown environment variable makes the node non-cacheable or blocks release.

The target compiler command model is:
- plan: print the DAG and predicted outputs without mutation;
- validate: validate manifest and source evidence;
- build: execute declared nodes;
- verify: recompute digests and check receipt correspondence;
- explain: report why a node was rebuilt or blocked.

**Implemented CLI subset:** `validate <manifest.json>` checks typed manifest structure and declared metadata, while `plan <build-graph.json>` validates and fingerprints a graph. Neither command reads source assets, executes transformations, checks source bytes against digests, or qualifies release. The illustrative [Seedworks graph](../../benchmarks/assets/fixtures/seedworks-build-graph.example.json) uses an all-zero placeholder content digest and placeholder tool identity; replace these with real content/tool identities before treating a plan as evidence.

Build planning and verification must work without network access. Network acquisition is a distinct, auditable command.

### 5.3 Determinism contract

Use three separate guarantees:

1. **Byte reproducibility:** same normalized inputs and pinned toolchain produce byte-identical non-render artifacts.
2. **Semantic reproducibility:** outputs may differ in container ordering or non-semantic metadata, but parsed geometry, materials, animation and declared numerical fields are equal within stated tolerances.
3. **Perceptual reproducibility:** renders are compared with fixed scene, camera, lighting, color transform and tolerance; pixel identity is not assumed across GPU vendors or driver versions.

Never claim global determinism for GPU rendering without an exact tested hardware/driver/toolchain scope.

Exclude wall-clock timestamps, absolute machine paths, nondeterministic iteration order, and unpinned environment state from canonical build inputs. Keep operational timestamps in an outer receipt envelope rather than in the content identity.

### 5.4 Failure semantics

The compiler returns explicit states:
- PASS;
- FAIL;
- BLOCKED;
- NOT_APPLICABLE;
- NOT_RUN;
- INCONCLUSIVE.

A skipped check is never a pass. A missing source or failed rights check blocks release. Unknown geometry is not silently replaced with a primitive. Missing physical data is not replaced with guessed density or unit mass.

## 6. Production tools and interchange standards

Use stable interchange standards and proven optimizers; reserve custom Rust code for the Symtropy-specific contract and evidence layer.

### 6.1 Authoring and interchange

- Blender 5.2 LTS: production baseline; pin exact patch, binary digest, Python environment, add-ons, and startup configuration. Blender 5.3 is a separate compatibility lane.
- OpenUSD: complex scene assembly, variants, layers, references, shots and high-end interchange. Avoid requiring USD for every small runtime prop.
- glTF 2.0 / GLB: real-time delivery baseline. Validate required extensions against the actual Bevy importer version.
- MaterialX: material graph interchange and reference look-development. It is not a promise that every graph node maps directly to Bevy.
- OpenColorIO / ACES: color management and rendering transforms.
- OpenEXR: scene-linear high-dynamic-range render sequences.
- OpenTimelineIO: editorial timeline interchange; media remains referenced rather than embedded.

### 6.2 Optimizers

Benchmark and use meshoptimizer / gltfpack for cache optimization, vertex-fetch reordering, quantization, simplification, instancing, and optional geometry compression. Symtropy should wrap these tools with typed profiles and receipts rather than reimplement their mature algorithms prematurely.

Texture targets should be profile-specific:
- desktop: GPU-native BC formats where supported;
- mobile: ASTC profiles chosen by hardware tier;
- cross-platform/web distribution: evaluate KTX2/Basis Universal and the exact runtime decoder path;
- high-dynamic-range: preserve suitable HDR encodings and validate the runtime format.

Texture compression is not a universal quality win. Record the codec, settings, color-space role, mip policy, and measured quality change.

### 6.3 Bevy version policy

The public root Cargo.toml currently pins Bevy 0.19. Keep that as the integration baseline for this programme. Bevy 0.20's improved BCn/ASTC compression and automatic mip generation make it an attractive migration target, but evaluate it in a dedicated compatibility branch with the same asset fixtures and benchmark scenes. Do not silently mix 0.20-only assets or extensions into the 0.19 production path.

## 7. Performance architecture

Performance means frame time, memory, load latency, streaming stability, storage and build throughput—not triangle count alone.

### 7.1 Geometry

- Preserve high-resolution source geometry separately from runtime LODs.
- Generate LODs from error budgets, not a fixed percentage alone.
- Validate silhouette deviation, surface distance, normal deviation, UV seam preservation and animation deformation.
- Optimize index order, vertex-fetch order, quantization and mesh compression.
- Use instancing for repeated geometry when material and transform semantics allow.
- Use meshlets only when a renderer consumes them and measured scenes benefit.
- Do not label a one-cluster prototype as Nanite, virtual geometry, or a production meshlet partitioner.

### 7.2 Texture and material

- Set explicit texture budgets by asset class and target tier.
- Generate complete mip chains and inspect aliasing, normal-map behavior, alpha edges and roughness response.
- Deduplicate identical textures and use texture arrays/atlases only where they reduce real binding or memory costs without harming streaming.
- Separate color textures from linear data textures.
- Record texel density and material-instance counts.
- Keep shader permutation counts bounded; bake unsupported node networks instead of emitting silent material fallbacks.

### 7.3 Runtime and streaming

- Measure cold and warm load time.
- Measure peak resident CPU and GPU memory, not just package size.
- Track draw calls, pipeline switches, shader compilation stutter, overdraw and transparent coverage.
- Test scene traversal and camera cuts, not a single static beauty frame.
- Keep a low-memory fallback profile with explicit visual tradeoffs.
- Use asynchronous loading and staged residency only with tested lifetime and cancellation behavior.

### 7.4 Cinematics

- Share source identity and representations with gameplay.
- Pin frame rate, color configuration, renderer version, camera, exposure, render samples and denoiser.
- Record render-farm hardware and driver information.
- Compare fixed-frame crops and sequence-level temporal metrics; a still-image metric cannot detect flicker or temporal instability.
- Preserve EXR masters and encode distribution copies separately.

## 8. Physical correctness contract

Physical properties are calculated from geometry and material evidence, not inferred from vertex attributes.

For a closed, consistently oriented triangle shell with uniform density:
- signed tetrahedral integration computes enclosed volume;
- first moments compute center of mass;
- second moments compute the full symmetric inertia tensor;
- global winding reversal is normalized only after manifold and orientation consistency checks;
- non-manifold, open, degenerate, self-intersecting, or unsupported multi-shell inputs fail qualification or return an explicitly labelled approximation.

The first implementation supports a single closed, connected, uniform-density shell. It does **not** claim volumetric multi-material support, hollow-shell semantics, or FEM qualification. Those require explicit conforming material-region geometry or a separate solver-backed representation.

Physical tests must include analytical primitives, translated and rotated fixtures, global winding reversal, invalid topology, and independent reference calculations.

## 9. Quality and release gates

Qualification is non-compensatory. A strong visual score cannot compensate for invalid physical properties or unverified rights.

| Gate | Minimum evidence | Hard failure examples |
|---|---|---|
| Rights | source, license, evidence digest, review state | unknown rights, missing attribution |
| Identity | stable ID, schema, source digest | duplicate ID, malformed digest |
| Geometry | finite coordinates, valid indices, topology report | NaN, out-of-range indices, invalid triangles |
| Visual | multi-light, multi-distance review; style review | missing maps, silhouette break, material mismatch |
| LOD | bounded silhouette/geometric error and no transition defects | hole, collapse, unacceptable popping |
| Runtime | target profile and measured budgets | target memory or frame-time exceeded |
| Physics | topology and analytical-oracle report | fake mass, open volume, invalid inertia |
| Reproducibility | repeated build receipts and digest comparison | unexplained output drift |
| Cinematic | fixed-frame and temporal review | flicker, color mismatch, missing frames |
| Semantics | capability schema and authority boundary | unapproved behavior or hidden side effects |

There is no aggregate release score. Report the vector of results and keep failures visible.

## 10. Benchmark programme

The benchmark suite is defined independently from the implementation. Each fixture has a license, known source hash, expected result, target hardware profile, and versioned scoring protocol.

Benchmark groups:
1. Geometry correctness: analytical solids, malformed topology, large-index and degenerate cases.
2. Physical fidelity: volume, mass, center of mass, full inertia tensor, coordinate invariance.
3. Optimization: triangle count, vertex count, mesh bytes, texture bytes, silhouette error, surface error, loading and rendering time.
4. Determinism: repeat builds, clean-machine builds, toolchain changes, platform changes.
5. Rights: missing source, changed license snapshot, unapproved AI provenance, attribution omission.
6. Runtime: cold/warm loading, p50/p95/p99 frame time, CPU/GPU memory, draw calls, streaming stalls.
7. Visual coherence: silhouette, palette, roughness/metallic response, scale consistency, biome identity, temporal stability.
8. Adversarial robustness: invalid indices, NaNs, zero-area triangles, non-manifold edges, missing textures, corrupted files, path traversal, oversized inputs, nondeterministic generators.

Use a frozen public fixture set and separately held-out challenge set. Any benchmark result must report dataset version, tool versions, hardware, driver, test count, failures, and raw artifacts.

## 11. Comparison with industry practice

The goal is not to claim that Symtropy replaces Unreal Nanite, Unity's asset import pipeline, Houdini procedural tools, or the USD ecosystem.

| Industry baseline | What it already does well | Symtropy's differentiated target |
|---|---|---|
| Blender | authoring, procedural geometry, animation, rendering | reproducible, rights-aware build contract across multiple targets |
| OpenUSD | layered scene composition and interchange | evidence-linked representation graph and qualified derived assets |
| glTF + gltfpack / meshoptimizer | efficient runtime asset layout and optimization | explicit profile selection, source lineage and qualification receipts |
| Unreal Nanite | virtualized high-detail rendering in its engine/runtime | cross-engine representations with physical and rights evidence; no claim of equivalent renderer performance |
| Unity import pipeline | broad editor/runtime import and platform processing | independent validation, immutable lineage and engine-neutral evidence |
| Bevy | composable Rust runtime, asset processing, renderer evolution | deeper content-addressed compiler and cross-domain physical qualification |

Symtropy should win on **trustworthiness, reproducibility, multi-representation correctness, and cross-domain reuse** first. It should compete on raw rendering performance only after controlled, matched benchmarks.

## 12. Implementation phases

### P0 — Correctness foundation
- fix index width and importer validation;
- implement closed-shell uniform-density mass properties;
- replace placeholder physical claims with explicit unqualified states;
- add analytic and negative-control fixtures.

### P1 — Asset compiler core
- typed manifest;
- rights and provenance validation;
- stable build fingerprints;
- deterministic plan and verify;
- content-addressed source/output receipts.

### P2 — Firstlight Seedworks slice
Produce a small, polished family:
- water pump;
- power junction;
- breaker and conduit;
- wetland vegetation and rocks;
- one modular commons structure;
- one workbench and tool set;
- one repair/aging state;
- one looping character animation.

At least one authored asset, one procedural family, one animated character, one physically qualified machine and one cinematic shot must share the same asset identity graph.

### P3 — Runtime and rendering profiles
- Bevy 0.19 integration first;
- dedicated Bevy 0.20 compatibility evaluation;
- collision and LOD ingestion;
- desktop, low-memory and cinematic profiles.

### P4 — Multi-physics representations
- explicit material-region geometry;
- structural and thermal adapters;
- acoustic and electrical representations;
- uncertainty and model adequacy metadata.

### P5 — Scale and ecosystem
- external creator intake;
- source connectors with rights-aware access;
- procedural biome grammars;
- shared art libraries;
- third-party benchmark submissions.

## 13. Definition of done

A vertical slice is complete only when:
1. its source files and licenses are traceable;
2. two clean builds produce matching declared digests under the pinned toolchain;
3. every output links to its source and recipe;
4. geometry and runtime profiles pass their relevant tests;
5. physical properties are either qualified or explicitly absent;
6. the Bevy scene loads and renders on the declared hardware tier;
7. a cinematic shot can be rendered from the same asset identities;
8. negative controls demonstrate that invalid inputs are rejected;
9. no skipped, queued, or unrun check is represented as a pass.

**Current maturity:** this document is a specification. The separate Rust crate and mesh-physics changes are initial implementation work, not a completed production Foundry.


## 14. Current implementation inventory

The first public implementation slice in the v0.3 engineering branch covers only the correctness foundation:

**Implemented in source:**
- `symtropy-assetc` typed manifest parsing, strict unknown-field rejection, fail-closed rights/AI-provenance states, explicit commercial-use permission, CC0 identifier consistency, standard BLAKE3 source digests, canonical manifest fingerprints, recipe fingerprints, and declared review-state checks.
- `symtropy-assetc` deterministic build-DAG planning: validates dependencies/cycles, topologically orders nodes, fingerprints source digests, tools, parameters and declared execution environment, creates transitive fingerprints and marks nondeterministic descendants non-cacheable. The graph contract is published as `docs/schemas/asset-build-graph-v1.schema.json`.
- `symtropy-assetc validate` and `symtropy-assetc plan` CLI commands. Both explicitly report transformation execution and release qualification as `NOT_RUN`.
- `symtropy-mesh` checked 32-bit indices, finite attribute and triangle validation, single preview-cluster bounds, and whole-shell uniform-density tetrahedral integration for volume, center of mass, and the full central inertia tensor.
- Scale-relative positive-semidefinite checks for the resulting inertia tensor.
- Analytical tetrahedron and unit-cube oracle tests, translation invariance, global winding reversal, open-shell rejection, density rejection, and importer index-width tests.
- A dedicated CI test step for `symtropy-assetc` and `symtropy-mesh`.

**Explicitly not implemented by this slice:**
- Blender, OpenUSD, glTF, MaterialX, texture, animation, or audio transformation adapters. The build graph is a planner only; no tool execution or artifact cache exists yet.
- Verification that a source file's bytes match its manifest digest; the digest primitive exists, but source-vault acquisition and verification do not.
- Immutable source storage, append-only provenance events, a rights evidence snapshot service, or signed release receipts.
- Production meshlet partitioning, virtual geometry, LOD generation, mesh optimization, collision decomposition, or Bevy asset-registry loading.
- Geometric self-intersection detection. Mass-property output currently records `self_intersection_check = NOT_RUN` and is therefore provisional rather than release-qualified.
- Nested cavities, multiple disconnected shells, variable-density composites, structural/FEM, thermal, electrical, acoustic, or kinematic qualification.
- Visual art-direction review, runtime profiling, renderer integration, cinematic rendering, or measured performance claims.

A passing manifest validation is not a passing asset build. A computed mass-property integral is not a full physical qualification. A compile or test result must be tied to its exact commit and environment before it can be used as release evidence.


## 15. Toolchain and SOTA decisions checked on 2026-12-16

The production system must treat tool versions as inputs to the build graph, not as permanent architecture decisions.

### Blender and captured environments

Blender 5.2 LTS is the conservative, two-year-supported production baseline; the 5.2.6 maintenance build was released on December 16, 2026. Pin the exact selected patch release, installer/binary digest, add-ons, and Python environment before production use. Keep Blender 5.3 in a separate compatibility lane. Blender 5.3 adds native Gaussian-splat import from PLY/SPZ, Geometry Nodes integration, relighting/rendering support, and initial OpenTimelineIO support in the Video Sequencer.

This creates a new source class: captured radiance/splat data. Do not automatically convert every Gaussian-splat scene into a triangle mesh. Preserve the original capture and its alignment, capture coverage, reconstruction/registration parameters, and source digest. Derive a mesh, point cloud, surfel set, or runtime-specific representation only when the target requires it, and record the measured fidelity loss.

### Bevy and the rendering baseline

Bevy 0.20.1 is now the available upgrade target. Its 0.20 line improves texture compression with BCn/ASTC paths and automatic mipmap generation, while preserving UASTC/Basis Universal for cross-platform distribution. The existing public workspace remains pinned to Bevy 0.19. Keep 0.19 as the first integration target; benchmark the same fixtures in a separate 0.20.1 lane before proposing a migration.

Texture decisions must be measured by semantic texture class, visual error, GPU-native format, memory footprint and target hardware. A compressed file is not automatically a smaller resident texture, and one codec should not be applied to color, normal, HDR and scalar data indiscriminately.

### MaterialX as a material-semantics contract

MaterialX 1.39.6 now documents formal mathematical foundations for its physically based BSDF, EDF and VDF nodes, with updates to OpenPBR and color-interoperability conventions. Symtropy should preserve material semantics and units in a typed material description, then derive MaterialX, Blender and Bevy-facing implementations. The qualification target is not merely “the shader compiled”; it is agreement on declared inputs, color spaces, energy behavior and reference renders within a stated tolerance.

### OpenUSD input security

OpenUSD 26.11 changed default handling for very old USDC binary files: files older than the supported baseline are rejected by default, with an update utility provided for migration. Do not weaken that security behavior merely to accept legacy assets. Treat USD, Blender, texture, image, video and archive parsing as untrusted-input boundaries:
- isolate decoders/converters in a process or container with CPU, memory, file-size and wall-time limits;
- disable network access during deterministic builds;
- restrict filesystem access to declared inputs and outputs;
- reject path traversal, symlink escape and undeclared external references;
- preserve parser version and security policy in the build receipt;
- quarantine corrupt, oversized, unsupported or version-obsolete source files.

### Nanite and fair industry comparisons

Unreal Nanite is an engine-integrated virtualized-geometry system with its own internal representation and renderer. It is a reference for high-detail rendering and high object counts, not a feature Symtropy should claim to reproduce by adding a meshlet struct.

Benchmark it as an engine-side challenger only when the same source asset, scene, camera path, screen-space quality target, lighting and hardware class can be compared. Publish renderer-specific constraints and fallback behavior. Symtropy's nearer-term competitive differentiation remains engine-neutral provenance, representation correctness, reproducibility, physically qualified source geometry and portable asset build receipts.

### What this changes in the architecture

The canonical object model must not assume that an asset is always a mesh. At minimum, source and derived representations should be able to express:
- polygon meshes and CAD/B-rep solids;
- point clouds and photogrammetry;
- Gaussian splats / captured radiance;
- signed-distance and voxel/volume representations;
- images, texture maps, material graphs and animation;
- physical, kinematic and semantic metadata.

A target profile chooses the suitable representation. The compiler records every lossy conversion and its validation result. This prevents an attractive but lossy game mesh from silently becoming the source of truth for engineering simulation.
