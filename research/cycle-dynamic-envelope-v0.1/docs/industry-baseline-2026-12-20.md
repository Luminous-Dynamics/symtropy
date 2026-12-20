# Cargo-Cycle Industry Baseline and Superiority Protocol

**Snapshot:** 20 December 2026  
**Evidence boundary:** manufacturer-published specifications unless explicitly stated otherwise.

## 1. Current reference products

The following products are useful reference architectures, but they are not a matched test set. Their maximum-mass definitions, passenger/cargo layouts, accessories and model options differ.

| Reference | Manufacturer-published limits | Architecture and relevant facts | Evidence class |
|---|---|---|---|
| Tern GSD Gen 3 (P00/P10 family) | 210 kg MGVW; 100 kg rear-rack limit; 130 kg max rider | Compact longtail; GSD manual lists 32–34 kg without battery; current P00 listing specifies Bosch Cargo Line up to 85 Nm and four-piston Magura hydraulic disc brakes; configurations/options differ | Vendor-published |
| Urban Arrow FamilyNext² | 250 kg maximum combined bike + rider + cargo/children; 125 kg max rider; 55.6 kg unladen | Front-loader / family box architecture; launched 30 July 2026 in limited Netherlands, Belgium and Germany release | Vendor-published |
| Riese & Müller Load4 75 | 200 kg GVWR; 110 kg max rider; 15 kg luggage rack | Long-wheelbase front-loader; 2.005 m wheelbase; 37.1 kg listed for one configuration including battery, excluding pedals and lock chain; available components/options vary | Vendor-published |

Primary sources:
- Tern safety/load limits: https://www.ternbicycles.com/us/explore/product-safety/how-we-test-our-cargo-and-passenger-carrying-bikes-safety
- Tern GSD P00: https://www.ternbicycles.com/us/bikes/473/gsd-p00
- Tern GSD Gen 3 manual: https://live.ternbicycles.com/2025-03/24-TN-UM-QSG-GSD-g3-EN-ES-FR-DE-IT_WEB.pdf
- Urban Arrow FamilyNext²: https://www.urbanarrow.com/family-bikes/familynext-two
- Riese & Müller Load4 75: https://www.r-m.de/en-us/bikes/load4-75/

## 2. What the reference products already do well

### Tern GSD Gen 3
- Compact longtail packaging and broad rider fit (manufacturer lists 150–200 cm).
- High rear-rack rating and a dual-leg loading stand.
- Dual-battery capability on relevant configurations.
- Four-piston hydraulic brakes and optional/configuration-dependent electronic safety features.
- Published third-party testing / standards claims that must be mapped to the exact variant and edition.

### Urban Arrow FamilyNext²
- High combined-mass rating for its front-loader family configuration.
- Integrated passenger/cargo box experience.
- Clear distinction between maximum combined mass and maximum rider mass.
- Its unladen mass is materially higher than compact longtails; the service mission and intended user experience are not the same.

### Riese & Müller Load4 75
- Long-wheelbase, front-loader architecture with front suspension and optional ABS configuration.
- Published wheelbase and rider/rack sublimits make it a useful geometry and load-boundary reference.
- Different handling, parking, storage and maintenance trade-offs from compact longtails.

These are not rankings. Do not infer superior braking, stability, reliability or energy consumption from a gross-mass rating, torque figure, component count or product page.

## 3. Fair comparison rules

Run two separate competitions.

### A. Fixed-mission comparison

All candidates receive:
- the same rider mass and declared rider posture/anthropometry;
- the same immutable cargo manifest and pickup/drop-off sequence;
- the same route geometry, elevation, surface and stop profile;
- the same weather/surface condition and tyre pressure procedure;
- the same measurement boundary and calibrated instrumentation;
- the same completion window and service task.

Each vehicle gets its own candidate-specific cargo-bay placements, restraint system and point-mass load map. The delivered cargo mass and stop chronology remain identical across candidates.

This answers: **Which vehicle completes the same real task with the best combination of hard safety performance, service, energy, time and lifecycle burden?**

### B. Capacity-frontier comparison

Each candidate is evaluated at a separately declared set of permissible load configurations, respecting:
- MGVW / GVWR;
- front/rear or individual wheel/axle limits;
- carrier/rack/box/seat/child-restraint limits;
- tyre, wheel, fork, frame, stand and fastener limits;
- rider and passenger limits;
- intended-use and road/legal classification.

This answers: **What safe and usable service envelope does each architecture provide?**

Do not combine A and B into one leaderboard. The fixed-mission race is a matched functional comparison; the capacity frontier is a design-envelope comparison.

