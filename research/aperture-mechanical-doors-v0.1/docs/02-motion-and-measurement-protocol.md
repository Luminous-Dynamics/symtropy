# Motion Model and Comparative Benchmark Protocol

## 1. Principle

A single opening-force value is an incomplete description of a mechanical door. The measured response depends on geometry, mass distribution, pressure, seals, latch, bearings, speed, acceleration, temperature, installation and wear.

Report the full torque-versus-angle and force-versus-angle traces, including repeatability and uncertainty.

## 2. First-order analytical model

For a uniform rectangular leaf of mass m, width w, thickness t, with a vertical pivot axis located at horizontal coordinate x_p and depth y_p, the vertical-axis mass moment of inertia is:

J_z = m(w² + t²)/12 + m[(w/2 − x_p)² + (t/2 − y_p)²]

For discrete payload masses m_i at coordinates (x_i, y_i):

J_payload = Σ m_i[(x_i − x_p)² + (y_i − y_p)²]

For uniform pressure difference Δp over a rectangular leaf of width w and height h, the idealized yaw torque is:

T_pressure = Δp · w · h · (w/2 − x_p)

Equivalent tangential handle force at radius r is:

F_handle = |T|/r

These are screening equations. They do not model bearing friction, local pressure, gusts, air flow, frame deformation, dynamic impact, nonlinear seals, anchorage, floor plates, structural load paths or closer characteristics. They are not design values for structural members or certification.

The included Python reference module implements these equations with input validation and unit tests. It is an independent analytical oracle, not a controller or product model.

## 3. Required specimen identity

Every test record must identify:
- unique specimen and configuration IDs;
- leaf width, height, thickness, total mass and measured centre of gravity;
- payload inventory and coordinates for loaded furniture leaves;
- pivot coordinates and support arrangement;
- handle location/radius, latch, seals and stops;
- frame, substrate, anchorage and installation method;
- opening direction, travel angle and allowed operating states;
- ambient temperature, relative humidity and pressure differential;
- conditioning history, cycle count and maintenance state.

Unknown fields remain unknown. Do not infer them from nominal drawings when a physical measurement is available.

## 4. Measurement channels

Minimum channels for a motion trace:
- angle versus time;
- applied tangential force or direct pivot torque versus angle;
- angular velocity and acceleration derived with declared filtering;
- closed-position alignment and reveal measurements;
- acoustic mechanism signature under a fixed microphone geometry;
- ambient temperature and relative humidity;
- optional pressure difference across the leaf.

Instrument metadata:
- instrument ID, range, resolution, calibration date and certificate;
- sampling rate, filter, synchronization and data-processing revision;
- uncertainty budget and repeat/block structure.

Force measured at a handle must be converted using the actual perpendicular moment arm. Do not treat force and torque as interchangeable when the handle geometry changes.

## 5. Matched comparison

A fair competitor comparison must match or explicitly normalize:
- opening type and operating mode;
- leaf width, height, thickness, mass and centre of gravity;
- pivot offset, handle radius and latch/seal configuration;
- installed substrate and anchorage;
- angle range, speed profile and environmental state;
- conditioning and cycle history.

Publish both raw observations and the normalized comparison. If matching is not possible, classify the result as contextual evidence, not a head-to-head ranking.

Keep at least four evidence classes separate:
1. component specification / capacity claim;
2. manufacturer project case study;
3. complete-assembly standardized test;
4. Aperture's own matched physical test.

## 6. Test families and standards routing

- **Manual operating effort:** EN 12046-2 and EN 12217:2015 are relevant for in-scope hinged/pivoted or sliding pedestrian doorsets with latches. The EN 12217 classification is for manual operation; self-closing devices engaged and certain special emergency devices are excluded. Verify the exact locally adopted edition and scope.
- **Repeated operation:** EN 1191:2012 and classification under EN 12400 are relevant references for complete windows/pedestrian doorsets. ISO 8274:2005 is a current ISO reference for complete door/window assemblies and was reviewed and confirmed in 2025. Select one method appropriate to the product, not a mixture of cycle counts.
- **Self-closing devices:** EN 1154:1996+A1:2002 is a relevant controlled-closing-device route. Verify current status and national adoption before specifying or claiming conformity.
- **Acoustic transmission:** ISO 10140-2:2021 measures laboratory airborne sound insulation of building elements; ISO 717-1:2020 provides rating rules. Mechanism operating noise is a different measurement and must not be reported as whole-door sound insulation.
- **Thermal transmission:** ISO 10077-1:2017 covers calculation of thermal transmittance of windows and pedestrian doors in scope. It does not itself include solar gain, air leakage, condensation or the building junction.
- **South African accessibility / building rules:** verify the current official SABS edition of SANS 10400-S and all project-specific fire, egress, structural, energy and local-authority requirements before geometry freeze. Do not reuse historical dimensions as current compliance values without checking the official text.

Standards references:
- ISO 8274: https://www.iso.org/standard/42860.html
- EN 1191 overview: https://knowledge.bsigroup.com/products/windows-and-doors-resistance-to-repeated-opening-and-closing-testmethod
- EN 12400 test/classification context: https://www.pfb-rosenheim.de/en/tests/repeated-opening-and-closing/
- EN 12217: https://knowledge.bsigroup.com/products/doors-operating-forces-requirements-and-classification
- EN 1154: https://www.intertekinform.com/en-gb/standards/en-1154-1996-a1-2002-344791_saig_cen_cen_3152700/
- ISO 10140-2: https://www.iso.org/standard/79487.html
- ISO 717-1: https://www.iso.org/standard/77435.html
- ISO 10077-1: https://www.iso.org/standard/67090.html

## 7. Proposed benchmark targets (hypotheses, not results)

- Preliminary residential mechanical-door endurance: 100,000 cycles on the complete configured assembly, with the applicable standard's setup and termination criteria.
- Higher-use stretch: 200,000–500,000 cycles, selected by declared duty category.
- Specialist one-million-cycle research target only where the use case and assembly justify it.
- Reveal stability: establish initial distribution and post-conditioning/post-cycle change; do not set a universal 3 mm pass criterion from a single case study.
- Operating effort: aim for at least 20% lower P95 torque than a matched comparator in the declared operating mode, with no regression in safe closing, retention, alignment, durability or egress. This is a research hypothesis, not a universal accessibility criterion.
- Serviceability: record median and P90 time, tools, skills, replacement parts, damage and post-service performance. Set numeric targets only after baseline observations.
- Acoustic performance: use standardized complete-element transmission testing for sound insulation; separately report mechanism noise with fixed geometry and background-noise control.

## 8. Statistical design

Start with a pilot across independent specimens to estimate between-specimen variance. Sensor samples within one door are repeated measures, not independent specimens. Randomize run order where practical, block by specimen and test day, pre-register exclusions, retain raw traces, report confidence intervals and identify calibration uncertainty. Determine confirmatory sample size from pilot variance and a predeclared effect size.

## 9. Qualification rules

Safety and structural gates precede performance ranking. A failed or unknown critical gate cannot be averaged away. Queued, skipped, synthetic or modelled evidence cannot qualify a physical requirement. No scalar score may conceal a weak safety, durability or egress dimension.
