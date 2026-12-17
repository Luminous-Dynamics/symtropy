# Symtropy temporal evidence — Bevy integration plan v0.1

**Status:** design contract only. No Bevy render node, G-buffer, motion-vector pass, or GPU execution is implemented by this document.

## Existing repository seams

The current `symtropy-render-bridge` is a Bevy-facing bridge from `symtropy-physics` to Bevy transforms. Its public 3D/4D projector and physics-sync APIs do not currently expose all temporal evidence needed by the new crate:

- a persistent object/surface identity with generation semantics;
- canonical surface point/chart anchor;
- previous-to-current or current-to-previous per-pixel motion in a declared unit;
- previous/current depth in a declared camera-space convention;
- stable world-space normal;
- material, illumination and exposure revisions;
- per-contributor alpha semantics and linear premultiplied color;
- a per-pixel ordered contributor list for independently moving transparent layers.

The 4D projector's slice-distance alpha is a useful test input for coverage variation, but it is not by itself a transparency layer buffer or a temporal correspondence record.

The render-contract PR remains engine-neutral; the render-evidence PR owns execution receipts, artifacts and paired-comparison analysis. This plan adds no competing profile, receipt or render graph.

## Integration layers

### 1. Entity/surface identity extraction

For each renderable entity, derive a persistent temporal key from an explicitly owned object ID, generation, surface ID and surface generation. Bevy entity indices alone are not a sufficient cross-run or lifecycle identity. Entity despawn/reuse increments generation. Material or mesh replacement increments the corresponding revision.

For skinned/deforming meshes, entity identity alone does not identify a surface point. The adapter must emit a canonical primitive/triangle or chart address plus barycentric/chart coordinates, or a separately qualified surface-map anchor. Unknown topology mapping rejects history.

### 2. Motion extraction

The render bridge may provide previous/current transforms for rigid physics-driven entities. That is only the rigid-object case. A production adapter still needs:

- camera previous/current matrices and reset epoch;
- previous/current object and skinning transforms;
- current-to-previous screen motion in an explicit unit and jitter convention;
- per-contributor validity/occlusion status;
- canonical-point residual after reprojection.

Motion should be computed at the render extraction stage from exactly the transforms used to generate the current and previous render. Physics tick motion and rendered motion may differ under interpolation, camera shake, TAA jitter and frame pacing; do not substitute physics velocity for the renderer's actual reprojection.

### 3. Current-frame geometry and color

Within Bevy's existing render graph, add a narrowly scoped evidence pass only after the required depth, normal, motion, identity and material inputs are known. Use the existing render-graph ownership; do not create a second wgpu device, renderer, queue, or graph.

The opaque fast path may continue to use the current dominant G-buffer contributor. Additional contributors are emitted only for selected ambiguity pixels/tiles. Transparent contributors require per-layer scene-linear premultiplied color/alpha, depth and independent motion. Refraction and participating media must be marked unsupported in this first alpha-over path.

### 4. Sparse multimodal storage

The reference Rust set allows at most 16 hypotheses for a sample. The initial GPU strategy should keep the dominant surface in existing G-buffer storage and append additional candidates only to tile-local sparse lists.

The current budget estimator assumes the CPU reference record layout (56 bytes/hypothesis), 4-byte pixel index and one-bit ambiguity mask. It is **not a GPU byte-layout estimate**. A WGSL-compatible record will likely use a different packed representation and must be measured with actual offsets, alignment, index/offset storage, counters and scan scratch.

Required behaviors:

- a pixel/record count is known before reading entries;
- every candidate retains its surface identity and generation;
- equal identities may carry multiple modes; distinct identities are never averaged together;
- overflow is explicit and counted;
- the current path falls back to the validated dominant surface or current-only output on overflow;
- no uninitialized or stale entries can be read;
- capacity and tile allocation are deterministic or explicitly recorded if scheduling order affects layout.

### 5. Evidence-to-history sequence

