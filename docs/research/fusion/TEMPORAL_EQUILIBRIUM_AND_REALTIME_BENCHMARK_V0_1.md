# Temporal, physics-evolution and real-time equilibrium research track v0.1

**Date:** 2026-12-18  
**Status:** research design and frozen metrics; no FEC model has been trained by this repository.

## 1. Why another equilibrium network is the wrong next bet

Framewise prediction is a useful baseline, but plasma equilibrium is a time-evolving state. Current density diffuses resistively, coil and vessel currents evolve, and Thomson measurements arrive asynchronously. A model that maps each independent frame to a flux image ignores important state information and cannot distinguish a physically smooth trajectory from a sequence of individually plausible but inconsistent maps.

The December 11, 2026 paper *Learned Euler–Lagrange Equilibria Across Tokamaks* provides a particularly relevant competitor. It separates learned universal plasma quantities from machine geometry and formulates the problem as coupled equilibrium and current-diffusion Euler–Lagrange equations. It reports a Challenge 2 transfer ratio G=0.9223 and a tie for second place. Its method:
- uses machine-normalized physical quantities;
- predicts an initial toroidal-current-density profile;
- models resistive evolution of current density across the shot;
- precomputes and superposes coil vacuum flux;
- solves a free-boundary equilibrium frame by frame;
- uses shot-level plasma-centroid information and a pinned flux correction to stabilize the reconstruction;
- applies temporal smoothing to submitted maps and q95.

This is stronger prior art than a flat vector-to-image model. It also provides a direct research target: reconstruct the physical current profile and its evolution, then solve the equilibrium using a reusable machine-specific field operator.

Paper:
https://arxiv.org/abs/2612.19487

Important comparison rule: G is a transfer ratio, not an absolute MAST score. Our scoreboard must show absolute DIII-D and MAST composites and every score component. The FEC public leaderboard warns that ratio-only rankings can reward a weak source-machine denominator.

## 2. New operational reference: TCV real-time deployment

A June 8, 2026 TCV study reports a physics-informed branch/trunk neural operator deployed on the actual TCV plasma control system:
- model inference below 100 microseconds;
- a 10 kHz equilibrium/shape-control loop;
- approximately 10,000 TCV discharges in training;
- validation against LIUQE-RT and LIH offline and in real time;
- closed-loop software-in-the-loop tests using FGE.

This work uses magnetic measurements and a different device/task, so its accuracy cannot be compared numerically with the blind DIII-D-to-MAST FEC benchmark. It does establish an operational latency and deployment reference. We should distinguish an offline FEC reconstruction model from a real-time control observer, and eventually qualify both.

Paper:
https://arxiv.org/abs/2606.09487

Operational target ladder:
- research/offline model: optimize FEC generalization and physical validity first;
- fast observer: p99 inference latency <= 1 ms on a pinned commodity CPU as an initial target;
- stretch: p99 <= 100 microseconds for a fixed-grid observer, with a declared input set and hardware;
- real-time control qualification: closed-loop software/hardware-in-the-loop at 10 kHz with bounded worst-case latency and explicit fallback to a trusted solver.

The 100-microsecond target applies to inference, not dataset ingestion, model training, the complete free-boundary solver or a whole-plant digital twin.

## 3. Solver and profile-evolution prior art

The December 2025/January 2026 GSPulse work addresses a related but broader question: equilibrium trajectory optimization under dynamic effects such as plasma current flux consumption, induced vessel currents and voltage constraints. It is a trajectory planner rather than a framewise equilibrium predictor.

The Forward Grad–Shafranov Evolutive solver (FGE), published in 2026, is a nonlinear free-boundary solver with current-diffusion coupling, vessel/coil current evolution and linearization around an equilibrium for control-oriented state-space models. It is a credible independent solver comparator and a source of test cases, not a component we should reimplement from scratch.

Sources:
- GSPulse: https://doi.org/10.1088/1741-4326/ae203c
- FGE: https://doi.org/10.1088/1361-6587/ae56b7

A separate December 8, 2026 study on real-time virtual circuits for plasma shape control reinforces that real-time shape-control systems must account for equilibrium-dependent coil coupling and precompute controller-relevant linear maps.

Source:
https://doi.org/10.1088/1361-6587/aec7fc

## 4. Proposed architecture: two-time-scale physics-conditioned inference

### Static geometry layer

- Geometry schema and units are immutable per machine revision.
- Precompute external-coil Green functions once.
- Use finite-area rectangular coils where source geometry warrants it.
- Cache the response basis by geometry, solver version, grid and quadrature.
- Keep plasma-current and vessel-current fields separate from external coil flux.
- Never convert total kA-turn to per-turn current without an explicit allocation receipt.

### Dynamic shot-state layer

