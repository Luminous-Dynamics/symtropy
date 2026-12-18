# December 2026 fusion-equilibrium frontier: competitive assessment and research differentiation

**Research cut-off:** 2026-12-18  
**Scope:** equilibrium inference without magnetic diagnostics, physics-based solvers, real-time control and assurance.

## 1. The most relevant new FEC competitor

On December 11, 2026, Lyra Zhornyak and M. Ani Hsieh published *Learned Euler–Lagrange Equilibria Across Tokamaks* (arXiv:2612.19487).

It is the most important recent competitor to inspect because it targets the exact cross-machine FEC challenge:
- It reports transfer ratio G=0.9223 and a tie for second place in Challenge 2.
- It splits the problem into equilibrium reconstruction and resistive current-diffusion evolution.
- It learns an initial plasma-current-density profile using machine-normalized quantities.
- It estimates a current-diffusion correction using a reduced flux-surface-averaged Ohm's-law model.
- It precomputes and superposes coil vacuum flux, then performs a free-boundary equilibrium solve.
- Machine geometry is kept out of the learned components, with geometry-specific effects handled by the physics solver.
- It identifies the equilibrium and current-diffusion problems as coupled and notes that a unified end-to-end solution remains future work.

Source:
https://arxiv.org/abs/2612.19487

The paper's reported G value must not be compared to an absolute MAST score. Our benchmark should retain DIII-D and MAST absolute composites and their component scores. The challenge history shows that transfer ratios can be misleading when their DIII-D denominator is weak.

### What it teaches us

The most promising principle is not "use a neural network to predict the flux image." It is:

**Learn transferable plasma constitutive/state variables; keep geometry, boundary conditions and equilibrium integration in a validated physics engine.**

Our geometry and input-channel Green operator is a useful deterministic substrate for this architecture, but it is not the novel result. The research result would have to demonstrate that:
1. the channel response operator is correct against an independent field reference;
2. a machine-normalized plasma-current/profile model transfers beyond DIII-D;
3. a causal diffusion model improves temporal consistency;
4. the resulting free-boundary solver improves the absolute MAST score and uncertainty without degrading DIII-D;
5. independent physics residuals and diagnostics remain credible.

The ELM paper uses a shot-specific vertical pinning optimization and averages the final maps over 13 frames, with q95 shrunk toward the shot median. We should explicitly compare both unfiltered causal predictions and a separate retrospective-smoothed mode. Causal/control scores must not use future frames or hide transient lag.

## 2. Operational SOTA: a deployed TCV equilibrium surrogate

Grandin et al., *Experimental validation of a fast control-oriented, physics-informed surrogate model for plasma equilibrium reconstruction in the TCV tokamak*, arXiv:2606.09487, June 8, 2026.

The paper reports:
- about 10,000 TCV discharges for training;
- a branch/trunk physics-informed neural operator;
- compiled native C deployed on a reserved CPU core of the TCV plasma control server;
- measured execution of 78±5 microseconds for a Small model and 20±1 microseconds for a Turbo model;
- closed-loop simulations with PID, MPC and mixed 10-kHz control schemes;
- validation against LIUQE-RT and LIH.

Source:
https://arxiv.org/abs/2606.09487

This is not directly comparable with FEC:
- TCV uses magnetic diagnostics;
- the machine, grid, model input and training corpus differ;
- the timing refers to model inference/control-point outputs, not an 812-coil, 65×65 FEC end-to-end solver.

It nevertheless demonstrates that equilibrium inference can be deployed as a real-time control observer. The next generation of our work should therefore measure not only FEC accuracy but also p50/p95/p99 inference latency, fixed-grid throughput, worst-case timing, fallback frequency and closed-loop control equivalence.

The TCV paper has a particularly important optimization observation: caching shared forward/backpropagation activations nearly halves inference time. It also notes that caching the trunk embedding across time steps could accelerate static control-point workloads. That is a useful precedent for our static geometry response cache and a reminder to benchmark reusable intermediate representations, not merely neural layer counts.

## 3. Solver prior art: compare and integrate, do not reinvent

### FGE

The 2026 FGE paper describes a nonlinear free-boundary Grad–Shafranov evolutive solver with analytical Jacobians, multiple solver formulations, coil/vessel/plasma current evolution and linearized state-space models for controller design.

Source:
https://doi.org/10.1088/1361-6587/ae56b7

### GSPulse

GSPulse is a feedforward equilibrium trajectory-optimization method and includes time-dependent effects such as plasma-current flux consumption, vessel currents and voltage constraints. It is a better comparator for scenario planning than a static equilibrium-only predictor.

Source:
https://doi.org/10.1088/1741-4326/ae203c

### Physics-informed operator learning

