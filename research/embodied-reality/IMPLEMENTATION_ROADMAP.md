# Embodied Reality implementation roadmap

## v0.1 — current proposal
Strict spatial observation envelope, JSON Schema, dependency-free Python semantic reference, synthetic positive/negative fixtures, ERB benchmark protocol. No Cargo changes or runtime dependency.

## v0.2 — Rust semantic core
Port validator into a small permissively licensed Rust core. Require exact parity with the Python reference and independent fixtures. Add basis and metric-scale conversion with explicit handedness handling; add SE(3) covariance Jacobian/adjoint transformations after perturbation convention is frozen.

## v0.3 — frames and time
Versioned frame tree with branch-scoped epochs; clock-domain mappings with bounded uncertainty; event-time ordering; deterministic delayed observation replay and bounded fixed-lag implementation checked against full-history oracle.

## v0.4 — Bevy presentation
Bevy 0.19 adapter consuming validated spatial snapshots. Persistent object IDs independent of ECS entity IDs. Separate simulation pose, render-predicted pose and late-latched presentation pose.

## v0.5 — XR capability adapter
Optional OpenXR adapter after selecting an actual runtime/device target. Capability negotiation must distinguish unknown, unsupported, permission-required, available and runtime failure. No assumed extension availability.

## v0.6 — perception and VIO
Integrate real sensor data only after source rights and calibration are pinned. Reproduce a public VIO baseline, then measure any feature frontend, calibration and adaptive-degradation work under ERB.

## v0.7 — federation and authority
Mycelix-backed identity/consent and object mutation authority. Transport and app-container visibility never grant object authority. Add conflict, revocation, replay and cross-operator tests.

## Exit gates
No production claim until Rust builds/tests/Clippy pass at exact head, one named headset/runtime path is exercised, physical timing/tracking measurements are instrumented, and human-factors work is conducted with appropriate review. No PR is considered qualified from queued or skipped CI.