## 4. Payload accounting

MGVW is not cargo capacity.

For each exact configuration:

    available gross-mass headroom =
        MGVW - ready-to-ride mass - rider(s) - passengers - accessories

Then apply every applicable local component limit and geometry/axle constraint. The actual permitted cargo is constrained by the smallest relevant remaining allowance, not the MGVW subtraction alone.

Important:
- Ready-to-ride mass must include the installed battery and all components included by the manufacturer's rating definition.
- If a published mass excludes battery, accessories or pedals, retain that boundary and do not silently compare it to an inclusive value.
- A 100 kg rack limit does not imply 100 kg cargo is available after rider/passenger and gross-mass limits.
- A 250 kg combined-mass rating does not establish that any chosen placement is safe.
- Component limits are configuration-specific and must have source references.

## 5. Benchmark tracks and outputs

### Dynamic braking and control
- front/rear normal-load estimates and measured wheel reactions;
- front/rear brake demand, intervention and friction-limit margin;
- stopping distance with reaction and braking phases separated;
- repeated-stop distance drift and rotor/caliper/pad temperatures;
- front/rear wheel lock, rear-contact loss, path deviation, yaw/steering events and test aborts;
- controlled dry/wet surface runs only under a separately approved test plan.

### Mission service
- attempted and completed tasks/stops;
- on-time delivery rate with denominator retained;
- payload delivered and payload-kilometres;
- failed/aborted missions and recovery time;
- task time and manual handling burden.

### Energy
- battery-terminal traction and auxiliary Wh;
- charger-input Wh and charging losses as separate boundaries;
- Wh per attempted mission and Wh per completed mission;
- regeneration measured at the battery boundary, with friction-brake work retained separately;
- temperature, SOC and degradation state.

### Repair and lifecycle
- technician-hours per 100 tasks;
- safe isolation, diagnosis, repair, test and return-to-service time;
- parts lead time and replacement cost;
- downtime distribution and fleet availability;
- pack throughput, replacement and end-of-life burden.

### Human factors and accessibility
- mounting/dismounting and parking under load;
- low-speed steering/turning and pushing with/without cargo;
- rider fit across declared anthropometry;
- passenger ingress/egress and restraint use where applicable;
- adaptive-control usability with co-designed user cohorts.

## 6. Evidence and statistics

Keep evidence classes separate:
1. Vendor-published product specification.
2. Standards catalogue / normative text.
3. Synthetic analytic vector.
4. Recomputed specification arithmetic.
5. Controlled laboratory measurement.
6. Independent third-party test.
7. Instrumented field trial.
8. Multi-site operational data.

Before physical comparison, run a pilot to estimate within-rider, between-rider, vehicle-to-vehicle and surface-day variability. Then preregister the primary outcomes, minimum meaningful difference, independent units, sample size/power method, counterbalanced order, exclusion/abort rules and uncertainty intervals.

Repeated runs on one bike are not independent product samples. Retain failed attempts, invalid runs and repairs. Do not report a probability of failure from a hand-authored stress list.

A superiority claim requires:
- exact matched functional mission;
- candidate-specific but equivalent safety boundaries;
- calibrated instrumentation and measurement uncertainty;
- preregistered primary outcomes;
- repeated physical trials and independent analysis;
- no hard-safety regression;
- public negative results and scenario-level deltas.

## 7. Proposed Luminous targets

These are programme targets, not present performance claims.

### Software/evidence qualification
- 100% required load-map and vehicle-configuration identity.
- 100% exact cargo-mass conservation across route segments.
- 100% detection of frozen hard-limit negative controls.
- 100/100 scenario input-order permutations produce identical canonical reports.
- Zero false-feasible results on the frozen finite adversarial corpus.
- Every worst-case margin names the exact binding scenario.
- No ungrounded probability or continuous-robustness claim.

### Physical product targets
Do not set a universal percentage improvement before collecting baseline variance. For each mission, preregister a meaningful improvement threshold after pilot measurements. Candidate targets should include:
- improved loaded braking margins without wheel-contact loss or stability regressions;
- improved repeated-stop thermal performance;
- lower energy per completed task, not merely lower energy per kilometre unloaded;
- lower technician-hours and shorter time-to-restoration;
- better fit/accessibility and lower load-handling effort;
- lower whole-life cost without transferring burden to public infrastructure or unpaid maintenance.

## 8. Near-term competitive strategy

