# CFI-Space range-regime observability benchmark v0.1

**Status:** research specification; proposed experiment, not an implemented navigation capability.  
**Date:** 2026-12-20  
**Tracking issue:** [#8308](https://github.com/Luminous-Dynamics/symtropy/issues/8308)  
**Owners composed:** #7929, #7966, #8004, #7996, #7880, #7999, #7828, #7944

## 1. Research question

When does a spacecraft's relative state become observable from optical measurements, and which additional observation is worth acquiring before the available safety margin disappears?

The answer must depend on:
- range regime and target image resolution;
- observer geometry and ephemeris quality;
- observation time window and target/observer dynamics;
- target attitude, shape, reflectance and illumination knowledge;
- sensor calibration, timing and common-cause dependencies;
- model error, resource budget and downstream action boundary.

This benchmark connects resolved-target pose estimation to angles-only relative navigation, unresolved-target photometry, multi-observer geometry and operational decision-making. It is a distinct task from a SPEED+ pose leaderboard. A FIM improvement is not itself a navigation-performance or safety result.

## 2. Evidence and related work

### 2.1 Bearing plus light curves for unresolved targets

Yoshimura and Hanada, *Improving observability of relative orbit estimation using bearing measurements and light curves*, Journal of Space Safety Engineering (September 2026), DOI 10.1016/j.jsse.2026.07.006:
https://doi.org/10.1016/j.jsse.2026.07.006

The study investigates optical bearing measurements fused with unresolved-target photometric light curves. Its physical argument is that received brightness contains a range-dependent term, but also depends on target shape, attitude, optical properties and illumination. Their model uses known time-varying target attitude and augments diffuse reflectance to handle some optical uncertainty.

The benchmark must not generalize this into “brightness is range.” It must explicitly test whether range remains identifiable after target attitude, reflectance/BRDF, phase angle, eclipse, shadow, glint and exposure are treated as uncertain nuisance variables. A synthetic oracle with known attitude is an upper-bound control, not a realistic operational baseline.

### 2.2 Geometric and dynamic Fisher information for angles-only navigation

Gao, Wang and Yue, *FIM-based observability analysis for angles-only navigation of cooperative and non-cooperative spacecraft systems*, Acta Astronautica (December 2026), DOI 10.1016/j.actaastro.2026.08.020:
https://doi.org/10.1016/j.actaastro.2026.08.020

The study separates line-of-sight geometric diversity from dynamic information accumulated through a state-transition matrix. It reports more than 150× computational speedup against its evaluated Monte Carlo filtering comparison for its tested configurations. This is a useful diagnostic-method comparator, not a general accuracy or safety guarantee.

### 2.3 LEO dynamics and observation-window sensitivity

Scalvini, Borelli and Gaias, *Sensitivity analysis of key modeling factors in angles-only relative orbit navigation for LEO applications*, Acta Astronautica 249 (December 2026), DOI 10.1016/j.actaastro.2026.07.048:
https://doi.org/10.1016/j.actaastro.2026.07.048

The study identifies differential drag as important in its lower-LEO cases, continuous-thrust modelling as necessary for sufficiently extended burns, and observation-batch length as a material observability factor. It also highlights that low residuals do not necessarily imply that the estimated state is correct.

The benchmark should therefore challenge both model mismatch and false confidence from residual-only health checks.

### 2.4 Operational comparison

NASA StarFOX is an on-orbit angles-only relative-navigation demonstration. NASA reports relative-position performance at approximately 0.5% of range for the demonstrated configurations. This is a system/mission reference, not a resolved-target pose score:
https://www.nasa.gov/smallsat-institute/sst-soa/guidance-navigation-and-control/

Keep three comparison classes separate:
1. monocular resolved-target pose (e.g. SPEED+/DOPER);
2. bearing/photometric relative navigation (e.g. StarFOX-style);
3. integrated RPO/OOS operational demonstrations.

A metric from one class must not be presented as beating a metric from another.

## 3. Range-regime model

The benchmark uses explicit regimes; no hard range threshold is assumed to apply to every target, camera, focal length or illumination.

| Regime | Typical observation | Main measurement families | Principal risks |
|---|---|---|---|
| Far / unresolved | Target is a point or small PSF | Bearing, angular rate, photometry, distributed bearings | Range/scale ambiguity; reflectance and attitude confounding |
| Mid / partial resolution | Truncated or few-pixel extent; intermittent landmarks | Bearing, extent, photometry, sparse keypoints, temporal motion | Model switching, aliasing, weak depth |
| Close / resolved | Shape/keypoints and potentially depth available | RGB/event/LiDAR, multi-branch PnP, target geometry | Symmetry, occlusion, CAD/calibration mismatch |
| Degraded / reacquisition | Blur, glint, eclipse, occlusion or sensor dropout | Surviving qualified channels only | Stale state, common-cause corruption, false corroboration |

The state representation must preserve the transition between regimes. It must not invent range or velocity when the measurement model is unobservable, and must not discard material branches when changing from bearing-only to pose-based updates.

## 4. Measurement models and observability

### 4.1 Bearing-only measurement

For target relative position \(\rho(t) = r_T(t)-r_O(t)\), the ideal line-of-sight measurement is:

\[
z_b(t)=\frac{\rho(t)}{\|\rho(t)\|}+\nu_b(t)
\]

A practical camera supplies two angular coordinates in its calibrated frame. The measurement is invariant to positive scaling of \(\rho\) at an instant; instantaneous bearing alone does not determine range or range-rate.

Use state vector \(x=[\rho^T,\dot\rho^T]^T\) or a regime-specific relative orbital state, with exact frame/time conventions and a declared dynamics model.

### 4.2 Dynamic information accumulation

For a local linearization with state transition matrix \(\Phi(t_k,t_0)\), measurement Jacobian \(H_k\), and qualified measurement covariance \(R_k\), the local dynamic information matrix can be written:

\[
\mathcal I(t_0,T)=\sum_k
\Phi(t_k,t_0)^T H_k^T R_k^{-1}H_k\Phi(t_k,t_0)
\]

Report the complete eigen-spectrum, eigenvectors/weak directions, numerical rank under a declared tolerance, condition number and sensitivity to the linearization point. Do not report only a scalar determinant or trace.

FIM and CRLB results are local to a model and linearization. They do not prove global identifiability, unimodality, calibration validity, coverage, or safe action. Compare the diagnostic against realized estimator errors, calibration, branch recall and decision outcomes on independent held-out episodes.

### 4.3 Photometric measurement with nuisance parameters

A simple received-flux model has the schematic form:

\[
F(t) \propto \frac{A_{\rm eff}(q(t),\text{shape},\text{BRDF},\text{illumination})}{r(t)^2}
\]

where the effective scattering term changes with target attitude \(q\), shape, reflectance/BRDF, phase angle, shadowing and illumination geometry. This term is not known merely because an intensity value is available.

The evaluated state should include or marginalize nuisance variables such as reflectance parameters, attitude/tumble state, exposure/gain and illumination uncertainty. Report joint identifiability and the marginalized information for range/range-rate. Where a nuisance parameter is unbounded or unmodelled, return weakly observable, INDETERMINATE or OUT_OF_SCOPE rather than manufacturing range evidence.

### 4.4 Distributed observers

For observer \(j\), bearing depends on its own position, attitude, calibration and clock. Multiple lines of sight can provide triangulation and geometric diversity, but only when observer ephemerides, frame registration, timing and dependency lineage are qualified.

More observers do not automatically mean independent observations. Common clocks, shared calibration, common target models, shared optical path or shared illumination can create correlated errors.

The information contribution of each additional observer should be reported conditionally on the already-used evidence and its dependency graph.

## 5. Required experimental lanes

### Lane A — Bearing-only dynamic observability

Compare:
1. single-epoch single observer;
2. multi-epoch single observer;
3. multiple observers at one epoch;
4. multiple observers over a time window;
5. oracle dynamics vs progressively misspecified dynamics.

Sweep in-track, cross-track, triangular and deliberately near-collinear geometries. Include LEO cases with differential drag/J2 and declared maneuver models. Do not mix LEO and cislunar assumptions in one score.

### Lane B — Photometric light-curve aiding

Compare:
1. bearing only;
2. bearing + raw brightness;
3. bearing + normalized light-curve features;
4. bearing + physics-based photometric likelihood;
5. bearing + photometric likelihood with nuisance optical parameters;
6. oracle known-attitude photometry as an upper-bound control;
7. estimated/uncertain attitude and target tumble;
8. conservative mode where photometry is used only for target discrimination, not range.

Challenge shape/CAD mismatch, BRDF and specular effects, reflectance variability, phase angle, solar ephemeris, shadow/eclipses, glint, auto-exposure, saturation, gain drift, temperature, SNR and partial occlusion.

### Lane C — Multi-observer geometry

Compare one, two and three-or-more observers. Sweep:
- baseline magnitude and orientation;
- in-track, cross-track, triangular, eccentricity/inclination and near-collinear formations;
- observer ephemeris uncertainty;
- clock offset/drift and time-transfer uncertainty;
- frame-registration and extrinsic uncertainty;
- independent versus shared clock, calibration, power, compute, target-model and illumination causes.

Report information added per observer, per joule and per communication byte, alongside actual navigation improvements.

### Lane D — Range-regime transitions

Generate continuous episodes from unresolved point target through partial resolution to resolved geometry, and then inject re-occlusion/degradation back to a lower-information regime.

Test state continuity, covariance/set coverage continuity, mode handoff, branch retention, evidence freshness and safe disposition across each transition.

## 6. Dependency and data provenance

Every episode must bind:
- target identity; geometry/shape/CAD version and digest where available;
- target attitude source, time basis, uncertainty and tumble model;
- reflectance/BRDF model, calibration scope and version;
- illumination geometry, ephemeris/time, eclipse/shadow and phase angle;
- camera response, gain, exposure, temperature, calibration and uncertainty;
- bearing/photometry covariance or set bounds and their joint dependence;
- observer ephemerides, attitude, frame, baseline and synchronization evidence;
- orbital dynamics model, perturbations, drag coefficient/area/mass and maneuver model;
- acquisition window, clock profile and timestamp provenance;
- shared fault-domain / dependency DAG and rights record.

A software DAG only supports disjointness under its declared taxonomy. It cannot prove physical independence because two sensors have different device IDs. Pair clean episodes with counterfactual shared-cause variants.

## 7. Falsification suite

### Positive controls

- A geometry with strong cross-line-of-sight diversity improves the appropriate weak FIM directions.
- A known-attitude synthetic photometric model produces the expected range-sensitive signal.
- A multi-observer geometry resolves a designed single-observer weak mode.
- The unresolved-to-resolved handoff preserves the truth state, branch identity and dependency lineage.
- A correctly modelled dynamic batch improves observability over the matched single-epoch baseline.

### Negative controls

- Brightness varies because attitude changes while range is fixed.
- Range changes while reflectance/illumination changes compensate brightness.
- Unknown reflectance creates a range/reflectance ambiguity.
- All observers share a clock offset or time drift.
- All optical channels share geometry, calibration or illumination bias.
- Additional observers are near-collinear and add negligible independent geometry.
- FIM improves but held-out estimator error or safety outcome does not.
- Longer observation batch accumulates unmodelled differential drag or maneuver bias.
- Residuals are small while the state estimate is wrong.
- A filter reports finite range/range-rate when the relevant direction is unobservable.
- A high-confidence channel becomes stale before the navigation decision is made.

Score false range acceptance, incorrect certainty, branch loss, false corroboration, abstention, reacquisition, and safety-disposition error.

## 8. Benchmark metrics

### Observability
- full geometric and dynamic FIM eigen-spectrum;
- numerical rank, condition number and weak directions;
- marginal/joint CRLB for range, range-rate, position and velocity;
- horizon-to-observability and geometry-degeneracy duration;
- sensitivity to initial-state and dynamics-model perturbation.

### Realized navigation
- range, range-rate, relative position and velocity error;
- convergence time, divergence and reacquisition;
- empirical coverage by independent episode/trajectory;
- branch recall and correct UNOBSERVABLE / INDETERMINATE dispositions;
- residual bias/variance and innovation statistics where the filter assumptions apply.

### Photometry
- range information conditional on attitude/reflectance/illumination nuisance uncertainty;
- nuisance-parameter coupling and identifiability;
- performance stratified by phase angle, target class, eclipse, material and exposure;
- false range inference under brightness-preserving counterfactuals.

### Multi-observer
- incremental information under conditional dependence;
- false-corroboration rate under shared causes;
- sensitivity to clock, ephemeris and registration errors;
- marginal navigation improvement per observer, energy and communication byte.

### Operational/resources
- acquisition, decision, reacquisition and transition latency;
- safety disposition and policy regret;
- p50/p95/p99 end-to-end latency, energy, memory and communications;
- Δv/fuel when maneuvers are used to improve observability;
- total time without qualified range/range-rate evidence.

Do not combine these into a single weighted score. Integrity and false-safe gates are hard constraints; optimize performance only among admissible systems.

## 9. Matched comparison protocol

#7944 remains the sole tournament owner. Match observation privilege, target truth, calibration, geometry, time window, data split, hardware and resource budget wherever methods permit.

Maintain distinct leaderboard tracks:
- SPEED+/resolved target pose;
- unresolved-target bearing and photometry;
- distributed-observer angles-only navigation;
- range-regime transition;
- integrated RPO navigation/operational demonstration;
- CFI independent qualification.

Keep paper-reported results separate from independently reproduced local results. Keep different hardware (e.g. GB300, Orin NX, Orin Nano) and different metrics separate. Report model-only timing and end-to-end pipeline timing separately.

## 10. Proposed promotion targets

These are proposed targets, not achieved results or flight certification criteria:

- 100% parity with independent analytical/synthetic FIM known-answer fixtures;
- zero false range/range-rate observability claims on frozen analytically unobservable controls;
- zero false independence credit for shared clock/calibration/illumination fixtures;
- correct OUT_OF_SCOPE / INDETERMINATE disposition when essential attitude, optical, timing or observer evidence is absent;
- report independent-episode 50/80/90/95/99% coverage and confidence intervals on HIL/physical holdouts;
- matched photometric or multi-observer additions must improve realized navigation or action quality at equal resource budget, not merely FIM;
- zero false-safe acceptance on frozen deterministic adversarial controls;
- publish risk–coverage–availability–resource Pareto frontiers by range regime;
- no adjacent-frame pseudo-replication: independent units are target/session/trajectory/sensor rig.

Finite zero-failure test results must be paired with statistical upper bounds and clear independence assumptions. No finite simulation suite proves a zero real-world failure probability.

## 11. Execution plan

1. Implement exact synthetic bearing Jacobian, state-transition and dynamic-FIM fixtures with an independent numerical challenger.
2. Reproduce the published geometric/dynamic FIM method on a small frozen configuration matrix.
3. Build photometric simulation with known attitude as an oracle control, then progressively introduce attitude, reflectance and illumination uncertainty.
4. Add multi-observer ephemeris and synchronization sweeps with common-cause injections.
5. Compose regime transitions with #8004 branch-conditioned state tubes and evidence freshness.
6. Connect candidate observations to #7996/#7880 only after measurement likelihoods and costs are independently qualified.
7. Promote to rights-qualified HIL / physical datasets with independent metrology and sealed holdouts.

## 12. Claim ceiling

A passing synthetic FIM or photometry benchmark validates only the declared mathematical model and its implementation. It does not establish that arbitrary spacecraft brightness is a reliable range sensor, that target attitude/reflectance are known, that observers are independent, that orbit dynamics are flight-valid, or that a maneuver is safe. Operational claims require rights-qualified data, independent truth, matched hardware and whole-trajectory safety evaluation.