Use a causal state-space or operator model to estimate:
- toroidal current-density profile \(j_\phi(\rho,t)\);
- evolving resistive/current-diffusion parameters;
- pressure-gradient and \(FF'\) profiles only where the diagnostic evidence supports them;
- plasma centroid and its uncertainty;
- missing-signal and timebase masks.

A candidate approach is to learn a compact constitutive/profile evolution model while a deterministic solver owns machine geometry, Green functions, boundary conditions and equilibrium reconstruction. This mirrors the most promising part of the Euler–Lagrange transfer result.

### Equilibrium solver layer

At each requested EFIT time:
1. sample each diagnostic on its native clock;
2. apply official timestamp and channel corrections;
3. causally interpolate only inputs to the target time;
4. update the shot-state estimate from current history and Thomson measurements;
5. compute external vacuum flux from the cached response basis;
6. include validated plasma-current and passive-structure source terms;
7. solve or correct the free-boundary Grad–Shafranov equilibrium;
8. derive q95, betaN, LCFS and shape quantities from one consistent field;
9. propagate state, profile and model uncertainty;
10. abstain or fall back when the state is outside the calibrated domain.

No target EFIT map, target q95/betaN or future input may enter the prediction path.

## 5. Temporal benchmark protocol

Use the FEC shot as the statistical group. Never mix frames of one shot between train and test.

Freeze at least these evaluation modes:
- shot-held-out: unseen entire shots from the same device;
- contiguous time-block holdout: later portions of shots never used in fitting;
- transient holdout: ramps, fast current changes, shape transitions and diagnostic gaps;
- regime holdout: shape, density, current and elongation regimes excluded from training;
- cross-machine: train/calibrate on DIII-D; MAST remains a blind target domain.

Compare:
1. official framewise PCA/Ridge and neural baselines;
2. causal temporal state-space or sequence model without physics solver;
3. geometry-aware static vacuum prior + framewise plasma residual;
4. geometry-aware vacuum prior + causal current-diffusion model + GS solver;
5. external FGE / other trusted equilibrium solver where a compatible forward case can be constructed.

Do not use bidirectional smoothing or future frames in the causal/control score. Retrospective smoothing can be reported as a separate offline mode.

## 6. Required metrics

### FEC score integrity
- official composite S and all four components;
- absolute DIII-D and MAST score;
- per-shot distribution, not only pooled framewise averages;
- frame/shot missingness and failed derivations.

### Temporal integrity
- per-frame and per-shot \(\psi\) error;
- q95 and betaN error;
- LCFS Hausdorff distance and event-window boundary error;
- time derivative error and trajectory consistency;
- phase lag in milliseconds;
- transient peak error and recovery time;
- error at current ramps, profile changes and diagnostic dropout;
- long-horizon drift across the full shot.

### Physics integrity
- Grad–Shafranov residual against independently sourced \(p'\) and \(FF'\);
- divergence-free poloidal-field consistency;
- global plasma-current closure;
- coil/vessel current response consistency;
- conservation and boundary condition checks;
- disagreement against independent equilibrium solvers and diagnostics.

### Uncertainty and OOD
- shot-grouped simultaneous conformal coverage;
- interval width versus coverage;
- coverage by operating regime;
- OOD detection AUROC/AUPRC and false-abstention rate;
- error conditional on confidence;
- explicit MAST non-coverage claim unless MAST target labels become lawfully available for an independent evaluation.

### Runtime
- p50/p95/p99 latency, with warm-up and batch size disclosed;
- single-shot vs batched inference;
- CPU/GPU, core count, power and precision;
- worst-case latency under missing diagnostics;
- memory footprint of the geometry basis and shot state.

## 7. Target ladder

| Gate | Target | Status |
|---|---|---|
| T0 | Reproduce official framewise baseline and scorer controls | Not run here |
| T1 | Correctly reproduce a published FEC Final entry from pinned source/weights | Not run here |
| T2 | Causal temporal model improves held-out DIII-D per-shot metrics without future leakage | Proposed |
| T3 | MAST absolute score >= 0.90 while DIII-D absolute score >= 0.90 | Stretch research target, not achieved |
| T4 | 95% simultaneous shot coverage on independent same-domain evaluation with reported interval width | Proposed; requires enough calibration shots |
| T5 | GS residual agrees with a trusted independent solver on matched cases | Not run |
| T6 | p99 < 1 ms observer inference on pinned commodity CPU | Initial engineering target |
| T7 | p99 <= 100 microseconds for a fixed-grid inference path | Stretch, TCV reference |
| T8 | 10 kHz control-equivalent behavior in software/hardware-in-loop with safe fallback | Long-term qualification gate |

No target is met by the present crate. It contains numerical kernels, assurance contracts and calibration utilities, not a trained equilibrium model or control deployment.

## 8. Immediate work order

P0:
- preserve the corrected Wb/rad convention in all kernels and scorer adapters;
- validate exact FEC sample geometry arrays and input-current ordering from the six pinned Parquet objects;
- verify explicit current-allocation weights against authoritative machine data;
- establish an independent numerical field reference for representative DIII-D and MAST coil packs;
- keep AF2 unsupported until its exact coordinate mapping is established.

P1:
- acquire or reproduce the released Euler–Lagrange method as a comparator;
- build a causal current-diffusion baseline with only shot history and current diagnostics;
- use the geometry basis as the deterministic external-coil layer;
- add profile/trajectory residual metrics and shot-grouped uncertainty calibration;
- compare with FGE or another independent equilibrium solver.

P2:
- create a fast observer path with fixed-grid operator inference;
- measure p99 latency on pinned hardware;
- software-in-the-loop control-equivalence and fallback design;
- hardware/control-system integration only after physics and uncertainty gates pass.

## 9. Non-claims

No FEC data bytes have been ingested by this PR. No model has been trained, no FEC score or MAST transfer result has been achieved, no external solver comparison has been run, and no 10 kHz control loop has been implemented. The proposed architecture and targets are a research plan; they are not measured results.