Do not try to beat every reference product on every spec. Pick a mission where current architectures show a real trade-off:
- a compact household cargo mission with narrow storage/parking constraints;
- a repeatable multi-drop local-business mission;
- a high-gradient hot-climate mission with loaded descending/braking duty;
- an adaptive family/accessible mobility mission.

Then build a matched benchmark around it and test the incumbent products. The first engineering advantage should be an evidenced combination of control, mission completion, serviceability and cost—not a bigger motor or a larger advertised MGVW.

## 9. Standards and legal boundary

The EN 17860 family must be mapped by exact intended use and architecture. DIN lists DIN EN 17860-2:2026-10 as available pre-publication in October 2026 and states that it replaces DIN EN 17860-2:2025-06. Obtain the exact licensed normative text and laboratory-agreed edition before freezing a conformity matrix.

EN 17860-5:2024 covers carrier-cycle electrical systems, batteries and chargers but explicitly excludes charging stations. A Luminous inductive dock requires its own system-level qualification.

The CPSC micromobility lithium-ion battery rule is a proposed US rule as of 20 December 2026, not a final rule. The South African road-vehicle classification and commencement position must be checked separately before public-road product claims.

This document is a public-source benchmark plan, not a standards interpretation or certification opinion.


## 10. Empirical and model research anchors for dynamic handling

### DEKRA 2025 cargo-cycle braking tests

DEKRA Accident Research reports tests on five cargo-bike models/types, including new and high-mileage examples. Test conditions included rider plus instrumentation, an added 50 kg load, and a fully loaded configuration up to the manufacturer's permitted total mass. The press release reports unloaded deceleration values from 4.4 to 7.7 m/s² and individual Long John manoeuvres up to 8 m/s². These values are a test-specific public reference, not a universal cargo-cycle target; the source does not make all load/surface/model configurations interchangeable.

Sources:
- https://www.dekra.com/en/cargo-bikes-braking-tests/
- https://dekraprod-media.e-spirit.cloud/416969f7-5dae-4948-b0f6-809804143c1e/media/2025-04-02-dekra-press-release-cargo-bikes-braking-tests.pdf

### Integral braking system (IBS) third-party test summary

MAGURA's 7 October 2025 page summarizes a DEKRA expert opinion based on bench testing and realistic road trials with seven riders. For its reported fully loaded e-cargo-bike emergency-braking test, the page reports average deceleration of 5.8 m/s² and 5.9 m with IBS, compared with 3.5 m/s² and 8.8 m without IBS. This is a manufacturer-published summary of a third-party test, not raw independent data reproduced by Luminous. Obtain and audit the full expert report before using the values as a fixed comparator.

Source: https://magura.com/dekra-expert-opinion-magura-ibs/

### Cargo geometry and loading influence

Paudel and Yap (2024), Heliyon, DOI 10.1016/j.heliyon.2024.e29524, study eight cargo bikes across retrofitted, Long John and Longtail architectures and three cargo-loading locations. Their reported rideability/safety measures include minimum speed for self-stability, maximum acceleration/deceleration before loss of wheel-ground contact, steady-turn handlebar torque and obstacle-negotiation force.

Source: https://www.sciencedirect.com/science/article/pii/S2405844024055555

### Measured cargo-cycle dynamics

Vrignaud et al. (2024), Technische Mechanik 44(2), 61–67, DOI 10.24352/UB.OVGU-2024-054, describe an instrumented single-track cargo cycle measuring saddle, pedal and steering forces, steering movement and velocity. This supports a human/vehicle instrumentation track rather than relying only on catalogue geometry and static mass values.

Source: https://journals.ub.ovgu.de/index.php/techmech/article/view/2209

### Rider-in-the-loop bicycle dynamics

Bush and Zhang (2025), IFAC-PapersOnLine, DOI 10.1016/j.ifacol.2025.12.264, compare a standard Whipple bicycle model with MuJoCo for low-speed riding, then measure rider/bicycle steering and roll interaction on a robotic bicycle. Their fitted rider data covers five subjects. This is an important methodological lead, but it is not cargo-cycle validation and the five subjects do not establish a population-level rider model.

Source: https://www.sciencedirect.com/science/article/pii/S240589632502974X

### Programme consequence

The current Luminous analytic oracle addresses only longitudinal two-contact-patch screening. It does not represent:
- roll, yaw, lean, steering torque or rider balance;
- rider-specific control response;
- tire relaxation, load sensitivity or transient contact;
- obstacle impact and suspension response;
- brake fade or ABS dynamics.

The next research owner is CYCLE-RIDER-DYNAMICS-001 (#8284). It should reproduce the Whipple benchmark and published cargo-bike study trends before making LumaCargo handling claims.
