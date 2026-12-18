# Model adequacy and decision protocol v0.1

## Paradigm shift

Move from one best-fit density volume to competing geological explanations plus quantities of interest that matter to a declared decision.

## Separate uncertainty classes

1. Measurement: instrument noise, calibration, station position/elevation, drift and repeatability.
2. Parameter: density, geometry and interface uncertainty conditional on one family.
3. Model family: cavity versus contact versus dipping body versus fold.
4. Model discrepancy: omitted sources, regional-field error, topography, datum mismatch and observation-operator error.
5. Decision functional: uncertainty in a target such as mass deficit, cavity roof depth or whether a planned corridor intersects a risk volume.

Do not collapse these into one confidence score.

## Model-family protocol

- Define geological families before exposing held-out truth.
- Include at least one scoring-only family absent from the estimator's candidate library.
- Maintain multiple candidates where observations do not discriminate.
- Run held-out posterior predictive checks.
- Measure survey-footprint, padding and regional-field sensitivity.
- Report prior-dominated and non-identifiable regions.
- Abstain when model adequacy or functional calibration fails.

## Decision protocol

For each quantity of interest, preregister the decision threshold and loss matrix, false-positive/false-negative consequences, cost and feasibility of additional observations, confidence requirements, decision-changing evidence and unresolved-result action.

The survey planner may use only current evidence and candidate likelihoods; it must never access held-out truth.

## Negative controls

- Duplicate a correlated station and ensure information is not double-counted.
- Shuffle station coordinates.
- Alter vertical sign or CRS metadata.
- Omit or perturb regional trends.
- Inject an omitted source.
- Use a geological family absent from the candidate library.
- Perturb topography and station heights.
- Create null cases with no anomaly.
- Make the target prior-dominated.
- Shift survey boundary and padding.
- Perturb covariance metadata.
- Shift noise spectrum.

## Related Luminous work

- Symtropy #1760 GEO-OBS-001: active observation design/model discrimination. Reuse generic ranking utilities.
- Symtropy #1728 GEO-SIM-001: known-truth observability controls.
- Symtropy #5983 LUNAR-SUBSURFACE-OBSERVABILITY-001: multi-modal cavity/lava-tube survey fusion; gravity is one modality.
- Sol Atlas #121 GEO-DATA-001: separate Aubert geodynamo simulation ingestion.
- Mycelix #2410 SCI-EVID-001: scientific artifact/provenance semantics.