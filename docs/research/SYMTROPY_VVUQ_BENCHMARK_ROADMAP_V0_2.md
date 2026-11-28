# Symtropy Physics VVUQ Benchmark Roadmap v0.2

**Status:** Research plan and proposed gates. No external qualification or SOTA result is claimed.

## 1. Positioning

Symtropy should not compete with MuJoCo, Isaac Lab, ManiSkill, Rapier, or other engines by making a broad claim that one simulator is universally more accurate or faster. These systems optimize different operating points: robotics task throughput, GPU parallelism, contact-rich manipulation, general rigid-body simulation, or application integration.

The differentiated goal is an **evidence-carrying physics capability engine**: every qualified result identifies the model, solver, inputs, uncertainty, validity envelope, independent comparators, and evidence needed to reproduce or challenge the result.

The benchmark should separate:
- implementation verification (did the code implement its stated algorithm?);
- numerical verification (does it converge and satisfy invariants?);
- physical validation (does it agree with independent observations or accepted reference data?);
- decision qualification (is the evidence sufficient for the intended engineering decision?).

Passing one layer does not imply passing the next.

## 2. External comparison matrix

| Reference system / practice | Strong comparison dimension | Symtropy should measure |
|---|---|---|
| MuJoCo | Mature rigid-body dynamics, contact modeling, reproducible robotics research | Trajectory/contact agreement, energy and constraint residuals, throughput under matched scenes |
| Isaac Lab / Isaac Sim | GPU-scale parallel environments, robotics training and sensor/rendering workflows | Throughput and memory at matched environment count; sensor/physics configuration parity |
| ManiSkill3 | GPU-parallel contact-rich manipulation and generalizable embodied-AI tasks | Task success and simulation throughput, plus independent physics and uncertainty evidence |
| Rapier / other real-time engines | Practical real-time rigid-body and collision workloads | Deterministic correctness, latency distributions, collision false-positive/negative rates |
| ASME V&V / NIST UQ guidance | Credibility assessment and uncertainty scaled to model risk | Evidence completeness, uncertainty propagation, validation domain and decision-specific acceptance |

Do not compare scores from different tasks or solver settings. For every cross-engine result publish geometry, mass/inertia, contact/friction parameters, timestep, integrator, solver iterations, precision, tolerances, warm-start settings, hardware, compiler, seed, and output digests.

## 3. Benchmark layers

### L0 — Geometry and collision oracle
- Analytic sphere/sphere, sphere/box, axis-aligned box and known transformed primitive cases.
- Independent SAT oracle for transformed OBB cases.
- GJK/EPA degeneracy, near-contact, high aspect ratio, scale extremes and coordinate extremes.
- Report false positives, false negatives, indeterminate cases, minimum separation margin, and runtime distribution.

Initial gate: zero mismatches on the frozen analytic corpus. The denominator and geometry generation seed must be published.

### L1 — Metamorphic invariants
- Common rigid rotation and translation preserve pairwise collision classification.
- Equivalent coordinate frames preserve physical outputs after transforming results back.
- Permuting object order preserves symmetric pair classifications.
- Uniform scaling preserves dimensionless classifications when all dimensional tolerances scale consistently.
- Time reversal or conservation invariants only where the selected physical model mathematically supports them.

Initial gate: all deterministic metamorphic properties pass. Each property must state assumptions and tolerances; do not apply invariants outside their mathematical domain.

### L2 — Numerical verification
- Timestep refinement and convergence order.
- Constraint drift, penetration depth and complementarity residuals.
- Energy, linear momentum and angular momentum residuals where conservation is expected.
- Sensitivity to solver tolerance, iteration count and floating-point precision.
- Deterministic replay on identical hardware; cross-hardware comparison with explicit numerical envelopes.

Initial gate: every reported numerical quantity has units, a declared norm, tolerance, and comparator. No silent tolerance widening.

### L3 — Independent engine comparison
Compare matched workloads against at least two independent engines where APIs and model semantics permit. First use canonical, low-complexity scenes; then contact-rich and stiff systems. Report disagreements instead of choosing whichever output looks most plausible. Distinguish model differences from numerical implementation differences.

Initial gate: a pre-registered comparison protocol and independent review of scene equivalence before collecting performance results.