For each current contributor:

1. Find historical candidates at its own current-to-previous motion address.
2. Match persistent surface identity/generation and canonical point.
3. Validate camera epoch, chart revision, depth, world normal, material/illumination/exposure revision, alpha semantics and history age.
4. Evaluate the calibrated motion residual score.
5. If multimodal, evaluate the mixture score and the posterior for the expected surface identity separately.
6. Compute first-order or selectively activated second-order radiance moments.
7. Incorporate current/history observation noise cross-covariance.
8. Reuse only that contributor's own history; otherwise use current radiance.
9. Composite contributors in deterministic depth/order sequence.

The statistical crate returns decisions and coefficients. It does not fetch GPU history or authorize identity.

## Bevy implementation order

1. **CPU-only adapter fixture:** construct deterministic current/previous object and camera transforms and compare screen/canonical point motion to analytic ground truth.
2. **Rigid-object validation pass:** one opaque surface per pixel; write identity, motion, depth and world normal; compare GPU capture against CPU oracle.
3. **Temporal evidence capture only:** gather residuals and covariance calibration samples with reuse disabled.
4. **Offline weighting:** score the captured samples with fixed, first-order joint, second-order, and conformal variants. Confirm scene-disjoint calibration.
5. **Single-layer reuse:** enable the selected model on opaque rigid objects.
6. **Sparse second-layer path:** add only a synthetic translucent plane with independent motion.
7. **Mode stress:** two moving planes crossing, repeated texture, and a disocclusion midpoint that belongs to neither surface.
8. **Tile-local capacity:** measure append/compact/score p50/p95/p99 and explicit overflow.
9. **Real scenes:** hair, foliage, particles, water/glass (alpha-over only), 4D slicing and physically interpolated scenes.

Do not combine this work with a Bevy version upgrade. Pin the renderer version being qualified, then test a Bevy upgrade as a separate branch/PR using the existing render-contract capability profile.

## Evidence required before enabling by default

- Rust crate tests pass in CI.
- WGSL/Naga compilation passes for every target backend.
- GPU/CPU oracle parity is within an explicitly defined floating-point tolerance.
- Zero wrong-surface history acceptance on labelled gold controls.
- Disjoint sequence-level motion calibration and score calibration.
- A/B captures on the same frozen benchmark sequences.
- Per-scene image quality, ghost area-time, disocclusion recovery and false accept/reject rates.
- VRAM bytes, memory traffic, p50/p95/p99 GPU and CPU time, and energy/frame.
- Effective DLSS/FSR/XeSS implementation and SDK/driver versions recorded for each hardware-supported comparison.

## Stop conditions

Do not enable this path by default if the Bevy adapter cannot provide canonical point correspondence, if current/history noise covariance cannot be estimated with adequate stability, if sparse storage loses the quality benefit to memory bandwidth, or if simple per-pixel reactive rejection/depth reprojection is as good at lower cost.

A missing measurement is `not measured`, not a pass.


## RTX 2070 / Linux Vulkan DLSS evaluation

NVIDIA's official DLSS guide documents Linux NGX loading and Vulkan integration. Streamline's programming guide remains Windows-oriented; on Linux, investigate direct NGX rather than using Streamline as a presumed dependency.

DLSS 4.5 Super Resolution is supported on all GeForce RTX GPUs. The RTX 20/30-series lacks native FP8 acceleration, so Model M/L can impose a larger performance penalty; keep Model K as a distinct first-generation transformer baseline. Query NGX and record which model/preset is actually selected on Linux—do not infer it from the driver or intended configuration. DLSS Frame Generation is a separate benchmark and not part of this SR lane.

For AMD, FSR Upscaling 4.1.2's ML path requires supported AMD hardware; an RTX 2070 uses the analytical FSR 3.1.6 path, which must be labelled as such. If an AMD ML FSR comparison is needed, run the same frozen sequences on an eligible AMD GPU and record the runtime-selected effect version.
