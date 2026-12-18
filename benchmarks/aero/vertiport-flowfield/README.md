# AeroWeft Vertiport Flowfield — benchmark input contract v0.1

Status: synthetic-first input/scoring contract; no physical data admitted yet.
Owner: AeroWeft Vertiport Flowfield Qualification (#8242).
Claim ceiling: exact-grid comparison semantics only; not a CFD result, site-safety finding, human injury model, regulatory approval or operational permission.

## Purpose

Qualify predicted downwash/outwash fields for the exact combination of aircraft/rotor configuration, operating state, site geometry, environment, numerical model and instrumentation. This benchmark is specifically about the interaction of aircraft-induced flow with rooftop edges, setbacks, terminal/building wakes, surrounding obstacles, ground handling areas and receptor locations.

This is not a generic eVTOL compatibility flag or universal stand-off-radius calculator.

## Data admission status

| Source | Role | Initial status | Limitation |
|---|---|---|---|
| FAA DOT/FAA/TC-26/35 (2026) | Full-scale helicopter/eVTOL downwash/outwash and landing-accuracy research | CANDIDATE | Public report is not automatically a raw machine-readable dataset; request and record rights/availability |
| Romander et al., VFS Forum 82 (2026), DOI 10.4050/F-0082-2026-0334 | Single-rotor NASA Ames outdoor test; hot-film and BOSV methods | RIGHTS_PENDING | Proceedings identify presentation-only; no raw data assumed admitted |
| UK CAA CAP 2576A (2023) | Computational modelling methodology and limitations | CANDIDATE | Model study, not universal full-scale validation |
| Synthetic fixture in this directory | Contract/negative-control test | SYNTHETIC_ONLY | Must never be reported as measured aircraft/site evidence |

## Canonical case fields

Each case must bind exact SHA-256 identities for aircraft/rotor configuration, site geometry and receptor map, atmospheric/environment input, measurement profile/calibration, and numerical model/solver build. It must additionally name the coordinate frame, vertical datum, time basis and SI velocity unit. Every measured and predicted sample binds the same canonical context digest.

Samples match only by exact sample ID, timestamp and spatial coordinates. No implicit interpolation is allowed by the reference oracle.

## Measurement contract

Preserve raw 3D velocity components in m/s and raw timestamps. Store sensor uncertainty, sensor identity, sensor placement/orientation and calibration provenance. Derived values such as instantaneous maxima, moving means, moving 95th-percentile values and time-integrated quantities are separate named outputs. Do not substitute a 3-second moving 95th percentile for an instantaneous peak.

The 34.5 mph / 15.42288 m/s value is only an explicitly named FAA design-caution trigger when the relevant guidance says it applies. It is not a universal injury threshold. A measured or predicted uncertainty interval crossing the trigger is ambiguous and fails the threshold-completeness gate.

## Scoring oracle

tools/aeroweift-flowfield-reference/flowfield_reference.py compares only exact matched samples. It reports vector-component RMSE, speed MAE, maximum speed underprediction, mean vector-direction error, sample coverage, false-safe caution classifications and unassessed observed exceedances.

Missing model samples are unassessed; they are never imputed as zero flow. A missing prediction at a measurement that definitely exceeds the named threshold fails the completeness gate without being mislabeled as a false-safe prediction. The oracle is an independent scorer, not a flow solver.

Run the following from the repository root:

    python3 -m unittest discover -s tools/aeroweift-flowfield-reference -p 'test_*.py' -v
    python3 tools/aeroweift-flowfield-reference/flowfield_reference.py benchmarks/aero/vertiport-flowfield/fixtures/synthetic-single-rotor-criterion.json

The fixture intentionally contains a false-safe underprediction. Its hard_gate_pass must be false. The context digest is bound to the exact context in this frozen fixture.

## Validation stages

1. Analytic/actuator-disk and isolated single-rotor references.
2. Multi-rotor interaction using exact rotor layout; do not add independent rotor fields as though interactions were linear.
3. Site geometry: roof edges, setbacks, parapets, walls, canopies, terminal/building blocks and open-pad controls.
4. Terrain and atmosphere: slope, ridge/valley, coastal wind, stratification and gust regimes, only after corresponding measurements are admitted.
5. Receptor handoff to AeroWeft #5539 for population/vulnerability analysis; this benchmark does not own that consequence model.

## Matched model families

Where the same geometry, operating state, data and measurement operator are available, compare actuator-disk/momentum references, RANS, LES or hybrid RANS/LES, vortex-particle/free-wake methods, and data-driven surrogates with explicit domain checks. Keep numerical verification (grid/time-step convergence) separate from physical validation against independent measurements.

A valid solver ranking requires matched inputs, resource budgets, output locations, measurement operators and held-out data. Report runtime, memory, mesh/time-step, convergence and abstention alongside error metrics.

## Claim ceiling

No solver has been validated by this benchmark yet. No physical aircraft dataset is admitted for confirmatory scoring. The current fixture is deliberately synthetic and is only evidence that the scoring contract detects a known underprediction case.

Source admission details and current rights states are maintained in source-register.json. Confirmatory data admission requires original bytes, reuse permission, metadata completeness and independent sampling-unit definitions.


## Analytic momentum reference (new v0.1 supplement)

The ideal isolated-hover actuator-disk oracle is documented in \`docs/research/aviation/ACTUATOR_DISK_REFERENCE_V0_1.md\` and implemented in \`tools/aeroweift-flowfield-reference/actuator_disk_reference.py\`. It checks one-dimensional momentum, mass-flow and ideal induced-power closure; it does not model ground effect, rotor interaction, obstacles or site outwash.

Run:

    python3 -m unittest discover -s tools/aeroweift-flowfield-reference -p 'test_*.py' -v
    python3 tools/aeroweift-flowfield-reference/actuator_disk_reference.py 500 1.225 1.0

The frozen numerical example in \`references/ideal-hover-momentum-v0.json\` is synthetic analytic data, not an aircraft measurement.

## SOTA comparison update

- NASA's Peters & Shirazi actuator-line study compares OVERFLOW actuator-line predictions with experiment for single-rotor OGE, single-rotor IGE and tandem-rotor IGE, as well as blade-resolved CFD and CHARM. It reports useful outwash fidelity at substantially lower computational cost for its declared cases. This is a core matched baseline; the exact model build and input setup must be recoverable before claiming reproduction.
- NASA's 2023 quadrotor ground-effect study compares OVERFLOW and vortex-particle-mesh methods and reports higher-velocity flow regions between rotors.
- NASA's November 2026 RCAS/VPM multirotor study analyzes rotor spacing and rotational direction on the NASA Multirotor Test Bed.
- NASA MTB2 publicly links wind-tunnel data, a variable readme, rotor positions and test report. Its measurements are rotor performance/loads, not spatial outwash velocity. See issue #8247 for a separate load-interaction qualification contract.

References:
- https://ntrs.nasa.gov/citations/20240015228
- https://ntrs.nasa.gov/citations/20230005883
- https://doi.org/10.1016/j.ast.2026.112961
- https://rotorcraft.arc.nasa.gov/Research/Programs/MTB2.html