Ding et al., PMLR 306 (2026), combine data anchors with a Grad–Shafranov residual and report mean relative RMSE 1.27% with millisecond inference on EXL-50U data. This is a fixed-boundary solver surrogate on a different device and is not numerically comparable with FEC's composite score.

Source:
https://proceedings.mlr.press/v306/ding26w.html

A convolutional physics-informed neural operator for equilibrium and separatrix reconstruction (PlaNet) was already published in 2024 and trained on 81,986 synthetic ITER-like equilibria.

Source:
https://doi.org/10.1016/j.fusengdes.2024.114193

Therefore, novelty cannot be claimed for any one of:
- a Grad–Shafranov residual;
- a physics-informed neural operator;
- a precomputed coil Green function;
- temporal current diffusion;
- a geometry-conditioned model.

The contribution must be the reproducible combination and evidence contract, with stronger cross-machine results or operational guarantees.

## 4. What our present implementation contributes—and does not

Implemented research components:
- analytic circular thin-loop vacuum psi in Wb/rad;
- finite-area rectangular coil integration with documented AF skew support and AF2 fail-closed handling;
- precomputed geometry-only per-element vacuum response maps;
- input-channel aggregation to collapse many conductor rows into a small set of dynamic current channels;
- explicit current unit conventions and row-aligned branch weights;
- exact in-memory cache keys covering geometry, allocation, current conventions, grid, quadrature and kernel identity;
- a separate Grad–Shafranov residual diagnostic;
- shot-grouped simultaneous conformal calibration.

Not implemented:
- no 2D free-boundary plasma equilibrium solver;
- no plasma current-density or p'/FF' estimator;
- no resistive current-diffusion solver;
- no trained temporal or cross-machine model;
- no actual FEC Parquet samples downloaded or scored;
- no independent EFIT/FreeGS/FGE field comparison;
- no real-time benchmark or controller integration.

The proper next step is to acquire a small legally accessible sample set, verify the geometry and current topology, compare the vacuum response with a trusted solver, and only then train a plasma residual/current-profile model.

## 5. Recommended research architecture

1. **Machine adapter:** ingest geometry, current channels, units, sign conventions, timebases and row allocations with checksummed provenance.
2. **Static field compiler:** build a channel-aggregated Green operator from verified geometry and current topology.
3. **Dynamic state estimator:** infer machine-normalized plasma variables, current profiles and their causal evolution from current histories and kinetic profiles.
4. **Physics solver:** solve free-boundary GS with external field, plasma source terms and passive structures where validated.
5. **Uncertainty and OOD:** calibrate simultaneous prediction bands at the shot level; abstain when a machine/regime is unsupported.
6. **Evidence gate:** compare official FEC metrics, independent solver residuals and measured diagnostic agreement; preserve explicit non-claims.
7. **Real-time observer:** compile a fixed-grid inference path, measure tail latency and run SIL/HIL control-equivalence tests before any operational claims.

## 6. Competitive benchmarks to beat

| Dimension | Public reference | Our target |
|---|---|---|
| FEC DIII-D composite | 0.997330 | >0.9975 aspirational; reproducibility first |
| FEC MAST absolute composite | 0.876103 best published absolute | >=0.90 while DIII-D >=0.90 |
| Cross-machine method | ELM G=0.9223 tied second | Improve absolute MAST; publish DIII-D denominator and components |
| Physics consistency | GS-constrained PINOs/FGE solvers | independent solver agreement and lower-tail GS residual, not just one mean |
| Uncertainty | No current benchmark-level shot-group conformal standard | 95% shot-level simultaneous coverage with width and regime breakdown |
| Real-time latency | TCV 20±1 µs Turbo, 78±5 µs Small | first p99 <1 ms commodity CPU; stretch <100 µs after full 65×65 workload is fixed |
| Control equivalence | TCV SIL closed-loop evidence | FGE-based SIL/HIL with fallback, then device-specific approval |

All target scores are aspirational and unmeasured here. TCV inference latency is a separate task and not a like-for-like benchmark for FEC full-grid equilibrium reconstruction.

## 7. Source list

- Learned Euler–Lagrange Equilibria Across Tokamaks (2026-12-11): https://arxiv.org/abs/2612.19487
- Experimental validation of fast control-oriented equilibrium surrogate on TCV (2026-06-08): https://arxiv.org/abs/2606.09487
- FGE free-boundary Grad–Shafranov evolutive solver (2026): https://doi.org/10.1088/1361-6587/ae56b7
- GSPulse equilibrium trajectory optimization (2025/2026): https://doi.org/10.1088/1741-4326/ae203c
- Physics-informed Neural Operator Learning for Nonlinear Grad-Shafranov Equation (PMLR 306, 2026): https://proceedings.mlr.press/v306/ding26w.html
- PlaNet convolutional physics-informed neural operator (2024): https://doi.org/10.1016/j.fusengdes.2024.114193