### L4 — Uncertainty qualification
- Propagate uncertainty in mass, inertia, geometry, friction, restitution, actuator delay, sensor noise and initial conditions.
- Compare predicted intervals with empirical/reference outcomes.
- Evaluate coverage, interval width, calibration and decision error.
- Use sensitivity analysis to identify parameters that dominate decision uncertainty.
- Publish the domain over which the model is validated and explicitly mark extrapolation.

Initial gate: nominal coverage is reported with confidence intervals and calibration diagnostics. An interval that always covers everything is not useful; report sharpness alongside coverage.

### L5 — Decision qualification
Define a decision-specific loss function and acceptance envelope. Examples include collision clearance, stability margin, actuator saturation, structural load envelope, and safe stopping distance. A simulator result is qualified only for the decision and operating domain represented by its evidence.

Initial gate: every qualification states the decision, consequence class, evidence, uncertainty, validity envelope, and residual limitations.

## 4. Metrics to publish

| Category | Metrics |
|---|---|
| Collision | FP/FN rate, indeterminate rate, separation error, contact manifold error |
| Dynamics | Position/velocity trajectory error, energy/momentum drift, constraint residual |
| Numerical | Convergence rate/order, solver iterations, conditioning, sensitivity |
| Uncertainty | Coverage, calibration error, interval width, sensitivity indices |
| Performance | Steps/s, simulated seconds/s, p50/p95 step latency, memory, CPU/GPU utilization |
| Reliability | Crash/hang rate, deterministic replay rate, failure recovery, evidence completeness |
| Cost | Compute cost per qualified simulated second and per independently verified decision |

Always report performance only after correctness and validity gates pass. Publish Pareto curves rather than a single weighted score.

## 5. Adversarial and held-out geometry

The test generator should produce immutable, seeded families:
- near-parallel separating axes;
- gaps and penetrations around numerical tolerance boundaries;
- large world coordinates with small local separations;
- very small and very large object scales;
- high aspect-ratio boxes;
- nearly coincident centers and near-zero extents;
- rotations close to half-turn and wrap boundaries;
- object-order and frame transformations;
- contact creation/destruction across adjacent timesteps.

Keep generator source and public seed available; hold out generated seeds and parameter ranges for final qualification. Do not tune thresholds on the held-out set.

## 6. Current implementation boundary

The current `vvuq_reference` work is a narrow transformed-OBB collision qualification slice: a deterministic SAT reference, transformed-GJK comparison, translation-only negative control, and common rigid-motion metamorphic cases. It is not yet a dynamics benchmark, engine-wide VVUQ qualification, real-world physical validation, or performance comparison against MuJoCo/Isaac/ManiSkill.

The next implementation slices should be separate:
1. near-degenerate and scale-extreme geometry generators;
2. independent primitive analytic oracles;
3. residual and tolerance reporting;
4. timestep refinement tests for a selected dynamics model;
5. a matched-scene cross-engine harness;
6. uncertainty propagation and decision-envelope receipts.

## 7. Publication rules

- Pin source commit, compiler, dependencies, build profile, hardware and seeds.
- Keep the oracle implementation independent from the implementation under test.
- Store raw per-case outputs and machine-readable summary receipts.
- Report all mismatches, timeouts, crashes, skipped cases and unresolved comparisons.
- Use separate public development and held-out qualification sets.
- Never convert missing evidence into a pass.
- Do not claim SOTA until a same-task, same-hardware, same-configuration comparison is independently reproducible.


## 8. External references

- [ManiSkill3, Robotics: Science and Systems 2025](https://www.roboticsproceedings.org/rss21/p021.pdf) — GPU-parallelized contact-rich robotics simulation; relevant to task throughput and manipulation workloads.
- [ManiSkill performance benchmarking methodology](https://maniskill.readthedocs.io/en/latest/user_guide/additional_resources/performance_benchmarking.html) — emphasizes workload and hardware dependence in simulator comparisons.
- [NIST 2026 UQ / metrology harmonization report](https://www.nist.gov/publications/methods-uncertainty-quantification-computational-modeling-and-simulation-harmonizing) — risk-scaled model credibility and uncertainty assessment.
- [ASME V&V standards overview](https://www.asme.org/codes-standards/find-codes-standards) — standards catalogue; select the applicable V&V standard for the specific model class and engineering decision rather than claiming generic compliance.
