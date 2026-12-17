# NEREID benchmarks and verification

All NEREID values below are proposed research targets, not achieved performance or certification criteria.

## AETHER

| Metric | Required treatment | Verification evidence |
|---|---|---|
| Operating-empty mass | Component-level ledger with installed/removable boundary, station and uncertainty | Drawings, supplier data, weighed articles, independent mass audit |
| Gross mass | OEW + people + payload + consumables + gas + other required operating items, each once | Configuration-controlled mass statement |
| Static-support fraction | Define against dry vehicle mass; calculate net support from density difference | Independent equation implementation and metrology |
| Atmosphere sensitivity | Pressure, temperature, humidity, gas temperature, cell overpressure, purity | Calibrated sensors, chamber/coupon tests, flight correlation |
| CG and inertia | Full 3-D stations and all approved loading states | Survey, weighing, mass-property measurement and independent check |
| Aero performance | Geometry-specific coefficients and stability derivatives | CFD with convergence studies and independent wind-tunnel / flight data |
| Mission performance | Range, endurance, payload and reserves at one simultaneous mission condition | Validated mission analysis and instrumented flight data |
| Prepared-site handling | Wind, support, tie-down, mast, load and abort envelopes | Structural proof, load instrumentation, fault injection and operating trials |
| Helium lifecycle | Leak rate per cell, recovery fraction, make-up quantity and gas purity | Calibrated inventory, leak testing, service records |

## SWIFT

| Metric | Proposed objective | Verification |
|---|---|---|
| Packaging | Folded and deployed dimensions are both fully defined | CAD, physical folding article and inspection |
| Retention | No unintended release under defined load cases | Positive mechanical retention, proof/fatigue tests and independent state sensing |
| Energy | Mission energy, reserves, thermal derating and aging explicit | Battery qualification and instrumented flight tests |
| Turnaround | Report median and P95; do not claim a time before service process is demonstrated | Timed maintenance, charging and turnaround trials |
| Autonomy | Unknown/contradictory lock, position or power state fails closed | Fault-injection testing and independent safety monitor |

## HAVEN

A 2025 experimental study on a 2.5 m model of a 112 m high-speed catamaran evaluated ride-control approaches in irregular waves. A nonlinear pitch-control method reduced bow MSDV by up to 70% in its small-wave test cases. This is a research lead, not a transferable guaranteed reduction for SWATH or a different vessel.

| Metric | Proposed objective | Verification |
|---|---|---|
| Motion sickness dose | ≥50% reduction vs matched uncontrolled baseline in a specified wave spectrum; 70% stretch only in a declared comparable regime | Repeated basin tests and instrumented sea trials |
| Spatial exposure | Report bow, midship, aft and each occupied deck | Multi-point accelerometry |
| Task comfort | Sleep, reading, work, cooking, walking and transfer separately | Pre-registered human-factors study |
| Safety | Comfort controller never violates stability, structural or manoeuvring limits | Independent naval architecture safety case |

## Model V&V rules

- Calibration and independent validation cases must be disjoint.
- Publish equations, numerical method, units, input ranges and convergence criteria.
- Track discrepancy against measured data; do not hide poor fit behind aggregate metrics.
- Test out-of-domain inputs and invalid / missing / stale data.
- Preserve negative controls for invalid humidity, pressure, temperature, gas purity, mass stations and aircraft-lock states.
- Unit tests validate code behaviour, not the physical adequacy of the model.
- Never label simulated, queued, skipped or unexecuted checks as passes.

## Ballonet-aware verification additions

- Verify helium-only special case reproduces previous outputs.
- Verify ambient-density ballonet air increases gross mass but cancels in net static support under the simplified equal-density assumption.
- Verify denser ballonet air reduces support.
- Reject negative ballonet volume and non-positive ballonet-air density.
- Add ballonet air mass at actual 3D centroid to the separate mass-properties model.
- Dynamic qualification must include compartment asymmetry, fill fraction, slosh, pressure regulation, compressor/valve transients and compartment failures.
- Model-scale or analytical equivalence is not flight validation.

## Equivalent slosh-mode verification additions

- Zero state plus zero excitation remains zero.
- Positive damping reduces stored modal energy for free decay.
- Base-acceleration sign produces the expected initial displacement direction.
- Identical state and input produce deterministic results on the same build/target.
- Undamped one-period integration returns close to the initial state under the documented timestep rule.
- Reject negative damping, invalid stiffness/mass, non-finite forcing, non-positive duration, excessive substep counts and non-finite output.
- Modal parameters require calibration against compartment geometry and higher-fidelity modelling/experiment before physical prediction.

## Coupled 6-DOF / multi-ballonet acceleration-kernel verification

- Verify the no-modal case reproduces the direct 6x6 SPD mass-matrix solution.
- Verify one modal spring force produces the analytical translational coupled acceleration.
- Verify a displaced compartment station produces the expected lever-arm angular acceleration.
- Verify symmetric off-diagonal added-mass terms are accepted and produce cross-axis response.
- Verify multiple compartment modes are solved simultaneously.
- Reject non-symmetric, indefinite, singular/ill-conditioned, non-finite or dimensionally invalid systems.
- Require each mode axis to be unit length and each modal mass/stiffness positive; damping must be nonnegative.
- The body mass matrix must include all physical mass/inertia with ballonet modal masses locked at their nominal stations; modal effective mass is not added again as a second rigid mass.
- This is an instantaneous linearized acceleration kernel, not a fully integrated nonlinear 6-DOF model. External wrench, state integration, variable-mass derivatives, Coriolis/gyroscopic terms, aero/hydro model, and physical parameter identification remain future work.

## Competitive reference-case gates

- Reproduce at least one published/reference ADaPT airship sizing case using matched mission, atmosphere and reserve assumptions; report mass, buoyancy, power/energy and payload-range discrepancies.
- Where STRATOS source/results are available, compare geometry volume, 6x6 added-mass matrix, thermal/aerostatic state and manufacturing petal area. Confirm source license before code reuse.
- Compare NEREID multi-ballonet slosh modes and stability trends against Ge et al. 2026 under a matched geometry/compartment assumption before making design claims.
- Compare variable-mass ballast terms against the 2026 Drones variable-mass 6-DOF study; distinguish numerical simulation correlation from experimental validation.
- Compare thermal sensitivity trends against published thermal-MDO cases only under matched boundary conditions; no percentage improvement transfers automatically.
