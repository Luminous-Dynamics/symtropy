# Finite Scenario Envelope v0.1

## Purpose

Aggregate a declared finite set of complete cargo-cycle braking cases into a deterministic stress report. The report retains every scenario, exposes binding worst margins and fails the complete corpus if any scenario is infeasible.

## Explicit non-claim

This is not a continuous robust optimization guarantee. Evaluating low/high or corner cases does not establish that every interior combination is safe. It is not a probability-of-failure model, and it does not create a physical safety case.

## Scenario identity

Every scenario has a stable non-empty identifier. Duplicate IDs reject the entire corpus. Outcomes are sorted by scenario ID, so reordering input rows cannot alter the canonical report.

## Evidence by input family

Each scenario carries separate evidence metadata for:
- road grade;
- front/rear friction coefficients;
- total mass and CG geometry;
- front/rear brake allocation.

Synthetic and assumption values may omit a source reference, but remain explicitly labelled. Vendor-published, measured and independent-test values require non-empty references. A reference is a source locator, not authentication.

## Hard-gate logic

A scenario passes only when:
- both normal loads remain positive;
- the front braking demand does not exceed front friction capacity;
- the rear braking demand does not exceed rear friction capacity.

The complete corpus passes only when every scenario passes. Performance in one scenario cannot compensate for failure in another.

The report exposes minimum front/rear normal loads and minimum front/rear braking margins, together with the scenario ID attaining each minimum. Negative values remain visible.

## Benchmark suite

A useful stress corpus should include:
1. Nominal ready-to-ride case.
2. Maximum permissible gross mass and component-specific limit.
3. Forward, rearward and elevated cargo positions.
4. Low/high rider mass and posture-derived CG changes.
5. Uphill, level and downhill grades.
6. Dry and lower-friction surfaces, with evidence class preserved.
7. Front/rear brake-allocation variation.
8. Battery/assist off and regenerative braking unavailable as separate operating cases where relevant.
9. Repeated braking and brake thermal state as future physical/model work; v0.1 does not model brake fade.
10. Missing, duplicate, invalid or mismatched evidence controls.

## Statistical interpretation

Do not report a probability of failure from an authored scenario list. If an operational probability is later required, define a target population, sampling process, dependence structure, censored/aborted event handling, calibration and external validation. A convenient uniform distribution over parameter bounds is not a measured population.

## Promotion

- Frozen synthetic scenario fixture: code contract only.
- Measured scenario parameters: laboratory/field input evidence.
- Analytic output: model-based screening only.
- Physical safety claim: requires independent testing and standards/compliance work.
- Product superiority: requires preregistered matched tests and uncertainty analysis.
