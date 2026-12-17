# Embodied Reality research programme

**Status:** research proposal and reference contract tool, v0.1. This increment does not contain an XR runtime, sensor frontend, renderer integration, or physical-device qualification.

## Objective

Develop a portable spatial substrate for desktop, XR, robotics, simulation and collaborative environments. The first integration is an evidence boundary between spatial observations and Symtropy's existing engine-independent geometry and physics stack.

The principle is: **a pose is not just a transform**. It must carry its frame, epoch, coordinate basis, scale, time domain, provenance, uncertainty semantics and source references. Downstream systems must be able to distinguish measured observations from authored, simulated and inferred state.

## Reuse existing Symtropy infrastructure

The public standalone repository already provides:
- engine-independent geometric transforms in symtropy-math;
- deterministic physics and replay in symtropy-physics;
- a permissive Bevy 0.19 integration in symtropy-bevy-core;
- robotics and safety contracts in symtropy-robotics-bridge-core.

This programme deliberately does not upgrade Bevy, alter workspace membership, add an OpenXR dependency, or create a second physics engine. Bevy remains a presentation client. Persistent spatial identity and evidence semantics must not depend on ECS entity IDs.

## Spatial observation contract v0.1

The reference envelope binds:
- schema, observation, producer and source-sequence identity;
- provenance: MEASURED, AUTHORED, SIMULATED or INFERRED;
- sensor/acquisition identity and calibration reference for measured inputs;
- parent/child frame IDs and frame epoch;
- explicit coordinate convention, metric scale and transform direction;
- source clock domain, capture time and a clock-mapping claim;
- translation, explicit XYZW quaternion and 6x6 covariance;
- covariance ordering and perturbation convention;
- tracking state and evidence references.

Admission states:
- **REJECTED:** malformed or internally inconsistent.
- **EVIDENCE_ONLY:** structurally valid but not eligible as a metric measured-observation candidate.
- **METRIC_OBSERVATION_CANDIDATE:** passes this preflight only.

No state grants action authority. The validator does not authenticate sensor bytes, device identity, calibration, clock-map signatures or source references; prove physical truth; localize; convert coordinate/covariance conventions; or authorize robot/XR actions.

Named coordinate conventions:
- ENU_RH: +X east, +Y north, +Z up.
- NED_RH: +X north, +Y east, +Z down.
- OPENCV_RH: +X image-right, +Y image-down, +Z optical-forward.
- BLENDER_RH: +X right, +Y up, +Z backward; camera viewing direction is -Z.
- UNITY_LH: +X right, +Y up, +Z forward.
- BEVY_RH: +X right, +Y up, +Z toward viewer; Bevy camera viewing direction is -Z.

The convention identifies the basis used to encode pose and covariance in the envelope. Native adapters must convert before serialization. v0.1 uses one basis and unit scale for the transform; differing native parent/child units are not represented.

The Python reference digest is a hash of sorted compact JSON under that implementation. It is not RFC 8785/JCS cross-language canonicalization or source authentication.

## Research and industry baseline (2026-12-17)

### OpenXR

Khronos published OpenXR 1.1.65 on 2026-10-16. Ratified additions include spatial object tracking, spatial mesh tracking, semantic door/window plane labels, spatial entity archetypes and a standardized detailed-hand-data permission string. Runtime support is optional: each device adapter must query extensions and permissions rather than assume them.

Source: https://github.com/KhronosGroup/OpenXR-Docs/blob/main/CHANGELOG.Docs.md

### Visual-inertial SLAM

The Hilti–Trimble SLAM Challenge 2026 emphasized dual-fisheye visual-inertial sensing and floor-plan-aware localization. The organizers report more than 1,800 submissions from 22 localization teams and 62 SLAM teams. The winning localization approach combined OKVIS2-X using both fisheye cameras, online extrinsic calibration and Z-FLoc floor-plan anchoring. The winning SLAM approach used spherical equal-area feature selection, point-and-line features and adaptive cross-camera loop closure.

Implication: prioritize explicit lens/rig geometry, spherical feature coverage, point+line tracking, observability-aware calibration, cross-camera loop closure and floor-plan disagreement detection. A floor plan is a prior, not ground truth; disagreement must not silently snap a trajectory.

Source: https://hilti-challenge.com/leaderboard-2026

### Calibration-free learned VIO

One-VIO (arXiv:2612.12068, 2026-12-07) proposes learned visual-inertial odometry that starts without intrinsics/extrinsics and estimates them online for arbitrary lens models. The paper states its code, lens prior, training renders and benchmark are forthcoming. Treat it as a replication target, not an available build dependency.

Source: https://arxiv.org/abs/2612.12068

## ERB benchmark lanes

Keep results separate and non-compensatory:
1. Spatial estimation: EuRoC, TUM-VI, LaMAR and Hilti 2026, each under its exact protocol and license.
2. Uncertainty/abstention: held-out 50/90/95% coverage, NEES/NIS with assumptions, NLL where justified, risk–coverage, false acceptance and out-of-distribution strata.
3. Runtime/rendering: application CPU/GPU p50/p95/p99/max, compositor misses, reprojection, thermals and energy per useful task. Measure motion-to-photon externally and by movement phase.
4. Human experience: comfort/cybersickness, presence, embodiment, workload, accessibility, task success and withdrawals separately.
5. Collaboration/trust: identity/frame consistency, duplicate/reordered events, reconnect/replay, conflict/revocation, cross-clock mismatch and unauthorized-mutation negatives.
6. Energy/thermal: physical system power and task quality at matched conditions.

Proposed research targets, not achieved results: at least 10% median ATE/RPE improvement over pinned baselines on three held-out sequences; no more than 5% regression on any critical sequence; nominal 90/95% uncertainty coverage statistically consistent with held-out truth; p99 application frame work within the selected display-mode budget; and 20% energy/task improvement only at matched task quality and measured comfort. Challenge-specific coverage gates must be honored without fabricating poses.

## Roadmap

- v0.1: strict observation contract, schema, semantic reference validator and adversarial fixtures.
- v0.2: coordinate/unit conversion and SE(3) covariance Jacobian/adjoint with independent oracle.
- v0.3: authenticated clock mapping, event-time ordering and bounded replay.
- v0.4: Bevy 0.19 presentation adapter; display prediction remains separate from authoritative simulation pose.
- v0.5: optional OpenXR capability adapter; explicit unsupported/unknown/permission-denied states.
- v0.6: real dataset baseline, sensor ingestion, calibrated uncertainty and degradation-aware estimation.
- v0.7: persistent shared identity with Mycelix-backed authority and cross-client conflict/replay/revocation tests.

See the contract and ERB protocol in this directory, and the executable reference tool under tools/embodied-reality-spatial-contract-bench.
