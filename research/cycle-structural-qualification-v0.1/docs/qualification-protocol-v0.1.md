# Cargo-Cycle Structural Qualification Protocol v0.1

## 1. Objective

Evaluate frame, fork, cargo platform, joints and load-bearing attachments across fatigue, impact, serviceability and repairability using exact configuration identities and a defensible simulation-to-test chain.

Do not reduce structural integrity to a single factor of safety or peak von Mises stress.

## 2. Reproduce before extending

The first comparison target is:

Sousa, Gomes, Torcato & Mota (2026), "Finite Element Assessment of Single-Track E-Cargo Bike Frames Under Standard-Inspired Fatigue and Impact Loading Conditions", Machines 14(8), 887, DOI 10.3390/machines14080887, published 4 August 2026.

Reference: https://www.mdpi.com/2075-1702/14/8/887

The study uses three aluminum 6061-T6 frame typologies—Urban, Long John and Long Tail—and fatigue/impact cases inspired by EN 15194:2020 and EN 17860-2:2024. Its published numerical summary reports:
- Urban and Long John met the study's adopted fatigue thresholds.
- Long Tail predicted 5.22 × 10^4 cycles in the vertical cargo-area fatigue case, below the 2 × 10^5-cycle threshold.
- Falling-frame impact peak stresses: 384 MPa Urban, 326 MPa Long John and 356 MPa Long Tail.
- Permanent wheelbase changes: 2.07 mm Urban, 1.97 mm Long John and 1.43 mm Long Tail.

These are paper-reported numerical results for the authors' models. They are not Luminous measurements, product certification results or universal typology rankings.

### Reproduction rule

Reconstruct public load cases and geometry only where the source exposes sufficient information. Unknown model parameters remain unknown. Do not adjust mesh, weld, material or boundary assumptions to force agreement with published outputs.

Report:
- exact geometry and mesh provenance;
- material and fatigue parameter source;
- weld and heat-treatment assumptions;
- boundary and contact conditions;
- loading history;
- solver and version;
- convergence and energy-balance evidence;
- every unavailable or reconstructed input.

## 3. Model-fidelity ladder

### Tier A — analytical section/member screen
- tube section properties and local coordinate frames;
- axial, shear, bending and torsional load paths;
- joint reactions and basic buckling checks;
- exact load/geometry identity.

Use this to reject bad layouts early, not to predict fatigue life.

### Tier B — as-built 3D elastic/plastic FEA
- actual tube dimensions, wall thicknesses and ovality;
- joints, gussets, dropouts, head tube, bottom bracket and cargo platform;
- component interfaces, motor/battery mount and suspension loads;
- documented element formulation and local mesh refinement;
- material plasticity and strain measures.

### Tier C — weld-aware fatigue and impact
- weld toe/root geometry or a validated equivalent structural-stress method;
- heat-affected-zone material properties;
- weld process and filler metal traceability;
- residual stress or explicit conservative assumption;
- fatigue method appropriate to multiaxial load histories;
- impact contact, rate assumptions, plasticity, energy balance and mesh/time-step sensitivity.

A homogeneous post-weld base-metal assumption is not allowed to produce a production fatigue-life claim unless independently validated for the exact process and design.

### Tier D — physical correlation
- material and weld coupons from the actual process/batch;
- strain-gauges at preregistered high-stress locations;
- calibrated load cells/actuators;
- displacement and wheelbase geometry measurements;
- nondestructive examination before/after;
- destructive sectioning of selected predicted hot spots;
- fatigue and impact tests on production-representative articles.

## 4. Load-case matrix

At minimum, classify each applicable normative case using the licensed standard edition and a competent laboratory's test plan:
- alternating pedal loading;
- horizontal front-axle loading;
- vertical seat-post loading;
- vertical cargo-area loading for applicable cargo typologies;
- falling-frame impact;
- falling-mass impact where applicable;
- motor/battery mount and accessory load cases;
- brake, curb, pothole and repeated rough-road service spectra;
- combined cargo placement and repeated-stop duty.

The 2026 paper describes requirements including 200,000 cycles for several dynamic fatigue cases, 100,000 cycles for the seat-post case, and 2 × g × permitted cargo mass for vertical loading-area fatigue. These values are an article's summary of the studied standard edition; confirm every actual test force, fixture and acceptance criterion in the licensed normative edition before use.

## 5. Weld and material evidence

For each structural joint, bind:
- exact joint ID and CAD revision;
- base material, alloy, temper, thickness and batch;
- welding process, filler, WPS/PQR/WPQT references where applicable;
- operator/machine/process parameters;
- heat treatment and post-weld processing;
- weld geometry, throat and inspection status;
- HAZ/base-metal coupon data with test method and calibration;
- fatigue curve source and applicability.

Use the WELD-EVIDENCE-TEMPORAL owner for event-time/knowledge-time provenance. Later NDT results must not rewrite what an earlier design decision knew.

## 6. Mesh, solver and numerical verification

- document element order/type, integration, hourglass control and contact formulation;
- run at least three systematic mesh levels with local refinements at stress gradients;
- evaluate displacement, reaction force, strain energy and stress range, not only maximum nodal stress;
- distinguish singularities from converged structural hot spots;
- publish the convergence trend and chosen mesh;
- retain solver warnings, non-convergence and failed cases;
- for explicit impact, report kinetic/internal/artificial energy, time-step stability, mass scaling and contact-energy sensitivity;
- perform independent analytical checks for simple member cases;
- do not present mesh convergence as physical validation.

## 7. Physical correlation

Preregister:
- test article serial/configuration;
- instrument identity and calibration;
- sensor positions/orientations and uncertainty;
- load fixture and load history;
- temperature/environment;
- sampling/synchronization;
- acceptance and abort criteria;
- analysis revision and raw data hashes.

Report per-sensor strain residual, displacement residual and load/reaction balance. An aggregate goodness-of-fit must not hide one critical joint with poor correlation.

Fatigue tests must retain crack location, cycle count, growth/inspection interval, runout and censoring rules. Do not treat a runout as infinite life.

## 8. Better-than-SOTA strategy

The immediate opportunity is not a more colourful stress plot. It is an auditable digital thread connecting:
1. exact as-built geometry;
2. material/weld batch and process;
3. mission-specific load chronology and cargo placement;
4. simulation configuration and mesh;
5. strain/deflection test;
6. NDT and failure inspection;
7. repair, rework and requalification.

The 2026 paper itself identifies weld simplifications that may overestimate absolute fatigue life. A stronger Luminous result would demonstrate improved predictive accuracy against measured strain and fatigue outcomes, not merely a higher predicted cycle count.

## 9. Hard gates and performance metrics

Hard gates:
- no crack, joint separation or unsafe permanent distortion under the approved test protocol;
- all standard-specific acceptance criteria met for the exact declared article and edition;
- load path continuity under all declared cargo/occupant configurations;
- no missing or untraceable safety-critical weld/process evidence;
- no model-only result promoted to a physical test outcome.

Performance:
- fatigue-life distribution and runout/censoring;
- permanent geometry change after impact;
- strain and displacement correlation;
- mass per qualified mission capacity;
- maintenance access and inspection time;
- repair time and requalification burden;
- manufacturing yield and weld defect/rework rates.

No universal percentage improvement should be set before a matched baseline and variance estimate exist. Compare architectures on the same functional mission and do not let lower mass compensate for a hard fatigue failure.

## 10. Claim ceiling

An FEA reproduction or validated numerical model is not certification. Only the competent conformity laboratory and relevant regulatory path can establish compliance for an exact product/configuration. A paper's numerical result is not physical evidence for a Luminous design.
