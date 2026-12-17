# Industry and SOTA baseline — 2026-12-17

## Standards and runtime

OpenXR 1.1.65 (2026-10-16) includes ratified spatial object tracking, spatial mesh tracking, semantic door/window plane labels, spatial entity archetypes and additional spatial permission capabilities. Ratification does not guarantee a particular runtime implements an extension. Query capabilities and permissions at runtime; keep unsupported, unknown and permission-denied distinct.

Source: https://github.com/KhronosGroup/OpenXR-Docs/blob/main/CHANGELOG.Docs.md

The standalone Symtropy repository inspected for this integration uses Bevy 0.19 in the root manifest and related bridge crates. Do not introduce a Bevy upgrade or OpenXR dependency as part of this contract proposal.

## Visual-inertial SLAM

The Hilti–Trimble SLAM Challenge 2026 reports >1,800 submissions, 22 localization teams and 62 SLAM teams. Its localization leader combined OKVIS2-X, both fisheye cameras, online extrinsic calibration and Z-FLoc floor-plan anchoring. Its SLAM leader used spherical equal-area feature selection, point/line features and adaptive cross-camera loop closure.

Research implications:
- model the lens/rig geometry rather than assume pinhole images;
- balance features over solid angle, not only pixel area;
- investigate point and line features;
- make cross-camera loop closure adaptive and testable;
- treat floor plans as uncertain priors and preserve disagreements.

Source: https://hilti-challenge.com/leaderboard-2026

## Calibration-free learned VIO

One-VIO (arXiv:2612.12068, 2026-12-07) investigates learned VIO for arbitrary lenses without supplied intrinsics/extrinsics, estimating calibration online. The paper describes code, lens prior and benchmark as forthcoming. It is a replication target, not an available dependency.

Source: https://arxiv.org/abs/2612.12068

## Positioning

The first defensible differentiator is not higher visual fidelity or lower latency—we have no matched device measurements. It is an engine-independent observation/evidence boundary that preserves provenance, coordinate frame, scale, clock domain and covariance semantics, with fail-closed preflight. This is an infrastructure contribution, not a claim to have built a production XR runtime or a state-of-the-art VIO estimator.
